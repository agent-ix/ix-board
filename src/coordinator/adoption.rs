// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded explicit adoption of a coordinator-verified current ownership roster.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use crate::relay_identity::NativeIdentity;
use ix_trace_rs::implements;
use relay_core::assignment::{AssignWrite, AssignWriter, AssignedTicket, AssignmentList};
use serde::{Deserialize, Serialize};

use super::GuardError;
use super::roster::{
    AdoptionReport, Baseline, DraftEvidence, ExpectedPlanVersion, Roster, RosterLane, RosterState,
    STATUS_FRESH_MS, VerifiedPlan,
};

pub(super) struct Deadline(Instant);
impl Deadline {
    #[implements("FR-054-AC-8", "FR-054-AC-11")]
    pub(super) fn new(timeout: Duration) -> Self {
        Self(Instant::now() + timeout)
    }
    #[implements("FR-054-AC-8", "FR-054-AC-11")]
    pub(super) fn step(&self, relay: &mut relay_core::Relay) -> Result<(), GuardError> {
        let remaining = self.0.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(source("roster adoption deadline exceeded"));
        }
        relay
            .set_timeout(remaining)
            .map_err(|error| source(&error.to_string()))
    }
}

#[implements("FR-054-AC-11")]
pub(super) fn adopt(program: &str, path: &Path, timeout: Duration) -> AdoptionReport {
    let mut report = AdoptionReport {
        schema_version: 1,
        adopted: false,
        program: program.to_lowercase(),
        baseline: None,
        written_lanes: Vec::new(),
        errors: Vec::new(),
    };
    match execute(program, path, timeout, &mut report.written_lanes) {
        Ok(baseline) => {
            report.adopted = true;
            report.baseline = Some(baseline);
        }
        Err(error) => report.errors.push(error.to_string()),
    }
    report
}

/// One status request and the replies collected for it so far.
pub(super) type RequestSnapshot = (relay_core::StatusRequest, Vec<relay_core::StatusReply>);

/// For each lane, the freshest reply that the lane's current session agent gave to a fresh
/// request created by the coordinator, submitted after that request. Requests by anyone else,
/// stale requests and replies, and replies from other agents are ignored.
#[implements("FR-054-AC-11")]
pub(super) fn lane_replies<'a>(
    coordinator: &relay_core::AgentName,
    lanes: &BTreeMap<String, relay_core::AgentName>,
    snapshots: &'a [RequestSnapshot],
    now: i64,
) -> BTreeMap<String, &'a relay_core::StatusReply> {
    let mut selected: BTreeMap<String, &relay_core::StatusReply> = BTreeMap::new();
    for (request, replies) in snapshots {
        if request.requester != *coordinator || !fresh(request.created_at_ms, now) {
            continue;
        }
        for reply in replies {
            if reply.request_id != request.id
                || !request.expected_agents.contains(&reply.agent)
                || !fresh(reply.submitted_at_ms, now)
                || reply.submitted_at_ms < request.created_at_ms
            {
                continue;
            }
            for (lane, agent) in lanes {
                if *agent != reply.agent {
                    continue;
                }
                let newer = selected
                    .get(lane)
                    .is_none_or(|current| reply.submitted_at_ms > current.submitted_at_ms);
                if newer {
                    selected.insert(lane.clone(), reply);
                }
            }
        }
    }
    selected
}

/// The lanes a new status request asks: every lane, or with `missing_only` only the lanes
/// without a usable reply.
#[implements("FR-054-AC-11")]
pub(super) fn status_targets(
    lanes: &BTreeMap<String, relay_core::AgentName>,
    answered: &BTreeMap<String, &relay_core::StatusReply>,
    missing_only: bool,
) -> Vec<String> {
    lanes
        .keys()
        .filter(|lane| !missing_only || !answered.contains_key(*lane))
        .cloned()
        .collect()
}

/// The reply used for each roster lane. Every lane needs one; together the requests may cover
/// the roster in parts.
#[implements("FR-054-AC-11")]
pub(super) fn complete_replies<'a>(
    coordinator: &relay_core::AgentName,
    roster: &Roster,
    snapshots: &'a [RequestSnapshot],
    now: i64,
) -> Result<BTreeMap<String, &'a relay_core::StatusReply>, GuardError> {
    let agents = roster
        .lanes
        .iter()
        .map(|lane| (lane.lane.to_lowercase(), lane.status_agent.clone()))
        .collect::<BTreeMap<_, _>>();
    let replies = lane_replies(coordinator, &agents, snapshots, now);
    let missing = status_targets(&agents, &replies, true);
    if !missing.is_empty() {
        return Err(source(&format!(
            "each roster lane needs a fresh reply from its current session to a fresh coordinator status request; missing: {}",
            missing.join(", ")
        )));
    }
    Ok(replies)
}

/// Reads each request once; an expired or unknown request contributes nothing.
#[implements("FR-054-AC-11")]
fn read_snapshots(
    relay: &mut relay_core::Relay,
    deadline: &Deadline,
    ids: &[relay_core::StatusRequestId],
) -> Result<Vec<RequestSnapshot>, GuardError> {
    let mut snapshots = Vec::new();
    for id in ids {
        deadline.step(relay)?;
        if let Some(snapshot) = relay
            .status_snapshot(id)
            .map_err(|error| source(&error.to_string()))?
        {
            snapshots.push(snapshot);
        }
    }
    Ok(snapshots)
}

/// The given requests followed by the program's recorded ones, without repeats. Reading never
/// creates the coordinator store; without one there are no recorded requests.
#[implements("FR-054-AC-11")]
fn request_ids(
    state_path: &Path,
    coordinator: &str,
    program: &str,
    given: &[relay_core::StatusRequestId],
) -> Result<Vec<relay_core::StatusRequestId>, GuardError> {
    let recorded = if state_path.exists() {
        super::store::Store::open(state_path)?.status_requests(coordinator, program)?
    } else {
        Vec::new()
    };
    let mut ids = Vec::new();
    for id in given.iter().chain(&recorded) {
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    Ok(ids)
}

/// Lowercased scoped lane addresses.
fn scope_lanes(scope: &crate::program_review::ProgramScope) -> Vec<String> {
    scope
        .lanes
        .iter()
        .map(|lane| lane.address.to_lowercase())
        .collect()
}

/// Current verified status agent of each lane; lanes without one are returned apart.
#[implements("FR-054-AC-11", "FR-054-AC-15")]
fn scoped_agents(
    lanes: &[String],
    registrations: &[relay_core::Registration],
    now: i64,
) -> (BTreeMap<String, relay_core::AgentName>, Vec<String>) {
    let mut agents = BTreeMap::new();
    let mut unbound = Vec::new();
    for address in lanes {
        match super::live::verified_registration(registrations, address, now) {
            Some(registration) => {
                agents.insert(address.clone(), registration.name.clone());
            }
            None => unbound.push(address.clone()),
        }
    }
    (agents, unbound)
}

#[implements("FR-054-AC-11")]
pub(super) fn draft(
    program: &str,
    given: &[relay_core::StatusRequestId],
    timeout: Duration,
) -> Result<Roster, GuardError> {
    let deadline = Deadline::new(timeout);
    let (config, name, entry) = super::load(program)?;
    let scope = crate::program_review::ProgramScope::load(&entry.scope)
        .map_err(|error| source(&error.to_string()))?;
    let ids = request_ids(&config.state_path, &entry.coordinator, &name, given)?;
    let mut relay = super::live::connect(timeout)?;
    let agents = relay.agents().map_err(|error| source(&error.to_string()))?;
    deadline.step(&mut relay)?;
    let now = relay
        .lane_lists()
        .map_err(|error| source(&error.to_string()))?
        .now_ms;
    let snapshots = read_snapshots(&mut relay, &deadline, &ids)?;
    let mut evidence = DraftEvidence {
        lane_replies: BTreeMap::new(),
        current_plans: BTreeMap::new(),
        retained_orders: Vec::new(),
        historical_order_gaps: Vec::new(),
        missing: Vec::new(),
    };
    let (lane_agents, _) = scoped_agents(&scope_lanes(&scope), &agents.registrations, now);
    let coordinator =
        super::live::verified_registration(&agents.registrations, &entry.coordinator, now);
    let mut status_request_ids = Vec::new();
    match coordinator {
        Some(coordinator) => {
            let used = lane_replies(&coordinator.name, &lane_agents, &snapshots, now);
            for (request, _) in &snapshots {
                if request.requester == coordinator.name && fresh(request.created_at_ms, now) {
                    status_request_ids.push(request.id.clone());
                }
            }
            evidence.lane_replies = used
                .into_iter()
                .map(|(lane, reply)| (lane, reply.clone()))
                .collect();
        }
        None => evidence.missing.push(
            "coordinator has no genuine current native binding; no status replies used".into(),
        ),
    }
    if status_request_ids.is_empty() {
        evidence
            .missing
            .push("no fresh status request by the coordinator is recorded or given".into());
    }
    let mut lanes = Vec::new();
    for scoped in &scope.lanes {
        let address = scoped.address.to_lowercase();
        deadline.step(&mut relay)?;
        let plan = relay
            .assignment(&address)
            .map_err(|error| source(&error.to_string()))?;
        let expected_plan_version =
            plan.as_ref()
                .map_or(ExpectedPlanVersion::NeverWritten, |plan| {
                    ExpectedPlanVersion::Version {
                        version: plan.version,
                    }
                });
        evidence
            .current_plans
            .insert(address.clone(), plan.as_ref().map(saved));
        let Some(registration) =
            super::live::verified_registration(&agents.registrations, &address, now)
        else {
            evidence.missing.push(format!("{address}: genuine current native identity is unavailable; no lane or empty ownership inferred"));
            continue;
        };
        if !evidence.lane_replies.contains_key(&address) {
            evidence.missing.push(format!(
                "{address}: fresh structured status reply from the current session is missing"
            ));
        }
        lanes.push(RosterLane {
            lane: address,
            worker_session_id: registration
                .session_id
                .as_ref()
                .ok_or_else(|| source("verified worker SID missing"))?
                .as_str()
                .into(),
            status_agent: registration.name.clone(),
            held_tickets: Vec::new(),
            queued_tickets: Vec::new(),
            evidence_refs: Vec::new(),
            expected_plan_version,
        });
    }
    deadline.step(&mut relay)?;
    let orders = crate::fleet::read_order_snapshot(&mut relay, now);
    evidence.retained_orders = orders
        .orders
        .into_iter()
        .filter(|order| {
            scope
                .lanes
                .iter()
                .any(|lane| lane.address.eq_ignore_ascii_case(&order.recipient))
        })
        .collect();
    evidence.historical_order_gaps = orders
        .coverage
        .historical_gaps
        .iter()
        .take(128)
        .map(|gap| format!("{gap:?}"))
        .collect();
    if !orders.coverage.is_complete() {
        evidence
            .missing
            .push("retained order window is incomplete".into());
    }
    let roster = Roster {
        schema_version: 1,
        status_request_ids,
        complete_held_and_queued: false,
        staffing_paused: false,
        lanes,
        released_orders: Vec::new(),
        draft_evidence: Some(evidence),
    };
    if serde_json::to_vec(&roster)
        .map_err(|error| source(&error.to_string()))?
        .len()
        > 1_048_576
    {
        return Err(source(
            "read-only roster draft exceeds 1MiB; no ownership assertion created",
        ));
    }
    Ok(roster)
}

/// Outcome of `coordinator adopt --request-status`.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct StatusRequestReport {
    pub schema_version: u32,
    pub program: String,
    /// The recorded request, or none when no lane needed asking.
    pub request_id: Option<relay_core::StatusRequestId>,
    /// Lanes the request asked.
    pub asked: Vec<String>,
    /// Lanes whose notice was not queued, with the reason.
    pub undelivered: Vec<String>,
    /// Scoped lanes without a genuine current binding; they cannot be asked.
    pub unbound: Vec<String>,
}

/// The relay and store effects of `--request-status`.
pub(super) trait StatusRequestSink {
    /// Creates a status request on the relay.
    fn create(
        &mut self,
        requester: &relay_core::AgentName,
        expected: Vec<relay_core::AgentName>,
    ) -> Result<relay_core::StatusRequest, GuardError>;
    /// Records the request for the program.
    fn record(
        &mut self,
        request: &relay_core::StatusRequestId,
        created_at_ms: i64,
    ) -> Result<(), GuardError>;
    /// Queues one reply notice; the error is a reason for the report.
    fn notify(
        &mut self,
        from: &relay_core::AgentName,
        to: &relay_core::AgentName,
        request: &relay_core::StatusRequestId,
    ) -> Result<(), String>;
}

/// What `--request-status` decides from: the configured coordinator, the caller's native
/// identity and pane, current registrations, scoped lanes and recorded request snapshots.
pub(super) struct StatusRequestCall<'a> {
    pub program: &'a str,
    pub coordinator: &'a str,
    pub native: &'a NativeIdentity,
    pub pane: Option<&'a str>,
    pub registrations: &'a [relay_core::Registration],
    pub lanes: &'a [String],
    pub snapshots: &'a [RequestSnapshot],
    pub missing_only: bool,
    pub now: i64,
}

/// Refuses any caller but the configured coordinator's genuine session, picks the lanes to ask,
/// and when any remain creates, records and announces one request.
#[implements("FR-054-AC-15")]
pub(super) fn send_status_request(
    call: &StatusRequestCall<'_>,
    sink: &mut impl StatusRequestSink,
) -> Result<StatusRequestReport, GuardError> {
    let coordinator =
        super::live::verified_registration(call.registrations, call.coordinator, call.now)
            .ok_or_else(|| source("configured coordinator has no unique genuine native binding"))?;
    require_native_caller(coordinator, call.coordinator, call.native, call.pane)?;
    let sender: relay_core::AgentName = coordinator
        .full_address()
        .ok_or_else(|| source("coordinator has no verified tab address"))?
        .to_string()
        .parse()
        .map_err(|error: relay_core::Error| source(&error.to_string()))?;
    let (lane_agents, unbound) = scoped_agents(call.lanes, call.registrations, call.now);
    let answered = if call.missing_only {
        lane_replies(&coordinator.name, &lane_agents, call.snapshots, call.now)
    } else {
        BTreeMap::new()
    };
    let asked = status_targets(&lane_agents, &answered, call.missing_only);
    let mut report = StatusRequestReport {
        schema_version: 1,
        program: call.program.to_lowercase(),
        request_id: None,
        asked: Vec::new(),
        undelivered: Vec::new(),
        unbound,
    };
    if asked.is_empty() {
        return Ok(report);
    }
    let expected = asked
        .iter()
        .filter_map(|lane| lane_agents.get(lane).cloned())
        .collect::<Vec<_>>();
    let request = sink.create(&coordinator.name, expected)?;
    let created_at_ms = i64::try_from(request.created_at_ms)
        .map_err(|_| source("status request time out of range"))?;
    sink.record(&request.id, created_at_ms)?;
    for lane in &asked {
        let Some(agent) = lane_agents.get(lane) else {
            continue;
        };
        if let Err(reason) = sink.notify(&sender, agent, &request.id) {
            report.undelivered.push(format!("{lane}: {reason}"));
        }
    }
    report.request_id = Some(request.id);
    report.asked = asked;
    Ok(report)
}

struct RelayStatusSink<'a> {
    relay: &'a mut relay_core::Relay,
    deadline: &'a Deadline,
    state_path: &'a Path,
    coordinator: &'a str,
    program: &'a str,
}

impl StatusRequestSink for RelayStatusSink<'_> {
    fn create(
        &mut self,
        requester: &relay_core::AgentName,
        expected: Vec<relay_core::AgentName>,
    ) -> Result<relay_core::StatusRequest, GuardError> {
        self.deadline.step(self.relay)?;
        self.relay
            .create_status_request(requester.clone(), expected)
            .map_err(|error| source(&error.to_string()))
    }

    fn record(
        &mut self,
        request: &relay_core::StatusRequestId,
        created_at_ms: i64,
    ) -> Result<(), GuardError> {
        super::store::Store::open(self.state_path)?.record_status_requests(
            self.coordinator,
            self.program,
            &[(request.clone(), created_at_ms)],
        )
    }

    fn notify(
        &mut self,
        from: &relay_core::AgentName,
        to: &relay_core::AgentName,
        request: &relay_core::StatusRequestId,
    ) -> Result<(), String> {
        self.deadline
            .step(self.relay)
            .map_err(|error| error.to_string())?;
        let message = relay_core::Message {
            from: from.clone(),
            to: relay_core::Target::Agent(to.clone()),
            text: format!(
                "Program review status request {request}. Reply with `agent-msg status-reply {request}` and the fixed form: tickets, pull requests, blocker ticket IDs, lane state, spare coder slots, and owner decisions."
            ),
            sent_at_ms: super::now_ms(),
            forwarded: false,
        };
        self.relay
            .send(&message)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}

/// Sends a status request from the genuine coordinator session to the scoped lanes, or with
/// `missing_only` to the lanes without a usable reply among recorded requests, and records it.
#[implements("FR-054-AC-15")]
pub(super) fn request_status(
    program: &str,
    missing_only: bool,
    timeout: Duration,
) -> Result<StatusRequestReport, GuardError> {
    let deadline = Deadline::new(timeout);
    let (config, name, entry) = super::load(program)?;
    let scope = crate::program_review::ProgramScope::load(&entry.scope)
        .map_err(|error| source(&error.to_string()))?;
    if !scope.program.eq_ignore_ascii_case(program) {
        return Err(source("scope file names another program"));
    }
    let mut relay = super::live::connect(timeout)?;
    deadline.step(&mut relay)?;
    let native = native_identity()?;
    deadline.step(&mut relay)?;
    let agents = relay.agents().map_err(|error| source(&error.to_string()))?;
    deadline.step(&mut relay)?;
    let now = relay
        .lane_lists()
        .map_err(|error| source(&error.to_string()))?
        .now_ms;
    let snapshots = if missing_only {
        let ids = request_ids(&config.state_path, &entry.coordinator, &name, &[])?;
        read_snapshots(&mut relay, &deadline, &ids)?
    } else {
        Vec::new()
    };
    let lanes = scope_lanes(&scope);
    let pane = current_pane();
    let call = StatusRequestCall {
        program,
        coordinator: &entry.coordinator,
        native: &native,
        pane: pane.as_deref(),
        registrations: &agents.registrations,
        lanes: &lanes,
        snapshots: &snapshots,
        missing_only,
        now,
    };
    send_status_request(
        &call,
        &mut RelayStatusSink {
            relay: &mut relay,
            deadline: &deadline,
            state_path: &config.state_path,
            coordinator: &entry.coordinator,
            program: &name,
        },
    )
}

#[implements("FR-054-AC-11")]
fn execute(
    program: &str,
    path: &Path,
    timeout: Duration,
    written: &mut Vec<String>,
) -> Result<Baseline, GuardError> {
    let deadline = Deadline::new(timeout);
    let (config, name, entry) = super::load(program)?;
    let scope = crate::program_review::ProgramScope::load(&entry.scope)
        .map_err(|error| source(&error.to_string()))?;
    let roster = Roster::read(path)?;
    let mut relay = super::live::connect(timeout)?;
    deadline.step(&mut relay)?;
    let native = native_identity()?;
    deadline.step(&mut relay)?;
    let agents = relay.agents().map_err(|error| source(&error.to_string()))?;
    deadline.step(&mut relay)?;
    let now = relay
        .lane_lists()
        .map_err(|error| source(&error.to_string()))?
        .now_ms;
    let coordinator =
        super::live::verified_registration(&agents.registrations, &entry.coordinator, now)
            .ok_or_else(|| source("configured coordinator has no unique genuine native binding"))?;
    require_native_caller(
        coordinator,
        &entry.coordinator,
        &native,
        current_pane().as_deref(),
    )?;
    let coordinator_sid = coordinator
        .session_id
        .as_ref()
        .ok_or_else(|| source("coordinator SID missing"))?
        .as_str()
        .to_owned();
    let scope_lanes = scope
        .lanes
        .iter()
        .map(|lane| lane.address.to_lowercase())
        .collect::<BTreeSet<_>>();
    if scope_lanes
        != roster
            .lanes
            .iter()
            .map(|lane| lane.lane.to_lowercase())
            .collect()
        || !scope.program.eq_ignore_ascii_case(program)
    {
        return Err(source(
            "complete roster must cover exactly the configured program lanes",
        ));
    }
    let ids = request_ids(
        &config.state_path,
        &entry.coordinator,
        &name,
        &roster.status_request_ids,
    )?;
    let snapshots = read_snapshots(&mut relay, &deadline, &ids)?;
    let replies = complete_replies(&coordinator.name, &roster, &snapshots, now)?;
    let mut plans = BTreeMap::new();
    for lane in &roster.lanes {
        let worker = super::live::verified_registration(&agents.registrations, &lane.lane, now)
            .ok_or_else(|| source("worker has no unique genuine native binding"))?;
        if worker.session_id.as_ref().map(|sid| sid.as_str())
            != Some(lane.worker_session_id.as_str())
            || worker.name != lane.status_agent
        {
            return Err(source(
                "roster worker SID/status agent does not match its current native binding",
            ));
        }
        let reply = replies
            .get(&lane.lane.to_lowercase())
            .ok_or_else(|| source("complete fresh worker status replies are required"))?;
        let held = lane
            .tickets()
            .map(str::to_uppercase)
            .collect::<BTreeSet<_>>();
        let reported = reply
            .tickets
            .iter()
            .map(|ticket| ticket.as_str().to_uppercase())
            .collect::<BTreeSet<_>>();
        if !held.is_subset(&reported) {
            return Err(source(
                "complete held/queued roster disagrees with referenced worker reply",
            ));
        }
        deadline.step(&mut relay)?;
        let plan = relay
            .assignment(&lane.lane)
            .map_err(|error| source(&error.to_string()))?;
        if !lane.matches_plan(plan.as_ref()) {
            return Err(source(
                "assignment plan version changed or explicit never-written proof failed",
            ));
        }
        plans.insert(lane.lane.to_lowercase(), plan);
    }
    // All historical associations are reconciled before any plan is replaced.
    deadline.step(&mut relay)?;
    let orders = crate::fleet::read_order_snapshot(&mut relay, now);
    validate_orders(&roster, &orders.orders, &orders.coverage, None)?;
    for lane in &roster.lanes {
        if let Some(Some(plan)) = plans.get(&lane.lane.to_lowercase()) {
            for ticket in &plan.tickets {
                if !lane
                    .tickets()
                    .any(|held| held.eq_ignore_ascii_case(&ticket.id))
                    && !release_covers_ticket(
                        &roster,
                        &lane.lane,
                        &ticket.id,
                        &orders.orders,
                        &orders.coverage,
                    )
                {
                    return Err(source(
                        "current plan holds omitted work; preserve every queued ticket or reconcile an exact evidenced release before adoption",
                    ));
                }
            }
        }
    }
    validate_reply_extras(&roster, &replies, &orders.orders, &orders.coverage)?;
    if !orders.coverage.is_complete() {
        return Err(source(
            "complete retained order window is required for adoption",
        ));
    }
    let settings = relay_core::config::load_core(relay_core::config::CoreFlags::default())
        .map_err(|error| source(&error.to_string()))?;
    let file = relay_core::config::load_file()
        .map_err(|error| source(&error.to_string()))?
        .unwrap_or(relay_core::config::FileConfig::default());
    let writer = AssignWriter::from_config(
        &file.assign,
        &settings.machine.value,
        Some(
            entry
                .coordinator
                .parse()
                .map_err(|error: relay_core::Error| source(&error.to_string()))?,
        ),
    )
    .map_err(|error| source(&error))?;
    if !writer.orchestrator {
        return Err(source(
            "explicit roster adoption requires the configured assignment orchestrator role",
        ));
    }
    let adoption_attempt =
        super::store::Store::open(&config.state_path)?.begin_adoption(&entry.coordinator, &name)?;
    let mut adopted_plans = BTreeMap::new();
    for lane in &roster.lanes {
        deadline.step(&mut relay)?;
        let current = relay
            .assignment(&lane.lane)
            .map_err(|error| source(&error.to_string()))?;
        if !lane.matches_plan(current.as_ref()) {
            return Err(source(
                "plan changed during paused adoption preflight; partial written lanes are reported",
            ));
        }
        deadline.step(&mut relay)?;
        let tickets = lane
            .tickets()
            .map(|ticket| AssignedTicket {
                id: ticket.to_uppercase(),
                reference: ticket.to_uppercase(),
            })
            .collect();
        let plan = relay
            .assign(&writer, &lane.lane, &AssignWrite::Set(tickets), None)
            .map_err(|error| source(&error.to_string()))?;
        written.push(lane.lane.to_lowercase());
        if plan.version
            != current
                .as_ref()
                .map_or(0, |plan| plan.version)
                .saturating_add(1)
        {
            return Err(source(
                "concurrent plan write detected at SET; partial writes reported and no baseline saved",
            ));
        }
        adopted_plans.insert(lane.lane.to_lowercase(), saved(&plan));
    }
    deadline.step(&mut relay)?;
    let earliest = adopted_plans
        .values()
        .map(|plan| plan.written_at_ms)
        .min()
        .ok_or_else(|| source("no explicit plan writes"))?;
    let (cursor, _, epoch) = transitions(
        &mut relay,
        &deadline,
        &format!("{}-0", earliest.saturating_sub(1)),
    )?;
    deadline.step(&mut relay)?;
    let post_orders = crate::fleet::read_order_snapshot(&mut relay, epoch);
    if !post_orders.coverage.is_complete()
        || post_orders.coverage.since_ms > epoch
        || post_orders.coverage.until_ms < epoch
    {
        return Err(source("post-adoption retained window is incomplete"));
    }
    validate_orders(
        &roster,
        &post_orders.orders,
        &post_orders.coverage,
        Some(epoch),
    )?;
    deadline.step(&mut relay)?;
    let final_native = native_identity()?;
    deadline.step(&mut relay)?;
    let final_agents = relay.agents().map_err(|error| source(&error.to_string()))?;
    deadline.step(&mut relay)?;
    let final_now = relay
        .lane_lists()
        .map_err(|error| source(&error.to_string()))?
        .now_ms;
    let final_coordinator = super::live::verified_registration(
        &final_agents.registrations,
        &entry.coordinator,
        final_now,
    )
    .ok_or_else(|| source("coordinator binding changed during adoption"))?;
    if final_coordinator
        .session_id
        .as_ref()
        .map(|sid| sid.as_str())
        != Some(coordinator_sid.as_str())
    {
        return Err(source("coordinator SID changed during adoption"));
    }
    require_native_caller(
        final_coordinator,
        &entry.coordinator,
        &final_native,
        current_pane().as_deref(),
    )?;
    for lane in &roster.lanes {
        let worker =
            super::live::verified_registration(&final_agents.registrations, &lane.lane, final_now)
                .ok_or_else(|| source("worker identity changed during adoption"))?;
        if worker.session_id.as_ref().map(|sid| sid.as_str())
            != Some(lane.worker_session_id.as_str())
        {
            return Err(source("worker SID changed during adoption"));
        }
        deadline.step(&mut relay)?;
        let plan = relay
            .assignment(&lane.lane)
            .map_err(|error| source(&error.to_string()))?
            .ok_or_else(|| source("explicit SET readback disappeared"))?;
        if adopted_plans
            .get(&lane.lane.to_lowercase())
            .is_none_or(|expected| {
                expected.version != plan.version || expected.tickets != saved(&plan).tickets
            })
        {
            return Err(source(
                "plan changed during adoption readback; no baseline saved",
            ));
        }
    }
    deadline.step(&mut relay)?;
    let mut baseline = Baseline {
        schema_version: 1,
        coordinator: entry.coordinator.clone(),
        coordinator_session_id: coordinator_sid,
        scope_revision: scope.guard_revision(),
        adopted_at_ms: epoch,
        retained_lower_ms: post_orders.coverage.since_ms,
        roster,
        plans: adopted_plans.clone(),
        assignment_cursor: cursor.clone(),
        proof_hash: String::new(),
    };
    baseline.proof_hash = super::digest(&baseline)?;
    super::store::Store::open(&config.state_path)?.save_roster(
        &entry.coordinator,
        &name,
        &RosterState {
            baseline: baseline.clone(),
            verified_plans: adopted_plans,
            assignment_cursor: cursor,
        },
        &adoption_attempt,
    )?;
    Ok(baseline)
}

#[implements("FR-054-AC-11")]
pub(super) fn transitions(
    relay: &mut relay_core::Relay,
    deadline: &Deadline,
    after: &str,
) -> Result<(String, Vec<relay_core::assignment::AssignTransition>, i64), GuardError> {
    let mut cursor = after.to_owned();
    let mut events = Vec::new();
    for _ in 0..16 {
        deadline.step(relay)?;
        let page = relay
            .assignment_events(&cursor, 1000)
            .map_err(|error| source(&error.to_string()))?;
        if page.truncated {
            return Err(source(
                "assignment transition coverage gap requires explicit roster adoption",
            ));
        }
        events.extend(page.events);
        if events.len() > 4096 {
            return Err(source("assignment transition snapshot exceeds bound"));
        }
        if !page.has_more {
            return Ok((page.next_cursor, events, page.observed_at_ms));
        }
        if page.next_cursor == cursor {
            return Err(source("assignment transition cursor did not advance"));
        }
        cursor = page.next_cursor;
    }
    Err(source("assignment transition pagination exceeds bound"))
}

#[implements("FR-054-AC-11")]
pub(super) fn saved(plan: &AssignmentList) -> VerifiedPlan {
    VerifiedPlan {
        version: plan.version,
        written_at_ms: plan.written_at_ms,
        tickets: plan
            .tickets
            .iter()
            .map(|ticket| ticket.id.to_uppercase())
            .collect(),
    }
}

#[implements("FR-054-AC-11", "FR-054-AC-15")]
fn require_native_caller(
    registration: &relay_core::Registration,
    coordinator: &str,
    native: &NativeIdentity,
    pane: Option<&str>,
) -> Result<(), GuardError> {
    if !native.matches(registration, coordinator, pane) {
        return Err(source(
            "adoption requires the configured coordinator's genuine current native session and pane",
        ));
    }
    Ok(())
}

fn current_pane() -> Option<String> {
    std::env::var("HERDR_PANE_ID").ok()
}

#[implements("FR-054-AC-11")]
fn native_identity() -> Result<NativeIdentity, GuardError> {
    crate::relay_identity::current(Duration::from_secs(3))
        .map_err(|error| source(&error.to_string()))
}

#[implements("FR-054-AC-11")]
fn fresh(at: u64, now: i64) -> bool {
    i64::try_from(at).is_ok_and(|at| at <= now && now.saturating_sub(at) <= STATUS_FRESH_MS)
}
fn source(reason: &str) -> GuardError {
    GuardError::Source(reason.to_owned())
}

#[implements("FR-054-AC-11")]
fn validate_orders(
    roster: &Roster,
    orders: &[relay_core::receipts::OrderState],
    coverage: &crate::fleet::RetainedOrderCoverage,
    epoch: Option<i64>,
) -> Result<(), GuardError> {
    let mut releases = BTreeSet::new();
    let retained = orders.iter().map(|order| {
        (
            order.order_id.as_str(),
            order.recipient.as_str(),
            order.expect_ticket.as_deref(),
            order.enqueued_at_ms,
        )
    });
    let outstanding = coverage.historical_gaps.iter().filter_map(|gap| match gap {
        crate::fleet::RetainedOrderHistoricalGap::BeforeRetainedWindow { .. } => None,
        crate::fleet::RetainedOrderHistoricalGap::OutstandingOrderMissing { order } => Some((
            order.original_id.as_str(),
            order.recipient.as_str(),
            order.expect_ticket.as_deref(),
            order.enqueued_at_ms,
        )),
    });
    for (order_id, recipient, expected, enqueued_ms) in retained.chain(outstanding) {
        let Some(lane) = roster
            .lanes
            .iter()
            .find(|lane| lane.lane.eq_ignore_ascii_case(recipient))
        else {
            continue;
        };
        let expected =
            expected.ok_or_else(|| source("scoped ticketless order cannot be adopted in v1"))?;
        let held = lane
            .tickets()
            .any(|ticket| ticket.eq_ignore_ascii_case(expected));
        let released = roster.released_orders.iter().find(|released| {
            released.order_id == order_id
                && released.lane.eq_ignore_ascii_case(&lane.lane)
                && released.worker_session_id == lane.worker_session_id
        });
        if let Some(released) = released {
            if epoch.is_some_and(|epoch| enqueued_ms > epoch)
                || lane
                    .tickets()
                    .any(|ticket| ticket.eq_ignore_ascii_case(expected))
            {
                return Err(source(
                    "released association conflicts with current held work or names a later order",
                ));
            }
            releases.insert(released.order_id.as_str());
        } else if !held {
            return Err(source(
                "retained expected order is neither held/queued nor explicitly released by exact identity",
            ));
        }
    }
    if roster
        .released_orders
        .iter()
        .any(|released| !releases.contains(released.order_id.as_str()))
    {
        return Err(source(
            "released order identity has no retained typed evidence",
        ));
    }
    Ok(())
}

#[implements("FR-054-AC-11")]
pub(super) fn coverage(
    read: &crate::fleet::ReceiptRead,
) -> Result<&crate::fleet::RetainedOrderCoverage, GuardError> {
    read.retained_order_coverage
        .as_ref()
        .ok_or_else(|| source("typed retained-order coverage is unavailable"))
}

#[implements("FR-054-AC-11")]
pub(super) fn current_baseline(
    program: &str,
    entry: &super::Program,
    scope: &crate::program_review::ProgramScope,
    agents: &[relay_core::Registration],
    read: &crate::fleet::ReceiptRead,
    relay: &mut relay_core::Relay,
    timeout: Duration,
) -> Result<Baseline, GuardError> {
    let (config, name, _) = super::load(program)?;
    let mut store = super::store::Store::open(&config.state_path)?;
    let prior = store
        .roster(&entry.coordinator, &name)?
        .ok_or_else(|| source("explicit current roster adoption is required"))?;
    let deadline = Deadline::new(timeout);
    let mut plans = BTreeMap::new();
    for lane in &scope.lanes {
        deadline.step(relay)?;
        let plan = relay
            .assignment(&lane.address)
            .map_err(|error| source(&error.to_string()))?;
        plans.insert(lane.address.to_lowercase(), plan);
    }
    let (cursor, events, identity_now) = transitions(relay, &deadline, &prior.assignment_cursor)?;
    let mut next = super::roster::verify_current(
        &prior,
        entry,
        &scope.guard_revision(),
        super::roster::NativeRoster {
            registrations: agents,
            observed_at_ms: identity_now,
        },
        &plans,
        coverage(read)?,
        &events,
    )?;
    next.assignment_cursor = cursor;
    deadline.step(relay)?;
    store.advance_roster(&entry.coordinator, &name, &prior, &next)?;
    Ok(next.baseline)
}

#[implements("FR-054-AC-11")]
fn validate_reply_extras(
    roster: &Roster,
    replies: &BTreeMap<String, &relay_core::StatusReply>,
    orders: &[relay_core::receipts::OrderState],
    coverage: &crate::fleet::RetainedOrderCoverage,
) -> Result<(), GuardError> {
    for lane in &roster.lanes {
        let reply = replies
            .get(&lane.lane.to_lowercase())
            .ok_or_else(|| source("worker reply absent"))?;
        for ticket in &reply.tickets {
            if !lane
                .tickets()
                .any(|held| held.eq_ignore_ascii_case(ticket.as_str()))
                && !release_covers_ticket(roster, &lane.lane, ticket.as_str(), orders, coverage)
            {
                return Err(source(
                    "reply extra ticket requires exact released-order evidence; recently completed prose is not disposition",
                ));
            }
        }
    }
    Ok(())
}

#[implements("FR-054-AC-11")]
fn release_covers_ticket(
    roster: &Roster,
    lane: &str,
    ticket: &str,
    orders: &[relay_core::receipts::OrderState],
    coverage: &crate::fleet::RetainedOrderCoverage,
) -> bool {
    roster.released_orders.iter().any(|released| {
        released.lane.eq_ignore_ascii_case(lane)
            && (orders.iter().any(|order| {
                order.order_id == released.order_id
                    && order
                        .expect_ticket
                        .as_deref()
                        .is_some_and(|expected| expected.eq_ignore_ascii_case(ticket))
            }) || coverage.historical_gaps.iter().any(|gap| match gap {
                crate::fleet::RetainedOrderHistoricalGap::BeforeRetainedWindow { .. } => false,
                crate::fleet::RetainedOrderHistoricalGap::OutstandingOrderMissing { order } => {
                    order.original_id == released.order_id
                        && order
                            .expect_ticket
                            .as_deref()
                            .is_some_and(|expected| expected.eq_ignore_ascii_case(ticket))
                }
            }))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-054-AC-11")]
    fn status_authority_evidence_can_cover_one_existing_thirty_minute_wake_without_renewal() {
        let now = 4_000_000;
        assert!(fresh(
            u64::try_from(now - 30 * 60_000).expect("timestamp"),
            now
        ));
        assert!(!fresh(
            u64::try_from(now - 46 * 60_000).expect("timestamp"),
            now
        ));
        assert!(!fresh(u64::try_from(now + 1).expect("timestamp"), now));
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn exact_released_association_allows_transfer_without_releasing_new_owner_or_later_order() {
        let mut roster: Roster = serde_json::from_value(serde_json::json!({
            "schema_version":1,"status_request_ids":["current-1"],"complete_held_and_queued":true,"staffing_paused":true,
            "lanes":[
                {"lane":"draco:qsl:old","worker_session_id":"old-sid","status_agent":"old","held_tickets":[],"queued_tickets":[],"evidence_refs":["reply:old"],"expected_plan_version":{"state":"version","version":1}},
                {"lane":"draco:qsl:new","worker_session_id":"new-sid","status_agent":"new","held_tickets":["QSL-1"],"queued_tickets":[],"evidence_refs":["reply:new"],"expected_plan_version":{"state":"never_written"}}
            ],
            "released_orders":[{"order_id":"old-order","lane":"draco:qsl:old","worker_session_id":"old-sid","evidence_refs":["transfer:old-to-new"]}]
        })).expect("coordinator assertion");
        roster.validate().expect("complete transferred roster");
        let order = relay_core::receipts::OrderState {
            receipt_state: Some("acted".into()),
            order_id: "old-order".into(),
            sender: "draco:qsl:arch".into(),
            recipient: "draco:qsl:old".into(),
            receipt_target: "old".into(),
            expect_ticket: Some("QSL-1".into()),
            ack_ms: 1000,
            deadline_at: 900,
            enqueued_at_ms: 800,
            delivered_at_ms: Some(810),
            acted_at_ms: Some(820),
            state: "acted".into(),
            expired: false,
        };
        let coverage = crate::fleet::RetainedOrderCoverage {
            available: true,
            since_ms: 100,
            until_ms: 1000,
            oldest_available_ms: Some(100),
            skipped: 0,
            unavailable_reason: None,
            historical_gaps: Vec::new(),
        };
        validate_orders(&roster, std::slice::from_ref(&order), &coverage, Some(1000))
            .expect("exact old association released; new owner still holds ticket");
        let mut later = order.clone();
        later.order_id = "later-order".into();
        later.enqueued_at_ms = 1100;
        assert!(
            validate_orders(&roster, &[order.clone(), later], &coverage, Some(1000)).is_err(),
            "later same-ticket order is not silently released"
        );
        roster.lanes[0].held_tickets.push("QSL-1".into());
        assert!(
            validate_orders(&roster, &[order], &coverage, Some(1000)).is_err(),
            "same old association cannot remain held and released"
        );
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn saved_plan_uses_exact_ticket_id_instead_of_url_reference() {
        let plan = AssignmentList {
            lane: "draco:qsl:code".into(),
            version: 4,
            written_at_ms: 1000,
            tickets: vec![AssignedTicket {
                id: "QSL-42".into(),
                reference: "https://linear.app/agent-ix/issue/QSL-42/name".into(),
            }],
        };
        assert_eq!(saved(&plan).tickets, ["QSL-42"]);
    }

    const NOW: i64 = 10_000_000;

    fn agent(session: &str) -> relay_core::AgentName {
        relay_core::AgentName::for_session(
            &"draco".parse().expect("machine"),
            &session.parse().expect("session"),
        )
    }

    fn at(offset_minutes: i64) -> u64 {
        u64::try_from(NOW - offset_minutes * 60_000).expect("timestamp")
    }

    fn reply(request: &str, agent: &relay_core::AgentName, at_ms: u64) -> relay_core::StatusReply {
        relay_core::StatusReply {
            request_id: request.parse().expect("request id"),
            agent: agent.clone(),
            tickets: Vec::new(),
            pull_requests: Vec::new(),
            blocker_ticket_ids: Vec::new(),
            lane_state: relay_core::LaneState::Active,
            spare_coder_slots: 0,
            owner_decisions: Vec::new(),
            submitted_at_ms: at_ms,
        }
    }

    fn snapshot(
        id: &str,
        requester: &relay_core::AgentName,
        created_ms: u64,
        replies: &[(&relay_core::AgentName, u64)],
    ) -> RequestSnapshot {
        (
            relay_core::StatusRequest {
                id: id.parse().expect("request id"),
                requester: requester.clone(),
                expected_agents: replies.iter().map(|(agent, _)| (*agent).clone()).collect(),
                created_at_ms: created_ms,
            },
            replies
                .iter()
                .map(|(agent, at_ms)| reply(id, agent, *at_ms))
                .collect(),
        )
    }

    fn two_lane_roster(a: &relay_core::AgentName, b: &relay_core::AgentName) -> Roster {
        serde_json::from_value(serde_json::json!({
            "schema_version":1,"status_request_ids":["request-a","request-b"],
            "complete_held_and_queued":true,"staffing_paused":true,
            "lanes":[
                {"lane":"draco:qsl:a","worker_session_id":"sid-a","status_agent":a,"held_tickets":[],"queued_tickets":[],"evidence_refs":["reply:a"],"expected_plan_version":{"state":"never_written"}},
                {"lane":"draco:qsl:b","worker_session_id":"sid-b","status_agent":b,"held_tickets":[],"queued_tickets":[],"evidence_refs":["reply:b"],"expected_plan_version":{"state":"never_written"}}
            ],
            "released_orders":[]
        }))
        .expect("roster")
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn two_coordinator_requests_covering_disjoint_lanes_complete_the_roster() {
        let coordinator = agent("coordinator");
        let (a, b) = (agent("lane-a"), agent("lane-b"));
        let snapshots = [
            snapshot("request-a", &coordinator, at(40), &[(&a, at(30))]),
            snapshot("request-b", &coordinator, at(10), &[(&b, at(5))]),
        ];
        let replies = complete_replies(&coordinator, &two_lane_roster(&a, &b), &snapshots, NOW)
            .expect("each lane answered one of the requests");
        assert_eq!(replies["draco:qsl:a"].request_id.as_str(), "request-a");
        assert_eq!(replies["draco:qsl:b"].request_id.as_str(), "request-b");
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn the_freshest_reply_of_a_lane_is_used() {
        let coordinator = agent("coordinator");
        let a = agent("lane-a");
        let snapshots = [
            snapshot("request-a", &coordinator, at(40), &[(&a, at(30))]),
            snapshot("request-b", &coordinator, at(10), &[(&a, at(5))]),
        ];
        let lanes = BTreeMap::from([("draco:qsl:a".to_owned(), a)]);
        let replies = lane_replies(&coordinator, &lanes, &snapshots, NOW);
        assert_eq!(replies["draco:qsl:a"].request_id.as_str(), "request-b");
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn a_lane_with_only_a_stale_reply_refuses_adoption() {
        let coordinator = agent("coordinator");
        let (a, b) = (agent("lane-a"), agent("lane-b"));
        let snapshots = [
            snapshot("request-a", &coordinator, at(50), &[(&a, at(46))]),
            snapshot("request-b", &coordinator, at(10), &[(&b, at(5))]),
        ];
        let error = complete_replies(&coordinator, &two_lane_roster(&a, &b), &snapshots, NOW)
            .expect_err("stale reply is not usable");
        assert!(
            error.to_string().contains("missing: draco:qsl:a"),
            "{error}"
        );
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn a_reply_from_an_old_session_of_the_lane_refuses_adoption() {
        let coordinator = agent("coordinator");
        let (old, current, b) = (agent("lane-a-old"), agent("lane-a"), agent("lane-b"));
        let snapshots = [snapshot(
            "request-a",
            &coordinator,
            at(10),
            &[(&old, at(5)), (&b, at(5))],
        )];
        let error = complete_replies(
            &coordinator,
            &two_lane_roster(&current, &b),
            &snapshots,
            NOW,
        )
        .expect_err("old session reply is not the current session's");
        assert!(
            error.to_string().contains("missing: draco:qsl:a"),
            "{error}"
        );
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn a_request_not_created_by_the_coordinator_is_ignored() {
        let coordinator = agent("coordinator");
        let (a, b) = (agent("lane-a"), agent("lane-b"));
        let snapshots = [
            snapshot("request-a", &agent("someone-else"), at(10), &[(&a, at(5))]),
            snapshot("request-b", &coordinator, at(10), &[(&b, at(5))]),
        ];
        let error = complete_replies(&coordinator, &two_lane_roster(&a, &b), &snapshots, NOW)
            .expect_err("foreign request supplies no reply");
        assert!(
            error.to_string().contains("missing: draco:qsl:a"),
            "{error}"
        );
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn a_reply_before_its_request_or_to_a_stale_request_is_ignored() {
        let coordinator = agent("coordinator");
        let a = agent("lane-a");
        let lanes = BTreeMap::from([("draco:qsl:a".to_owned(), a.clone())]);
        let early = [snapshot("request-a", &coordinator, at(10), &[(&a, at(11))])];
        assert!(lane_replies(&coordinator, &lanes, &early, NOW).is_empty());
        let stale = [snapshot("request-a", &coordinator, at(46), &[(&a, at(5))])];
        assert!(lane_replies(&coordinator, &lanes, &stale, NOW).is_empty());
    }

    #[test]
    #[trace("FR-054-AC-15")]
    fn missing_only_targets_only_lanes_without_a_fresh_reply() {
        let coordinator = agent("coordinator");
        let (a, b, c) = (agent("lane-a"), agent("lane-b"), agent("lane-c"));
        let lanes = BTreeMap::from([
            ("draco:qsl:a".to_owned(), a.clone()),
            ("draco:qsl:b".to_owned(), b.clone()),
            ("draco:qsl:c".to_owned(), c.clone()),
        ]);
        let snapshots = [snapshot(
            "request-a",
            &coordinator,
            at(20),
            &[(&a, at(10)), (&b, at(15))],
        )];
        let answered = lane_replies(&coordinator, &lanes, &snapshots, NOW);
        assert_eq!(status_targets(&lanes, &answered, true), ["draco:qsl:c"]);
        assert_eq!(
            status_targets(&lanes, &answered, false),
            ["draco:qsl:a", "draco:qsl:b", "draco:qsl:c"]
        );
    }

    #[test]
    #[trace("FR-054-AC-11")]
    fn a_reply_from_an_agent_the_request_did_not_ask_is_ignored() {
        let coordinator = agent("coordinator");
        let (a, b) = (agent("lane-a"), agent("lane-b"));
        let mut asked_a = snapshot("request-a", &coordinator, at(10), &[(&a, at(5))]);
        asked_a.1.push(reply("request-a", &b, at(5)));
        let lanes = BTreeMap::from([("draco:qsl:a".to_owned(), a), ("draco:qsl:b".to_owned(), b)]);
        let snapshots = [asked_a];
        let replies = lane_replies(&coordinator, &lanes, &snapshots, NOW);
        assert_eq!(replies.keys().collect::<Vec<_>>(), ["draco:qsl:a"]);
    }

    fn registered(tab: &str, name: &str, sid: &str) -> relay_core::Registration {
        serde_json::from_value(serde_json::json!({"name":name,"machine":"draco","kind":"claude",
            "session_id":sid,"herdr_pane":"w1:p1","last_seen_ms":NOW,
            "place":{"workspace":"qsl","tab":tab,"herdr_ids":{
                "workspace":"w1","tab":"t1","pane":"w1:p1","session_id":sid,"verified_at_ms":NOW}}}))
        .expect("genuine session registration")
    }

    fn native(name: &str, address: &str) -> NativeIdentity {
        serde_json::from_value(
            serde_json::json!({"name":name,"address":address,"source":"location"}),
        )
        .expect("native identity")
    }

    fn named(name: &str) -> relay_core::AgentName {
        serde_json::from_value(serde_json::json!(name)).expect("agent name")
    }

    #[derive(Default)]
    struct FakeSink {
        created: Vec<Vec<relay_core::AgentName>>,
        recorded: Vec<(String, i64)>,
        notified: Vec<relay_core::AgentName>,
    }

    impl StatusRequestSink for FakeSink {
        fn create(
            &mut self,
            requester: &relay_core::AgentName,
            expected: Vec<relay_core::AgentName>,
        ) -> Result<relay_core::StatusRequest, GuardError> {
            self.created.push(expected.clone());
            Ok(relay_core::StatusRequest {
                id: "request-new".parse().expect("request id"),
                requester: requester.clone(),
                expected_agents: expected,
                created_at_ms: at(0),
            })
        }
        fn record(
            &mut self,
            request: &relay_core::StatusRequestId,
            created_at_ms: i64,
        ) -> Result<(), GuardError> {
            self.recorded
                .push((request.as_str().to_owned(), created_at_ms));
            Ok(())
        }
        fn notify(
            &mut self,
            _from: &relay_core::AgentName,
            to: &relay_core::AgentName,
            _request: &relay_core::StatusRequestId,
        ) -> Result<(), String> {
            self.notified.push(to.clone());
            Ok(())
        }
    }

    struct Fixture {
        registrations: Vec<relay_core::Registration>,
        lanes: Vec<String>,
        caller: NativeIdentity,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                registrations: vec![
                    registered("arch", "coordinator", "coordinator-sid"),
                    registered("a", "worker-a", "sid-a"),
                    registered("b", "worker-b", "sid-b"),
                ],
                lanes: vec!["draco:qsl:a".into(), "draco:qsl:b".into()],
                caller: native("draco:qsl:arch", "draco:qsl:arch"),
            }
        }

        fn call<'a>(
            &'a self,
            snapshots: &'a [RequestSnapshot],
            missing_only: bool,
        ) -> StatusRequestCall<'a> {
            StatusRequestCall {
                program: "QSL",
                coordinator: "draco:qsl:arch",
                native: &self.caller,
                pane: Some("w1:p1"),
                registrations: &self.registrations,
                lanes: &self.lanes,
                snapshots,
                missing_only,
                now: NOW,
            }
        }
    }

    #[test]
    #[trace("FR-054-AC-15")]
    fn request_status_refuses_a_caller_other_than_the_coordinator() {
        let mut fixture = Fixture::new();
        fixture.caller = native("draco:qsl:a", "draco:qsl:a");
        let mut sink = FakeSink::default();
        assert!(send_status_request(&fixture.call(&[], false), &mut sink).is_err());
        let fixture = Fixture::new();
        let mut call = fixture.call(&[], false);
        call.pane = Some("w9:p9");
        assert!(send_status_request(&call, &mut sink).is_err());
        assert!(sink.created.is_empty() && sink.recorded.is_empty() && sink.notified.is_empty());
    }

    #[test]
    #[trace("FR-054-AC-15")]
    fn request_status_creates_records_and_announces_one_request() {
        let fixture = Fixture::new();
        let mut sink = FakeSink::default();
        let report = send_status_request(&fixture.call(&[], false), &mut sink).expect("sent");
        assert_eq!(report.request_id.expect("request").as_str(), "request-new");
        assert_eq!(report.asked, ["draco:qsl:a", "draco:qsl:b"]);
        assert_eq!(sink.created, [vec![named("worker-a"), named("worker-b")]]);
        assert_eq!(
            sink.recorded,
            [("request-new".to_owned(), i64::try_from(at(0)).expect("ms"))]
        );
        assert_eq!(sink.notified, [named("worker-a"), named("worker-b")]);
    }

    #[test]
    #[trace("FR-054-AC-15")]
    fn request_status_missing_only_creates_nothing_when_no_lane_is_missing() {
        let fixture = Fixture::new();
        let (a, b) = (named("worker-a"), named("worker-b"));
        let snapshots = [snapshot(
            "request-a",
            &named("coordinator"),
            at(10),
            &[(&a, at(5)), (&b, at(5))],
        )];
        let mut sink = FakeSink::default();
        let report =
            send_status_request(&fixture.call(&snapshots, true), &mut sink).expect("decided");
        assert!(report.request_id.is_none() && report.asked.is_empty());
        assert!(sink.created.is_empty() && sink.recorded.is_empty() && sink.notified.is_empty());
    }

    #[test]
    #[trace("FR-054-AC-15")]
    fn request_status_missing_only_asks_only_missing_lanes() {
        let fixture = Fixture::new();
        let a = named("worker-a");
        let snapshots = [snapshot(
            "request-a",
            &named("coordinator"),
            at(10),
            &[(&a, at(5))],
        )];
        let mut sink = FakeSink::default();
        let report = send_status_request(&fixture.call(&snapshots, true), &mut sink).expect("sent");
        assert_eq!(report.asked, ["draco:qsl:b"]);
        assert_eq!(sink.created, [vec![named("worker-b")]]);
    }

    #[test]
    #[trace("FR-054-AC-15")]
    fn request_status_lists_unbound_lanes_and_does_not_ask_them() {
        let mut fixture = Fixture::new();
        fixture.lanes.push("draco:qsl:gone".into());
        let mut sink = FakeSink::default();
        let report = send_status_request(&fixture.call(&[], false), &mut sink).expect("sent");
        assert_eq!(report.unbound, ["draco:qsl:gone"]);
        assert_eq!(report.asked, ["draco:qsl:a", "draco:qsl:b"]);
        assert_eq!(sink.created, [vec![named("worker-a"), named("worker-b")]]);
    }
}
