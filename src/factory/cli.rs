// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board factory ingest|log|replay` (FR-088).

use std::process::ExitCode;
use std::{collections::BTreeSet, path::PathBuf};

use clap::{Args, Subcommand};
use ix_trace_rs::implements;

use super::error::{FactoryError, FactoryErrorCode};
use super::fold::{Cut, FoldKind, FoldRules, Replay, check_unambiguous, replay};
use super::ingest::repo::RepoEvents;
use super::ingest::tracker::TrackerEvents;
use super::ingest::{
    Adapter, BuildEvents, BuildRecords, ControllerRecords, HostCapacity, IngestReport, LaneRecords,
    ReviewRecords, TokenRecords, ingest,
};
use super::log::FactoryLog;
use super::model::{
    BatchName, GroupName, ProgramId, Repository, Source, Subject, Ticket, Timestamp,
};
use crate::flow::pack::Pack;
use crate::plan::lifecycle::Lifecycle;
use crate::plan::rules::{Fsl, KindRules, PackDirs, RuleRunner};
use crate::program_registry;
use crate::program_store::RelayStore;
use crate::work_scope::now_ms;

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
    #[arg(long, conflicts_with = "order")]
    issue: bool,
    /// Replay a priority order (a JSON list of item ids). Repeat for alternatives.
    #[arg(long, value_name = "FILE")]
    order: Vec<PathBuf>,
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
    /// Include current batch grouping and activities. Uses last cached tracker evidence.
    #[arg(long, conflicts_with_all = ["at", "known_at"])]
    gantt_details: bool,
    /// Include live batch analyses, lane evidence and open work outside batches.
    #[arg(long, conflicts_with_all = ["at", "known_at"])]
    planning_details: bool,
    /// Read the program's live pull-request observations from a flow check JSON assessment.
    #[arg(long, conflicts_with_all = ["at", "known_at", "sections", "gantt_details", "planning_details"])]
    program_readings: Option<PathBuf>,
}

#[derive(Args, Debug)]
pub(super) struct AdvanceArgs {
    /// The program.
    #[arg(long)]
    pub(super) program: String,
    #[command(flatten)]
    pub(super) packs: PackDirs,
    #[command(flatten)]
    pub(super) more: FactoryPacks,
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
        Action::Forecast(args) => forecast_command(args),
    }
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
    ingest_into(args, json, &program, &mut relay()?)
}

#[implements("FR-088-AC-6", "FR-088-AC-15", "FR-088-AC-23")]
fn ingest_into(
    args: &IngestArgs,
    json: bool,
    program: &ProgramId,
    store: &mut dyn crate::program_store::ProgramStore,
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
        .then(|| TrackerEvents::from_env(tickets.clone(), scope.clone()));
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
    let mut repo_events = RepoEvents::new(repositories, repo_issues);
    if let Some(reason) = repo_unavailable {
        repo_events = repo_events.with_unavailable(reason);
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
        } else if *source == Source::Tracker {
            if let Some(adapter) = tracker_events.as_ref() {
                adapters.push(adapter);
            }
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
    let report = ingest(
        &mut FactoryLog::new(store, program),
        program,
        &adapters,
        since,
        now,
    )?;
    print_report(&report, json);
    Ok(if !report.refused.is_empty() {
        4
    } else if !report.unread.is_empty() {
        1
    } else {
        0
    })
}

#[cfg(test)]
mod source_tests {
    use super::{Source, ingest_sources};
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-090-AC-12")]
    fn program_readings_are_live_only() {
        #[derive(Parser)]
        struct Factory {
            #[command(subcommand)]
            action: Action,
        }
        let command = [
            "factory",
            "view",
            "--program",
            "QSL",
            "--program-readings",
            "check.json",
        ];
        let Action::View(view) = Factory::try_parse_from(command).unwrap().action else {
            unreachable!()
        };
        assert_eq!(
            view.program_readings.as_deref(),
            Some(std::path::Path::new("check.json"))
        );
        for extra in [
            ["--at", "2026-12-01T00:00:00Z"],
            ["--known-at", "2026-12-01T00:00:00Z"],
            ["--section", "readings"],
        ] {
            assert!(Factory::try_parse_from(command.into_iter().chain(extra)).is_err());
        }
    }

    #[test]
    #[trace("FR-090-AC-4", "FR-090-AC-14")]
    fn program_readings_include_unplanned_changes_and_reject_failed_sources() {
        use super::view::{SectionResult, coverage::Freshness};
        use serde_json::json;

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("check.json");
        let at = "2026-12-01T00:00:00Z";
        let mut check = json!({
            "format": "flow-check/1", "program": "QSL", "observed_at": at, "unavailable": [],
            "viewer_readings": {
                "repo_activity_available": false,
                "observations": [{
                    "format": "flow-observation/1", "at": at, "lifecycle": "CHANGE",
                    "item": "org/repo#1", "state": "Building", "facts": {}, "findings": []
                }]
            }
        });
        let original = check.to_string();
        std::fs::write(&path, &original).unwrap();
        let (_, SectionResult::Available { data, sources }) =
            super::program_readings(&path, "QSL").unwrap()
        else {
            panic!("program readings missing")
        };
        assert_eq!(
            data.iter().map(|r| r.item.as_str()).collect::<Vec<_>>(),
            ["org/repo#1"]
        );
        assert_eq!(sources.get(&Source::Repo), Some(&Freshness::Unavailable));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
        assert!(super::program_readings(&path, "FPC").is_err());
        check["unavailable"] =
            json!([{"source":"GitHub pull requests of org/repo","reason":"timeout"}]);
        std::fs::write(&path, check.to_string()).unwrap();
        assert!(super::program_readings(&path, "QSL").is_err());
    }

    #[test]
    #[trace("FR-090-AC-1", "FR-090-AC-12")]
    fn planning_evidence_cli_only_accepts_the_live_view() {
        use super::Action;
        use clap::Parser;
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
            let err =
                Factory::try_parse_from(base.into_iter().chain([flag, "2026-12-26T00:00:00Z"]))
                    .err()
                    .unwrap();
            assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
        }
    }

    #[test]
    #[trace("FR-088-AC-11")]
    fn ingest_accepts_seven_days_as_one_week() {
        use super::Action;
        use clap::Parser;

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
    #[trace("FR-088-AC-2", "FR-088-AC-6", "FR-088-AC-23", "FR-089-AC-1")]
    fn controller_cli_records_a_single_gap_and_recovers_in_the_program_log() {
        use super::{Action, FactoryLog, ProgramId, ingest_into};
        use crate::factory::event::Payload;
        use crate::program_review::ProgramScope;
        use crate::program_store::MemoryStore;
        use clap::Parser;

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
            assert_eq!(ingest_into(&args, true, &program, &mut store).unwrap(), 1);
        }
        std::fs::write(
            &path,
            r#"{"format":"controller-observation/1","program":"DEMO","ticket":"T-1","at":"2026-01-01T00:00:00Z","fact":{"kind":"close_observed"}}"#,
        )
        .unwrap();
        for _ in 0..2 {
            assert_eq!(ingest_into(&args, true, &program, &mut store).unwrap(), 0);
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

#[implements("FR-091-AC-8", "FR-091-AC-12", "FR-091-AC-13")]
fn forecast_command(args: &ForecastArgs) -> Result<u8, Failure> {
    use super::forecast::{forecast, issue};
    use super::model::ItemId;
    let rules = rules_of(&args.packs, &args.more, true)?;
    let program_id = ProgramId::new(args.program.as_str())?;
    let mut store = relay()?;
    let program = program_registry::fetch(&mut store, &args.program).map_err(lookup_failure)?;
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
    let mut orders = Vec::new();
    for path in &args.order {
        let bytes = std::fs::read(path)
            .map_err(|err| FactoryError::store(format!("{}: {err}", path.display())))?;
        let order = serde_json::from_slice::<Vec<ItemId>>(&bytes)
            .map_err(|err| Failure::unknown(format!("{}: {err}", path.display())))?;
        orders.push(order);
    }
    if orders.is_empty() {
        orders.push(Vec::new());
    }
    let mut records = Vec::new();
    for order in orders {
        let record = forecast(
            &input,
            &program.scope().lanes,
            &events,
            as_of,
            args.seed,
            args.runs,
            &order,
        )?;
        if args.issue {
            let path = crate::factory::forecast::archive_store::default_path()
                .map_err(|err| FactoryError::store(err.to_string()))?;
            issue(&mut log, &path, &record, now)?;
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

fn replay_command(args: &ReplayArgs) -> Result<u8, Failure> {
    let at = time_arg(args.at.as_ref())?;
    let known_at = time_arg(args.known_at.as_ref())?;
    let rules = rules_of(&args.packs, &args.more, true)?;
    let program_id = ProgramId::new(args.program.as_str())?;
    let mut store = relay()?;
    let program = program_registry::fetch(&mut store, &args.program).map_err(lookup_failure)?;
    let runner: Box<dyn RuleRunner> = Box::new(Fsl(args.packs.fsl.clone()));
    let events = FactoryLog::new(&mut store, &program_id).read()?;
    let report = replay(
        &Replay {
            rules: &rules,
            plan: &program.scope().plan,
            program: program.name(),
            plan_revision: program.revision(),
            runner: runner.as_ref(),
        },
        &events,
        Cut { at, known_at },
    );
    println!(
        "{}",
        serde_json::to_string_pretty(&report)
            .map_err(|error| FactoryError::store(error.to_string()))?
    );
    Ok(0)
}

#[implements("FR-090-AC-14")]
fn view_command(args: &ViewArgs, json: bool) -> Result<u8, Failure> {
    use super::view::{FactoryView, Section, derive_with_history};
    let opts = &args.replay;
    let cut = Cut {
        at: time_arg(opts.at.as_ref())?,
        known_at: time_arg(opts.known_at.as_ref())?,
    };
    let id = ProgramId::new(opts.program.as_str())?;
    let sections = if args.program_readings.is_some() {
        &[Section::Coverage, Section::Readings]
    } else {
        args.sections.as_slice()
    };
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
        let history = if events
            .iter()
            .any(|e| matches!(e.payload, super::event::Payload::FactoryForecastIssued(_)))
            && (sections.is_empty()
                || sections.iter().any(|s| {
                    matches!(
                        s,
                        super::view::Section::Timeline
                            | super::view::Section::Scoreboard
                            | super::view::Section::ForecastScores
                    )
                })) {
            crate::factory::forecast::archive_store::default_path()
                .and_then(|path| crate::factory::forecast::archive_store::read(&path))
                .map(|entries| {
                    entries
                        .into_iter()
                        .filter_map(|entry| match entry {
                            crate::factory::forecast::archive_store::Entry::Issued { forecast } => {
                                Some(*forecast)
                            }
                            crate::factory::forecast::archive_store::Entry::Forecast { .. }
                            | crate::factory::forecast::archive_store::Entry::Score { .. } => None,
                        })
                        .collect::<Vec<_>>()
                })
                .map_err(|error| error.to_string())
        } else {
            Ok(Vec::new())
        };
        let live_readings = args
            .program_readings
            .as_ref()
            .map(|path| program_readings(path, program.name()))
            .transpose()?;
        let cut = live_readings.as_ref().map_or(cut, |(at, _)| Cut {
            at: Some(*at),
            known_at: None,
        });
        let mut view = derive_with_history(
            &input,
            &events,
            cut,
            sections,
            history.as_deref().map_err(String::as_str),
        );
        if let Some((_, readings)) = live_readings {
            view.readings = Some(readings);
        }
        if args.gantt_details || args.planning_details {
            let snapshot = crate::LinearGraphQlSource::from_env()
                .and_then(crate::ReadService::open_default)
                .and_then(|service| service.cached_workspace_snapshot())
                .map_err(|error| error.to_string())
                .and_then(|snapshot| snapshot.ok_or_else(|| "no cached tracker snapshot".into()));
            let builds = match &view.builds {
                Some(super::view::SectionResult::Available { data, .. }) => Some(data),
                _ => None,
            };
            let snapshot = snapshot.as_ref().map_err(String::as_str);
            if args.gantt_details {
                view.gantt = Some(super::view::gantt::details(
                    input.plan, &events, builds, snapshot,
                ));
            }
            if args.planning_details {
                view.planning = Some(crate::plan::analysis::live(
                    &program,
                    None,
                    Ok(&events),
                    Some(crate::plan::unplanned::from_snapshot(&program, snapshot)),
                ));
            }
        }
        Ok(view)
    };
    let (view, exit) = match read() {
        Ok(view) => (view, 0),
        Err(failure) => (
            FactoryView::failed(&opts.program, sections, &failure.error),
            failure.exit,
        ),
    };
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

/// The live viewer follows pull requests in scope even when the program has no dispatch plan.
#[implements("FR-090-AC-4")]
fn program_readings(
    path: &std::path::Path,
    program: &str,
) -> Result<
    (
        Timestamp,
        super::view::SectionResult<Vec<crate::flow::log::Observation>>,
    ),
    Failure,
> {
    use std::io::Read;

    use super::view::{SectionResult, coverage::Freshness};
    use crate::flow::{Unavailable, check::ViewerReadings};
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Snapshot {
        format: String,
        program: String,
        observed_at: Timestamp,
        unavailable: Vec<Unavailable>,
        viewer_readings: ViewerReadings,
    }

    let unreadable = |reason: String| FactoryError::new(FactoryErrorCode::SourceUnreadable, reason);
    const MAX_ASSESSMENT: u64 = 32 * 1024 * 1024;
    let mut bytes = Vec::new();
    let size = std::fs::File::open(path)
        .and_then(|file| file.take(MAX_ASSESSMENT + 1).read_to_end(&mut bytes))
        .map_err(|error| unreadable(format!("{}: {error}", path.display())))?;
    if u64::try_from(size).map_or(true, |size| size > MAX_ASSESSMENT) {
        return Err(unreadable(format!("{}: assessment exceeds 32 MiB", path.display())).into());
    }
    let snapshot: Snapshot = serde_json::from_slice(&bytes)
        .map_err(|error| unreadable(format!("{}: {error}", path.display())))?;
    if snapshot.format != "flow-check/1" || !snapshot.program.eq_ignore_ascii_case(program) {
        return Err(unreadable(format!(
            "{}: expected a flow check for {program}",
            path.display()
        ))
        .into());
    }
    if !snapshot.unavailable.is_empty() {
        let reasons = snapshot
            .unavailable
            .iter()
            .map(|source| format!("{}: {}", source.source, source.reason))
            .collect::<Vec<_>>()
            .join(", ");
        return Err(unreadable(reasons).into());
    }
    for reading in &snapshot.viewer_readings.observations {
        if reading.format != "flow-observation/1"
            || Timestamp::parse(&reading.at)? != snapshot.observed_at
        {
            return Err(unreadable(format!(
                "{}: inconsistent observation for {}",
                path.display(),
                reading.item
            ))
            .into());
        }
    }
    let repo = if snapshot.viewer_readings.repo_activity_available {
        Freshness::Fresh
    } else {
        Freshness::Unavailable
    };
    Ok((
        snapshot.observed_at,
        SectionResult::Available {
            data: snapshot.viewer_readings.observations,
            sources: [
                (Source::Repo, repo),
                (Source::Tracker, Freshness::Fresh),
                (Source::Review, Freshness::Fresh),
                (Source::Lane, Freshness::Fresh),
            ]
            .into(),
        },
    ))
}
