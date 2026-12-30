// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `fleet assign`: send a lane its tickets and store its lane scope (FR-035, FR-055) in one
//! relay-core `assign` call, record the assignment in the fleet ledger (FR-039) and exit; it
//! never waits for the lane to take the work up.
//!
//! The command talks to the relay through [`AssignBus`], implemented for [`Relay`].

use super::observed::ObservedEvent;
use crate::model::{Issue, IssueBatch, WorkflowStateType};
use crate::work_scope::{Scope, ScopeRef, ScopeRefKind};
use ix_trace_rs::implements;
use relay_core::assignment::lane_address;
use relay_core::fleet::{FleetLane, fleet_registry};
use relay_core::receipts::{RECEIPT_PAGE_CAP, ReceiptEvent, ReceiptRequest};
use relay_core::scope::MAX_SCOPE_TICKET_BYTES;
use relay_core::{
    ACTIVITY_MAX_EVENTS, Address, AgentName, MachineName, Message, Relay, Target, text,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use thiserror::Error as ThisError;

pub mod block;

/// Who is assigning: the calling session's lane when it is one, and the name recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssignCaller {
    /// Recorded as the scope's `set_by`.
    pub name: String,
    /// The lane of the calling session, when it is one: a lane never assigns to itself.
    pub lane: Option<Address>,
}

impl AssignCaller {
    /// The caller on `machine`, named by its lane when it has one.
    #[must_use]
    pub fn new(machine: &MachineName, lane: Option<Address>) -> Self {
        Self {
            name: lane
                .as_ref()
                .map_or_else(|| format!("orchestrator@{machine}"), ToString::to_string),
            lane,
        }
    }
}

/// Why the relay did not return a commit time for an assignment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SendFailure {
    message: String,
    refused: bool,
}

impl SendFailure {
    /// The relay refused the assignment and committed nothing.
    #[must_use]
    pub fn refused(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            refused: true,
        }
    }

    /// Whether the relay refused it, so that nothing was committed.
    #[must_use]
    pub fn is_refused(&self) -> bool {
        self.refused
    }
}

impl From<String> for SendFailure {
    /// A failure whose outcome is unknown.
    fn from(message: String) -> Self {
        Self {
            message,
            refused: false,
        }
    }
}

impl From<&str> for SendFailure {
    fn from(message: &str) -> Self {
        Self::from(message.to_owned())
    }
}

impl std::fmt::Display for SendFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<SendFailure> for AssignError {
    fn from(failure: SendFailure) -> Self {
        if failure.refused {
            Self::NotCommitted(failure.message)
        } else {
            Self::Send(failure.message)
        }
    }
}

/// A refusal or failure of `fleet assign`. Nothing was sent and the relay list is unchanged.
#[derive(Debug, ThisError)]
pub enum AssignError {
    /// No ticket was named, or one was named twice.
    #[error("assign needs at least one ticket and names each once: {0}")]
    Tickets(String),
    /// The ticket could not be read from the cache.
    #[error("ticket {0} is unreadable: not in the Linear cache read")]
    Unreadable(String),
    /// The ticket is finished.
    #[error("ticket {ticket} is {state} and cannot be assigned")]
    Closed {
        /// The ticket.
        ticket: String,
        /// Its state.
        state: String,
    },
    /// The caller is not the orchestrator of the program whose roster lists the lane.
    #[error("not_orchestrator: {0}")]
    NotOrchestrator(String),
    /// The caller is the target lane.
    #[error("own_lane: a lane does not write its own assignment list")]
    OwnLane,
    /// The lane is not a `server:workspace:tab` address.
    #[error("invalid_lane: expected server:workspace:tab, got {0}")]
    InvalidLane(String),
    /// The lane is in no registry.
    #[error("unknown_lane: {0} is not in the fleet registry")]
    UnknownLane(String),
    /// The lane's host lease has expired.
    #[error("host_registry_stale: the registry lease of the host of {0} has expired")]
    HostRegistryStale(String),
    /// The lane has no unique registered session to send to.
    #[error("no_recipient: {0}")]
    NoRecipient(String),
    /// Another lane already holds the ticket.
    #[error("{}", assigned_elsewhere(ticket, lane, *off_roster))]
    AssignedElsewhere {
        /// The ticket.
        ticket: String,
        /// The lane holding it.
        lane: String,
        /// The holder is on no program roster, so only `scope clear --lane` frees the ticket.
        off_roster: bool,
    },
    /// The assignment text is over the relay's message bound or holds an unsafe character.
    #[error("assignment text refused: {0}")]
    Text(String),
    /// A ticket id or the sender name was refused.
    #[error("assignment refused: {0}")]
    Refused(String),
    /// A relay read failed before the send.
    #[error("relay: {0}")]
    Relay(String),
    /// A Block label could not be added; the labels added before are taken off again.
    #[error("block labels: {0}")]
    Labels(String),
    /// The relay refused the assignment, as a lane revision conflict or a pause; nothing was
    /// committed.
    #[error("assignment refused by the relay: {0}")]
    NotCommitted(String),
    /// The transaction result was lost or the relay failed: whether it committed is unknown.
    #[error("assignment failed: {0}")]
    Send(String),
    /// The ledger path could not be resolved.
    #[error("ledger: {0}")]
    Ledger(String),
}

impl AssignError {
    /// Whether the failure is operational (the relay, the send or the ledger) and not a refusal
    /// of the request.
    #[must_use]
    pub fn operational(&self) -> bool {
        matches!(
            self,
            Self::Relay(_)
                | Self::Send(_)
                | Self::NotCommitted(_)
                | Self::Ledger(_)
                | Self::Labels(_)
        )
    }
}

/// A failure the command reports instead of dropping.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AssignDefect {
    /// `ledger_unwritable`.
    pub kind: String,
    /// The cause.
    pub detail: String,
}

/// The assignment as reported, and the shape of an `assignment_history` row (FR-039).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AssignReport {
    /// Role authorized to send this assignment.
    pub sender_role: String,
    /// Relay identity that sent this assignment.
    pub sender_addr: String,
    /// The lane address as the registry spells it.
    pub lane: String,
    /// The assigned ticket ids in order.
    pub tickets: Vec<String>,
    /// The lane scope written.
    pub scope: Scope,
    /// Relay time of the send, Unix milliseconds.
    pub sent_at_ms: i64,
    /// Relay time the stored scope was set, Unix milliseconds.
    pub scope_set_at_ms: i64,
    /// Relay claim fingerprint for ledger replay. No queue identity or body is logged.
    #[serde(skip)]
    pub delivery_claim: [u8; 32],
    /// The list the lane held before this assignment.
    pub previous_tickets: Vec<String>,
    /// Failures that did not stop the command but make its result incomplete.
    pub defects: Vec<AssignDefect>,
    /// The Block assigned, `block/<slug>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block: Option<String>,
    /// A Block run that found its own committed scope held and sent nothing.
    pub resumed: bool,
    /// Tickets this run put the Block label on.
    pub labels_added: Vec<String>,
}

impl AssignReport {
    /// Whether the tickets were sent, the list stored and the assignment recorded.
    #[must_use]
    #[implements("FR-035-AC-5", "FR-035-AC-14")]
    pub fn succeeded(&self) -> bool {
        self.defects.is_empty()
    }
}

/// The fleet ledger's `assignment_history` write: one row per sent assignment.
pub trait AssignLedger {
    /// Records the assignment.
    ///
    /// # Errors
    ///
    /// The ledger could not take the row.
    fn record(&mut self, row: &AssignReport) -> Result<(), String>;
    /// Whether the lane already has a row assigned at `assigned_at_ms`, so a resumed Block
    /// run writes no second one.
    ///
    /// # Errors
    ///
    /// The ledger could not be read.
    fn recorded(&mut self, lane: &str, assigned_at_ms: i64) -> Result<bool, String>;
}

/// A ledger that keeps nothing, for callers that only want the report.
pub struct NoLedger;

impl AssignLedger for NoLedger {
    fn record(&mut self, _row: &AssignReport) -> Result<(), String> {
        Ok(())
    }
    fn recorded(&mut self, _lane: &str, _assigned_at_ms: i64) -> Result<bool, String> {
        Ok(false)
    }
}

/// What the registry holds, read at one relay time.
#[derive(Clone, Debug)]
pub struct RegistryView {
    /// Relay server time, Unix milliseconds.
    pub now_ms: i64,
    /// The fleet registry.
    pub lanes: Vec<FleetLane>,
    /// Registered sessions with a verified lane address: queue name and address.
    pub registrations: Vec<(AgentName, String)>,
}

/// The relay operations `fleet assign`, the action-send record and the scope reader use.
pub trait AssignBus {
    /// The registry and the relay clock.
    ///
    /// # Errors
    ///
    /// The relay could not be read.
    fn registry(&mut self) -> Result<RegistryView, String>;
    /// Every lane scope, keyed by lower-case lane address.
    ///
    /// # Errors
    ///
    /// The relay could not be read.
    fn lane_scopes(&mut self) -> Result<BTreeMap<String, Scope>, String>;
    /// Transport receipts observed at or after `since_ms`, with named coverage limitations.
    ///
    /// # Errors
    ///
    /// The receipts could not be read.
    fn receipt_history(
        &mut self,
        since_ms: i64,
    ) -> Result<(Vec<ReceiptEvent>, Vec<String>), String>;
    /// The hook events of one lane.
    ///
    /// # Errors
    ///
    /// The activity stream could not be read.
    fn lane_events(&mut self, lane: &str) -> Result<Vec<ObservedEvent>, String>;

    /// Hook events for several lanes from one source read when available.
    ///
    /// # Errors
    ///
    /// The activity stream could not be read.
    fn lane_events_for(
        &mut self,
        lanes: &[String],
    ) -> Result<BTreeMap<String, Vec<ObservedEvent>>, String> {
        lanes
            .iter()
            .map(|lane| Ok((lane.to_lowercase(), self.lane_events(lane)?)))
            .collect()
    }
}

impl AssignBus for Relay {
    fn registry(&mut self) -> Result<RegistryView, String> {
        let lists = self.lane_lists().map_err(|e| e.to_string())?;
        let agents = self.agents().map_err(|e| e.to_string())?;
        let registrations: Vec<(AgentName, String)> = agents
            .registrations
            .iter()
            .filter_map(|r| {
                r.verified_place()
                    .map(|p| (r.name.clone(), p.address(&r.machine).to_string()))
            })
            .collect();
        let addresses: Vec<String> = registrations.iter().map(|r| r.1.clone()).collect();
        Ok(RegistryView {
            now_ms: lists.now_ms,
            lanes: fleet_registry(&lists.lists, &addresses, lists.now_ms),
            registrations,
        })
    }

    fn lane_scopes(&mut self) -> Result<BTreeMap<String, Scope>, String> {
        super::lane_scope::read_all(self)
    }

    #[implements("FR-039-AC-13")]
    fn receipt_history(
        &mut self,
        since_ms: i64,
    ) -> Result<(Vec<ReceiptEvent>, Vec<String>), String> {
        let now_ms = self.lane_lists().map_err(|e| e.to_string())?.now_ms;
        super::live::collect_receipts(|after| {
            self.receipt_export(&ReceiptRequest {
                since_ms,
                until_ms: now_ms,
                now_ms,
                page_size: RECEIPT_PAGE_CAP,
                after,
            })
            .map_err(|e| super::SourceError(format!("relay receipts: {e}")))
        })
        .map_err(|e| e.to_string())
    }

    #[implements("FR-053-AC-1")]
    fn lane_events(&mut self, lane: &str) -> Result<Vec<ObservedEvent>, String> {
        let stream = self
            .activity_events(ACTIVITY_MAX_EVENTS)
            .map_err(|e| e.to_string())?;
        let (events, violations) = parse_lane_events(&stream, lane);
        for violation in violations {
            eprintln!("fleet activity violation: {violation}");
        }
        Ok(events)
    }

    #[implements("FR-053-AC-1", "FR-053-AC-10")]
    fn lane_events_for(
        &mut self,
        lanes: &[String],
    ) -> Result<BTreeMap<String, Vec<ObservedEvent>>, String> {
        let wanted = lanes
            .iter()
            .map(|lane| lane.to_lowercase())
            .collect::<std::collections::BTreeSet<_>>();
        let mut events = wanted
            .iter()
            .map(|lane| (lane.clone(), Vec::new()))
            .collect::<BTreeMap<_, _>>();
        let stream = self
            .activity_events(ACTIVITY_MAX_EVENTS)
            .map_err(|error| error.to_string())?;
        for lane in lanes {
            let (rows, violations) = parse_lane_events(&stream, lane);
            events.insert(lane.to_lowercase(), rows);
            for violation in violations {
                eprintln!("fleet activity violation: {violation}");
            }
        }
        Ok(events)
    }
}

#[implements("FR-053-AC-1", "FR-053-AC-10")]
pub(crate) fn parse_observed_event(
    line: &str,
    position: usize,
) -> Result<Option<(String, ObservedEvent)>, crate::fleet::contract::Violation> {
    super::contract::relay::observed_event(line, position)
}

#[implements("FR-053-AC-10")]
fn parse_lane_events(lines: &[String], lane: &str) -> (Vec<ObservedEvent>, Vec<String>) {
    let mut events = Vec::new();
    let mut violations = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        match parse_observed_event(line, index) {
            Ok(Some((addr, event))) if addr.eq_ignore_ascii_case(lane) => events.push(event),
            Ok(_) => {}
            Err(error) => violations.push(format!("record={index} rule={:?}", error.rule)),
        }
    }
    (events, violations)
}

/// One `fleet assign` request.
#[derive(Clone, Debug)]
pub struct AssignRequest {
    /// The lane address `server:workspace:tab`.
    pub lane: String,
    /// The resolved lane scope; its ticket references are sent in order.
    pub scope: Scope,
    /// The orchestrator of the program whose roster lists the lane, when one does.
    pub orchestrator: Option<String>,
    /// No `--description` was given: the lane's current description is kept.
    pub keep_description: bool,
    /// Every lane any program lists (lower case), when the programs were read: a holder outside
    /// it is named as off-roster in a refusal.
    pub roster_lanes: Option<std::collections::BTreeSet<String>>,
    /// The Block, for a `--block` assignment.
    pub block: Option<crate::block::BlockSlug>,
    /// The program's assignment mode.
    pub assignment: crate::program_review::AssignmentMode,
}

impl AssignRequest {
    /// The request for `refs`; no `description` means the lane keeps its current one.
    #[must_use]
    #[implements("FR-055-AC-23")]
    pub fn new(
        lane: String,
        refs: Vec<ScopeRef>,
        description: Option<String>,
        set_by: &str,
        orchestrator: Option<String>,
    ) -> Self {
        Self {
            lane,
            keep_description: description.is_none(),
            scope: Scope::new(refs, description, set_by),
            orchestrator,
            roster_lanes: None,
            block: None,
            assignment: crate::program_review::AssignmentMode::ReadyQueue,
        }
    }
}

/// Refuses `--program` when it names a program other than `roster_program`, the one whose
/// roster lists `lane`. Callers run it before any ticket read or write.
///
/// # Errors
///
/// [`AssignError::Refused`] (exit 3) on a mismatch.
#[implements("FR-035-AC-23")]
pub fn check_named_program(
    lane: &str,
    roster_program: &str,
    named: Option<&str>,
) -> Result<(), AssignError> {
    match named {
        Some(named) if named != roster_program => Err(AssignError::Refused(format!(
            "lane {lane} is on the roster of program {roster_program}, not {named}"
        ))),
        _ => Ok(()),
    }
}

/// The refusal text for a ticket another lane holds.
#[implements("FR-035-AC-4")]
fn assigned_elsewhere(ticket: &str, lane: &str, off_roster: bool) -> String {
    if off_roster {
        format!(
            "ticket {ticket} is already assigned to lane {lane}, which is on no program roster; \
             free it with `ix-board scope clear --lane {lane}`"
        )
    } else {
        format!("ticket {ticket} is already assigned to lane {lane}")
    }
}

/// Versioned writes are available only to the assignment path.
pub trait AssignWriter: AssignBus {
    /// Read the revision before reading any description or previous tickets.
    ///
    /// # Errors
    /// The relay could not be read.
    fn lane_revision(&mut self, lane: &str) -> Result<u64, String>;

    /// Reserve the scope and enqueue atomically, returning the original commit time on replay.
    ///
    /// # Errors
    /// The relay refused the request ([`SendFailure::refused`]) or its reply was lost.
    fn assign(
        &mut self,
        lane: &str,
        scope: &Scope,
        msg: &Message,
        expected_revision: u64,
    ) -> Result<i64, SendFailure>;

    /// Write the lane scope alone, with no message, and return what is stored.
    ///
    /// # Errors
    /// The relay refused the write.
    fn write_scope(
        &mut self,
        lane: &str,
        scope: &Scope,
        expected_revision: u64,
    ) -> Result<Scope, String>;
}

impl AssignWriter for Relay {
    #[implements("FR-055-AC-14")]
    fn lane_revision(&mut self, lane: &str) -> Result<u64, String> {
        super::lane_scope::read_versioned(self, lane).map(|(_, revision)| revision)
    }

    #[implements("FR-035-AC-3", "FR-035-AC-7", "FR-055-AC-11", "FR-055-AC-14")]
    fn assign(
        &mut self,
        lane: &str,
        scope: &Scope,
        msg: &Message,
        expected_revision: u64,
    ) -> Result<i64, SendFailure> {
        Relay::assign(self, lane, &scope.into(), msg, expected_revision)
            .map(|assigned| assigned.scope.set_at_ms)
            .map_err(|error| {
                let message = error.to_string();
                match error {
                    relay_core::Error::Assign(_) | relay_core::Error::Scope(_) => {
                        SendFailure::refused(message)
                    }
                    _ => SendFailure::from(message),
                }
            })
    }

    #[implements("FR-055-AC-26")]
    fn write_scope(
        &mut self,
        lane: &str,
        scope: &Scope,
        expected_revision: u64,
    ) -> Result<Scope, String> {
        super::lane_scope::write(self, lane, scope, expected_revision)
    }
}

fn closed(issue: &Issue) -> bool {
    matches!(
        issue.state_type,
        WorkflowStateType::Completed | WorkflowStateType::Canceled | WorkflowStateType::Duplicate
    ) || ["done", "canceled", "cancelled", "merged"]
        .iter()
        .any(|s| issue.state.eq_ignore_ascii_case(s) || issue.state_name.eq_ignore_ascii_case(s))
}

fn validate_tickets<'a>(
    request: &AssignRequest,
    batch: &'a IssueBatch,
) -> Result<Vec<&'a Issue>, AssignError> {
    if request.scope.refs.is_empty() {
        return Err(AssignError::Tickets("none given".to_owned()));
    }
    let tickets = request.scope.tickets();
    let mut found = Vec::new();
    for (index, id) in tickets.iter().enumerate() {
        if tickets[..index]
            .iter()
            .any(|seen| seen.eq_ignore_ascii_case(id))
        {
            return Err(AssignError::Tickets(format!("{id} is named twice")));
        }
        let issue = batch
            .issues
            .iter()
            .find(|i| i.identifier.eq_ignore_ascii_case(id) || i.id.0.eq_ignore_ascii_case(id))
            .ok_or_else(|| AssignError::Unreadable(id.clone()))?;
        if closed(issue) {
            return Err(AssignError::Closed {
                ticket: issue.identifier.clone(),
                state: issue.state.clone(),
            });
        }
        found.push(issue);
    }
    Ok(found)
}

/// Resolve the entire order against one tracker read before sending.
///
/// # Errors
///
/// Stale evidence, missing program scope or a reference outside that scope.
#[implements("FR-035-AC-17")]
pub fn assignment_batch(
    program: Option<&Scope>,
    refs: &[ScopeRef],
    snapshot: &crate::WorkspaceSnapshot,
    stale: bool,
    now: i64,
) -> Result<IssueBatch, AssignError> {
    if stale || !(0..=crate::CACHE_TTL_SECONDS).contains(&now.saturating_sub(snapshot.fetched_at)) {
        return Err(AssignError::Refused(
            "assignment requires fresh tracker evidence".into(),
        ));
    }
    let scope = program
        .filter(|s| !s.refs.is_empty())
        .ok_or_else(|| AssignError::Refused("program has no scope".into()))?;
    let members = scope.members(snapshot);
    let projects = scope.project_ids(snapshot);
    let mut issues = Vec::new();
    for reference in refs {
        let allowed = match reference.kind {
            ScopeRefKind::Ticket => {
                let mut matching = snapshot
                    .issues
                    .iter()
                    .filter(|i| i.identifier.eq_ignore_ascii_case(&reference.id));
                let issue = matching
                    .next()
                    .ok_or_else(|| AssignError::Unreadable(reference.id.clone()))?;
                if matching.next().is_some() {
                    return Err(AssignError::Refused(format!(
                        "ambiguous ticket {}",
                        reference.id
                    )));
                }
                issues.push(issue.clone());
                members.contains(&reference.id.to_ascii_uppercase())
            }
            ScopeRefKind::Project => projects.contains(&crate::ProjectId(reference.id.clone())),
            ScopeRefKind::Initiative => scope
                .refs
                .iter()
                .any(|r| r.kind == reference.kind && r.id == reference.id),
        };
        if !allowed {
            return Err(AssignError::Refused(format!(
                "{} outside program scope",
                reference.key()
            )));
        }
    }
    Ok(IssueBatch {
        issues,
        complete: true,
        missing: Vec::new(),
    })
}

/// Full assignment text when it fits, otherwise an ordered scope lookup.
///
/// # Errors
///
/// Unsafe source text or a reference list that exceeds the relay limit.
#[implements("FR-035-AC-2", "FR-035-AC-13", "FR-035-AC-18", "FR-035-AC-19")]
pub fn assignment_text(
    lane: &str,
    scope: &Scope,
    issues: &[&Issue],
    block: Option<&crate::block::BlockSlug>,
) -> Result<String, AssignError> {
    let block_lines = block.map(|slug| {
        format!(
            "Block: {}\nPR title prefix: {}; branch: {}\n{}\n",
            slug.label(),
            slug.pr_prefix(),
            slug.branch(),
            crate::block::ORDER_SENTENCE
        )
    });
    let total = issues.len();
    let mut out = match issues.first() {
        Some(first) => format!(
            "ASSIGNMENT for lane {lane}: work these {total} ticket(s) in order, starting with {}.\n",
            first.identifier
        ),
        None => format!("ASSIGNMENT for lane {lane}: your scope is set; pick ready work in it.\n"),
    };
    if let Some(lines) = &block_lines {
        out.push_str(lines);
    }
    let others: Vec<String> = scope
        .refs
        .iter()
        .filter(|r| r.kind != crate::work_scope::ScopeRefKind::Ticket)
        .map(ToString::to_string)
        .collect();
    if !others.is_empty() {
        out.push_str(&format!("Scope: {}\n", others.join("; ")));
    }
    if let Some(description) = &scope.description {
        out.push_str(&format!("Description: {description}\n"));
    }
    for (index, issue) in issues.iter().enumerate() {
        out.push_str(&format!(
            "\n=== {pos}/{total} {id} ===\nTitle: {title}\nState: {state}\nDescription:\n{description}\n",
            pos = index + 1,
            id = issue.identifier,
            title = issue.title,
            state = issue.state,
            description = issue.description.as_deref().unwrap_or("(none)"),
        ));
    }
    if let Some((offset, c)) = text::first_unsafe(&out) {
        return Err(AssignError::Text(format!(
            "ticket text holds U+{:04X} at byte {offset}; clean the ticket in Linear",
            u32::from(c)
        )));
    }
    if out.len() <= relay_core::MAX_MESSAGE_BYTES {
        return Ok(out);
    }
    let keys = scope
        .refs
        .iter()
        .map(ScopeRef::key)
        .collect::<Vec<_>>()
        .join(" ");
    let compact = format!(
        "ASSIGNMENT for lane {lane}: {keys}\nBefore acting, verify these exact ordered references with `ix-board scope show`. If missing or different, do not start this order. Read the full tickets and acceptance criteria with `ix-board issues` before starting."
    );
    let compact = match &block_lines {
        Some(lines) => format!("{compact}\n{lines}"),
        None => compact,
    };
    if compact.len() > relay_core::MAX_MESSAGE_BYTES || text::first_unsafe(&compact).is_some() {
        return Err(AssignError::Text(
            "compact assignment exceeds the safe relay limit".into(),
        ));
    }
    Ok(compact)
}

/// The first of `tickets` that the scope of a lane other than `lane` already reserves (an
/// explicit ticket reference), with that lane. `fleet assign` and `scope set --lane` both refuse
/// on it (FR-055).
#[must_use]
#[implements("FR-055-AC-11", "FR-055-AC-6")]
pub fn reserved_elsewhere(
    held: &BTreeMap<String, Scope>,
    lane: &str,
    tickets: &[String],
) -> Option<(String, String)> {
    held.iter()
        .filter(|(holder, _)| !same_lane(holder, lane))
        .find_map(|(holder, scope)| {
            let reserved = scope.tickets();
            tickets
                .iter()
                .find(|id| reserved.iter().any(|t| t.eq_ignore_ascii_case(id)))
                .map(|ticket| (ticket.clone(), holder.clone()))
        })
}

fn same_lane(a: &str, b: &str) -> bool {
    match (lane_address(a), lane_address(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a.eq_ignore_ascii_case(b),
    }
}

/// The team keys an observed ticket is read with: the configured keys and the keys of `tickets`.
#[must_use]
pub fn ticket_keys(configured: &[String], tickets: &[String]) -> Vec<String> {
    let mut keys: Vec<String> = configured
        .iter()
        .cloned()
        .chain(
            tickets
                .iter()
                .filter_map(|t| t.rsplit_once('-').map(|(key, _)| key.to_owned())),
        )
        .map(|key| key.to_ascii_uppercase())
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

/// Mirror the pinned relay-core Relay::assign claim tuple. The relay queue name
/// binds a verified session. Local timestamps are intentionally absent on replay.
#[implements("FR-035-AC-7")]
fn delivery_claim(lane: &str, scope: &Scope, message: &Message) -> Result<[u8; 32], AssignError> {
    let Target::Agent(target) = &message.to else {
        return Err(AssignError::NoRecipient(lane.to_owned()));
    };
    let scope = relay_core::LaneScope::from(scope);
    let payload = serde_json::to_vec(&(
        lane,
        &scope.refs,
        &scope.description,
        &scope.set_by,
        &message.from,
        target,
        &message.text,
        message.forwarded,
    ))
    .map_err(|error| AssignError::Refused(error.to_string()))?;
    Ok(Sha256::digest(payload).into())
}

/// Everything an assignment commits, built and checked before any write.
pub(crate) struct Prepared {
    lane: String,
    scope: Scope,
    message: Message,
    revision: u64,
    ids: Vec<String>,
    previous_tickets: Vec<String>,
    sender: AgentName,
    delivery_claim: [u8; 32],
}

/// The description an assignment stores: the given or kept text with any leading Block token
/// removed, led by `block/<slug>: ` for a Block assignment.
#[implements("FR-069-AC-3", "FR-035-AC-19")]
fn final_description(request: &AssignRequest, held: Option<&Scope>) -> Option<String> {
    let text = if request.keep_description {
        crate::work_scope::kept_description(held)
    } else {
        request.scope.description.clone()
    };
    match &request.block {
        Some(slug) => Some(slug.describe(text.as_deref().unwrap_or_default())),
        None => crate::block::stripped(text.as_deref()),
    }
}

/// Every check and read of an assignment, and its message, with no write.
#[implements(
    "FR-035-AC-1",
    "FR-035-AC-3",
    "FR-035-AC-4",
    "FR-035-AC-5",
    "FR-035-AC-8"
)]
#[implements("FR-035-AC-13", "FR-035-AC-14", "FR-055-AC-23", "FR-035-AC-18")]
#[implements("FR-035-AC-7", "FR-055-AC-14")]
fn prepare(
    bus: &mut impl AssignWriter,
    request: &AssignRequest,
    batch: &IssueBatch,
    writer: &AssignCaller,
) -> Result<Prepared, AssignError> {
    let issues = validate_tickets(request, batch)?;
    let ids: Vec<String> = issues.iter().map(|i| i.identifier.clone()).collect();
    if let Some(long) = ids.iter().find(|id| id.len() > MAX_SCOPE_TICKET_BYTES) {
        return Err(AssignError::Refused(format!(
            "ticket id {long} is over {MAX_SCOPE_TICKET_BYTES} bytes"
        )));
    }
    match (&request.orchestrator, &writer.lane) {
        (Some(orchestrator), Some(caller)) if same_lane(orchestrator, &caller.to_string()) => {}
        (None, _) => {
            return Err(AssignError::NotOrchestrator(format!(
                "the program listing lane {} names no orchestrator or coordinator to assign it",
                request.lane
            )));
        }
        (Some(orchestrator), caller) => {
            return Err(AssignError::NotOrchestrator(format!(
                "the program assigner (orchestrator, else coordinator) is {orchestrator}; the caller is {}",
                caller
                    .as_ref()
                    .map_or_else(|| "unknown".to_owned(), ToString::to_string)
            )));
        }
    }
    let lane = lane_address(&request.lane)
        .map_err(|_| AssignError::InvalidLane(request.lane.clone()))?
        .to_string();
    if writer
        .lane
        .as_ref()
        .is_some_and(|own| same_lane(&own.to_string(), &lane))
    {
        return Err(AssignError::OwnLane);
    }
    let registry = bus.registry().map_err(AssignError::Relay)?;
    let entry = registry
        .lanes
        .iter()
        .find(|l| same_lane(&l.address, &lane))
        .ok_or_else(|| AssignError::UnknownLane(lane.clone()))?;
    if entry.stale {
        return Err(AssignError::HostRegistryStale(entry.address.clone()));
    }
    let lane = entry.address.clone();
    let recipients: Vec<&AgentName> = registry
        .registrations
        .iter()
        .filter(|(_, address)| same_lane(address, &lane))
        .map(|(name, _)| name)
        .collect();
    let [recipient] = recipients.as_slice() else {
        return Err(AssignError::NoRecipient(format!(
            "{lane} has {} registered sessions, expected one",
            recipients.len()
        )));
    };
    let recipient = (*recipient).clone();
    let revision = bus.lane_revision(&lane).map_err(AssignError::Relay)?;
    let held = bus.lane_scopes().map_err(AssignError::Relay)?;
    if let Some((ticket, holder)) = reserved_elsewhere(&held, &lane, &ids) {
        let off_roster = request
            .roster_lanes
            .as_ref()
            .is_some_and(|lanes| !lanes.contains(&holder.to_lowercase()));
        return Err(AssignError::AssignedElsewhere {
            ticket,
            lane: holder,
            off_roster,
        });
    }
    let held_scope = held
        .iter()
        .find(|(holder, _)| same_lane(holder, &lane))
        .map(|(_, scope)| scope.clone());
    let previous_tickets = held_scope.as_ref().map(Scope::tickets).unwrap_or_default();
    let mut scope = request.scope.clone();
    scope.set_by.clone_from(&writer.name);
    scope.description = final_description(request, held_scope.as_ref());
    if let Err(error) = relay_core::scope::validate_lane_scope(&(&scope).into()) {
        return Err(AssignError::Refused(error.to_string()));
    }
    let body = assignment_text(&lane, &scope, &issues, request.block.as_ref())?;
    let sender: AgentName = writer
        .lane
        .as_ref()
        .map_or_else(|| "ix-board".parse(), |lane| lane.to_string().parse())
        .map_err(|e: relay_core::Error| AssignError::Refused(e.to_string()))?;
    let message = Message {
        from: sender.clone(),
        to: Target::Agent(recipient),
        text: body,
        sent_at_ms: registry.now_ms,
        forwarded: false,
        assignment: None,
    };
    let delivery_claim = delivery_claim(&lane, &scope, &message)?;
    Ok(Prepared {
        lane,
        scope,
        message,
        revision,
        ids,
        previous_tickets,
        sender,
        delivery_claim,
    })
}

/// The report of a committed assignment, with its ledger row written.
#[implements("FR-035-AC-14")]
fn record(ledger: &mut impl AssignLedger, prepared: Prepared, set_at_ms: i64) -> AssignReport {
    let Prepared {
        lane,
        mut scope,
        ids,
        previous_tickets,
        sender,
        delivery_claim,
        ..
    } = prepared;
    scope.set_at_ms = set_at_ms;
    let mut report = AssignReport {
        sender_role: "orchestrator".to_owned(),
        sender_addr: sender.to_string(),
        lane,
        tickets: ids,
        scope,
        sent_at_ms: set_at_ms,
        scope_set_at_ms: set_at_ms,
        delivery_claim,
        previous_tickets,
        defects: Vec::new(),
        block: None,
        resumed: false,
        labels_added: Vec::new(),
    };
    if let Err(error) = ledger.record(&report) {
        report.defects.push(AssignDefect {
            kind: "ledger_unwritable".to_owned(),
            detail: error,
        });
    }
    report
}

/// Sends the lane its tickets, stores the ordered list, records the assignment and returns. It
/// never waits for the lane: whether the lane works the ticket is the fleet engine's scope.
///
/// # Errors
///
/// A refusal or an unconfirmed relay transaction, as [`AssignError`]; a Block request is
/// refused here and goes through [`block::assign_block`].
#[implements("FR-035-AC-1", "FR-035-AC-5", "FR-035-AC-14")]
pub fn assign(
    bus: &mut impl AssignWriter,
    ledger: &mut impl AssignLedger,
    request: &AssignRequest,
    batch: &IssueBatch,
    writer: &AssignCaller,
) -> Result<AssignReport, AssignError> {
    if request.block.is_some() {
        return Err(AssignError::Refused(
            "a Block assignment needs the tracker: use block::assign_block".into(),
        ));
    }
    let prepared = prepare(bus, request, batch, writer)?;
    let set_at_ms = bus
        .assign(
            &prepared.lane,
            &prepared.scope,
            &prepared.message,
            prepared.revision,
        )
        .map_err(AssignError::from)?;
    Ok(record(ledger, prepared, set_at_ms))
}

/// The plain-text rendering of a report.
#[must_use]
#[implements("FR-055-AC-23")]
#[implements("FR-035-AC-14")]
pub fn render_text(report: &AssignReport) -> String {
    let status = match (report.succeeded(), report.resumed) {
        (true, false) => "sent".to_owned(),
        (true, true) => "resumed".to_owned(),
        (false, _) => {
            let kinds = report
                .defects
                .iter()
                .map(|defect| defect.kind.as_str())
                .collect::<Vec<_>>();
            format!("queued, {}", kinds.join(", "))
        }
    };
    let mut lines = vec![format!(
        "{status} lane={} tickets={}",
        report.lane,
        report.tickets.join(",")
    )];
    if let Some(block) = &report.block {
        lines.push(format!("block: {block}"));
        if !report.labels_added.is_empty() {
            lines.push(format!("labels added: {}", report.labels_added.join(",")));
        }
    }
    lines.push(format!("scope_set_at_ms: {}", report.scope_set_at_ms));
    lines.push(format!(
        "description: {}",
        report.scope.description.as_deref().unwrap_or("(none)")
    ));

    for defect in &report.defects {
        lines.push(format!("defect: {} {}", defect.kind, defect.detail));
    }
    lines.join("\n")
}

#[cfg(test)]
mod activity_tests {
    use super::*;
    use ix_trace_rs::trace;

    #[trace("FR-053-AC-10")]
    #[test]
    fn malformed_activity_record_is_reported_without_dropping_decodable_events() {
        let lines = vec![
            "{\"addr\":1}".to_owned(),
            "{\"addr\":\"host-a:team:lane\",\"server_ms\":7,\"kind\":\"pre_tool\",\"cwd\":\"/tmp/work\",\"branch\":\"SWM-638\"}".to_owned(),
        ];
        let (events, violations) = parse_lane_events(&lines, "host-a:team:lane");
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].server_ms, 7);
        assert_eq!(violations, ["record=0 rule=RelayRecordDecode"]);
    }
}
