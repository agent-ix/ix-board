// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `scope`, `program` and `skills` command groups (FR-055, FR-056).

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};
use ix_board::program_registry::{self, LaneList, ProgramDefinition};
use ix_board::program_review::{LaneRef, ProgramScope};
use ix_board::work_scope::{Scope, resolve_refs};
use ix_board::{Error, FocusSelection, LinearGraphQlSource, ReadService};
use ix_trace_rs::implements;
use serde::Serialize;

use crate::{Output, parse_positive_days, parse_positive_size};

/// Who owns the scope a command reads or writes.
#[derive(Args, Clone, Debug, Default)]
pub struct OwnerArgs {
    /// Registered program whose scope file holds the scope.
    #[arg(long, conflicts_with = "lane")]
    pub program: Option<String>,
    /// Lane address server:workspace:tab; the caller's own lane when neither flag is given.
    #[arg(long)]
    pub lane: Option<String>,
}

/// Inline selectors, or one owner whose scope is the selection.
#[derive(Args, Clone, Debug, Default)]
pub struct SelectorArgs {
    /// Linear initiative UUID, identifier (for example I-10), or exact name; may be repeated.
    #[arg(long = "initiative", action = clap::ArgAction::Append)]
    pub initiatives: Vec<String>,
    /// Linear project UUID, identifier, or exact name; may be repeated.
    #[arg(long = "project", action = clap::ArgAction::Append)]
    pub projects: Vec<String>,
    /// Linear milestone UUID or exact globally unique name; may be repeated.
    #[arg(long = "milestone", action = clap::ArgAction::Append)]
    pub milestones: Vec<String>,
    /// Linear issue UUID or identifier; may be repeated.
    #[arg(long = "issue", action = clap::ArgAction::Append)]
    pub issues: Vec<String>,
    /// Use this registered program's scope as the selection.
    #[arg(long, conflicts_with_all = ["lane", "initiatives", "projects", "milestones", "issues"])]
    pub program: Option<String>,
    /// Use this lane's scope as the selection.
    #[arg(long, conflicts_with_all = ["initiatives", "projects", "milestones", "issues"])]
    pub lane: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum ScopeCommand {
    /// Resolve names or refs and set a program or lane scope.
    Set {
        #[command(flatten)]
        owner: OwnerArgs,
        /// Initiative or project names, kind:id refs, or ticket identifiers, in order.
        #[arg(required = true, num_args = 1..)]
        refs: Vec<String>,
        /// Plain-language description of the work.
        #[arg(long)]
        description: Option<String>,
    },
    /// Show a program or lane scope.
    Show {
        #[command(flatten)]
        owner: OwnerArgs,
    },
    /// Remove a program or lane scope.
    Clear {
        #[command(flatten)]
        owner: OwnerArgs,
    },
    /// Report project and milestone status, blockers, and ready issues of a scope.
    Status {
        #[command(flatten)]
        selectors: SelectorArgs,
        /// Limit blocker roots and ready issues to these exact milestone IDs or names; repeatable.
        #[arg(long = "work-milestone", action = clap::ArgAction::Append)]
        work_milestones: Vec<String>,
        /// Report closures and PR events inside this window (for example 90m, 48h).
        #[arg(long, default_value = "48h", value_parser = ix_board::agents::parse_duration)]
        closed_since: u64,
    },
    /// Prepare a bounded dependency-ordered handoff chunk of a scope.
    Plan {
        #[command(flatten)]
        selectors: SelectorArgs,
        /// Limit handoff roots to these exact milestone IDs or names; repeatable.
        #[arg(long = "work-milestone", action = clap::ArgAction::Append)]
        work_milestones: Vec<String>,
        /// Maximum number of open scope issues to emit.
        #[arg(long, value_parser = parse_positive_size)]
        size: Option<NonZeroUsize>,
    },
    /// Report hygiene findings and changes for a scope.
    Hygiene {
        #[command(flatten)]
        selectors: SelectorArgs,
        /// Stale threshold in positive whole days.
        #[arg(long, default_value_t = 30, value_parser = parse_positive_days)]
        stale_days: u32,
    },
    /// Expand a scope into its issues and prerequisite layers.
    Expand {
        #[command(flatten)]
        selectors: SelectorArgs,
    },
}

#[derive(Subcommand, Debug)]
pub enum ProgramCommand {
    /// Show a program's roles, lanes, scope, Herdr workspace and repositories.
    Show {
        /// Registered program.
        program: String,
    },
    /// Write a new scope file and register it in the ix-board configuration.
    Create {
        /// Program name.
        program: String,
        /// Coordinator address server:workspace:tab.
        #[arg(long)]
        coordinator: String,
        /// Herdr workspace of the program's sessions.
        #[arg(long)]
        workspace: String,
        /// Linear team key of the program's tickets.
        #[arg(long)]
        linear_team: Option<String>,
        /// Scope file to write; next to the registered scope files by default.
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// Check a program scope against Linear and GitHub.
    Check {
        /// Registered program.
        #[arg(required_unless_present = "scope", conflicts_with = "scope")]
        program: Option<String>,
        /// TOML program scope file to check instead of a registered program.
        #[arg(long)]
        scope: Option<PathBuf>,
    },
    /// Edit or list a program's lane roster.
    Lane {
        #[command(subcommand)]
        command: LaneCommand,
    },
}

#[derive(Subcommand, Debug)]
pub enum LaneCommand {
    /// Add a lane to the roster.
    Add {
        /// Registered program.
        program: String,
        /// Lane address server:workspace:tab.
        address: String,
        /// Tickets the lane works at once.
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        slots: Option<u32>,
    },
    /// Remove a lane from the roster.
    Remove {
        /// Registered program.
        program: String,
        /// Lane address server:workspace:tab.
        address: String,
    },
    /// List the roster against the relay registry, with unlisted workspace sessions.
    List {
        /// Registered program.
        program: String,
        /// Relay read deadline.
        #[arg(long, default_value = "20s", value_parser = ix_board::agents::parse_duration)]
        timeout: u64,
    },
}

#[derive(Subcommand, Debug)]
pub enum SkillsCommand {
    /// Check ix-board and agent-msg invocations in skills against the command trees.
    Check {
        /// Skill directories or files to scan.
        #[arg(required = true, num_args = 1..)]
        paths: Vec<PathBuf>,
    },
}

/// A scope as shown, with its owner.
#[derive(Debug, Serialize)]
pub struct ScopeShow {
    /// `program:<P>` or `lane:<address>`.
    pub owner: String,
    /// The scope, absent when none is set.
    pub scope: Option<Scope>,
}

/// One program as `program show` and `program create` report it.
#[derive(Debug, Serialize)]
pub struct ProgramShow {
    /// Scope file path.
    pub scope_path: PathBuf,
    /// Whether the coordinator guard enforces.
    pub enforce: bool,
    /// The scope file.
    pub definition: ProgramScope,
}

impl ProgramShow {
    fn of(program: &ProgramDefinition) -> Self {
        Self {
            scope_path: program.scope_path().to_owned(),
            enforce: program.enforce(),
            definition: program.scope().clone(),
        }
    }
}

fn review(error: impl ToString) -> Error {
    Error::ProgramReview {
        message: error.to_string(),
    }
}

fn snapshot() -> Result<ix_board::WorkspaceSnapshot, Error> {
    ReadService::open_default(LinearGraphQlSource::from_env()?)?.workspace_snapshot()
}

/// Who is setting a scope: the caller's verified address, else the local user.
fn setter() -> String {
    program_registry::caller_address().unwrap_or_else(|_| {
        std::env::var("USER").unwrap_or_else(|_| "unknown".to_owned())
    })
}

enum Owner {
    Program(Box<ProgramDefinition>),
    Lane(String),
}

impl Owner {
    fn resolve(args: &OwnerArgs) -> Result<Self, Error> {
        match (&args.program, &args.lane) {
            (Some(program), _) => Ok(Self::Program(Box::new(
                program_registry::resolve_configured(program).map_err(review)?,
            ))),
            (None, Some(lane)) => Ok(Self::Lane(lane.clone())),
            (None, None) => program_registry::caller_address()
                .map(Self::Lane)
                .map_err(|reason| Error::ScopeRef {
                    message: format!("pass --program or --lane: the caller's lane is unknown ({reason})"),
                }),
        }
    }

    fn label(&self) -> String {
        match self {
            Self::Program(program) => format!("program:{}", program.name()),
            Self::Lane(lane) => format!("lane:{lane}"),
        }
    }

    fn read(&self) -> Result<Option<Scope>, Error> {
        match self {
            Self::Program(program) => Ok(program.scope().scope.clone()),
            Self::Lane(lane) => {
                let mut relay = relay()?;
                ix_board::fleet::lane_scope::read(&mut relay, lane).map_err(relay_error)
            }
        }
    }

    fn write(&self, scope: Option<Scope>) -> Result<(), Error> {
        match self {
            Self::Program(program) => {
                let mut file = program.scope().clone();
                file.scope = scope;
                file.save(program.scope_path()).map_err(review)
            }
            Self::Lane(lane) => {
                let mut relay = relay()?;
                match scope {
                    Some(scope) => ix_board::fleet::lane_scope::write(&mut relay, lane, &scope),
                    None => ix_board::fleet::lane_scope::clear(&mut relay, lane),
                }
                .map_err(relay_error)
            }
        }
    }
}

fn relay_error(message: String) -> Error {
    Error::Fleet(ix_board::fleet::FleetError::Relay(message))
}

fn relay() -> Result<relay_core::Relay, Error> {
    ix_board::fleet::lane_scope::connect(std::time::Duration::from_secs(10)).map_err(relay_error)
}

/// The report selection of inline selectors, a program scope or a lane scope.
///
/// # Errors
///
/// The owner cannot be resolved or has no scope, or no selector was given.
#[implements("FR-055-AC-5")]
pub fn selection(args: SelectorArgs) -> Result<FocusSelection, Error> {
    let owner = match (&args.program, &args.lane) {
        (Some(program), _) => Some(Owner::Program(Box::new(
            program_registry::resolve_configured(program).map_err(review)?,
        ))),
        (None, Some(lane)) => Some(Owner::Lane(lane.clone())),
        (None, None) => None,
    };
    let selection = match owner {
        Some(owner) => {
            let scope = owner.read()?.ok_or_else(|| Error::ScopeRef {
                message: format!(
                    "{} has no scope; set one with `ix-board scope set`",
                    owner.label()
                ),
            })?;
            scope.selection()
        }
        None => FocusSelection {
            initiatives: args.initiatives,
            projects: args.projects,
            milestones: args.milestones,
            issues: args.issues,
        },
    };
    if selection.initiatives.is_empty()
        && selection.projects.is_empty()
        && selection.milestones.is_empty()
        && selection.issues.is_empty()
    {
        return Err(Error::EmptyFocus);
    }
    Ok(selection)
}

/// Runs `scope set|show|clear`; the report commands go through the Linear dispatch.
///
/// # Errors
///
/// As each command.
#[implements("FR-055-AC-3")]
pub fn run_owner_command(command: ScopeCommand) -> Result<Output, Error> {
    match command {
        ScopeCommand::Set {
            owner,
            refs,
            description,
        } => {
            let owner = Owner::resolve(&owner)?;
            let refs = resolve_refs(&snapshot()?, &refs)?;
            let scope = Scope::new(refs, description, &setter());
            owner.write(Some(scope.clone()))?;
            Ok(Output::ScopeShow(ScopeShow {
                owner: owner.label(),
                scope: Some(scope),
            }))
        }
        ScopeCommand::Show { owner } => {
            let owner = Owner::resolve(&owner)?;
            Ok(Output::ScopeShow(ScopeShow {
                scope: owner.read()?,
                owner: owner.label(),
            }))
        }
        ScopeCommand::Clear { owner } => {
            let owner = Owner::resolve(&owner)?;
            owner.write(None)?;
            Ok(Output::ScopeShow(ScopeShow {
                owner: owner.label(),
                scope: None,
            }))
        }
        _ => unreachable!("scope reports are dispatched with the Linear read service"),
    }
}

/// Where `program create` writes a scope file by default: next to the registered scope files,
/// else under the ix-board configuration directory.
fn default_scope_path(program: &str) -> Result<PathBuf, Error> {
    let settings = ix_board::settings_value()?;
    let sibling = program_registry::program_names(settings.as_ref())
        .first()
        .and_then(|name| program_registry::resolve(settings.as_ref(), name).ok())
        .and_then(|first| first.scope_path().parent().map(Path::to_owned));
    let directory = match sibling {
        Some(directory) => directory,
        None => std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .ok_or_else(|| review("no HOME to place the scope file under; pass --path"))?
            .join("ix-board/programs"),
    };
    Ok(directory.join(format!("{program}.toml")))
}

/// Runs the `program` group.
///
/// # Errors
///
/// As each command.
#[implements("FR-055-AC-10", "FR-019-AC-9")]
pub fn run_program(command: ProgramCommand) -> Result<Output, Error> {
    match command {
        ProgramCommand::Show { program } => {
            let program = program_registry::resolve_configured(&program).map_err(review)?;
            Ok(Output::ProgramShow(Box::new(ProgramShow::of(&program))))
        }
        ProgramCommand::Create {
            program,
            coordinator,
            workspace,
            linear_team,
            path,
        } => {
            let path = match path {
                Some(path) => path,
                None => default_scope_path(&program)?,
            };
            let mut scope = ProgramScope::new(&program);
            scope.coordinator = Some(coordinator);
            scope.herdr_workspace = Some(workspace);
            scope.linear_team = linear_team;
            let created = program_registry::create(&scope, &path).map_err(review)?;
            Ok(Output::ProgramShow(Box::new(ProgramShow::of(&created))))
        }
        ProgramCommand::Check { program, scope } => {
            let scope = match (scope, program) {
                (Some(path), _) => ProgramScope::load(path).map_err(review)?,
                (None, Some(program)) => program_registry::resolve_configured(&program)
                    .map_err(review)?
                    .scope()
                    .clone(),
                (None, None) => unreachable!("clap requires a program or --scope"),
            };
            let source = LinearGraphQlSource::from_env()?;
            let read = source.summary_snapshot_cached()?;
            let report = ix_board::program_review::check_summary_scope(&scope, &read.data)?;
            Ok(Output::Cached {
                result: Box::new(Output::ProgramScopeCheck(report)),
                freshness: read.freshness,
            })
        }
        ProgramCommand::Lane { command } => match command {
            LaneCommand::Add {
                program,
                address,
                slots,
            } => edit_roster(&program, &address, Some(slots)),
            LaneCommand::Remove { program, address } => edit_roster(&program, &address, None),
            LaneCommand::List { program, timeout } => {
                let program = program_registry::resolve_configured(&program).map_err(review)?;
                Ok(Output::ProgramLanes(program_registry::registered_lane_list(
                    &program,
                    std::time::Duration::from_secs(timeout),
                )))
            }
        },
    }
}

fn edit_roster(program: &str, address: &str, add: Option<Option<u32>>) -> Result<Output, Error> {
    let program = program_registry::resolve_configured(program).map_err(review)?;
    let scope = program_registry::edit_roster(&program, address, add).map_err(review)?;
    let edited = ProgramDefinition::new(program.scope_path().to_owned(), program.enforce(), scope);
    Ok(Output::ProgramShow(Box::new(ProgramShow::of(&edited))))
}

fn render_scope(scope: &Scope) -> Vec<String> {
    let mut lines = vec![format!("set by {} at {}", scope.set_by, scope.set_at)];
    if let Some(description) = &scope.description {
        lines.push(format!("description: {description}"));
    }
    lines.extend(scope.refs.iter().map(|r| format!("  {r}")));
    lines
}

/// Text of `scope show|set|clear`.
pub fn render_scope_show(show: &ScopeShow) -> String {
    match &show.scope {
        None => format!("{}: no scope", show.owner),
        Some(scope) => std::iter::once(format!("{}:", show.owner))
            .chain(render_scope(scope))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// Text of `program show|create|lane add|lane remove`.
pub fn render_program(show: &ProgramShow) -> String {
    let file = &show.definition;
    let mut lines = vec![
        format!("program {} ({})", file.program, show.scope_path.display()),
        format!("herdr_workspace: {}", file.workspace()),
    ];
    for (field, value) in [
        ("linear_team", &file.linear_team),
        ("plan", &file.plan),
    ] {
        if let Some(value) = value {
            lines.push(format!("{field}: {value}"));
        }
    }
    lines.extend(file.roles().map(|(role, address)| format!("{role}: {address}")));
    lines.push(format!("enforce: {}", show.enforce));
    match &file.scope {
        Some(scope) => {
            lines.push("scope:".to_owned());
            lines.extend(render_scope(scope).into_iter().map(|line| format!("  {line}")));
        }
        None => lines.push("scope: none".to_owned()),
    }
    lines.extend(file.lanes.iter().map(|LaneRef { address, slots }| {
        format!("lane: {address} slots={}", slots.unwrap_or(1))
    }));
    lines.extend(
        file.repos
            .iter()
            .map(|repo| format!("repo: {} ({})", repo.name, repo.purpose)),
    );
    lines.join("\n")
}

/// Text of `program lane list`.
pub fn render_lanes(list: &LaneList) -> String {
    let mut lines = vec![format!(
        "program {} workspace {}",
        list.program, list.workspace
    )];
    for lane in &list.lanes {
        let registered = match lane.registered {
            Some(true) => "registered",
            Some(false) => "unregistered",
            None => "registration unknown",
        };
        lines.push(format!("lane {} slots={} {registered}", lane.address, lane.slots));
    }
    for address in &list.unlisted {
        lines.push(format!("unlisted session {address}"));
    }
    if let Some(error) = &list.registry_error {
        lines.push(format!("registry unavailable: {error}"));
    }
    lines.join("\n")
}
