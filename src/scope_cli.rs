// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `scope`, `program` and `skills` command groups (FR-055, FR-056).

use std::num::NonZeroUsize;
use std::path::PathBuf;

use clap::{Args, Subcommand};
use ix_board::program_registry::{self, LaneList, ProgramDefinition, Programs};
use ix_board::program_review::{
    DutyBinding, DutyRole, LaneRef, ProgramScope, RepositoryRef, ServiceRequest,
};
use ix_board::program_store::ProgramStore;
use ix_board::work_scope::{Scope, ScopeRef, resolve_refs};
use ix_board::{Error, LinearGraphQlSource, ReadService, ScopeSelectors};
use ix_trace_rs::implements;
use serde::Serialize;

use crate::{Output, parse_positive_days, parse_positive_size};

/// Who owns the scope a command reads or writes.
#[derive(Args, Clone, Debug, Default)]
pub struct OwnerArgs {
    /// Program whose document holds the scope.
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
    /// Use this program's scope as the selection.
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
        /// Plain-language description of the work; without it the current one is kept, and "" clears it.
        #[arg(long)]
        description: Option<String>,
        /// Seed a lane already working a Block: label the tickets `block/<SLUG>` and lead the
        /// description with `block/<SLUG>: `, with no message. Needs `--lane`.
        #[arg(long, requires = "lane")]
        block: Option<String>,
    },
    /// Resolve names or refs to scope references without writing anything.
    Resolve {
        /// Initiative or project names, kind:id refs, or ticket identifiers, in order.
        #[arg(required = true, num_args = 1..)]
        refs: Vec<String>,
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
        /// Count started issues with no activity for longer than this as stalled (for example 30m, 4h).
        #[arg(long, default_value = "4h", value_parser = ix_board::agents::parse_duration)]
        stalled_after: u64,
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
    /// Report each Block of a program: tickets, holding lanes, open PRs and findings.
    Blocks {
        /// The program; without it, the caller's program.
        #[arg(long)]
        program: Option<String>,
    },
    /// Expand a scope into its issues and prerequisite layers.
    Expand {
        #[command(flatten)]
        selectors: SelectorArgs,
    },
}

#[derive(Subcommand, Debug)]
pub enum ProgramCommand {
    /// Record Board validation of this exact verified-empty candidate.
    Validate(LifecycleArgs),
    /// Activate the exact revision carrying Board validation.
    Activate(LifecycleArgs),
    /// Authorize or revoke fixed work and one-shot project starts as the planner.
    #[command(flatten)]
    Approval(ix_board::automation::Approval),
    /// List the programs as `program show` objects.
    List {
        /// Only the programs the default-program rule picks for the caller.
        #[arg(long)]
        mine: bool,
    },
    /// Show a program's roles, lanes, scope, Herdr workspace and repositories.
    Show {
        /// Program; by default the one listing the caller, else the one using its workspace.
        program: Option<String>,
    },
    /// Create a program in the relay; an existing program is never replaced.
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
    },
    /// Delete a program's document at its current revision, valid or not; without a revision,
    /// only a record that does not decode.
    Delete {
        /// Program.
        program: String,
        /// The document's current revision, as `program list` or `program show` prints it;
        /// omit it only for a record `program list` shows with a null revision.
        #[arg(long)]
        revision: Option<u64>,
    },
    /// Check a program scope against Linear and GitHub.
    Check {
        /// Program.
        program: String,
    },
    /// Set a program's roles, Herdr workspace, Linear team, feedback project or enforcement.
    Set {
        /// Program.
        program: String,
        /// Coordinator address server:workspace:tab.
        #[arg(long)]
        coordinator: Option<String>,
        /// Remove the coordinator only when enforcement is off.
        #[arg(long, conflicts_with = "coordinator")]
        clear_coordinator: bool,
        /// Orchestrator address server:workspace:tab.
        #[arg(long)]
        orchestrator: Option<String>,
        /// Planner address server:workspace:tab.
        #[arg(long)]
        planner: Option<String>,
        /// Herdr workspace of the program's sessions.
        #[arg(long)]
        workspace: Option<String>,
        /// Linear team key of the program's tickets.
        #[arg(long)]
        linear_team: Option<String>,
        /// Linear project name `problem report` files and links tickets in.
        #[arg(long)]
        feedback_project: Option<String>,
        /// Whether the coordinator guard blocks turns and spends reminders.
        #[arg(long)]
        enforce: Option<bool>,
        /// How the program's lanes get work: blocks, chunks or ready_queue.
        #[arg(long, value_enum, hide_possible_values = true)]
        assignment: Option<ix_board::program_review::AssignmentMode>,
    },
    /// Edit or list a program's lane roster.
    Lane {
        #[command(subcommand)]
        command: LaneCommand,
    },
    /// Add or remove a repository of a program.
    Repo {
        #[command(subcommand)]
        command: RepoCommand,
    },
}

#[derive(Subcommand, Debug)]
pub enum LaneCommand {
    /// Add a lane to the roster.
    Add {
        /// Program.
        program: String,
        /// Lane address server:workspace:tab.
        address: String,
        /// Tickets the lane works at once.
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        slots: Option<u32>,
    },
    /// Restrict an existing lane to one role and repository. Omit --request to withdraw.
    Bind {
        program: String,
        address: String,
        #[arg(long, value_enum)]
        role: DutyRole,
        #[arg(long)]
        domain: String,
        #[arg(long,requires_all=["ticket","scope_set_at_ms"])]
        request: Option<String>,
        #[arg(long, requires = "request")]
        ticket: Option<String>,
        #[arg(long, requires = "request")]
        scope_set_at_ms: Option<i64>,
        #[arg(long, requires = "request")]
        pr: Option<u64>,
    },
    /// Restore general delivery authority on this lane.
    Unbind { program: String, address: String },
    /// Remove a lane from the roster.
    Remove {
        /// Program.
        program: String,
        /// Lane address server:workspace:tab.
        address: String,
    },
    /// List the roster against the relay registry, with unlisted workspace sessions.
    List {
        /// Program.
        program: String,
        /// Relay read deadline.
        #[arg(long, default_value = "20s", value_parser = ix_board::agents::parse_duration)]
        timeout: u64,
    },
}

#[derive(Subcommand, Debug)]
pub enum RepoCommand {
    /// Add a repository to the program's `repos` list.
    Add {
        /// Program.
        program: String,
        /// GitHub repository owner/name.
        repo: String,
        /// One line on the repository's role in the program.
        #[arg(long)]
        purpose: String,
    },
    /// Remove a repository from the program's `repos` list.
    Remove {
        /// Program.
        program: String,
        /// GitHub repository owner/name.
        repo: String,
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

/// Who owns a scope.
#[derive(Clone, Debug, Serialize)]
pub struct ScopeOwner {
    /// `program` or `lane`.
    pub kind: &'static str,
    /// The program name or the lane address.
    pub id: String,
}

/// A scope as shown, with its owner.
#[derive(Debug, Serialize)]
pub struct ScopeShow {
    /// The program or lane the scope belongs to.
    pub owner: ScopeOwner,
    /// The scope, null when none is set.
    pub scope: Option<Scope>,
}

/// `scope resolve`: the references the inputs name, in order.
#[derive(Debug, Serialize)]
pub struct ScopeResolved {
    /// The resolved references.
    pub refs: Vec<ScopeRef>,
}

/// One program as `program show` and `program create` report it.
#[derive(Debug, Serialize)]
pub struct ProgramShow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<String>,
    /// Explicit grants, omitted on programs without approvals.
    #[serde(skip_serializing_if = "ix_board::automation::Policy::is_empty")]
    pub automation: ix_board::automation::Policy,
    /// Program name.
    pub program: String,
    /// Version of the program document schema stored in the relay.
    pub document_schema_version: i64,
    /// Highest program document schema version this reader supports.
    pub reader_schema_version: i64,
    /// Program fields this reader preserves when editing a stored plan.
    pub reader_capabilities: Vec<&'static str>,
    /// Linear team key of the program's tickets.
    pub linear_team: Option<String>,
    /// Herdr workspace of the program's sessions.
    pub herdr_workspace: String,
    /// Coordinator address.
    pub coordinator: Option<String>,
    /// Orchestrator address; the only caller `fleet assign` accepts.
    pub orchestrator: Option<String>,
    /// Planner address.
    pub planner: Option<String>,
    /// Linear project `problem report` files into.
    pub feedback_project: Option<String>,
    /// The lane roster.
    pub lanes: Vec<LaneRef>,
    /// Repositories with their purpose.
    pub repos: Vec<RepositoryRef>,
    /// The program scope, null when none is set.
    pub scope: Option<Scope>,
    /// The program document revision.
    pub revision: u64,
    /// Whether the coordinator guard enforces.
    pub enforce: bool,
    /// How the program's lanes get work.
    pub assignment: ix_board::program_review::AssignmentMode,
}

impl ProgramShow {
    #[implements("FR-061-AC-1")]
    fn of(program: &ProgramDefinition) -> Self {
        let file = program.scope();
        Self {
            lifecycle: None,
            program: file.program.clone(),
            document_schema_version: file.version,
            reader_schema_version: ix_board::program_review::PROGRAM_SCHEMA_VERSION,
            reader_capabilities: ix_board::program_review::PROGRAM_READER_CAPABILITIES.to_vec(),
            automation: file.automation.clone(),
            linear_team: file.linear_team.clone(),
            herdr_workspace: file.workspace().to_owned(),
            coordinator: file.coordinator.clone(),
            orchestrator: file.orchestrator.clone(),
            planner: file.planner.clone(),
            feedback_project: file.feedback_project.clone(),
            lanes: file.lanes.clone(),
            repos: file.repos.clone(),
            scope: file.scope.clone(),
            revision: program.revision(),
            enforce: program.enforce(),
            assignment: file.assignment,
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
    program_registry::caller_address()
        .unwrap_or_else(|_| std::env::var("USER").unwrap_or_else(|_| "unknown".to_owned()))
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
                    message: format!(
                        "pass --program or --lane: the caller's lane is unknown ({reason})"
                    ),
                }),
        }
    }

    fn label(&self) -> String {
        let owner = self.owner();
        format!("{}:{}", owner.kind, owner.id)
    }

    fn owner(&self) -> ScopeOwner {
        match self {
            Self::Program(program) => ScopeOwner {
                kind: "program",
                id: program.name().to_owned(),
            },
            Self::Lane(lane) => ScopeOwner {
                kind: "lane",
                id: lane.clone(),
            },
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

    /// Writes the scope, or clears it, and returns what is stored. With `keep_description` (no
    /// `--description`) the owner's current description is kept.
    #[implements("FR-055-AC-23")]
    #[implements("FR-055-AC-14")]
    fn write(&self, scope: Option<Scope>, keep_description: bool) -> Result<Option<Scope>, Error> {
        if let Some(scope) = &scope {
            relay_core::scope::validate_lane_scope(&scope.into()).map_err(|error| {
                Error::ScopeRef {
                    message: error.to_string(),
                }
            })?;
        }
        match self {
            Self::Program(program) => write_program_scope(
                &mut programs_store()?,
                program.name(),
                scope,
                keep_description,
            ),
            Self::Lane(lane) => {
                let mut relay = relay()?;
                let (previous, revision) =
                    ix_board::fleet::lane_scope::read_versioned(&mut relay, lane)
                        .map_err(relay_error)?;
                let mut scope = scope;
                if let Some(scope) = &mut scope {
                    let held =
                        ix_board::fleet::lane_scope::read_all(&mut relay).map_err(relay_error)?;
                    refuse_reserved(&held, lane, scope)?;
                    if keep_description {
                        scope.description =
                            ix_board::work_scope::kept_description(previous.as_ref());
                    }
                    // Only a Block writer keeps a Block token.
                    scope.description = ix_board::block::stripped(scope.description.as_deref());
                }
                match scope {
                    Some(scope) => {
                        ix_board::fleet::lane_scope::write(&mut relay, lane, &scope, revision)
                            .map(Some)
                    }
                    None => {
                        ix_board::fleet::lane_scope::clear(&mut relay, lane, revision).map(|_| None)
                    }
                }
                .map_err(relay_error)
            }
        }
    }
}

/// Sets or clears a program's scope in its document, with the revision check, and returns what
/// is stored. With `keep_description` the stored scope keeps the description the document holds
/// at the revision it is written over, so a concurrent edit cannot be lost.
#[implements("FR-055-AC-3", "FR-055-AC-19", "FR-055-AC-23")]
fn write_program_scope(
    store: &mut dyn ProgramStore,
    program: &str,
    scope: Option<Scope>,
    keep_description: bool,
) -> Result<Option<Scope>, Error> {
    let mut stored = None;
    program_registry::edit(store, program, &setter(), |file| {
        let mut next = scope.clone();
        if let Some(next) = next.as_mut().filter(|_| keep_description) {
            next.description = ix_board::work_scope::kept_description(file.scope.as_ref());
        }
        file.scope.clone_from(&next);
        stored = next;
        Ok(())
    })
    .map_err(review)?;
    Ok(stored)
}

/// Refuses a lane scope whose ticket references another lane's scope already reserves, with the
/// check `fleet assign` applies.
#[implements("FR-055-AC-11")]
fn refuse_reserved(
    held: &std::collections::BTreeMap<String, Scope>,
    lane: &str,
    scope: &Scope,
) -> Result<(), Error> {
    match ix_board::fleet::assign::reserved_elsewhere(held, lane, &scope.tickets()) {
        Some((ticket, holder)) => Err(Error::ScopeRef {
            message: format!(
                "ticket {ticket} is already reserved by lane {holder}; clear or change that lane's scope first"
            ),
        }),
        None => Ok(()),
    }
}

fn relay_error(message: String) -> Error {
    Error::Fleet(ix_board::fleet::FleetError::Relay(message))
}

fn programs_store() -> Result<ix_board::program_store::RelayStore, Error> {
    program_registry::connect().map_err(Error::from)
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
pub fn selection(args: SelectorArgs) -> Result<ScopeSelectors, Error> {
    let owner = match (&args.program, &args.lane) {
        (Some(program), _) => Some(Owner::Program(Box::new(
            program_registry::resolve_configured(program).map_err(review)?,
        ))),
        (None, Some(lane)) => Some(Owner::Lane(lane.clone())),
        (None, None) => None,
    };
    selection_of(owner, args)
}

/// [`selection`] once the owner, if any, is known.
#[implements("FR-055-AC-5")]
fn selection_of(owner: Option<Owner>, args: SelectorArgs) -> Result<ScopeSelectors, Error> {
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
        None => ScopeSelectors {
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
        return Err(Error::EmptyScope);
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
            block: Some(block),
        } => {
            let lane = owner.lane.clone().ok_or_else(|| Error::ScopeRef {
                message: "--block needs --lane".into(),
            })?;
            let stored = crate::seed_lane_block(lane.clone(), &refs, description, &block)?;
            Ok(Output::ScopeShow(ScopeShow {
                owner: Owner::Lane(lane).owner(),
                scope: Some(stored),
            }))
        }
        ScopeCommand::Set {
            owner,
            refs,
            description,
            block: None,
        } => {
            let owner = Owner::resolve(&owner)?;
            let refs = resolve_refs(&snapshot()?, &refs)?;
            let keep_description = description.is_none();
            let scope = Scope::new(refs, description, &setter());
            let stored = owner.write(Some(scope), keep_description)?;
            Ok(Output::ScopeShow(ScopeShow {
                owner: owner.owner(),
                scope: stored,
            }))
        }
        ScopeCommand::Show { owner } => {
            let owner = Owner::resolve(&owner)?;
            Ok(Output::ScopeShow(ScopeShow {
                scope: owner.read()?,
                owner: owner.owner(),
            }))
        }
        ScopeCommand::Clear { owner } => {
            let owner = Owner::resolve(&owner)?;
            owner.write(None, false)?;
            Ok(Output::ScopeShow(ScopeShow {
                owner: owner.owner(),
                scope: None,
            }))
        }
        ScopeCommand::Resolve { refs } => match resolve_refs(&snapshot()?, &refs) {
            Ok(refs) => Ok(Output::ScopeResolved(ScopeResolved { refs })),
            Err(Error::UnresolvedScopeRef(unresolved)) => Ok(Output::ScopeUnresolved(unresolved)),
            Err(error) => Err(error),
        },
        _ => unreachable!("scope reports are dispatched with the Linear read service"),
    }
}

/// Runs the `program` group.
///
/// # Errors
///
/// As each command.
#[implements("FR-055-AC-10", "FR-019-AC-9", "FR-057-AC-7")]
#[implements("FR-061-AC-1", "FR-061-AC-6")]
pub fn run_program(command: ProgramCommand) -> Result<Output, Error> {
    match command {
        ProgramCommand::Validate(args) => {
            lifecycle(args, program_registry::lifecycle::Action::Validate)
        }
        ProgramCommand::Activate(args) => {
            lifecycle(args, program_registry::lifecycle::Action::Activate)
        }
        ProgramCommand::Approval(command) => {
            let edited = command.apply().map_err(review)?;
            Ok(Output::ProgramShow(Box::new(ProgramShow::of(&edited))))
        }
        ProgramCommand::List { mine } => list_programs(mine),
        ProgramCommand::Show { program } => {
            let program =
                program_registry::select_configured(program.as_deref()).map_err(Error::from)?;
            let mut show = ProgramShow::of(&program);
            if program_registry::lifecycle::recorded(&program) {
                show.lifecycle = Some(
                    program_registry::lifecycle::project(&mut programs_store()?, &program)
                        .map_err(review)?
                        .into(),
                );
            }
            Ok(Output::ProgramShow(Box::new(show)))
        }
        ProgramCommand::Create {
            program,
            coordinator,
            workspace,
            linear_team,
        } => {
            let mut scope = ProgramScope::new(&program);
            scope.coordinator = Some(coordinator);
            scope.herdr_workspace = Some(workspace);
            scope.linear_team = linear_team;
            let created = program_registry::create(&mut programs_store()?, &scope, &setter())
                .map_err(review)?;
            Ok(Output::ProgramShow(Box::new(ProgramShow::of(&created))))
        }
        ProgramCommand::Delete { program, revision } => {
            program_registry::delete(&mut programs_store()?, &program, revision).map_err(review)?;
            Ok(Output::ProgramDeleted(ProgramDeleted { program, revision }))
        }
        ProgramCommand::Check { program } => {
            let scope = program_registry::resolve_configured(&program)
                .map_err(review)?
                .scope()
                .clone();
            let source = LinearGraphQlSource::from_env()?;
            let read = source.summary_snapshot_cached()?;
            let report = ix_board::program_review::check_summary_scope(&scope, &read.data)?;
            Ok(Output::Cached {
                result: Box::new(Output::ProgramScopeCheck(report)),
                freshness: read.freshness,
            })
        }
        ProgramCommand::Set {
            program,
            coordinator,
            clear_coordinator,
            orchestrator,
            planner,
            workspace,
            linear_team,
            feedback_project,
            enforce,
            assignment,
        } => {
            let fields = program_registry::ProgramFields {
                coordinator,
                clear_coordinator,
                orchestrator,
                planner,
                herdr_workspace: workspace,
                linear_team,
                feedback_project,
                enforce,
                assignment,
            };
            let edited =
                program_registry::set_fields(&mut programs_store()?, &program, &setter(), fields)
                    .map_err(review)?;
            Ok(Output::ProgramShow(Box::new(ProgramShow::of(&edited))))
        }
        ProgramCommand::Repo { command } => {
            let (program, repo, purpose) = match command {
                RepoCommand::Add {
                    program,
                    repo,
                    purpose,
                } => (program, repo, Some(purpose)),
                RepoCommand::Remove { program, repo } => (program, repo, None),
            };
            let edited = program_registry::edit_repos(
                &mut programs_store()?,
                &program,
                &setter(),
                &repo,
                purpose,
            )
            .map_err(review)?;
            Ok(Output::ProgramShow(Box::new(ProgramShow::of(&edited))))
        }
        ProgramCommand::Lane { command } => match command {
            LaneCommand::Add {
                program,
                address,
                slots,
            } => edit_roster(&program, &address, Some(slots)),
            LaneCommand::Bind {
                program,
                address,
                role,
                domain,
                request,
                ticket,
                scope_set_at_ms,
                pr,
            } => {
                let request = request.map(|id| ServiceRequest {
                    id,
                    ticket: ticket.unwrap_or_default(),
                    scope_set_at_ms: scope_set_at_ms.unwrap_or_default(),
                    pr,
                });
                bind_lane(
                    &program,
                    &address,
                    Some(DutyBinding {
                        role,
                        domain,
                        request,
                    }),
                )
            }
            LaneCommand::Unbind { program, address } => bind_lane(&program, &address, None),
            LaneCommand::Remove { program, address } => edit_roster(&program, &address, None),
            LaneCommand::List { program, timeout } => {
                let program = program_registry::resolve_configured(&program).map_err(review)?;
                Ok(Output::ProgramLanes(
                    program_registry::registered_lane_list(
                        &program,
                        std::time::Duration::from_secs(timeout),
                    ),
                ))
            }
        },
    }
}

#[implements("FR-057-AC-7")]
fn bind_lane(program: &str, address: &str, binding: Option<DutyBinding>) -> Result<Output, Error> {
    let edited = program_registry::edit(&mut programs_store()?, program, &setter(), |scope| {
        let entry = scope
            .lanes
            .iter_mut()
            .find(|e| e.address.eq_ignore_ascii_case(address))
            .ok_or_else(|| format!("lane {address} is not listed"))?;
        entry.binding = binding.clone();
        Ok(())
    })
    .map_err(review)?;
    Ok(Output::ProgramShow(Box::new(ProgramShow::of(&edited))))
}

/// `program lane add|remove`. A removed lane that no other program lists also loses its relay
/// scope, so a retired lane holds no tickets; a failed clear is an error naming the lane, and
/// the roster edit stands.
#[implements("FR-055-AC-25")]
fn edit_roster(program: &str, address: &str, add: Option<Option<u32>>) -> Result<Output, Error> {
    let mut store = programs_store()?;
    let edited = program_registry::edit_roster(&mut store, program, &setter(), address, add)
        .map_err(review)?;
    if add.is_none() {
        let programs = Programs::read(&mut store).map_err(Error::from)?;
        if !program_registry::listed_elsewhere(&programs, edited.name(), address) {
            clear_retired_lane(address).map_err(|reason| {
                relay_error(format!(
                    "lane {address} was removed from {}, but its relay scope was not cleared \
                     ({reason}); run `ix-board scope clear --lane {address}`",
                    edited.name()
                ))
            })?;
        }
    }
    Ok(Output::ProgramShow(Box::new(ProgramShow::of(&edited))))
}

/// Clears `lane`'s relay scope at the revision read, when it holds one.
fn clear_retired_lane(lane: &str) -> Result<(), String> {
    let mut relay = ix_board::fleet::lane_scope::connect(std::time::Duration::from_secs(10))?;
    let (held, revision) = ix_board::fleet::lane_scope::read_versioned(&mut relay, lane)?;
    if held.is_some() {
        ix_board::fleet::lane_scope::clear(&mut relay, lane, revision)?;
    }
    Ok(())
}

/// `program list [--mine]`.
fn list_programs(mine: bool) -> Result<Output, Error> {
    let programs = Programs::load().map_err(Error::from)?;
    let caller = if mine {
        Some(program_registry::caller().map_err(|reason| Error::Program {
            message: format!("program list --mine: the caller is unknown ({reason})"),
        })?)
    } else {
        None
    };
    let list = program_list(&programs, caller.as_ref());
    for entry in &list.unreadable {
        eprintln!("program list: {}", entry.error);
    }
    Ok(Output::ProgramList(list))
}

/// Every program, or with `caller` the ones the selection rule picks for the caller from the
/// raw documents. A program whose document does not match the schema is listed under
/// `unreadable`, never dropped silently, and so is a record that does not decode at all, which
/// may be anyone's.
#[implements("FR-055-AC-20", "FR-055-AC-22")]
fn program_list(programs: &Programs, caller: Option<&program_registry::Caller>) -> ProgramList {
    // A session that is not a placed lead has no identity, so no program is its own; a record
    // that does not decode may still be anyone's and is listed.
    let chosen = caller.map(|caller| match caller {
        program_registry::Caller::Lead(address) => {
            program_registry::candidates(programs, address).chosen
        }
        program_registry::Caller::NotALead | program_registry::Caller::Unverified => Vec::new(),
    });
    let mut list = ProgramList {
        programs: Vec::new(),
        unreadable: Vec::new(),
    };
    for record in programs.records() {
        if chosen
            .as_ref()
            .is_some_and(|chosen| !chosen.contains(&record.name))
        {
            continue;
        }
        match program_registry::definition(record) {
            Ok(program) => list.programs.push(ProgramShow::of(&program)),
            Err(error) => list.unreadable.push(UnreadableProgram {
                program: record.name.clone(),
                revision: Some(record.revision),
                error: error.to_string(),
            }),
        }
    }
    list.unreadable
        .extend(programs.broken().iter().map(|record| UnreadableProgram {
            program: record.name.clone(),
            revision: None,
            error: format!(
                "program {}: the relay record does not decode: {}",
                record.name, record.error
            ),
        }));
    list.unreadable
        .sort_by(|left, right| left.program.cmp(&right.program));
    list
}

/// `program delete`.
#[derive(Debug, Serialize)]
pub struct ProgramDeleted {
    /// The deleted program.
    pub program: String,
    /// The revision it was deleted at; null for a record that did not decode.
    pub revision: Option<u64>,
}

/// Text of `program delete`.
pub fn render_program_deleted(deleted: &ProgramDeleted) -> String {
    match deleted.revision {
        Some(revision) => format!("deleted program {} at revision {revision}", deleted.program),
        None => format!(
            "deleted program {}, a record that did not decode",
            deleted.program
        ),
    }
}

/// `program list --json`.
#[derive(Debug, Serialize)]
pub struct ProgramList {
    /// The listed programs, in name order.
    pub programs: Vec<ProgramShow>,
    /// Programs whose document does not match the program schema.
    pub unreadable: Vec<UnreadableProgram>,
}

/// A program whose document does not match the program schema.
#[derive(Debug, Serialize)]
pub struct UnreadableProgram {
    /// The program name.
    pub program: String,
    /// The document revision; null when the relay record does not decode.
    pub revision: Option<u64>,
    /// Why it cannot be read.
    pub error: String,
}

/// Text of `program list`.
pub fn render_program_list(list: &ProgramList) -> String {
    let mut parts: Vec<String> = list.programs.iter().map(render_program).collect();
    if list.programs.is_empty() && list.unreadable.is_empty() {
        parts.push("no programs".to_owned());
    }
    for entry in &list.unreadable {
        parts.push(match entry.revision {
            Some(revision) => format!(
                "unreadable: {} (revision {revision}): {}",
                entry.program, entry.error
            ),
            None => format!("unreadable: {}: {}", entry.program, entry.error),
        });
    }
    parts.join("\n\n")
}

#[implements("FR-055-AC-23")]
fn render_scope(scope: &Scope) -> Vec<String> {
    let mut lines = vec![format!(
        "set by {} at {}",
        scope.set_by,
        ix_board::work_scope::rfc3339(scope.set_at_ms)
    )];
    lines.push(format!(
        "description: {}",
        scope.description.as_deref().unwrap_or("(none)")
    ));
    lines.extend(scope.refs.iter().map(|r| format!("  {r}")));
    lines
}

/// Text of `scope resolve`.
pub fn render_resolved(resolved: &ScopeResolved) -> String {
    resolved
        .refs
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Text of `scope show|set|clear`.
pub fn render_scope_show(show: &ScopeShow) -> String {
    let owner = format!("{}:{}", show.owner.kind, show.owner.id);
    match &show.scope {
        None => format!("{owner}: no scope"),
        Some(scope) => std::iter::once(format!("{owner}:"))
            .chain(render_scope(scope))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// Text of `program show|create|lane add|lane remove`.
#[implements("FR-057-AC-7")]
#[implements("FR-061-AC-1")]
pub fn render_program(show: &ProgramShow) -> String {
    let mut lines = vec![
        format!("program {} (revision {})", show.program, show.revision),
        format!("document_schema_version: {}", show.document_schema_version),
        format!("reader_schema_version: {}", show.reader_schema_version),
        format!(
            "reader_capabilities: {}",
            show.reader_capabilities.join(", ")
        ),
        format!("herdr_workspace: {}", show.herdr_workspace),
    ];
    for (field, value) in [
        ("lifecycle", &show.lifecycle),
        ("linear_team", &show.linear_team),
        ("coordinator", &show.coordinator),
        ("orchestrator", &show.orchestrator),
        ("planner", &show.planner),
        ("feedback_project", &show.feedback_project),
    ] {
        if let Some(value) = value {
            lines.push(format!("{field}: {value}"));
        }
    }
    lines.push(format!("enforce: {}", show.enforce));
    lines.push(format!("assignment: {}", show.assignment.as_str()));
    for q in &show.automation.queues {
        lines.push(format!(
            "queue {} (target {} per lane) {} → {}",
            q.name,
            q.target_inventory,
            q.tickets.join(" "),
            q.lanes.join(", ")
        ));
    }
    for start in &show.automation.starts {
        lines.push(format!(
            "project {} {:?} after {:?}",
            start.project, start.state, start.after
        ));
    }
    match &show.scope {
        Some(scope) => {
            lines.push("scope:".to_owned());
            lines.extend(
                render_scope(scope)
                    .into_iter()
                    .map(|line| format!("  {line}")),
            );
        }
        None => lines.push("scope: none".to_owned()),
    }
    lines.extend(show.lanes.iter().map(
        |LaneRef {
             address,
             slots,
             binding,
         }| {
            let duty = binding
                .as_ref()
                .map(|b| {
                    format!(
                        " role={} domain={} request={}",
                        b.role.name(),
                        b.domain,
                        b.request.as_ref().map_or("-", |r| r.id.as_str())
                    )
                })
                .unwrap_or_default();
            format!("lane: {address} slots={}{duty}", slots.unwrap_or(1))
        },
    ));
    lines.extend(
        show.repos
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
        lines.push(format!(
            "lane {} slots={} {registered}",
            lane.address, lane.slots
        ));
    }
    for address in &list.unlisted {
        lines.push(format!("unlisted session {address}"));
    }
    if let Some(error) = &list.registry_error {
        lines.push(format!("registry unavailable: {error}"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use ix_board::work_scope::ScopeRefKind;
    use ix_trace_rs::trace;
    use serde_json::json;

    use ix_board::program_store::MemoryStore;

    use super::*;

    const FILE: &str = r#"{
  "version": 1,
  "program": "EXAMPLE",
  "linear_team": "EX",
  "herdr_workspace": "example",
  "coordinator": "host-a:example:lead",
  "orchestrator": "host-a:example:orch",
  "planner": "host-a:example:plan",
  "lanes": [{"address": "host-b:example:lane-1"}],
  "scope": {
    "set_by": "host-a:example:orch",
    "set_at_ms": 7,
    "refs": [{"kind": "project", "id": "p-1", "label": "Parser"}]
  }
}"#;

    fn example_scope() -> ProgramScope {
        serde_json::from_str(FILE).unwrap()
    }

    #[test]
    #[trace("FR-068-AC-1")]
    fn program_show_prints_the_feedback_project() {
        let mut scope = example_scope();
        let none = ProgramShow::of(&ProgramDefinition::new(1, scope.clone()));
        assert!(!render_program(&none).contains("feedback_project"));
        scope.feedback_project = Some("Tool feedback".into());
        let show = ProgramShow::of(&ProgramDefinition::new(1, scope));
        assert!(render_program(&show).contains("feedback_project: Tool feedback"));
        assert_eq!(
            serde_json::to_value(&show).unwrap()["feedback_project"],
            "Tool feedback"
        );
    }

    #[test]
    #[trace("FR-055-AC-13")]
    fn program_show_json_carries_roles_lanes_and_scope() {
        let program = ProgramDefinition::new(3, example_scope());
        let value = serde_json::to_value(ProgramShow::of(&program)).unwrap();
        assert_eq!(value["program"], "EXAMPLE");
        assert_eq!(value["document_schema_version"], 1);
        assert_eq!(
            value["reader_schema_version"],
            ix_board::program_review::PROGRAM_SCHEMA_VERSION
        );
        assert_eq!(value["reader_capabilities"][0], "batch.planning");
        assert_eq!(value["revision"], 3);
        assert_eq!(value["enforce"], false);
        assert_eq!(value["linear_team"], "EX");
        assert_eq!(value["herdr_workspace"], "example");
        assert_eq!(value["coordinator"], "host-a:example:lead");
        assert_eq!(value["orchestrator"], "host-a:example:orch");
        assert_eq!(value["planner"], "host-a:example:plan");
        assert_eq!(
            value["lanes"],
            json!([{"address": "host-b:example:lane-1"}])
        );
        assert_eq!(
            value["scope"],
            json!({
                "refs": [{"kind": "project", "id": "p-1", "label": "Parser"}],
                "description": null,
                "set_by": "host-a:example:orch",
                "set_at_ms": 7
            })
        );
    }

    fn program_in_store() -> (MemoryStore, ProgramDefinition) {
        let mut store = MemoryStore::default();
        let program = program_registry::create(&mut store, &example_scope(), "test").unwrap();
        (store, program)
    }

    fn reload(store: &mut MemoryStore) -> ProgramDefinition {
        program_registry::resolve(&Programs::read(store).unwrap(), "EXAMPLE").unwrap()
    }

    #[test]
    #[trace("FR-055-AC-3")]
    fn scope_set_show_and_clear_for_a_program_write_its_document() {
        let (mut store, _) = program_in_store();
        let scope = Scope {
            refs: vec![
                ScopeRef {
                    kind: ScopeRefKind::Initiative,
                    id: "0b6f2e0c-3c1a-4a51-9a52-2f0a3d6e1b77".into(),
                    label: Some("Core".into()),
                },
                ScopeRef {
                    kind: ScopeRefKind::Ticket,
                    id: "EX-4".into(),
                    label: Some("Parser".into()),
                },
            ],
            description: Some("alpha".into()),
            set_by: "host-a:example:lead".into(),
            set_at_ms: 42,
        };
        assert_eq!(
            write_program_scope(&mut store, "EXAMPLE", Some(scope.clone()), false).unwrap(),
            Some(scope.clone())
        );
        let stored = reload(&mut store);
        assert_eq!(stored.revision(), 2);
        assert_eq!(stored.scope().scope.as_ref(), Some(&scope));
        assert_eq!(
            stored.lane_addresses(),
            ["host-b:example:lane-1"],
            "other keys kept"
        );
        let shown = Owner::Program(Box::new(stored.clone())).read().unwrap();
        assert_eq!(shown, Some(scope.clone()));
        assert_eq!(
            write_program_scope(&mut store, "EXAMPLE", None, false).unwrap(),
            None
        );
        assert_eq!(reload(&mut store).scope().scope, None);
    }

    #[test]
    #[trace("FR-055-AC-23")]
    fn program_scope_set_keeps_clears_or_replaces_the_description() {
        let (mut store, _) = program_in_store();
        let with = |description: Option<&str>| Scope {
            refs: vec![ScopeRef {
                kind: ScopeRefKind::Ticket,
                id: "EX-4".into(),
                label: None,
            }],
            description: description.map(str::to_owned),
            set_by: "host-a:example:lead".into(),
            set_at_ms: 42,
        };
        let description = |store: &mut MemoryStore| {
            reload(store)
                .scope()
                .scope
                .as_ref()
                .and_then(|scope| scope.description.clone())
        };
        write_program_scope(&mut store, "EXAMPLE", Some(with(Some("alpha"))), false).unwrap();
        // No --description: the current description is kept and shown.
        let kept = write_program_scope(&mut store, "EXAMPLE", Some(with(None)), true).unwrap();
        assert_eq!(kept.unwrap().description.as_deref(), Some("alpha"));
        assert_eq!(description(&mut store).as_deref(), Some("alpha"));
        // A new description replaces it.
        write_program_scope(&mut store, "EXAMPLE", Some(with(Some("beta"))), false).unwrap();
        assert_eq!(description(&mut store).as_deref(), Some("beta"));
        // --description "" clears it (Scope::new drops empty text).
        let cleared = Scope::new(with(None).refs, Some(String::new()), "x");
        write_program_scope(&mut store, "EXAMPLE", Some(cleared), false).unwrap();
        assert_eq!(description(&mut store), None);
        let text = render_scope(&with(None));
        assert!(
            text.iter().any(|line| line == "description: (none)"),
            "{text:?}"
        );
    }

    #[test]
    #[trace("FR-055-AC-5")]
    fn a_program_scope_is_the_report_selection() {
        let program = ProgramDefinition::new(1, example_scope());
        let owner = Owner::Program(Box::new(program.clone()));
        let selected = selection_of(Some(owner), SelectorArgs::default()).unwrap();
        assert_eq!(selected.projects, ["p-1"]);
        assert!(selected.initiatives.is_empty() && selected.issues.is_empty());
        let scope = Scope {
            refs: vec![
                ScopeRef {
                    kind: ScopeRefKind::Initiative,
                    id: "i-1".into(),
                    label: None,
                },
                ScopeRef {
                    kind: ScopeRefKind::Ticket,
                    id: "EX-4".into(),
                    label: None,
                },
            ],
            ..Scope::default()
        };
        let selected = scope.selection();
        assert_eq!(
            (selected.initiatives, selected.projects, selected.issues),
            (
                vec!["i-1".to_owned()],
                Vec::<String>::new(),
                vec!["EX-4".to_owned()]
            )
        );
        let mut empty = example_scope();
        empty.scope = None;
        let bare = ProgramDefinition::new(1, empty);
        assert!(
            selection_of(
                Some(Owner::Program(Box::new(bare))),
                SelectorArgs::default()
            )
            .is_err()
        );
        let inline = SelectorArgs {
            issues: vec!["EX-9".into()],
            ..SelectorArgs::default()
        };
        assert_eq!(selection_of(None, inline).unwrap().issues, ["EX-9"]);
    }

    #[test]
    #[trace("FR-055-AC-11")]
    fn scope_set_for_a_lane_refuses_a_ticket_another_lane_reserves() {
        let ticket = |id: &str| ScopeRef {
            kind: ScopeRefKind::Ticket,
            id: id.into(),
            label: None,
        };
        let held = std::collections::BTreeMap::from([(
            "host-b:example:lane-1".to_owned(),
            Scope {
                refs: vec![ticket("EX-1")],
                ..Scope::default()
            },
        )]);
        let wanted = Scope {
            refs: vec![ticket("EX-2"), ticket("ex-1")],
            ..Scope::default()
        };
        let error = refuse_reserved(&held, "host-c:example:lane-2", &wanted)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("ex-1") && error.contains("host-b:example:lane-1"),
            "{error}"
        );
        assert!(
            refuse_reserved(&held, "HOST-B:example:lane-1", &wanted).is_ok(),
            "a lane may set its own tickets again"
        );
        let free = Scope {
            refs: vec![ticket("EX-3")],
            ..Scope::default()
        };
        assert!(refuse_reserved(&held, "host-c:example:lane-2", &free).is_ok());
    }

    #[test]
    #[trace("FR-055-AC-20")]
    fn program_list_json_is_an_object_of_program_show_objects() {
        let empty = program_list(&Programs::default(), None);
        assert_eq!(
            serde_json::to_value(&empty).unwrap(),
            json!({"programs": [], "unreadable": []})
        );
        assert_eq!(render_program_list(&empty), "no programs");
        let programs = Programs::of([example_scope()]);
        let value = serde_json::to_value(program_list(&programs, None)).unwrap();
        assert_eq!(value["programs"][0]["program"], "EXAMPLE");
        assert_eq!(value["programs"][0]["revision"], 1);
        assert_eq!(
            value["programs"][0]["lanes"][0]["address"],
            "host-b:example:lane-1"
        );
        assert_eq!(value["unreadable"], json!([]));
    }

    fn document(name: &str, body: serde_json::Value) -> ix_board::program_store::ProgramRecord {
        ix_board::program_store::ProgramRecord {
            name: name.to_owned(),
            revision: 4,
            body,
            updated_by: "test".to_owned(),
            updated_at_ms: 0,
        }
    }

    #[test]
    #[trace("FR-055-AC-20", "FR-055-AC-22")]
    fn program_list_names_unreadable_programs_and_mine_only_those_that_may_be_the_callers() {
        let mut records = Programs::of([example_scope()]).records().to_vec();
        // An invalid document listing the caller, one sharing the caller's workspace, and
        // another program's invalid document elsewhere.
        records.push(document(
            "OWN",
            json!({"version": 2, "program": "OWN", "herdr_workspace": "other",
                   "lanes": [{"address": "host-c:mine:me"}]}),
        ));
        records.push(document(
            "SHARED",
            json!({"version": 1, "program": "SHARED", "herdr_workspace": "example", "owns": 1}),
        ));
        records.push(document(
            "ELSEWHERE",
            json!({"program": "ELSEWHERE", "herdr_workspace": "far"}),
        ));
        let programs = Programs::new(records);
        let unreadable = |list: &ProgramList| -> Vec<String> {
            let mut names: Vec<String> = list
                .unreadable
                .iter()
                .map(|entry| entry.program.clone())
                .collect();
            names.sort();
            names
        };
        let all = program_list(&programs, None);
        assert_eq!(all.programs.len(), 1);
        assert_eq!(unreadable(&all), ["ELSEWHERE", "OWN", "SHARED"]);
        let entry = all
            .unreadable
            .iter()
            .find(|entry| entry.program == "OWN")
            .unwrap();
        assert_eq!(entry.revision, Some(4));
        assert!(entry.error.contains("version 2"), "{}", entry.error);
        let value = serde_json::to_value(&all).unwrap();
        assert_eq!(value["unreadable"].as_array().unwrap().len(), 3);
        assert!(
            value["unreadable"][0]["revision"].is_u64()
                && value["unreadable"][0]["error"].is_string()
        );
        let text = render_program_list(&all);
        assert!(text.contains("unreadable: OWN (revision 4)"), "{text}");
        // Mine: the invalid document listing the caller is reported; others are not.
        let mine = program_list(
            &programs,
            Some(&program_registry::Caller::Lead("host-c:mine:me".to_owned())),
        );
        assert!(mine.programs.is_empty());
        assert_eq!(unreadable(&mine), ["OWN"]);
        // A caller in workspace example matches EXAMPLE and SHARED by workspace: both lists.
        let shared = program_list(
            &programs,
            Some(&program_registry::Caller::Lead(
                "host-q:example:x".to_owned(),
            )),
        );
        assert_eq!(shared.programs.len(), 1);
        assert_eq!(unreadable(&shared), ["SHARED"]);
        // A caller EXAMPLE lists: only its program.
        let listed = program_list(
            &programs,
            Some(&program_registry::Caller::Lead(
                "host-b:example:lane-1".to_owned(),
            )),
        );
        assert_eq!(listed.programs.len(), 1);
        assert!(listed.unreadable.is_empty());
        // A session that is not a placed lead owns nothing, not even an invalid document.
        let none = program_list(&programs, Some(&program_registry::Caller::NotALead));
        assert!(none.programs.is_empty() && none.unreadable.is_empty());
        let none = program_list(&programs, Some(&program_registry::Caller::Unverified));
        assert!(none.programs.is_empty() && none.unreadable.is_empty());
    }

    #[test]
    #[trace("FR-055-AC-13", "FR-055-AC-12")]
    fn scope_show_and_resolve_json_shapes() {
        let shown = ScopeShow {
            owner: ScopeOwner {
                kind: "lane",
                id: "host-b:example:lane-1".into(),
            },
            scope: None,
        };
        assert_eq!(
            serde_json::to_value(&shown).unwrap(),
            json!({"owner": {"kind": "lane", "id": "host-b:example:lane-1"}, "scope": null})
        );
        let resolved = ScopeResolved {
            refs: vec![ScopeRef {
                kind: ScopeRefKind::Ticket,
                id: "EX-1".into(),
                label: None,
            }],
        };
        assert_eq!(
            serde_json::to_value(&resolved).unwrap(),
            json!({"refs": [{"kind": "ticket", "id": "EX-1", "label": null}]})
        );
    }
}

#[derive(clap::Args, Debug, Clone)]
pub struct LifecycleArgs {
    program: String,
    /// Exact current program document revision. This operation never rebases.
    #[arg(long)]
    revision: u64,
    /// Confirm all program and factory readers support program.lifecycle records.
    #[arg(long)]
    allow_incompatible_readers: bool,
}

fn lifecycle(
    args: LifecycleArgs,
    action: program_registry::lifecycle::Action,
) -> Result<Output, Error> {
    let mut store = programs_store()?;
    let program = program_registry::lifecycle::apply(
        &mut store,
        &args.program,
        args.revision,
        action,
        args.allow_incompatible_readers,
    )
    .map_err(review)?;
    let mut show = ProgramShow::of(&program);
    show.lifecycle = Some(
        program_registry::lifecycle::project(&mut store, &program)
            .map_err(review)?
            .into(),
    );
    Ok(Output::ProgramShow(Box::new(show)))
}
