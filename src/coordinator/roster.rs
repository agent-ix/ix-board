// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Explicit coordinator assertions of current ownership, separate from ticket disposition.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::GuardError;

const MAX_ROSTER_BYTES: u64 = 1_048_576;
pub(super) const STATUS_FRESH_MS: i64 = 45 * 60_000;
/// Most status requests one roster may name.
pub(super) const MAX_STATUS_REQUESTS: usize = 16;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Roster {
    pub schema_version: u32,
    /// Coordinator status requests whose replies support the roster; replies are matched per lane.
    pub status_request_ids: Vec<relay_core::StatusRequestId>,
    pub complete_held_and_queued: bool,
    pub staffing_paused: bool,
    pub lanes: Vec<RosterLane>,
    pub released_orders: Vec<ReleasedOrder>,
    /// Read-only setup context; adoption always rereads sources and never trusts this as authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft_evidence: Option<DraftEvidence>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DraftEvidence {
    /// The freshest current-session reply used for each lane, keyed by lane; each names its
    /// request.
    pub lane_replies: BTreeMap<String, relay_core::StatusReply>,
    pub current_plans: BTreeMap<String, Option<VerifiedPlan>>,
    pub retained_orders: Vec<relay_core::receipts::OrderState>,
    pub historical_order_gaps: Vec<String>,
    pub missing: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RosterLane {
    pub lane: String,
    pub worker_session_id: String,
    pub status_agent: relay_core::AgentName,
    pub held_tickets: Vec<String>,
    pub queued_tickets: Vec<String>,
    pub evidence_refs: Vec<String>,
    pub expected_plan_version: ExpectedPlanVersion,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(tag = "state", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum ExpectedPlanVersion {
    NeverWritten,
    Version { version: u64 },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReleasedOrder {
    pub order_id: String,
    pub lane: String,
    pub worker_session_id: String,
    pub evidence_refs: Vec<String>,
}

/// Immutable current-roster adoption evidence. Verification progress never renews its epoch.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Baseline {
    pub schema_version: u32,
    pub coordinator: String,
    pub coordinator_session_id: String,
    pub scope_revision: String,
    pub adopted_at_ms: i64,
    pub retained_lower_ms: i64,
    pub roster: Roster,
    pub plans: BTreeMap<String, VerifiedPlan>,
    pub assignment_cursor: String,
    pub proof_hash: String,
}

/// Last verified transition position; adoption evidence remains immutable.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct VerifiedPlan {
    pub version: u64,
    pub written_at_ms: i64,
    pub tickets: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RosterState {
    pub baseline: Baseline,
    pub verified_plans: BTreeMap<String, VerifiedPlan>,
    pub assignment_cursor: String,
}

pub(super) struct NativeRoster<'a> {
    pub registrations: &'a [relay_core::Registration],
    pub observed_at_ms: i64,
}

#[implements("FR-054-AC-11")]
pub(super) fn verify_current(
    state: &RosterState,
    entry: &super::Program,
    revision: &str,
    identity: NativeRoster<'_>,
    plans: &BTreeMap<String, Option<relay_core::assignment::AssignmentList>>,
    coverage: &crate::fleet::RetainedOrderCoverage,
    transitions: &[relay_core::assignment::AssignTransition],
) -> Result<RosterState, GuardError> {
    let baseline = &state.baseline;
    let mut unhashed = baseline.clone();
    unhashed.proof_hash.clear();
    if baseline.schema_version != 1
        || baseline.proof_hash != super::digest(&unhashed)?
        || baseline.scope_revision != revision
        || !baseline
            .coordinator
            .eq_ignore_ascii_case(&entry.coordinator)
        || !coverage.is_complete()
        || coverage.since_ms > baseline.adopted_at_ms
        || coverage.until_ms < baseline.adopted_at_ms
    {
        return Err(invalid(
            "ownership baseline identity, retained window or proof has expired",
        ));
    }
    let coordinator = super::live::verified_registration(
        identity.registrations,
        &entry.coordinator,
        identity.observed_at_ms,
    )
    .ok_or_else(|| invalid("coordinator binding unavailable for baseline"))?;
    if coordinator.session_id.as_ref().map(|sid| sid.as_str())
        != Some(baseline.coordinator_session_id.as_str())
    {
        return Err(invalid(
            "new coordinator SID requires explicit roster adoption",
        ));
    }
    for lane in &baseline.roster.lanes {
        let registration = super::live::verified_registration(
            identity.registrations,
            &lane.lane,
            identity.observed_at_ms,
        )
        .ok_or_else(|| invalid("worker binding unavailable for baseline"))?;
        if registration.session_id.as_ref().map(|sid| sid.as_str())
            != Some(lane.worker_session_id.as_str())
            || registration.name != lane.status_agent
        {
            return Err(invalid("worker identity changed since roster adoption"));
        }
    }
    let mut verified = state.clone();
    for event in transitions {
        let Some(plan) = verified.verified_plans.get_mut(&event.lane.to_lowercase()) else {
            continue;
        };
        if !event.writer.eq_ignore_ascii_case(&entry.coordinator)
            || !matches!(event.op.as_str(), "set" | "append" | "remove" | "reorder")
            || event.version != plan.version.saturating_add(1)
            || event.at_ms < baseline.adopted_at_ms
            || event.at_ms > coverage.until_ms
        {
            return Err(invalid(
                "assignment transition gap, unknown writer, move or uncovered update",
            ));
        }
        plan.version = event.version;
        plan.written_at_ms = event.at_ms;
        plan.tickets = event
            .tickets
            .iter()
            .map(|ticket| ticket.to_uppercase())
            .collect();
    }
    for (lane, expected) in &verified.verified_plans {
        let actual = plans.get(lane).and_then(Option::as_ref).ok_or_else(|| {
            invalid("an explicit per-lane plan is missing; empty must be verified")
        })?;
        let actual = super::adoption::saved(actual);
        if actual.version != expected.version
            || actual.tickets != expected.tickets
            || actual.written_at_ms != expected.written_at_ms
            || actual.written_at_ms > coverage.until_ms
        {
            return Err(invalid(
                "current plan does not match the complete validated transition chain",
            ));
        }
    }
    Ok(verified)
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AdoptionReport {
    pub schema_version: u32,
    pub adopted: bool,
    pub program: String,
    pub baseline: Option<Baseline>,
    pub written_lanes: Vec<String>,
    pub errors: Vec<String>,
}

impl RosterLane {
    #[implements("FR-054-AC-11")]
    pub(super) fn matches_plan(
        &self,
        plan: Option<&relay_core::assignment::AssignmentList>,
    ) -> bool {
        match (self.expected_plan_version, plan) {
            (ExpectedPlanVersion::NeverWritten, None) => true,
            (ExpectedPlanVersion::Version { version }, Some(plan)) => version == plan.version,
            (ExpectedPlanVersion::NeverWritten, Some(_))
            | (ExpectedPlanVersion::Version { .. }, None) => false,
        }
    }
}

impl Roster {
    #[implements("FR-054-AC-11")]
    pub(super) fn read(path: &Path) -> Result<Self, GuardError> {
        use std::io::Read;
        let file = std::fs::File::open(path)
            .map_err(|error| GuardError::Configuration(error.to_string()))?;
        let mut bytes = Vec::new();
        file.take(MAX_ROSTER_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| GuardError::Configuration(error.to_string()))?;
        if bytes.len() > MAX_ROSTER_BYTES as usize {
            return Err(invalid("roster exceeds 1MiB"));
        }
        let roster: Self =
            serde_json::from_slice(&bytes).map_err(|error| invalid(&error.to_string()))?;
        roster.validate()?;
        Ok(roster)
    }

    #[implements("FR-054-AC-11")]
    pub(super) fn validate(&self) -> Result<(), GuardError> {
        if self.schema_version != 1
            || !self.complete_held_and_queued
            || !self.staffing_paused
            || self.lanes.is_empty()
            || self.lanes.len() > 128
            || self.released_orders.len() > 4096
        {
            return Err(invalid(
                "roster requires v1, complete held/queued assertion, paused staffing and 1..128 lanes",
            ));
        }
        let requests = self
            .status_request_ids
            .iter()
            .map(relay_core::StatusRequestId::as_str)
            .collect::<BTreeSet<_>>();
        if requests.is_empty()
            || requests.len() != self.status_request_ids.len()
            || requests.len() > MAX_STATUS_REQUESTS
        {
            return Err(invalid("roster requires 1..16 unique status request IDs"));
        }
        let mut lanes = BTreeSet::new();
        for lane in &self.lanes {
            let mut tickets = BTreeSet::new();
            if !crate::relay_address::is_valid(&lane.lane)
                || !lanes.insert(lane.lane.to_lowercase())
                || lane.worker_session_id.is_empty()
                || lane.worker_session_id.len() > 256
                || lane.held_tickets.len() + lane.queued_tickets.len() > 50
            {
                return Err(invalid("roster lane identity or queue bound is invalid"));
            }
            evidence(&lane.evidence_refs)?;
            for ticket in lane.tickets() {
                let normalized = ticket.to_uppercase();
                let valid = normalized.split_once('-').is_some_and(|(team, number)| {
                    !team.is_empty()
                        && team.bytes().all(|byte| byte.is_ascii_alphanumeric())
                        && !number.is_empty()
                        && number.bytes().all(|byte| byte.is_ascii_digit())
                });
                if !valid || normalized.len() > 64 || !tickets.insert(normalized) {
                    return Err(invalid(
                        "held/queued tickets require unique exact IDs within each lane",
                    ));
                }
            }
        }
        let mut released = BTreeSet::new();
        for order in &self.released_orders {
            if order.order_id.is_empty()
                || order.order_id.len() > 64
                || !released.insert(&order.order_id)
                || !self.lanes.iter().any(|lane| {
                    lane.lane.eq_ignore_ascii_case(&order.lane)
                        && lane.worker_session_id == order.worker_session_id
                })
            {
                return Err(invalid(
                    "released order requires an exact unique order and current roster lane/session",
                ));
            }
            evidence(&order.evidence_refs)?;
        }
        Ok(())
    }
}

impl RosterLane {
    #[implements("FR-054-AC-11")]
    pub(super) fn tickets(&self) -> impl Iterator<Item = &str> {
        self.held_tickets
            .iter()
            .chain(&self.queued_tickets)
            .map(String::as_str)
    }
}

#[implements("FR-054-AC-11")]
fn evidence(values: &[String]) -> Result<(), GuardError> {
    if values.is_empty()
        || values.len() > 64
        || values.iter().any(|value| {
            value.trim().is_empty() || value.len() > 512 || value.chars().any(char::is_control)
        })
    {
        return Err(invalid(
            "each assertion requires 1..64 bounded evidence references",
        ));
    }
    Ok(())
}

fn invalid(reason: &str) -> GuardError {
    GuardError::Configuration(format!("roster adoption: {reason}"))
}

#[cfg(test)]
#[path = "roster_tests.rs"]
mod tests;
