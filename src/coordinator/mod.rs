// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Scoped coordinator obligations and durable, bounded Claude Stop reminders (FR-054).

mod adoption;
pub mod cli;
mod live;
mod roster;
mod store;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Guard schema version shared by the producer, cache and hook.
pub const SCHEMA_VERSION: u32 = 1;
const CACHE_MAX_AGE_MS: i64 = 120_000;
const MAX_GAP_MS: i64 = 600_000;
const IDLE_AFTER_MS: i64 = 600_000;
const COOLDOWN_MS: i64 = 900_000;
const REMINDER_LIMIT: u32 = 3;

/// One registered program as the guard uses it. The global coordinator store prevents
/// program-switch cooldown bypass.
#[derive(Clone, Debug)]
pub struct Program {
    /// Verified three-part lead address, from the scope file's `coordinator`.
    pub coordinator: String,
    /// The program's scope file, from `[programs.<P>].scope`.
    pub scope: PathBuf,
    /// From `[programs.<P>].enforce`; false by default: observing never blocks a turn or spends
    /// a reminder budget.
    pub enforce: bool,
}

/// The `[coordinator]` table: only the guard's own state path.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    pub state_path: PathBuf,
}

/// Stable guard error categories; hook errors are diagnostic and always allow stopping.
#[derive(Debug, Error)]
pub enum GuardError {
    /// Missing, ambiguous or invalid configuration.
    #[error("coordinator configuration: {0}")]
    Configuration(String),
    /// An unavailable external source.
    #[error("coordinator source: {0}")]
    Source(String),
    /// Durable state cannot be trusted or updated.
    #[error("coordinator state: {0}")]
    State(String),
    /// A malformed or excessive hook input.
    #[error("coordinator hook input: {0}")]
    Input(String),
}

/// Overall disposition, separate from reminder eligibility.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResultKind {
    /// No overdue coordinator obligation.
    Clear,
    /// One or more named obligations are overdue, including suppressed/escalated ones.
    ActionRequired,
    /// All scoped workers have named active work or waits.
    Waiting,
    /// Complete scoped inventory found no unowned ready work.
    NoReadyWork,
    /// A required source or configuration is unavailable.
    Unknown,
}

/// Stable cause identity, independent of volatile human diagnostics.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConditionKind {
    /// An assigned ticket is not being acted on.
    AssignedIdle,
    /// An idle lane can take unowned ready work.
    NeedsAssignment,
    /// Required scoped facts are unavailable.
    SourceFault,
    /// A previously sent order has expired without verified uptake.
    StaleOrder,
}

/// One obligation with persisted notification and escalation state.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    /// Permits only current-owner/status inspection, never work resumption or reassignment.
    #[serde(default)]
    pub verification_only: bool,
    /// Opaque stable condition identity.
    pub id: String,
    /// Relay address, or source name for a program-level fault.
    pub lane: String,
    /// The actionable cause.
    pub kind: ConditionKind,
    /// Assigned ticket; empty staffing is deliberately ticket-independent.
    pub ticket: Option<String>,
    /// Human-readable evidence and next action, never used as identity.
    pub action: String,
    /// Beginning of the current uninterrupted idle observation run.
    pub idle_since_ms: Option<i64>,
    /// Number of durable reminder claims, preserved through unknown evidence.
    pub reminders: u32,
    /// Next possible reminder time; absent when no reminder was claimed.
    pub next_prompt_ms: Option<i64>,
    /// Persistent open escalation after the reminder budget is spent.
    pub escalated: bool,
    /// Current observation permits a reminder, independently of notification throttling.
    pub eligible: bool,
    /// Explicit reason the finding cannot currently prompt.
    pub suppressed: Option<String>,
}

/// A verified collector-side binding used locally by the hook.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    /// Native harness session, never derived from a nearby pane.
    pub session_id: String,
    /// Pane the watcher verified for that session.
    pub pane: String,
    /// Last Herdr verification time.
    pub verified_at_ms: i64,
}

/// Compact current lane observation from the one shared fleet classifier.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LaneObservation {
    /// Normalized three-part address.
    pub lane: String,
    /// Shared fleet class spelling.
    pub class: crate::fleet::ClassKind,
    /// Derived focus, if known.
    pub focus: Option<String>,
    /// Complete FR-072 assignment list, or absent when unreadable.
    pub assignments: Option<Vec<String>>,
    /// Source failure prevents this lane from authorizing an idle push.
    pub unavailable: Option<String>,
    /// Receipt evidence says an order expired without verified uptake.
    pub stale_order: bool,
    /// Shared native session/turn-close identity; changes restart continuous idle sampling.
    pub idle_epoch: Option<String>,
    /// Fresh authoritative lower bound covering native and owned-work inactivity.
    #[serde(default)]
    pub idle_proven_since_ms: Option<i64>,
    /// Typed relay order coverage and unresolved ownership; old caches lack proof.
    #[serde(default)]
    pub order_ownership: OrderOwnership,
    /// Exact nonterminal expected tickets from complete typed order evidence.
    #[serde(default)]
    pub pending_order_tickets: BTreeSet<String>,
    /// Unconfirmed orders settled by later evidence from the current session, one line each.
    #[serde(default)]
    pub settled_orders: Vec<String>,
    /// The operator pause in force; a paused lane is parked and gets no finding or fault.
    pub pause: Option<relay_work_wire::LanePauseRecord>,
    /// The target of the relay lane focus record set by the lane's current session.
    pub lane_focus: Option<relay_work_wire::FocusTarget>,
    /// How the lane focus compares with the lane's assigned ticket, when they differ.
    pub focus_check: Option<String>,
}

/// Whether complete relay order evidence permits treating this lane as unassigned.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderOwnership {
    /// Retained typed coverage and dispositions leave no unresolved order.
    Clear,
    /// A known expected ticket remains reserved by an unresolved order.
    Pending,
    /// Coverage or the expected-ticket association is unavailable.
    #[default]
    Unknown,
}

/// Current scope inventory. Unavailable fields are never interpreted as empty.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    /// Immutable epoch of the currently revalidated explicit ownership roster.
    #[serde(default)]
    pub ownership_baseline_epoch_ms: Option<i64>,
    /// Exact immutable proof currently backing this observation; checked again under the claim lock.
    #[serde(default)]
    pub ownership_baseline_proof_hash: Option<String>,
    /// Earlier ownership uncertainty retained for inspection after explicit current-roster adoption.
    #[serde(default)]
    pub historical_ownership_gaps: Vec<String>,
    /// Snapshot read start, rather than cache access time.
    pub observed_ms: i64,
    /// Ready tickets with no live ownership.
    pub ready: Vec<String>,
    /// Every in-scope open ticket with native state for operator inspection.
    pub open_tickets: BTreeMap<String, String>,
    /// Every ticket positively resolved inside the configured project scope.
    pub member_tickets: BTreeSet<String>,
    /// Explicit native terminal states; absence never proves completion.
    pub terminal_tickets: BTreeMap<String, crate::WorkflowStateType>,
    /// Whether scope, blocker references, PRs, branches and assignments were all readable.
    pub complete: bool,
    /// Bounded named reasons completeness could not be established.
    pub unavailable: Vec<String>,
}

/// Collector output before durable idle continuity is applied.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    /// Local UTC time of collection, checked against relay time.
    pub observed_ms: i64,
    /// Report revision of the scope (guard revision and membership); not a reminder identity
    /// component.
    pub scope_revision: String,
    /// Verified coordinator binding, unique across live registrations.
    pub binding: Option<Binding>,
    /// Exact explicit program lanes.
    pub lanes: Vec<LaneObservation>,
    /// Scoped complete readiness and ownership inventory.
    pub inventory: Inventory,
    /// Scoped source faults, keyed by stable producer identity.
    pub faults: BTreeMap<String, String>,
}

/// Versioned report cached atomically by check and read without remote calls by hook.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    /// Supported wire and cache schema.
    pub schema_version: u32,
    /// Collection attempt token; the hook rejects a report superseded by a newer refresh.
    pub generation: Option<String>,
    /// Configured program name, normalized for identity.
    pub program: String,
    /// Normalized configured lead address.
    pub coordinator: String,
    /// Report revision of the scope, used to invalidate a cached report when the guard revision or
    /// the membership changes.
    pub scope_revision: String,
    /// UTC time the collection completed.
    pub observed_ms: i64,
    /// Required source coverage, independent from positive findings.
    pub complete: bool,
    /// Overall current disposition.
    pub result: ResultKind,
    /// Binding used by the hook, absent rather than guessed.
    pub binding: Option<Binding>,
    /// Current lane facts.
    pub lanes: Vec<LaneObservation>,
    /// Current readiness and source evidence.
    pub inventory: Inventory,
    /// Current obligations, including escalations after prompt exhaustion.
    pub findings: Vec<Finding>,
    /// Lanes under an operator pause: no finding, no fault, outside completeness and WAITING.
    pub parked: Vec<relay_work_wire::LanePauseRecord>,
}

impl Report {
    /// Settled dispositions exit zero; actionable or unknown reports exit one.
    #[implements("FR-054-AC-1")]
    pub fn exit_code(&self) -> u8 {
        match self.result {
            ResultKind::Clear | ResultKind::Waiting | ResultKind::NoReadyWork => 0,
            ResultKind::ActionRequired | ResultKind::Unknown => 1,
        }
    }
}

#[implements("FR-054-AC-1", "FR-054-AC-7", "FR-054-AC-19")]
pub(crate) fn load(program: &str) -> Result<(Config, String, Program), GuardError> {
    let file =
        crate::settings_value().map_err(|error| GuardError::Configuration(error.to_string()))?;
    load_from(file.as_ref(), program)
}

/// Resolves the guard settings for `program` from a parsed configuration file: `[coordinator]`
/// holds only `state_path`; the program comes from the registry and its scope file.
#[implements("FR-054-AC-1", "FR-054-AC-7", "FR-054-AC-19")]
pub(crate) fn load_from(
    file: Option<&toml::Value>,
    program: &str,
) -> Result<(Config, String, Program), GuardError> {
    let configuration = |error: String| GuardError::Configuration(error);
    crate::program_registry::refuse_retired_coordinator_programs(file)
        .map_err(|error| configuration(error.to_string()))?;
    let section = file
        .and_then(|file| file.get("coordinator"))
        .ok_or_else(|| configuration("missing [coordinator] table".into()))?;
    let config: Config = section
        .clone()
        .try_into()
        .map_err(|error: toml::de::Error| configuration(error.to_string()))?;
    if !config.state_path.is_absolute() {
        return Err(configuration(
            "coordinator.state_path must be absolute".into(),
        ));
    }
    let definition = crate::program_registry::resolve(file, program)
        .map_err(|error| configuration(error.to_string()))?;
    let coordinator = definition
        .coordinator("the coordinator guard")
        .map_err(|error| configuration(error.to_string()))?
        .to_lowercase();
    let entry = Program {
        coordinator,
        scope: definition.scope_path().to_owned(),
        enforce: definition.enforce(),
    };
    Ok((config, definition.name().to_lowercase(), entry))
}

pub(crate) fn digest(value: &impl Serialize) -> Result<String, GuardError> {
    let bytes = serde_json::to_vec(value).map_err(|error| GuardError::State(error.to_string()))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

/// The report revision of the scope file at `path`: a cached report and its idle runs are valid
/// only while the guard revision and the program membership are unchanged.
#[implements("FR-054-AC-20")]
pub(crate) fn report_revision(path: &Path) -> Result<String, GuardError> {
    let scope = crate::program_review::ProgramScope::load(path)
        .map_err(|error| GuardError::Configuration(error.to_string()))?;
    Ok(scope.report_revision())
}

/// Local UTC milliseconds; time reversal never matures an idle run.
pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

#[cfg(test)]
mod tests;
