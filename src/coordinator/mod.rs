// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Scoped coordinator obligations and durable, bounded Claude Stop reminders (FR-054).

pub mod cli;
mod live;
mod store;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;

/// Guard schema version shared by the producer, cache and hook.
pub const SCHEMA_VERSION: u32 = 4;
const CACHE_MAX_AGE_MS: i64 = 120_000;
const MAX_GAP_MS: i64 = 600_000;
const IDLE_AFTER_MS: i64 = 600_000;
const COOLDOWN_MS: i64 = 900_000;
const REMINDER_LIMIT: u32 = 3;

/// One registered program as the guard uses it. The global coordinator store prevents
/// program-switch cooldown bypass.
#[derive(Clone, Debug)]
pub struct Program {
    /// Verified three-part lead address, from the program's `coordinator`.
    pub coordinator: String,
    /// The program document as read when the guard started.
    pub scope: Box<crate::program_review::ProgramScope>,
    /// The program's `enforce`; false by default: observing never blocks a turn or spends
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
}

/// One obligation with persisted notification and escalation state.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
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
    /// Independent activity evidence and the shared, non-consuming lead decision.
    #[serde(default)]
    pub signals: Option<crate::fleet::signals::Signals>,
    /// Normalized three-part address.
    pub lane: String,
    /// Shared fleet class spelling.
    pub class: crate::fleet::ClassKind,
    /// The ticket observed from the lane's branch or working directory, if known.
    pub observed: Option<String>,
    /// The lane's reserved tickets (its scope's ticket references), or absent when unreadable.
    pub assignments: Option<Vec<String>>,
    /// Source failure prevents this lane from authorizing an idle push.
    pub unavailable: Option<String>,
    /// Shared native session/turn-close identity; changes restart continuous idle sampling.
    pub idle_epoch: Option<String>,
    /// Fresh authoritative lower bound covering native and owned-work inactivity.
    pub idle_proven_since_ms: Option<i64>,
    /// The operator pause in force; a paused lane is parked and gets no finding or fault.
    pub pause: Option<relay_work_wire::LanePauseRecord>,
    /// The lane scope held in the relay (FR-055).
    pub scope: Option<crate::work_scope::Scope>,
    /// The observed ticket is outside the lane scope, naming both.
    pub out_of_scope: Option<String>,
}

/// Current scope inventory. Unavailable fields are never interpreted as empty.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Inventory {
    /// Snapshot read start, rather than cache access time.
    pub observed_ms: i64,
    /// Ready tickets with no live ownership.
    pub ready: Vec<String>,
    /// Every in-scope open ticket with native state for operator inspection.
    pub open_tickets: BTreeMap<String, String>,
    /// Every ticket positively resolved inside the configured project scope.
    pub member_tickets: BTreeSet<String>,
    /// Membership and lifecycle came from a fresh workspace, whatever else is missing. Decides
    /// within one refresh and is not stored.
    #[serde(default, skip_serializing)]
    pub membership_read: bool,
    /// Started duties and authorized coding starts, including those already owned.
    #[serde(default)]
    pub actionable_tickets: BTreeSet<String>,
    /// Explicit native terminal states; absence never proves completion.
    pub terminal_tickets: BTreeMap<String, crate::WorkflowStateType>,
    /// Whether scope, blocker references, PRs, branches and assignments were all readable.
    pub evidence_complete: bool,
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
    /// The program's assignment mode, which decides how idle lanes are staffed.
    pub assignment: crate::program_review::AssignmentMode,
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
    pub evidence_complete: bool,
    /// The program's assignment mode the findings were judged under.
    pub assignment: crate::program_review::AssignmentMode,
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

    /// Completion is independent of the reminder budget and of a lane's activity class.
    #[implements("FR-054-AC-25")]
    fn completion_hold(&self, now: i64) -> Option<String> {
        if self.result == ResultKind::Unknown
            || !self.evidence_complete
            || !self.inventory.evidence_complete
            || !(0..=CACHE_MAX_AGE_MS).contains(&now.saturating_sub(self.inventory.observed_ms))
        {
            let detail = self
                .inventory
                .unavailable
                .first()
                .map_or("", String::as_str);
            return Some(format!(
                "Coordinator completion is unverified. {detail} Resolve the source or wait for its recorded reevaluation. Do not push work using unknown evidence."
            ));
        }
        let mut open = BTreeMap::<String, BTreeSet<String>>::new();
        for lane in &self.lanes {
            let recorded_pause = lane.pause.as_ref().is_some_and(|pause| {
                pause.at_ms <= now
                    && pause.until_ms.is_none_or(|until| now < until)
                    && pause
                        .reason
                        .as_deref()
                        .is_some_and(|reason| !reason.trim().is_empty())
            });
            let recorded_dependency = lane.unavailable.is_none()
                && lane
                    .signals
                    .as_ref()
                    .and_then(|signals| signals.continuation.as_ref())
                    .is_some_and(|signal| {
                        signal.native_complete
                            && signal.status == "BLOCKED"
                            && signal.gaps.is_empty()
                    });
            if recorded_pause {
                continue;
            }
            if lane.pause.is_some() {
                return Some(format!(
                    "Verify the current pause for {}. Its blocker record is expired or incomplete.",
                    lane.lane
                ));
            }
            if recorded_dependency {
                continue;
            }
            let Some(tickets) = &lane.assignments else {
                return Some(format!(
                    "Verify assigned work for {}. The lane's assignment is unavailable.",
                    lane.lane
                ));
            };
            for ticket in tickets {
                let ticket = ticket.to_ascii_uppercase();
                if !self.inventory.member_tickets.contains(&ticket)
                    || !self
                        .inventory
                        .terminal_tickets
                        .get(&ticket)
                        .is_some_and(|state| {
                            matches!(
                                state,
                                crate::WorkflowStateType::Completed
                                    | crate::WorkflowStateType::Canceled
                                    | crate::WorkflowStateType::Duplicate
                            )
                        })
                {
                    open.entry(ticket).or_default().insert(lane.lane.clone());
                }
            }
        }
        if !open.is_empty() {
            return Some(format!(
                "Assigned work remains open: {}. Continue the next verified action or wait for owned work. Record a real blocker before stopping.",
                open.into_iter()
                    .take(8)
                    .map(|(ticket, lanes)| format!(
                        "{ticket} on {}",
                        lanes.into_iter().collect::<Vec<_>>().join(", ")
                    ))
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        }
        (self.result == ResultKind::ActionRequired).then(|| {
            "Coordinator obligations remain open. Check the current findings and handle each eligible action. Keep recorded escalations visible.".into()
        })
    }
}

#[implements("FR-054-AC-1", "FR-054-AC-7", "FR-054-AC-19")]
pub(crate) fn load(program: &str) -> Result<(Config, String, Program), GuardError> {
    load_within(program, std::time::Duration::from_secs(10))
}

/// [`load`] with `timeout` bounding the relay connection and each program read, so a Stop hook
/// stays inside its `--timeout`.
#[implements("FR-054-AC-7", "FR-054-AC-19")]
pub(crate) fn load_within(
    program: &str,
    timeout: std::time::Duration,
) -> Result<(Config, String, Program), GuardError> {
    let file =
        crate::settings_value().map_err(|error| GuardError::Configuration(error.to_string()))?;
    let programs = crate::program_registry::Programs::load_within(timeout)
        .map_err(|error| GuardError::Source(error.to_string()))?;
    load_from(file.as_ref(), &programs, program)
}

/// Resolves the guard settings for `program` from a parsed configuration file: `[coordinator]`
/// holds only `state_path`; the program comes from its relay program document.
#[implements("FR-054-AC-1", "FR-054-AC-7", "FR-054-AC-19")]
pub(crate) fn load_from(
    file: Option<&toml::Value>,
    programs: &crate::program_registry::Programs,
    program: &str,
) -> Result<(Config, String, Program), GuardError> {
    let configuration = |error: String| GuardError::Configuration(error);
    crate::program_registry::refuse_program_tables(file).map_err(configuration)?;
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
    let definition = crate::program_registry::resolve(programs, program)
        .map_err(|error| configuration(error.to_string()))?;
    let coordinator = definition
        .coordinator("the coordinator guard")
        .map_err(|error| configuration(error.to_string()))?
        .to_lowercase();
    let entry = Program {
        coordinator,
        scope: Box::new(definition.scope().clone()),
        enforce: definition.enforce(),
    };
    Ok((config, definition.name().to_lowercase(), entry))
}

pub(crate) fn digest(value: &impl Serialize) -> Result<String, GuardError> {
    let bytes = serde_json::to_vec(value).map_err(|error| GuardError::State(error.to_string()))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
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
pub(crate) mod tests;
