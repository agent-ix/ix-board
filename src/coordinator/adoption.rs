// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded explicit adoption of a coordinator-verified current ownership roster.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use ix_trace_rs::implements;
use relay_core::assignment::{AssignWrite, AssignWriter, AssignedTicket, AssignmentList};

use super::GuardError;
use super::roster::{AdoptionReport, Baseline, Roster, RosterState, STATUS_FRESH_MS, VerifiedPlan};

pub(super) struct Deadline(Instant);
impl Deadline {
    pub(super) fn new(timeout: Duration) -> Self {
        Self(Instant::now() + timeout)
    }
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
    let now = relay
        .assignment_events("0-0", 1)
        .map_err(|error| source(&error.to_string()))?
        .observed_at_ms;
    deadline.step(&mut relay)?;
    let agents = relay.agents().map_err(|error| source(&error.to_string()))?;
    let coordinator =
        super::live::verified_registration(&agents.registrations, &entry.coordinator, now)
            .ok_or_else(|| source("configured coordinator has no unique genuine native binding"))?;
    require_native_caller(coordinator)?;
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
    deadline.step(&mut relay)?;
    let (request, replies) = relay
        .status_snapshot(&roster.status_request_id)
        .map_err(|error| source(&error.to_string()))?
        .ok_or_else(|| source("status request is missing or expired"))?;
    if request.requester != coordinator.name
        || !fresh(request.created_at_ms, now)
        || request
            .expected_agents
            .iter()
            .map(|agent| agent.as_str())
            .collect::<BTreeSet<_>>()
            .len()
            != roster.lanes.len()
        || request
            .expected_agents
            .iter()
            .any(|agent| !roster.lanes.iter().any(|lane| &lane.status_agent == agent))
    {
        return Err(source(
            "fresh status request must be owned by the genuine coordinator and cover the exact roster",
        ));
    }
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
            .iter()
            .find(|reply| reply.agent == lane.status_agent)
            .ok_or_else(|| source("complete fresh worker status replies are required"))?;
        if !fresh(reply.submitted_at_ms, now) || reply.submitted_at_ms < request.created_at_ms {
            return Err(source("worker status reply is stale or precedes request"));
        }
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
    validate_orders(&roster, &orders.orders, None)?;
    validate_reply_extras(&roster, &replies, &orders.orders)?;
    if !orders.coverage.is_complete() {
        return Err(source(
            "complete retained order window is required for adoption",
        ));
    }
    let settings = relay_core::config::load_core(relay_core::config::CoreFlags::default())
        .map_err(|error| source(&error.to_string()))?;
    let file = relay_core::config::load_file()
        .map_err(|error| source(&error.to_string()))?
        .unwrap_or_default();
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
    super::store::Store::begin_refresh(&config.state_path, &entry.coordinator, &name)?;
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
    validate_orders(&roster, &post_orders.orders, Some(epoch))?;
    deadline.step(&mut relay)?;
    let final_agents = relay.agents().map_err(|error| source(&error.to_string()))?;
    let final_coordinator =
        super::live::verified_registration(&final_agents.registrations, &entry.coordinator, epoch)
            .ok_or_else(|| source("coordinator binding changed during adoption"))?;
    if final_coordinator
        .session_id
        .as_ref()
        .map(|sid| sid.as_str())
        != Some(coordinator_sid.as_str())
    {
        return Err(source("coordinator SID changed during adoption"));
    }
    require_native_caller(final_coordinator)?;
    for lane in &roster.lanes {
        let worker =
            super::live::verified_registration(&final_agents.registrations, &lane.lane, epoch)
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
        scope_revision: super::digest(&scope)?,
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

#[implements("FR-054-AC-11")]
fn require_native_caller(registration: &relay_core::Registration) -> Result<(), GuardError> {
    let session = [
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDE_SESSION_ID",
        "CODEX_THREAD_ID",
    ]
    .into_iter()
    .filter_map(|key| std::env::var(key).ok())
    .collect::<Vec<_>>();
    let pane = std::env::var("HERDR_PANE_ID").ok();
    if !registration
        .session_id
        .as_ref()
        .is_some_and(|sid| session.iter().any(|candidate| candidate == sid.as_str()))
        || registration.herdr_pane.as_ref().map(|id| id.as_str()) != pane.as_deref()
    {
        return Err(source(
            "adoption requires the configured coordinator's genuine current native session and pane",
        ));
    }
    Ok(())
}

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
    epoch: Option<i64>,
) -> Result<(), GuardError> {
    let mut releases = BTreeSet::new();
    for order in orders {
        let Some(lane) = roster
            .lanes
            .iter()
            .find(|lane| lane.lane.eq_ignore_ascii_case(&order.recipient))
        else {
            continue;
        };
        let expected = order
            .expect_ticket
            .as_deref()
            .ok_or_else(|| source("scoped ticketless order cannot be adopted in v1"))?;
        let held = lane
            .tickets()
            .any(|ticket| ticket.eq_ignore_ascii_case(expected));
        let released = roster.released_orders.iter().find(|released| {
            released.order_id == order.order_id
                && released.lane.eq_ignore_ascii_case(&lane.lane)
                && released.worker_session_id == lane.worker_session_id
        });
        if let Some(released) = released {
            if epoch.is_some_and(|epoch| order.enqueued_at_ms > epoch)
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
    let (cursor, events, _) = transitions(relay, &deadline, &prior.assignment_cursor)?;
    let mut next = super::roster::verify_current(
        &prior,
        entry,
        &super::digest(scope)?,
        agents,
        &plans,
        coverage(read)?,
        &events,
    )?;
    next.assignment_cursor = cursor;
    deadline.step(relay)?;
    store.advance_roster(&entry.coordinator, &name, &prior, &next)?;
    Ok(next.baseline)
}

fn validate_reply_extras(
    roster: &Roster,
    replies: &[relay_core::StatusReply],
    orders: &[relay_core::receipts::OrderState],
) -> Result<(), GuardError> {
    for lane in &roster.lanes {
        let reply = replies
            .iter()
            .find(|reply| reply.agent == lane.status_agent)
            .ok_or_else(|| source("worker reply absent"))?;
        for ticket in &reply.tickets {
            if !lane
                .tickets()
                .any(|held| held.eq_ignore_ascii_case(ticket.as_str()))
                && !roster.released_orders.iter().any(|released| {
                    released.lane.eq_ignore_ascii_case(&lane.lane)
                        && orders.iter().any(|order| {
                            order.order_id == released.order_id
                                && order.expect_ticket.as_deref().is_some_and(|expected| {
                                    expected.eq_ignore_ascii_case(ticket.as_str())
                                })
                        })
                })
            {
                return Err(source(
                    "reply extra ticket requires exact released-order evidence; recently completed prose is not disposition",
                ));
            }
        }
    }
    Ok(())
}
