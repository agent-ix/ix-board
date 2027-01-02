// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `plan` command line and its revision-checked writes.

use std::{collections::BTreeMap, process::ExitCode};

use clap::{Args, Subcommand};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{
    PlanCode, PlanError,
    controller::{Request, Skipped},
    document::{
        Event, Kind, Plan, Radius, ReleaseActivity, ReleaseActivityKind, Risk, Verification,
    },
    edit::{Editor, Hold, Mark, Place, RADIUS_SET, RadiusEdit},
    events::{open_forecasts, plan_candidates},
    landing_test,
    observe::Live,
    queue::{Queue, next_with_factory_events},
    render,
    rules::{Fsl, PackDirs, Rules, Untold},
    waves::{Waves, queue},
};
use crate::{
    factory::{
        log::FactoryLog,
        model::{ProgramId, Timestamp},
        stream::EventBatch,
    },
    program_registry::{self, ProgramDefinition, RegistryError},
    program_review::ProgramScope,
    program_store::{ProgramStore, StoreError},
    work_scope::now_ms,
};

/// Bytes of the relay's document bound a plan write leaves for the rest of the program.
const RESERVE_BYTES: usize = 32 * 1024;
/// Leave this much of the plan's own allowance for lifecycle outcomes and reconciliation.
const ANALYSIS_RESERVE_BYTES: usize = 8 * 1024;
const PLAN_LIMIT_BYTES: usize = relay_core::program::MAX_PROGRAM_DOC_BYTES - RESERVE_BYTES;

/// How long ago a pull request may have merged and still be read, when a command does not say.
pub(super) const DEFAULT_MERGED_WITHIN_SECONDS: u64 = 7 * 24 * 3600;

const EXIT_HELP: &str = "\
Exit status:
  0  done
  1  a landing group's test ran and failed: the failure is recorded
  2  refused, nothing written: the lifecycle, a limit, the revision or the plan does not allow it
  3  unknown item or program, a missing or malformed rule pack, or no evaluator
  4  the program store or a rule run failed";

/// `plan`: a program's stored plan.
#[derive(Args, Debug)]
#[command(after_help = EXIT_HELP)]
pub struct Command {
    #[command(flatten)]
    pub(super) target: Target,
    #[command(flatten)]
    pub(super) packs: PackDirs,
    #[command(subcommand)]
    pub(super) action: Action,
}

#[derive(Args, Debug)]
pub(super) struct Target {
    /// The program; without it, the caller's program.
    #[arg(long, global = true)]
    pub(super) program: Option<String>,
    /// Refuse to write unless the program is at this revision.
    #[arg(long, global = true, value_name = "N")]
    pub(super) revision: Option<u64>,
}

#[derive(Debug, Subcommand)]
pub(super) enum Action {
    /// Print the plan, or one item with its history.
    Show {
        /// A ticket, batch or landing group.
        item: Option<String>,
    },
    /// Restore archived plan events from a verified, full plan show JSON capture.
    RestoreHistory {
        /// Path to the capture for this program.
        snapshot: std::path::PathBuf,
        /// Independently verified event count of the full capture.
        #[arg(long)]
        expected_events: usize,
    },
    /// Print what became of a build the controller submitted: its state, and `failed` first when it
    /// ended without passing. A landing pack declares this as the `reads` of the build it asks for.
    BuildState {
        /// The request id the ask printed.
        request: String,
    },
    /// Print the merge queue: landing groups in landing order with their batches in merge order,
    /// the batches that wait to be put in a group, and the builds with their state from ix-build.
    Queue,
    /// Print what a lane takes next.
    Next {
        /// Lane address server:workspace:tab; by default the caller's.
        #[arg(long)]
        lane: Option<String>,
    },
    /// Declare and inspect named handoffs between plan operations.
    Handoff {
        #[command(subcommand)]
        action: super::handoff::Command,
    },
    /// Record and show what the program delivers, what each ticket needs, and the milestones and
    /// targets.
    Delivery {
        #[command(subcommand)]
        action: super::delivery::Command,
    },
    /// Put tickets in the plan.
    Add {
        /// Ticket identifiers.
        #[arg(required = true)]
        tickets: Vec<String>,
        /// The repository the change is made in, owner/name.
        #[arg(long)]
        repository: String,
    },
    /// Group changes of one repository that are worked as one unit.
    Batch {
        #[command(subcommand)]
        action: BatchAction,
    },
    /// Group batches of one repository that land together.
    Landing {
        #[command(subcommand)]
        action: LandingAction,
    },
    /// Move an item within its queue: its batch or landing group, else the items in its state.
    Order {
        /// The item to move.
        item: String,
        #[command(flatten)]
        place: PlaceArgs,
    },
    /// Give an item to a lane.
    Assign {
        /// A ticket, batch or landing group.
        item: String,
        /// Lane address server:workspace:tab.
        #[arg(required_unless_present = "none")]
        lane: Option<String>,
        /// Take the item back from its lane.
        #[arg(long, conflicts_with = "lane")]
        none: bool,
    },
    /// Make one move the item's lifecycle declares.
    Move {
        /// A ticket, batch or landing group.
        item: String,
        /// The operation, as the lifecycle names it.
        operation: String,
        /// The state to end in, when the operation is declared to several.
        #[arg(long)]
        to: Option<String>,
    },
    /// Record an observed outcome in one move. If the lifecycle has no such move from the
    /// item's state, the pack may declare a late discovery whose conditions must hold.
    /// The event is marked as reached before recording.
    Reconcile {
        /// A ticket, batch or landing group.
        item: String,
        /// The operation named by the lifecycle or the pack's late discovery.
        operation: String,
        /// What shows the outcome, such as the merged pull request.
        #[arg(long)]
        evidence: String,
        /// The id the source gave it; seeing the same id again records nothing.
        #[arg(long)]
        source: Option<String>,
    },
    /// Reconcile several explicitly observed outcomes in one guarded observation and one write.
    ReconcileMany {
        /// JSON array of `{item, operation, evidence, source?}` entries.
        #[arg(long, value_name = "JSON")]
        file: std::path::PathBuf,
    },
    /// Put an item in a wait its lifecycle declares.
    Hold {
        /// A ticket, batch or landing group.
        item: String,
        /// What prevents progress. A typed wait needs --on to name who clears it.
        #[arg(long, value_enum, requires = "on")]
        kind: Option<super::document::WaitKind>,
        /// Why it waits.
        #[arg(long)]
        reason: String,
        /// Who clears the typed wait, or the person, ticket or item waited on.
        #[arg(long, visible_alias = "cleared-by")]
        on: Option<String>,
        /// The operation, when its state has several that lead to a wait.
        #[arg(long)]
        operation: Option<String>,
    },
    /// End an item's wait: it returns to the state it left.
    Release {
        /// A ticket, batch or landing group.
        item: String,
    },
    /// Make every move the rule pack declares due, on landing groups that are not waiting, and
    /// report those it could not make.
    Controller {
        /// Apply this authenticated delivery original.
        #[arg(long)]
        delivery_original: Option<String>,
        /// Read pull requests merged within this long, such as 168h.
        #[arg(long, default_value = "168h", value_parser = crate::agents::parse_duration)]
        merged_within: u64,
    },
    /// Apply one authenticated protected merge input.
    Merge { original: String },
    /// Apply one authenticated assignment settlement input.
    AssignmentRelease { original: String },
    /// Take a member that is not ready out of its batch or landing group; the rest go on.
    Eject {
        /// A ticket in a batch, or a batch in a landing group.
        item: String,
        /// Why.
        #[arg(long)]
        reason: String,
    },
    /// Record or print a change's blast radius: what it depends on, reaches and risks.
    Radius {
        #[command(subcommand)]
        action: RadiusAction,
    },
}

#[derive(Debug, Subcommand)]
pub(super) enum RadiusAction {
    /// Record parts of a change's blast radius; a part not named stays as it was. The history
    /// keeps the radius before and after.
    Set(Box<RadiusSet>),
    /// Print a change's blast radius and the earlier ones its history keeps.
    Show {
        /// The ticket of a change in the plan.
        ticket: String,
    },
}

/// `plan radius set`.
#[derive(Args, Debug)]
pub(super) struct RadiusSet {
    /// The ticket of a change in the plan.
    ticket: String,
    /// A ticket that must be finished first; repeat for each. Replaces the recorded list.
    #[arg(long = "depends-on", value_name = "TICKET")]
    depends_on: Vec<String>,
    /// Empty the recorded list of tickets it depends on.
    #[arg(long, conflicts_with = "depends_on")]
    clear_depends_on: bool,
    /// A repository the change touches, owner/name; repeat for each. Replaces the recorded list.
    #[arg(long = "repo", value_name = "OWNER/NAME")]
    repositories: Vec<String>,
    /// Empty the recorded list of repositories.
    #[arg(long, conflicts_with = "repositories")]
    clear_repo: bool,
    /// A file the change touches, by its path in the repository; repeat for each. Replaces the
    /// recorded list.
    #[arg(long = "file", value_name = "PATH")]
    files: Vec<String>,
    /// Empty the recorded list of files.
    #[arg(long, conflicts_with = "files")]
    clear_files: bool,
    /// Its risk level, one the change pack's risk record declares.
    #[arg(long, requires = "reason")]
    risk: Option<String>,
    /// Why it is at that level.
    #[arg(long, requires = "risk")]
    reason: Option<String>,
    /// How many builds it is expected to take.
    #[arg(long)]
    builds: Option<u32>,
    /// A size input and its amount, name=N, by a name the risk record declares; repeat for each.
    #[arg(long = "size", value_name = "NAME=N", value_parser = named_amount)]
    size: Vec<(String, u64)>,
    /// A complexity factor, name=true|false, by a name the risk record declares; repeat for each.
    #[arg(long = "complexity", value_name = "NAME=BOOL", value_parser = named_flag)]
    complexity: Vec<(String, bool)>,
    /// What breaks, and for whom, if it goes wrong.
    #[arg(long)]
    consequence: Option<String>,
    /// The estimated seconds, likely and high.
    #[arg(long, value_name = "LIKELY,HIGH", value_parser = amount_pair)]
    estimate_time: Option<(u64, u64)>,
    /// The estimated tokens, likely and high.
    #[arg(long, value_name = "LIKELY,HIGH", value_parser = amount_pair)]
    estimate_tokens: Option<(u64, u64)>,
    /// Remove the estimate: it has no basis.
    #[arg(long, conflicts_with_all = ["estimate_time", "estimate_tokens"])]
    clear_estimate: bool,
    /// The seconds it took.
    #[arg(long, value_name = "S")]
    actual_time: Option<u64>,
    /// The tokens it took.
    #[arg(long, value_name = "N")]
    actual_tokens: Option<u64>,
    /// A file the change changed, by its path in the repository, recorded when its ticket
    /// closes; repeat for each. Replaces the recorded list.
    #[arg(long = "actual-file", value_name = "PATH")]
    actual_files: Vec<String>,
}

/// `name=N`.
fn named_amount(text: &str) -> Result<(String, u64), String> {
    let (name, amount) = text
        .split_once('=')
        .ok_or_else(|| format!("{text:?} is not name=N"))?;
    let amount = amount
        .parse()
        .map_err(|_| format!("{amount:?} in {text:?} is not a whole number"))?;
    Ok((name.to_owned(), amount))
}

/// `name=true` or `name=false`.
fn named_flag(text: &str) -> Result<(String, bool), String> {
    let (name, value) = text
        .split_once('=')
        .ok_or_else(|| format!("{text:?} is not name=true or name=false"))?;
    let value = value
        .parse()
        .map_err(|_| format!("{value:?} in {text:?} is neither true nor false"))?;
    Ok((name.to_owned(), value))
}

/// `LIKELY,HIGH`.
fn amount_pair(text: &str) -> Result<(u64, u64), String> {
    let (likely, high) = text
        .split_once(',')
        .ok_or_else(|| format!("{text:?} is not LIKELY,HIGH"))?;
    let whole = |part: &str| {
        part.trim()
            .parse::<u64>()
            .map_err(|_| format!("{part:?} in {text:?} is not a whole number"))
    };
    Ok((whole(likely)?, whole(high)?))
}

impl RadiusSet {
    /// The ticket and what the command changes of its radius.
    #[implements("FR-081-AC-2")]
    ///
    /// # Errors
    ///
    /// A `--size` or `--complexity` name is given twice.
    fn edit(&self) -> Result<(String, RadiusEdit), PlanError> {
        let size = once_each("--size", &self.size)?;
        let complexity = once_each("--complexity", &self.complexity)?;
        let list = |given: Vec<String>, clear: bool| {
            if clear {
                Some(Vec::new())
            } else {
                (!given.is_empty()).then_some(given)
            }
        };
        let edit = RadiusEdit {
            depends_on: list(ids(&self.depends_on), self.clear_depends_on),
            repositories: list(self.repositories.clone(), self.clear_repo),
            files: list(self.files.clone(), self.clear_files),
            risk: self
                .risk
                .clone()
                .zip(self.reason.clone())
                .map(|(level, reason)| Risk { level, reason }),
            expected_builds: self.builds,
            size,
            complexity,
            consequence: self.consequence.clone(),
            estimate_time: self.estimate_time,
            estimate_tokens: self.estimate_tokens,
            clear_estimate: self.clear_estimate,
            actual_time: self.actual_time,
            actual_tokens: self.actual_tokens,
            actual_files: (!self.actual_files.is_empty()).then(|| self.actual_files.clone()),
        };
        Ok((id(&self.ticket), edit))
    }
}

/// `entries` by name, refusing a name given twice.
fn once_each<T: Copy>(
    flag: &str,
    entries: &[(String, T)],
) -> Result<BTreeMap<String, T>, PlanError> {
    let mut named = BTreeMap::new();
    for (name, value) in entries {
        if named.insert(name.clone(), *value).is_some() {
            return Err(PlanError::refused(format!("{flag} {name} is named twice")));
        }
    }
    Ok(named)
}

#[derive(Debug, Subcommand)]
pub(super) enum BatchAction {
    /// Apply one authenticated original batch input.
    Apply { original: String },
    /// Record what a planning pass found, including a hold or incomplete work.
    Analysis(super::analysis::AnalysisArgs),
    /// Record the number of lanes requested, independently of assignments.
    Demand {
        /// Batch name.
        name: String,
        /// Number requested. Zero is an explicit request for no lanes.
        #[arg(long, required_unless_present = "clear", conflicts_with = "clear")]
        lanes: Option<u16>,
        /// Return to unknown demand.
        #[arg(long)]
        clear: bool,
        /// Why the request changed.
        #[arg(long)]
        reason: String,
        /// Permit writing planning fields that older ix-board readers may reject.
        #[arg(long)]
        allow_incompatible_readers: bool,
    },
    /// Create a batch of changes, in the order given.
    Create {
        /// Its name.
        name: String,
        /// Tickets already in the plan.
        #[arg(required = true)]
        tickets: Vec<String>,
        /// The lane that owns it.
        #[arg(long)]
        lane: Option<String>,
        /// The risk level of each member that has none, one the change pack's risk record
        /// declares; a round reads it. A member with a level keeps it.
        #[arg(long, requires = "reason")]
        risk: Option<String>,
        /// Why the members are at that level.
        #[arg(long, requires = "risk")]
        reason: Option<String>,
        /// A batch that must be finished before this one starts; repeat for each.
        #[arg(long = "waits-on", value_name = "BATCH")]
        waits_on: Vec<String>,
    },
    /// Record the batches a batch waits on, replacing the recorded list; none clears it. Waves
    /// are derived from these.
    WaitsOn {
        /// The batch.
        name: String,
        /// The batches that must be finished first.
        on: Vec<String>,
    },
    /// Record a build a batch needs, or the ix-build request once it was submitted.
    Build {
        /// The batch.
        name: String,
        /// What the build is for, such as `merge test`, `target build` or `full test run`.
        #[arg(long)]
        purpose: String,
        /// A target the build builds or tests; repeat for each.
        #[arg(long = "target", value_name = "TARGET")]
        targets: Vec<String>,
        /// The id ix-build printed when the build was submitted.
        #[arg(long)]
        request: Option<String>,
    },
    /// Record a planned or observed tag or release for the batch.
    ReleaseActivity {
        /// The batch.
        name: String,
        /// The type of activity.
        kind: ReleaseActivityKind,
        /// Repository-qualified tag or release reference.
        reference: String,
        /// Scheduled time (RFC 3339).
        #[arg(long, value_parser = Timestamp::parse)]
        planned_at: Option<Timestamp>,
        /// Recorded actual time (RFC 3339).
        #[arg(long, value_parser = Timestamp::parse)]
        observed_at: Option<Timestamp>,
    },
    /// Record how a batch is tested and reviewed, replacing what was recorded.
    Verify {
        /// The batch.
        name: String,
        /// A build or test target; repeat for each.
        #[arg(long = "target", value_name = "TARGET")]
        targets: Vec<String>,
        /// A review method; repeat for each.
        #[arg(long = "review-method", value_name = "METHOD")]
        review_methods: Vec<String>,
        /// What the review covers.
        #[arg(long)]
        review_scope: Option<String>,
        /// The most review rounds planned.
        #[arg(long)]
        review_rounds: Option<u32>,
    },
    /// Add changes at the end of a batch.
    Add {
        /// The batch.
        name: String,
        /// Tickets already in the plan.
        #[arg(required = true)]
        tickets: Vec<String>,
    },
    /// Take changes out of a batch that has not started.
    Remove {
        /// The batch.
        name: String,
        /// Tickets in the batch.
        #[arg(required = true)]
        tickets: Vec<String>,
    },
    /// Move changes of a batch to a new batch.
    Split {
        /// The batch.
        name: String,
        /// The name of the new batch.
        #[arg(long)]
        into: String,
        /// Tickets in the batch.
        #[arg(required = true)]
        tickets: Vec<String>,
    },
    /// Append the changes of one batch to another and remove the emptied one.
    Merge {
        /// The batch that stays.
        into: String,
        /// The batch that is removed.
        from: String,
    },
}

#[derive(Debug, Subcommand)]
pub(super) enum LandingAction {
    /// Apply one authenticated original landing input.
    Apply { original: String },
    /// Create an empty landing group.
    Create {
        /// Its name.
        name: String,
        /// The repository it lands in, owner/name.
        #[arg(long)]
        repository: String,
        /// The lane that lands it.
        #[arg(long)]
        lane: Option<String>,
    },
    /// Add a batch at the end of a landing group.
    Add {
        /// The landing group.
        group: String,
        /// The batch.
        batch: String,
    },
    /// Test a landing group on the main head it recorded: merge the pull requests of its batches
    /// onto it in a scratch checkout, run the gate there, and record the result as the move that
    /// passes or fails the group's test.
    Test {
        /// The landing group.
        group: String,
        /// The operation recorded when the gate passes.
        #[arg(long, default_value = "pass_test")]
        pass_operation: String,
        /// The operation recorded when the gate fails or a pull request does not merge.
        #[arg(long, default_value = "fail_test")]
        fail_operation: String,
        /// After `--`: the gate to run in the merged checkout, program and arguments. Without it,
        /// `make test`, and a repository with no `test` target is refused, not failed.
        #[arg(last = true)]
        gate: Vec<String>,
    },
    /// Move a landing group within the landing order, which spans repositories.
    Order {
        /// The landing group.
        group: String,
        #[command(flatten)]
        place: PlaceArgs,
    },
}

#[derive(Args, Clone, Debug)]
#[group(required = true, multiple = false)]
pub(super) struct PlaceArgs {
    /// Directly before this item.
    #[arg(long, value_name = "ITEM")]
    before: Option<String>,
    /// Directly after this item.
    #[arg(long, value_name = "ITEM")]
    after: Option<String>,
    /// Before the rest of its queue.
    #[arg(long)]
    first: bool,
    /// After the rest of its queue.
    #[arg(long)]
    last: bool,
}

impl PlaceArgs {
    fn place(&self) -> Place {
        match (&self.before, &self.after) {
            (Some(other), _) => Place::Before(id(other)),
            (None, Some(other)) => Place::After(id(other)),
            (None, None) if self.first => Place::First,
            (None, None) => Place::Last,
        }
    }
}

/// An id as the plan spells it: a ticket identifier is upper case.
pub(super) fn id(text: &str) -> String {
    if crate::work_scope::is_ticket_identifier(text) {
        text.to_ascii_uppercase()
    } else {
        text.to_owned()
    }
}

fn ids(texts: &[String]) -> Vec<String> {
    texts.iter().map(|text| id(text)).collect()
}

/// What `plan show` says of a change that has no blast radius.
pub const NOT_RECORDED: &str = "not recorded; needs blast radius before coding";

/// What `plan radius show` says of a radius with no estimate.
pub const NO_BASIS: &str = "no basis";

/// A change that is not finished and has no blast radius.
#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct Unrecorded {
    /// Its ticket.
    pub ticket: String,
    /// [`NOT_RECORDED`].
    pub radius: &'static str,
}

/// `plan show`.
#[derive(Debug, Serialize)]
pub struct ShowReport {
    /// `plan-show/1`.
    pub format: &'static str,
    /// The program.
    pub program: String,
    /// Its revision.
    pub revision: u64,
    /// True when no item filter was applied to the capture.
    pub full_plan: bool,
    /// Serialized program size against the plan-write and analysis-write limits.
    pub storage: Storage,
    /// The plan, or one item of it.
    pub plan: Plan,
    /// The plan's events, read from the factory log and filtered with `plan`.
    pub events: Vec<super::document::Event>,
    /// Batch planning evidence, with a separate group for open tickets outside batches.
    pub planning: super::analysis::PlanningReport,
    /// The changes shown that are not finished and have no blast radius.
    pub radius_not_recorded: Vec<Unrecorded>,
    /// The waves of the batches that are not over, derived from what each waits on; empty when
    /// one item is shown.
    pub waves: Waves,
}

/// Capacity of the current program document under the plan-write policy.
#[derive(Debug, Serialize)]
pub struct Storage {
    /// Bytes of the program's current fields when encoded for a write. Legacy inline events
    /// are excluded because the write moves them to the factory log.
    pub bytes: usize,
    /// Largest program document a plan write may produce.
    pub plan_limit_bytes: usize,
    /// Remaining bytes below that limit at the encoded size.
    pub plan_headroom_bytes: usize,
    /// Largest program document an analysis write may produce.
    pub analysis_limit_bytes: usize,
    /// Remaining bytes below the analysis limit.
    pub analysis_headroom_bytes: usize,
}

#[implements("FR-075-AC-28")]
fn storage(scope: &ProgramScope) -> Result<Storage, PlanError> {
    let mut write_scope = scope.clone();
    write_scope.plan.history.clear();
    let bytes = serde_json::to_vec(&write_scope)
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?
        .len();
    let analysis_limit_bytes = PLAN_LIMIT_BYTES - ANALYSIS_RESERVE_BYTES;
    Ok(Storage {
        bytes,
        plan_limit_bytes: PLAN_LIMIT_BYTES,
        plan_headroom_bytes: PLAN_LIMIT_BYTES.saturating_sub(bytes),
        analysis_limit_bytes,
        analysis_headroom_bytes: analysis_limit_bytes.saturating_sub(bytes),
    })
}

/// One recorded blast radius of a change, as `radius set` left it.
#[derive(Debug, Eq, PartialEq, Serialize)]
pub struct RadiusChange {
    /// Unix milliseconds.
    pub at_ms: i64,
    /// Who recorded it, when the legacy plan record supplied a name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// The radius before; none for the first.
    pub from: Option<Radius>,
    /// The radius after.
    pub to: Option<Radius>,
}

/// `plan radius show`.
#[derive(Debug, Serialize)]
pub struct RadiusReport {
    /// `plan-radius/1`.
    pub format: &'static str,
    /// The program.
    pub program: String,
    /// Its revision.
    pub revision: u64,
    /// The change.
    pub ticket: String,
    /// Its blast radius as it is now.
    pub radius: Option<Radius>,
    /// [`NOT_RECORDED`], when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<&'static str>,
    /// [`NO_BASIS`], when a radius is recorded and has no estimate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimate_note: Option<&'static str>,
    /// Every radius recorded for it, oldest first.
    pub history: Vec<RadiusChange>,
}

/// `plan next`.
#[derive(Debug, Serialize)]
pub struct NextReport {
    /// `plan-next/1`.
    pub format: &'static str,
    /// The program.
    pub program: String,
    /// Its revision.
    pub revision: u64,
    /// The lane asked for.
    pub lane: String,
    /// What it may take, first first, and what waits.
    #[serde(flatten)]
    pub next: Queue,
}

/// The result of a command that changed the plan.
#[derive(Debug, Serialize)]
pub struct Changed {
    /// Exact retained M04-CommitSatisfaction identity, including on read-only replay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub satisfaction: Option<String>,
    /// `plan-change/1`.
    pub format: &'static str,
    /// The program.
    pub program: String,
    /// Its revision after the write.
    pub revision: u64,
    /// What the command did.
    pub events: Vec<Event>,
    /// Limit rules that could not be told.
    pub cannot_tell: Vec<Untold>,
    /// Due moves the controller did not make.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skipped: Vec<Skipped>,
    /// Tests the controller asked for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requests: Vec<Request>,
    /// Evidence the controller left for its next run: moves that need it were not considered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deferred: Option<String>,
}

impl Action {
    /// The command as the history names it.
    pub(super) fn name(&self) -> &'static str {
        match self {
            Self::Show { .. } => "show",
            Self::RestoreHistory { .. } => "restore-history",
            Self::BuildState { .. } => "build-state",
            Self::Queue => "queue",
            Self::Next { .. } => "next",
            Self::Handoff { .. } => "handoff",
            Self::Delivery { action } => action.name(),
            Self::Add { .. } => "add",
            Self::Batch { action } => match action {
                BatchAction::Apply { .. } => "batch apply",
                BatchAction::Analysis(_) => "batch analysis",
                BatchAction::Demand { .. } => "batch demand",
                BatchAction::Create { .. } => "batch create",
                BatchAction::Add { .. } => "batch add",
                BatchAction::Remove { .. } => "batch remove",
                BatchAction::Split { .. } => "batch split",
                BatchAction::Merge { .. } => "batch merge",
                BatchAction::WaitsOn { .. } => "batch waits-on",
                BatchAction::Build { .. } => "batch build",
                BatchAction::ReleaseActivity { .. } => "batch release-activity",
                BatchAction::Verify { .. } => "batch verify",
            },
            Self::Landing { action } => match action {
                LandingAction::Apply { .. } => "landing apply",
                LandingAction::Create { .. } => "landing create",
                LandingAction::Add { .. } => "landing add",
                LandingAction::Order { .. } => "landing order",
                LandingAction::Test { .. } => "landing test",
            },
            Self::Order { .. } => "order",
            Self::Assign { .. } => "assign",
            Self::Move { .. } => "move",
            Self::Reconcile { .. } => "reconcile",
            Self::ReconcileMany { .. } => "reconcile-many",
            Self::Hold { .. } => "hold",
            Self::Release { .. } => "release",
            Self::Eject { .. } => "eject",
            Self::Controller { .. } => "controller",
            Self::Merge { .. } => "merge",
            Self::AssignmentRelease { .. } => "assignment-release",
            Self::Radius { action } => match action {
                RadiusAction::Set(_) => RADIUS_SET,
                RadiusAction::Show { .. } => "radius show",
            },
        }
    }

    /// Makes the command's change. `show` and `next` change nothing.
    pub(super) fn apply(&self, editor: &mut Editor<'_>) -> Result<(), PlanError> {
        match self {
            Self::Show { .. }
            | Self::RestoreHistory { .. }
            | Self::Queue
            | Self::Next { .. }
            | Self::Handoff { .. }
            | Self::BuildState { .. } => Ok(()),
            Self::Delivery { action } => action.apply(editor),
            Self::Radius { action } => match action {
                RadiusAction::Set(set) => {
                    let (ticket, edit) = set.edit()?;
                    editor.radius_set(&ticket, edit)
                }
                RadiusAction::Show { .. } => Ok(()),
            },
            Self::Add {
                tickets,
                repository,
            } => editor.add(&ids(tickets), repository),
            Self::Batch { action } => match action {
                BatchAction::Apply { .. } => {
                    Err(PlanError::refused("authenticated batch route required"))
                }
                BatchAction::Analysis(input) => editor.batch_analysis(input),
                BatchAction::Demand {
                    name,
                    lanes,
                    reason,
                    allow_incompatible_readers,
                    ..
                } => editor.batch_demand(name, *lanes, reason, *allow_incompatible_readers),
                BatchAction::Create {
                    name,
                    tickets,
                    lane,
                    risk,
                    reason,
                    waits_on,
                } => {
                    editor.batch_create(name, &ids(tickets), lane.as_deref())?;
                    if !waits_on.is_empty() {
                        editor.batch_waits_on(name, waits_on)?;
                    }
                    match (risk, reason) {
                        (Some(level), Some(reason)) => editor.batch_risk(
                            name,
                            &Risk {
                                level: level.clone(),
                                reason: reason.clone(),
                            },
                        ),
                        _ => Ok(()),
                    }
                }
                BatchAction::Add { name, tickets } => editor.batch_add(name, &ids(tickets)),
                BatchAction::Remove { name, tickets } => editor.batch_remove(name, &ids(tickets)),
                BatchAction::Split {
                    name,
                    into,
                    tickets,
                } => editor.batch_split(name, into, &ids(tickets)),
                BatchAction::Merge { into, from } => editor.batch_merge(into, from),
                BatchAction::WaitsOn { name, on } => editor.batch_waits_on(name, on),
                BatchAction::Build {
                    name,
                    purpose,
                    targets,
                    request,
                } => editor.batch_build(name, purpose, targets, request.as_deref()),
                BatchAction::ReleaseActivity {
                    name,
                    kind,
                    reference,
                    planned_at,
                    observed_at,
                } => editor.batch_release_activity(
                    name,
                    ReleaseActivity {
                        kind: *kind,
                        reference: reference.clone(),
                        planned: *planned_at,
                        observed: *observed_at,
                    },
                ),
                BatchAction::Verify {
                    name,
                    targets,
                    review_methods,
                    review_scope,
                    review_rounds,
                } => editor.batch_verify(
                    name,
                    Verification {
                        targets: targets.clone(),
                        review_methods: review_methods.clone(),
                        review_scope: review_scope.clone(),
                        review_rounds: *review_rounds,
                    },
                ),
            },
            Self::Landing { action } => match action {
                LandingAction::Apply { .. } => {
                    Err(PlanError::refused("authenticated landing route required"))
                }
                LandingAction::Create {
                    name,
                    repository,
                    lane,
                } => editor.landing_create(name, repository, lane.as_deref()),
                LandingAction::Add { group, batch } => editor.landing_add(group, batch),
                LandingAction::Test { .. } => Err(PlanError::refused(
                    "landing test runs a gate and is made by `ix-board plan landing test`",
                )),
                LandingAction::Order { group, place } => {
                    editor.order_landing(group, &place.place())
                }
            },
            Self::Order { item, place } => editor.order(&id(item), &place.place()),
            Self::Assign { item, lane, .. } => editor.assign(&id(item), lane.as_deref()),
            Self::Move {
                item,
                operation,
                to,
            } => editor.move_item(&id(item), operation, to.as_deref()),
            Self::Hold {
                item,
                kind,
                reason,
                on,
                operation,
            } => editor.hold(
                &id(item),
                operation.as_deref(),
                Hold {
                    kind: *kind,
                    reason: reason.clone(),
                    on: on.clone(),
                },
            ),
            Self::Release { item } => editor.release(&id(item)),
            Self::Reconcile {
                item,
                operation,
                evidence,
                source,
            } => editor.reconcile(&id(item), operation, source.as_deref(), evidence),
            Self::ReconcileMany { file } => {
                let entries: Vec<ReconcileEntry> =
                    serde_json::from_reader(std::fs::File::open(file).map_err(|error| {
                        PlanError::refused(format!("{}: {error}", file.display()))
                    })?)
                    .map_err(|error| PlanError::refused(format!("{}: {error}", file.display())))?;
                if entries.is_empty() {
                    return Err(PlanError::refused(
                        "reconcile-many needs at least one entry",
                    ));
                }
                for entry in entries {
                    editor.reconcile(
                        &id(&entry.item),
                        &entry.operation,
                        entry.source.as_deref(),
                        &entry.evidence,
                    )?;
                }
                Ok(())
            }
            Self::Eject { item, reason } => editor.eject(&id(item), reason),
            Self::Controller { .. } => editor.controller(),
            Self::Merge { .. } | Self::AssignmentRelease { .. } => {
                Err(PlanError::refused("authenticated delivery route required"))
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReconcileEntry {
    item: String,
    operation: String,
    evidence: String,
    #[serde(default)]
    source: Option<String>,
}

/// Who a write is recorded for, and the revision it insists on.
#[derive(Clone, Debug)]
pub(crate) struct Write<'a> {
    pub program: &'a str,
    pub command: &'a str,
    pub by: &'a str,
    pub revision: Option<u64>,
    /// Whether the command appends its plan events to the program's factory stream, in the same
    /// atomic step as the program document.
    pub events: bool,
}

/// Applies `change` to the program's plan and writes it with the revision check. Without a named
/// revision a write that meets another writer is applied again to the program as it then is.
#[implements("FR-075-AC-1", "FR-075-AC-13", "FR-075-AC-17")]
pub(super) fn write_plan(
    store: &mut dyn ProgramStore,
    rules: &Rules,
    write: &Write<'_>,
    change: impl Fn(&mut Editor<'_>) -> Result<(), PlanError>,
) -> Result<Changed, PlanError> {
    write_plan_checked(store, rules, write, None, change)
}

/// A replay-based command must commit against the same stream it read, as well as the
/// same program revision. The relay checks this length again when committing the batch.
#[implements("FR-088-AC-12", "FR-088-AC-20")]
pub(crate) fn write_plan_checked(
    store: &mut dyn ProgramStore,
    rules: &Rules,
    write: &Write<'_>,
    expected_len: Option<usize>,
    change: impl Fn(&mut Editor<'_>) -> Result<(), PlanError>,
) -> Result<Changed, PlanError> {
    let mut outcome = Err(PlanError::new(PlanCode::Store, "nothing was applied"));
    let mut edit = |store: &mut dyn ProgramStore,
                    scope: &mut ProgramScope,
                    revision: u64|
     -> Result<EventBatch, String> {
        let mut made = EventBatch::default();
        let log = if write.events {
            let program = ProgramId::new(write.program).map_err(|error| error.to_string())?;
            FactoryLog::new(store, &program)
                .read()
                .map_err(|error| error.to_string())?
        } else {
            Vec::new()
        };
        if write.events && expected_len.is_some_and(|len| len != log.len()) {
            let error = PlanError::refused("the factory log changed during replay");
            outcome = Err(error.clone());
            return Err(error.to_string());
        }
        outcome = applied(scope, rules, write, &log, &change).and_then(|applied| {
            if write.events {
                made.read_len = Some(log.len());
                let mut activities = applied.events.clone();
                activities.extend(applied.archived.iter().cloned());
                made.events = plan_candidates(
                    write.program,
                    revision,
                    &scope.plan,
                    rules,
                    (&activities, &applied.marks),
                    &open_forecasts(&log),
                    &applied.legacy_history,
                    &super::events::activities(&log),
                )?;
            }
            Ok(applied)
        });
        outcome.as_ref().map(|_| made).map_err(ToString::to_string)
    };
    let written = match write.revision {
        None => program_registry::edit_events(store, write.program, write.by, &mut edit)
            .map_err(registry_failure),
        Some(revision) => write_at(store, write, revision, &mut edit),
    };
    match (written, outcome) {
        // The command itself was refused: its own error, not the store's.
        (Err(_), Err(refused)) if refused.code != PlanCode::Store => Err(refused),
        (Err(error), _) | (Ok(_), Err(error)) => Err(error),
        (
            Ok(program),
            Ok(Applied {
                events,
                cannot_tell,
                skipped,
                requests,
                ..
            }),
        ) => Ok(Changed {
            format: "plan-change/1",
            satisfaction: None,
            program: program.name().to_owned(),
            revision: program.revision(),
            events,
            cannot_tell,
            skipped,
            requests,
            deferred: None,
        }),
    }
}

fn registry_failure(error: RegistryError) -> PlanError {
    match error {
        RegistryError::Entry { .. } => PlanError::new(PlanCode::Store, error.to_string()),
        other => other.into(),
    }
}

/// What a change did to a plan, before it is written.
struct Applied {
    events: Vec<Event>,
    archived: Vec<Event>,
    legacy_history: Vec<Event>,
    marks: Vec<(usize, Mark)>,
    cannot_tell: Vec<Untold>,
    skipped: Vec<Skipped>,
    requests: Vec<Request>,
}
/// Applies `change` to `scope`, or leaves it as it was.
#[implements("FR-075-AC-17", "FR-075-AC-27", "FR-075-AC-28")]
fn applied(
    scope: &mut ProgramScope,
    rules: &Rules,
    write: &Write<'_>,
    factory_events: &[crate::factory::event::Event],
    change: impl Fn(&mut Editor<'_>) -> Result<(), PlanError>,
) -> Result<Applied, PlanError> {
    let legacy_history = scope.plan.history.clone();
    let at = now_ms();
    let mut editor = Editor::new(scope.plan.clone(), rules, write.command, write.by, at)
        .for_program(write.program)
        .with_factory_events(factory_events);
    editor.defer_closes = true;
    change(&mut editor)?;
    super::delivery::settle(&scope.plan, &mut editor)?;
    if !editor.plan.handoffs.is_empty()
        && let Some(path) = super::handoff::Graph::new(&editor.plan, &editor.plan.handoffs, None, 0)
            .with_admissions(rules.of(Kind::Batch).ok(), rules.of(Kind::Change).ok())
            .cycle()
    {
        return Err(PlanError::refused(format!(
            "operation dependency cycle: {path}"
        )));
    }
    let events = editor.events().to_vec();
    let marks = editor.marks();
    let mut edited = scope.clone();
    edited.plan = editor.plan;
    edited.plan.history.clear();
    let archived = if write.events {
        let mut activity = super::analysis::archive_superseded(&mut edited.plan)?;
        if !scope.plan.handoffs.is_empty() || !edited.plan.handoffs.is_empty() || !edited.plan.delivery.is_empty() || factory_events.iter().any(|event| {
            matches!(&event.payload, crate::factory::event::Payload::PlanHandoffRecorded(_))
                || matches!(&event.payload, crate::factory::event::Payload::PlanActivityRecorded(p) if super::handoff::is_activity(&p.activity))
        }) {
            activity.extend(super::handoff::topology_events(&scope.plan, &edited.plan, write.by, write.program, at)?);
        }
        activity
    } else {
        Vec::new()
    };
    let capacity = storage(&edited)?;
    let size = capacity.bytes;
    let bound = if write.command == "batch analysis" {
        capacity.analysis_limit_bytes
    } else {
        capacity.plan_limit_bytes
    };
    if size > bound {
        return Err(PlanError::refused(format!(
            "the program document would be {size} bytes, over the {bound} a plan may fill"
        )));
    }
    *scope = edited;
    Ok(Applied {
        events,
        archived,
        legacy_history,
        marks,
        cannot_tell: editor.untold,
        skipped: editor.skipped,
        requests: editor.requests,
    })
}

/// The event part of a trusted full plan-show export. Recovery leaves the current plan intact.
#[derive(Deserialize)]
pub(super) struct HistoryCapture {
    pub(super) format: String,
    pub(super) program: String,
    pub(super) revision: u64,
    pub(super) full_plan: Option<bool>,
    pub(super) events: Vec<Event>,
}

#[derive(Serialize)]
pub(super) struct RestoredHistory {
    pub(super) revision: u64,
    pub(super) restored: usize,
}

#[implements("FR-075-AC-29", "FR-088-AC-20")]
pub(super) fn restore_history(
    store: &mut dyn ProgramStore,
    write: &Write<'_>,
    capture: &HistoryCapture,
    expected_events: usize,
) -> Result<RestoredHistory, PlanError> {
    let revision = write
        .revision
        .ok_or_else(|| PlanError::refused("pass --revision"))?;
    if capture.format != "plan-show/1"
        || capture.program != write.program
        || capture.revision >= revision
        || capture.events.is_empty()
        || capture.full_plan == Some(false)
        || capture.events.len() != expected_events
    {
        return Err(PlanError::refused(
            "expected an older full plan-show/1 capture of this program with the verified event count",
        ));
    }
    let current = program_registry::fetch(store, write.program)?;
    if current.revision() != revision {
        return Err(PlanError::new(
            PlanCode::StaleRevision,
            format!(
                "program {} is at revision {}, not {revision}; nothing was written",
                write.program,
                current.revision()
            ),
        ));
    }
    if !current.scope().plan.history.is_empty() {
        return Err(PlanError::refused("the program still has inline history"));
    }
    let program =
        ProgramId::new(write.program).map_err(|error| PlanError::refused(error.to_string()))?;
    let log = FactoryLog::new(store, &program)
        .read()
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    let events = super::events::recovery_candidates(
        write.program,
        revision + 1,
        &current.scope().plan,
        &capture.events,
        &super::events::activities(&log),
    )?;
    let restored = events.len();
    if restored == 0 {
        return Ok(RestoredHistory { revision, restored });
    }
    let mut batch = Some(EventBatch {
        events,
        read_len: Some(log.len()),
    });
    let written = write_at(store, write, revision, &mut |_, _, _| {
        batch
            .take()
            .ok_or_else(|| "history recovery was already prepared".to_owned())
    })?;
    Ok(RestoredHistory {
        revision: written.revision(),
        restored,
    })
}

/// One write at exactly `revision`.
#[implements("FR-075-AC-13")]
fn write_at(
    store: &mut dyn ProgramStore,
    write: &Write<'_>,
    revision: u64,
    edit: &mut impl FnMut(&mut dyn ProgramStore, &mut ProgramScope, u64) -> Result<EventBatch, String>,
) -> Result<ProgramDefinition, PlanError> {
    let stale = |current: u64| {
        PlanError::new(
            PlanCode::StaleRevision,
            format!(
                "program {} is at revision {current}, not {revision}; nothing was written",
                write.program
            ),
        )
    };
    let failed = |message: String| PlanError::new(PlanCode::Store, message);
    let current = program_registry::fetch(store, write.program)?;
    if current.revision() != revision {
        return Err(stale(current.revision()));
    }
    let mut scope = current.scope().clone();
    let events = edit(store, &mut scope, revision + 1).map_err(failed)?;
    program_registry::lifecycle::ordinary_edit(store, &current, &scope).map_err(failed)?;
    let body = scope.to_body().map_err(|error| failed(error.to_string()))?;
    match store.put_with_events(write.program, Some(revision), &body, write.by, &events) {
        Ok(record) => Ok(ProgramDefinition::new(record.revision, scope)),
        Err(StoreError::RevisionMismatch { current }) => Err(stale(current)),
        Err(error @ StoreError::EventTaken { .. }) => Err(failed(format!("FE_CONFLICT: {error}"))),
        Err(error) => Err(failed(error.to_string())),
    }
}

/// The plan of `program`, or the part that concerns `item`.
#[implements("FR-075-AC-16", "FR-081-AC-3")]
#[cfg(test)]
pub(super) fn show(
    program: &ProgramDefinition,
    item: Option<&str>,
) -> Result<ShowReport, PlanError> {
    show_with_history(program, item, &program.scope().plan.history)
}

pub(super) fn show_with_events(
    program: &ProgramDefinition,
    item: Option<&str>,
    factory_events: &[crate::factory::event::Event],
) -> Result<ShowReport, PlanError> {
    let activities = super::events::activities(factory_events);
    let history = if activities.is_empty() {
        &program.scope().plan.history
    } else {
        &activities
    };
    show_with_history(program, item, history)
}

fn show_with_history(
    program: &ProgramDefinition,
    item: Option<&str>,
    history: &[super::document::Event],
) -> Result<ShowReport, PlanError> {
    let mut plan = program.scope().plan.clone();
    plan.history.clear();
    let mut events = history.to_vec();
    super::analysis::join_archive_parts(&mut events);
    if let Some(item) = item {
        let item = id(item);
        plan.changes.retain(|change| change.ticket == item);
        plan.batches.retain(|batch| batch.name == item);
        plan.landing_groups.retain(|group| group.name == item);
        events.retain(|event| event.names(&item));
        // The records of the whole program are `plan delivery show`.
        plan.delivery = Default::default();
        if plan.is_empty() {
            return Err(PlanError::new(
                PlanCode::UnknownItem,
                format!("the plan has no item {item}"),
            ));
        }
    }
    let radius_not_recorded = plan
        .changes
        .iter()
        .filter(|change| change.radius.is_none() && !change.status.ended)
        .map(|change| Unrecorded {
            ticket: change.ticket.clone(),
            radius: NOT_RECORDED,
        })
        .collect();
    Ok(ShowReport {
        format: "plan-show/1",
        program: program.name().to_owned(),
        revision: program.revision(),
        full_plan: item.is_none(),
        storage: storage(program.scope())?,
        events,
        waves: if item.is_some() {
            Waves::default()
        } else {
            super::waves::waves_at(&plan, Some(now_ms()))
        },
        planning: super::analysis::report(
            &program.scope().plan,
            item,
            Err("lane log not read"),
            None,
            now_ms(),
        ),
        plan,
        radius_not_recorded,
    })
}

/// The blast radius of the change `ticket` and the ones recorded before it.
#[implements("FR-081-AC-2", "FR-081-AC-3")]
#[cfg(test)]
pub(super) fn radius(program: &ProgramDefinition, ticket: &str) -> Result<RadiusReport, PlanError> {
    radius_with_events(program, ticket, &[])
}

pub(super) fn radius_with_events(
    program: &ProgramDefinition,
    ticket: &str,
    events: &[crate::factory::event::Event],
) -> Result<RadiusReport, PlanError> {
    let ticket = id(ticket);
    let plan = &program.scope().plan;
    let change = plan.change(&ticket).ok_or_else(|| {
        PlanError::new(
            PlanCode::UnknownItem,
            format!("the plan has no change {ticket}"),
        )
    })?;
    let read = |text: &Option<String>| {
        text.as_deref()
            .and_then(|text| serde_json::from_str::<Radius>(text).ok())
    };
    let mut prior = None;
    let mut history = Vec::new();
    for event in events {
        if let crate::factory::event::Payload::PlanRadiusSet(radius) = &event.payload
            && radius.ticket.as_str() == ticket
        {
            let next = Some(radius.radius.clone());
            history.push(RadiusChange {
                at_ms: event
                    .event_time
                    .map_or_else(|| event.observed_time.millis(), |at| at.millis()),
                by: None,
                from: prior,
                to: next.clone(),
            });
            prior = next;
        }
    }
    if history.is_empty() {
        history = plan
            .history
            .iter()
            .filter(|event| event.item == ticket && event.command == RADIUS_SET)
            .map(|event| RadiusChange {
                at_ms: event.at_ms,
                by: Some(event.by.clone()),
                from: read(&event.from),
                to: read(&event.to),
            })
            .collect();
    }
    Ok(RadiusReport {
        format: "plan-radius/1",
        program: program.name().to_owned(),
        revision: program.revision(),
        note: change.radius.is_none().then_some(NOT_RECORDED),
        estimate_note: change
            .radius
            .as_ref()
            .is_some_and(|radius| radius.estimate.is_none())
            .then_some(NO_BASIS),
        radius: change.radius.clone(),
        ticket,
        history,
    })
}

fn print(report: &impl Serialize, text: &str, json: bool) {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(report).unwrap_or_default()
        );
    } else {
        println!("{text}");
    }
}

/// Runs the controller on a copy of the program's plan. When it makes no move the report is
/// returned and nothing is to be written, so a schedule that finds nothing due leaves the
/// program's revision alone.
#[implements("FR-076-AC-9")]
pub(super) fn idle_controller(
    program: &ProgramDefinition,
    rules: &Rules,
    write: &Write<'_>,
    factory_events: &[crate::factory::event::Event],
) -> Result<Option<Changed>, PlanError> {
    if let Some(revision) = write.revision
        && revision != program.revision()
    {
        return Err(PlanError::new(
            PlanCode::StaleRevision,
            format!(
                "{} is at revision {}, not {revision}",
                program.name(),
                program.revision()
            ),
        ));
    }
    let mut dry = Editor::new(
        program.scope().plan.clone(),
        rules,
        write.command,
        write.by,
        now_ms(),
    )
    .for_program(write.program)
    .with_factory_events(factory_events);
    dry.preview = true;
    let recording = rules
        .observations()
        .map(|source| (source, source.set_recording(false)));
    let checked = dry.controller();
    if let Some((source, previous)) = recording {
        source.set_recording(previous);
    }
    checked?;
    if !dry.events().is_empty() || dry.pending_test_request {
        return Ok(None);
    }
    Ok(Some(Changed {
        format: "plan-change/1",
        satisfaction: None,
        program: program.name().to_owned(),
        revision: program.revision(),
        events: Vec::new(),
        cannot_tell: dry.untold,
        skipped: dry.skipped,
        requests: dry.requests,
        deferred: None,
    }))
}

/// Runs the controller and records the run, with what it asked of Linear and what it deferred, in
/// the request ledger at `ledger`. A ledger that cannot be written does not stop the run.
#[implements("FR-031-AC-9", "FR-076-AC-30")]
pub(super) fn recorded_controller(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    rules: &Rules,
    write: &Write<'_>,
    events: &[crate::factory::event::Event],
    ledger: Option<&std::path::Path>,
) -> Result<Changed, PlanError> {
    let recorded = |result: Result<(), crate::Error>| {
        if let Err(error) = result {
            eprintln!("ix-board: this run's request record was not written: {error}");
        }
    };
    if let Some(path) = ledger {
        let caller = crate::quota::RequestCaller {
            program: Some(program.name().to_owned()),
            ..crate::quota::RequestCaller::from_process()
        };
        let limit = crate::request_runs::CONTROLLER_OBSERVATION_LIMIT;
        recorded(crate::request_runs::begin(path, &caller, limit));
    }
    let result = controller_transaction(store, program, rules, write, events);
    let deferred = rules.observations().and_then(|source| source.deferred());
    if let Some(path) = ledger {
        recorded(crate::request_runs::finish_with_github(
            path,
            deferred.as_deref(),
            crate::source::operation::github_requests(),
        ));
    }
    Ok(Changed {
        deferred,
        ..result?
    })
}

#[implements("FR-075-AC-33", "FR-076-AC-17")]
pub(super) fn controller_transaction(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    rules: &Rules,
    write: &Write<'_>,
    events: &[crate::factory::event::Event],
) -> Result<Changed, PlanError> {
    use super::controller::{CLOSE_AUTHORIZED, close_deadline};
    let advanced;
    let (program, revision) = if program.scope().lifecycle.is_some()
        && !program.scope().plan.is_empty()
        && program
            .scope()
            .originals
            .as_ref()
            .is_none_or(|index| index.terminal_count() < program.scope().plan.changes.len())
    {
        if write.revision.is_some_and(|r| r != program.revision()) {
            return Err(PlanError::refused("stale controller revision"));
        }
        advanced = match super::authority::change::review(store, program)
            .map_err(|hold| PlanError::refused(format!("M06 held: {hold:?}")))?
        {
            Some(next) => next,
            None => super::authority::governing::controller(store, program)
                .map_err(|hold| PlanError::refused(format!("M04 held: {hold:?}")))?,
        };
        (&advanced, Some(advanced.revision()))
    } else {
        (program, write.revision)
    };
    if let Some((revision, id)) =
        super::authority::satisfaction::controller(store, program, revision)?
    {
        return Ok(Changed {
            format: "plan-change/1",
            program: program.name().to_owned(),
            revision,
            satisfaction: Some(id),
            events: Vec::new(),
            cannot_tell: Vec::new(),
            skipped: Vec::new(),
            requests: Vec::new(),
            deferred: None,
        });
    }
    if program.scope().lifecycle.is_some() {
        return Ok(Changed {
            format: "plan-change/1",
            program: program.name().into(),
            revision: program.revision(),
            satisfaction: None,
            events: vec![],
            cannot_tell: vec![],
            skipped: vec![],
            requests: vec![],
            deferred: None,
        });
    }
    if let Some(report) = idle_controller(program, rules, write, events)? {
        return Ok(report);
    }
    let exact = Write {
        revision: Some(program.revision()),
        ..write.clone()
    };
    let mut report = write_plan_checked(
        store,
        rules,
        &exact,
        write.events.then_some(events.len()),
        |editor| editor.controller(),
    )?;
    let approvals: Vec<_> = report
        .events
        .iter()
        .filter(|event| event.source.as_deref() == Some(CLOSE_AUTHORIZED))
        .cloned()
        .collect();
    if approvals.is_empty() {
        return Ok(report);
    }
    let mut replies = Vec::new();
    for approval in approvals {
        let current = program_registry::fetch(store, write.program)?;
        let attempted =
            current.revision() == report.revision && now_ms() < close_deadline(&approval);
        let reply = if attempted {
            rules
                .observations()
                .ok_or_else(|| "no tracker was given".to_owned())
                .and_then(|source| {
                    source.close_ticket_before(&approval.item, close_deadline(&approval))
                })
        } else {
            Err("close authorization expired or the plan changed".into())
        };
        replies.push((approval, reply, attempted));
    }
    let reconcile = Write {
        revision: None,
        ..write.clone()
    };
    let completed = write_plan(store, rules, &reconcile, |editor| {
        for (approval, reply, attempted) in &replies {
            editor.reconcile_close_reply(approval, reply, *attempted)?;
        }
        Ok(())
    })?;
    report.revision = completed.revision;
    report.events.extend(completed.events);
    report.skipped.extend(completed.skipped);
    report.cannot_tell.extend(completed.cannot_tell);
    Ok(report)
}

#[implements("FR-075-AC-25", "FR-090-AC-5")]
pub(super) fn dispatch_evidence(
    program: &ProgramDefinition,
    events: &[crate::factory::event::Event],
) -> Result<crate::factory::view::Evidence, PlanError> {
    Ok(crate::factory::view::dispatch_evidence(
        &program.scope().plan,
        events,
        program.revision(),
    ))
}

#[implements("FR-075-AC-25")]
fn execute(command: &Command, json: bool) -> Result<(), PlanError> {
    if let Action::BuildState { request } = &command.action {
        let line = super::build_state::read(request).map_err(PlanError::refused)?;
        println!("{line}");
        return Ok(());
    }
    let mut store = program_registry::connect()?;
    let program = match &command.target.program {
        Some(name) => program_registry::fetch(&mut store, name)?,
        None => program_registry::select_configured(None)?,
    };
    if let Some((original, revision)) = apply_delivery_command(
        &mut store,
        &program,
        &command.action,
        command.target.revision,
    )? {
        print(
            &serde_json::json!({"original": original, "revision": revision}),
            original,
            json,
        );
        return Ok(());
    }
    if let Action::Handoff { action } = &command.action {
        let rules = Rules::load(&command.packs, Box::new(Fsl(command.packs.fsl.clone())))?;
        return action.run(&program, &mut store, &rules, command.target.revision, json);
    }
    if let Action::RestoreHistory {
        snapshot,
        expected_events,
    } = &command.action
    {
        let capture: HistoryCapture = serde_json::from_reader(
            std::fs::File::open(snapshot)
                .map_err(|error| PlanError::refused(format!("{}: {error}", snapshot.display())))?,
        )
        .map_err(|error| PlanError::refused(format!("{}: {error}", snapshot.display())))?;
        let by = program_registry::caller_address()
            .unwrap_or_else(|_| std::env::var("USER").unwrap_or_else(|_| "unknown".to_owned()));
        let write = Write {
            program: program.name(),
            command: "restore-history",
            by: &by,
            revision: command.target.revision,
            events: true,
        };
        let report = restore_history(&mut store, &write, &capture, *expected_events)?;
        print(
            &report,
            &format!(
                "revision {} retained {} recovered plan events",
                report.revision, report.restored
            ),
            json,
        );
        return Ok(());
    }
    let program_id = ProgramId::new(program.name())
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    let events = FactoryLog::new(&mut store, &program_id)
        .read()
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    if let Action::Show { item } = &command.action {
        let mut report = show_with_events(&program, item.as_deref(), &events)?;
        if !program.scope().plan.handoffs.is_empty() {
            let rules = Rules::load(&command.packs, Box::new(Fsl(command.packs.fsl.clone())))?;
            let lifecycle = rules.of(Kind::Change).ok().map(|kind| &kind.lifecycle);
            let plan = &program.scope().plan;
            report.waves.handoffs =
                super::handoff::Graph::new(plan, &plan.handoffs, lifecycle, now_ms())
                    .with_admissions(rules.of(Kind::Batch).ok(), rules.of(Kind::Change).ok())
                    .projection();
        }
        report.planning = super::analysis::live(
            &program,
            item.as_deref(),
            Ok(&events),
            item.is_none().then(|| super::unplanned::read(&program)),
        );
        print(&report, &render::show(&report), json);
        return Ok(());
    }
    if matches!(command.action, Action::Queue) {
        let status = super::observe::run_command(&["ix-build".to_owned(), "status".to_owned()]);
        let read = |request: &str| {
            status
                .as_ref()
                .map_err(Clone::clone)
                .and_then(|status| super::build_state::describe(status, request))
        };
        let report = queue(
            &program.scope().plan,
            program.name(),
            program.revision(),
            &read,
        );
        print(&report, &render::queue(&report), json);
        return Ok(());
    }
    if let Action::Radius {
        action: RadiusAction::Show { ticket },
    } = &command.action
    {
        let report = radius_with_events(&program, ticket, &events)?;
        print(&report, &render::radius(&report), json);
        return Ok(());
    }
    if let Action::Delivery {
        action: super::delivery::Command::Show { name },
    } = &command.action
    {
        let rules = Rules::load(&command.packs, Box::new(Fsl(command.packs.fsl.clone())))?;
        let plan = &program.scope().plan;
        let report = super::delivery::about(
            plan,
            rules.of(Kind::Change).ok(),
            Some(now_ms()),
            name.as_deref(),
        )?;
        print(&report, &super::delivery::text(&report), json);
        return Ok(());
    }
    let dispatch = if matches!(command.action, Action::Next { .. }) {
        dispatch_evidence(&program, &events)?
    } else {
        crate::factory::view::Evidence::default()
    };
    let rules = Rules::load(&command.packs, Box::new(Fsl(command.packs.fsl.clone())))?;
    let merged_within = match &command.action {
        Action::Controller { merged_within, .. } => *merged_within,
        _ => DEFAULT_MERGED_WITHIN_SECONDS,
    };
    let live = Live::new(
        program.name().to_owned(),
        program.repositories(),
        rules.of(Kind::Change).ok().map(|kind| kind.pack.clone()),
        program.scope().plan.clone(),
        i64::try_from(merged_within).unwrap_or(i64::MAX),
    )
    .with_factory_events(events.clone());
    let live = if matches!(command.action, Action::Controller { .. }) {
        live.for_controller()
    } else {
        live
    };
    let rules = rules.with_observations(Box::new(live));
    if let Action::Next { lane } = &command.action {
        let lane = match lane {
            Some(lane) => lane.clone(),
            None => program_registry::caller_address()
                .map_err(|reason| PlanError::refused(format!("pass --lane: {reason}")))?,
        };
        let report = NextReport {
            format: "plan-next/1",
            program: program.name().to_owned(),
            revision: program.revision(),
            next: next_with_factory_events(
                &program.scope().plan,
                &rules,
                &lane,
                &dispatch,
                &events,
            )?,
            lane,
        };
        print(&report, &render::next(&report), json);
        return Ok(());
    }
    let by = program_registry::caller_address()
        .unwrap_or_else(|_| std::env::var("USER").unwrap_or_else(|_| "unknown".to_owned()));
    let revision = if matches!(command.action, Action::ReconcileMany { .. }) {
        if command
            .target
            .revision
            .is_some_and(|requested| requested != program.revision())
        {
            return Err(PlanError::refused(format!(
                "reconcile-many was read at revision {}; pass the same --revision or omit it",
                program.revision()
            )));
        }
        Some(program.revision())
    } else {
        command.target.revision
    };
    let write = Write {
        program: program.name(),
        command: command.action.name(),
        by: &by,
        revision,
        events: true,
    };
    if let Action::Landing {
        action:
            LandingAction::Test {
                group,
                gate,
                pass_operation,
                fail_operation,
            },
    } = &command.action
    {
        let outcome = landing_test::run(&program.scope().plan, &rules, group, gate)?;
        let operation = if outcome.passed {
            pass_operation
        } else {
            fail_operation
        };
        let report = write_plan(&mut store, &rules, &write, |editor| {
            editor.record_test(
                group,
                &outcome.base,
                &outcome.state,
                operation,
                &outcome.detail,
            )
        })?;
        eprintln!(
            "landing test of {group}: {}; recorded {operation}",
            outcome.detail
        );
        print(&report, &render::changed(&report), json);
        return landing_test::exit(outcome.passed, group, operation);
    }
    if matches!(command.action, Action::Controller { .. }) {
        let ledger = crate::default_cache_path().ok();
        let report = recorded_controller(
            &mut store,
            &program,
            &rules,
            &write,
            &events,
            ledger.as_deref(),
        )?;
        print(&report, &render::changed(&report), json);
        return Ok(());
    }
    let report = write_plan(&mut store, &rules, &write, |editor| {
        command.action.apply(editor)
    })?;
    print(&report, &render::changed(&report), json);
    Ok(())
}

/// Runs a plan command and prints its result.
pub fn run(command: &Command, json: bool) -> ExitCode {
    let status = finish(
        execute(command, json),
        json,
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    );
    ExitCode::from(status)
}

/// The exit status of a command's result, and what an error prints: the JSON error on `out` with
/// `--json`, its text on `err`. A test that failed was recorded and its report printed, so it
/// exits 1 without a second JSON document.
#[implements("FR-076-AC-21")]
pub(super) fn finish(
    result: Result<(), PlanError>,
    json: bool,
    out: &mut dyn std::io::Write,
    err: &mut dyn std::io::Write,
) -> u8 {
    match result {
        Ok(()) => 0,
        Err(error) => {
            if json && error.code != PlanCode::TestFailed {
                let _ = writeln!(out, "{}", serde_json::to_string(&error).unwrap_or_default());
            }
            let _ = writeln!(err, "{error}");
            error.code.exit()
        }
    }
}

#[cfg(test)]
mod reconcile_many_tests {
    use ix_trace_rs::trace;

    use super::ReconcileEntry;

    #[test]
    #[trace("FR-076-AC-28")]
    fn reconcile_many_input_keeps_each_evidence_and_source_tuple() {
        let entries: Vec<ReconcileEntry> = serde_json::from_value(serde_json::json!([
            {
                "item": "EX-1",
                "operation": "land",
                "evidence": "merge event",
                "source": "github:pull/1"
            },
            {
                "item": "EX-2",
                "operation": "observe_land",
                "evidence": "merge event"
            }
        ]))
        .unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].source.as_deref(), Some("github:pull/1"));
        assert_eq!(entries[1].source, None);
    }
}

#[implements("FR-1688-AC-4", "FR-1689-AC-4", "FR-1690-AC-2", "FR-1692-AC-2")]
fn apply_delivery_command<'a>(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
    action: &'a Action,
    expected: Option<u64>,
) -> Result<Option<(&'a str, u64)>, PlanError> {
    if let Some((original, machines)) = owner_delivery_route(action) {
        let revision =
            super::authority::delivery::advance(store, program, expected, original, machines, None)
                .map_err(|reason| PlanError::refused(format!("delivery owner held: {reason:?}")))?;
        return Ok(Some((original, revision)));
    }
    if program.scope().lifecycle.is_some() && legacy_delivery_write(action, &program.scope().plan) {
        return Err(PlanError::refused(
            "delivery transition requires an authenticated original",
        ));
    }
    Ok(None)
}

#[implements("FR-1688-AC-4", "FR-1689-AC-4", "FR-1690-AC-2", "FR-1692-AC-2")]
fn owner_delivery_route(
    action: &Action,
) -> Option<(&str, &'static [super::authority::delivery::Machine])> {
    use super::authority::delivery::Machine;
    match action {
        Action::Batch {
            action: BatchAction::Apply { original },
        } => Some((original, &[Machine::Batch])),
        Action::Landing {
            action: LandingAction::Apply { original },
        } => Some((original, &[Machine::Landing])),
        Action::Merge { original } => Some((original, &[Machine::Merge, Machine::MergeClock])),
        Action::AssignmentRelease { original } => Some((original, &[Machine::Release])),
        Action::Controller {
            delivery_original: Some(original),
            ..
        } => Some((
            original,
            &[
                Machine::Batch,
                Machine::Landing,
                Machine::Merge,
                Machine::MergeClock,
                Machine::Closure,
                Machine::Release,
            ],
        )),
        _ => None,
    }
}

#[cfg(test)]
mod delivery_command_tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-1688-AC-4", "FR-1689-AC-4")]
    fn governed_controller_dispatches_the_authoritative_input_and_refuses_legacy_writes() {
        let (mut store, program, id) = super::super::authority::delivery::tests::command_fixture();
        let raw = Action::Eject {
            item: "T-2".into(),
            reason: "operator request".into(),
        };
        assert!(apply_delivery_command(&mut store, &program, &raw, None).is_err());
        let controller = Action::Controller {
            delivery_original: Some(id.clone()),
            merged_within: 1,
        };
        let actual =
            apply_delivery_command(&mut store, &program, &controller, Some(program.revision()))
                .unwrap();
        assert_eq!(actual, Some((id.as_str(), program.revision() + 1)));
        let current = program_registry::fetch(&mut store, program.name()).unwrap();
        let wrong = Action::Landing {
            action: LandingAction::Apply { original: id },
        };
        assert!(apply_delivery_command(&mut store, &current, &wrong, None).is_err());
    }
}

#[implements("FR-1688-AC-4", "FR-1689-AC-4")]
fn legacy_delivery_write(action: &Action, plan: &Plan) -> bool {
    match action {
        Action::Batch {
            action: BatchAction::Analysis(_) | BatchAction::Demand { .. },
        } => false,
        Action::Batch { .. }
        | Action::Landing { .. }
        | Action::Eject { .. }
        | Action::ReconcileMany { .. } => true,
        Action::Order { item, .. }
        | Action::Assign { item, .. }
        | Action::Move { item, .. }
        | Action::Reconcile { item, .. }
        | Action::Hold { item, .. }
        | Action::Release { item } => {
            plan.batches.iter().any(|batch| batch.name == *item)
                || plan.landing_groups.iter().any(|group| group.name == *item)
        }
        _ => false,
    }
}
