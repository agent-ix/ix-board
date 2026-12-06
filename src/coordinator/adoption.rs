// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded explicit adoption of a coordinator-verified current ownership roster.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{Duration, Instant};

use crate::relay_identity::NativeIdentity;
use ix_trace_rs::implements;
use relay_core::assignment::{AssignWrite, AssignWriter, AssignedTicket, AssignmentList};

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

#[implements("FR-054-AC-11")]
pub(super) fn draft(
    program: &str,
    request_id: &str,
    timeout: Duration,
) -> Result<Roster, GuardError> {
    let deadline = Deadline::new(timeout);
    let (_, _, entry) = super::load(program)?;
    let scope = crate::program_review::ProgramScope::load(&entry.scope)
        .map_err(|error| source(&error.to_string()))?;
    let id: relay_core::StatusRequestId = request_id
        .parse()
        .map_err(|error: relay_core::StatusError| source(&error.to_string()))?;
    let mut relay = super::live::connect(timeout)?;
    let agents = relay.agents().map_err(|error| source(&error.to_string()))?;
    deadline.step(&mut relay)?;
    let now = relay
        .lane_lists()
        .map_err(|error| source(&error.to_string()))?
        .now_ms;
    deadline.step(&mut relay)?;
    let status = relay
        .status_snapshot(&id)
        .map_err(|error| source(&error.to_string()))?;
    let mut evidence = DraftEvidence {
        worker_status: Vec::new(),
        current_plans: BTreeMap::new(),
        retained_orders: Vec::new(),
        historical_order_gaps: Vec::new(),
        missing: Vec::new(),
    };
    if let Some((request, replies)) = status {
        if !fresh(request.created_at_ms, now) {
            evidence
                .missing
                .push("status request is stale or future dated".into());
        }
        evidence.worker_status = replies;
    } else {
        evidence.missing.push("status request is missing".into());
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
        if !evidence
            .worker_status
            .iter()
            .any(|reply| reply.agent == registration.name && fresh(reply.submitted_at_ms, now))
        {
            evidence.missing.push(format!(
                "{address}: fresh structured status reply is missing"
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
        status_request_id: id,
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
    require_native_caller(coordinator, &entry.coordinator, &native)?;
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
    require_native_caller(final_coordinator, &entry.coordinator, &final_native)?;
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

#[implements("FR-054-AC-11")]
fn require_native_caller(
    registration: &relay_core::Registration,
    coordinator: &str,
    native: &NativeIdentity,
) -> Result<(), GuardError> {
    let pane = std::env::var("HERDR_PANE_ID").ok();
    if !native.matches(registration, coordinator, pane.as_deref()) {
        return Err(source(
            "adoption requires the configured coordinator's genuine current native session and pane",
        ));
    }
    Ok(())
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
        &super::digest(scope)?,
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
    replies: &[relay_core::StatusReply],
    orders: &[relay_core::receipts::OrderState],
    coverage: &crate::fleet::RetainedOrderCoverage,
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
            "schema_version":1,"status_request_id":"current-1","complete_held_and_queued":true,"staffing_paused":true,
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
}
