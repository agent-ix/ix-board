// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Typed lane facts with explicit timestamps and unknown reasons (FR-034).

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::agents::{Probe, WorkerObservation, WorkerState};
use crate::fleet::contract::Fact;
use crate::fleet::contract::ixbuild::BuildOwner;
use crate::fleet::contract::rollout::OpenCall;

/// Session lifecycle facts from the pane's own harness session.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnFacts {
    /// Session id selected from Herdr first, then the relay registration.
    pub session_id: Fact<String>,
    /// Whether the session's top-level turn is open.
    pub turn_open: Fact<bool>,
    /// Start time of the current or latest turn; known absence is `Known(None)`.
    pub turn_started_at: Fact<Option<u64>>,
    /// End time of the latest turn; known absence is `Known(None)`.
    pub turn_ended_at: Fact<Option<u64>>,
    /// Newest record of any type, including token counts.
    pub last_record_at: Fact<Option<u64>>,
    /// Calls that have no matching output yet.
    pub open_tool_calls: Fact<Vec<OpenCall>>,
    /// Active child sessions, complete only when child discovery completed.
    pub live_children: Fact<Vec<WorkerObservation>>,
}

impl TurnFacts {
    /// Binds the first session present in the probe and derives typed lifecycle facts.
    #[implements(
        "FR-034-AC-33",
        "FR-034-AC-34",
        "FR-034-AC-35",
        "FR-034-AC-40",
        "FR-053-AC-1",
        "FR-053-AC-6"
    )]
    pub fn from_probe(
        probe: &Probe,
        herdr_session_id: Option<&str>,
        relay_session_id: Option<&str>,
    ) -> Self {
        let bound = [herdr_session_id, relay_session_id]
            .into_iter()
            .flatten()
            .find_map(|session_id| {
                probe
                    .sessions
                    .get(session_id)
                    .map(|session| (session_id, session))
            });
        let Some((session_id, session)) = bound else {
            return Self::unknown("session_unbound");
        };

        let contract_rule = session
            .parent_lifecycle
            .issues
            .iter()
            .find_map(|issue| contract_rule(issue));
        if let Some(rule) = contract_rule {
            let violation = || {
                crate::fleet::contract::Violation::new(rule, "fleet transcript contract violation")
            };
            return Self {
                session_id: Fact::violated(violation()),
                turn_open: Fact::violated(violation()),
                turn_started_at: Fact::violated(violation()),
                turn_ended_at: Fact::violated(violation()),
                last_record_at: Fact::violated(violation()),
                open_tool_calls: Fact::violated(violation()),
                live_children: Fact::violated(violation()),
            };
        }

        let observed_at = probe.finished_at;
        let lifecycle = &session.parent_lifecycle;
        let history_known = session.transcript_availability.complete;
        let turn_open = match lifecycle.state {
            WorkerState::Running | WorkerState::Waiting
                if lifecycle.execution_ended_at.is_none_or(|ended| {
                    lifecycle
                        .execution_started_at
                        .is_some_and(|started| started > ended)
                }) =>
            {
                Fact::known(true, observed_at)
            }
            WorkerState::Running | WorkerState::Waiting
                if history_known
                    && lifecycle
                        .execution_started_at
                        .zip(lifecycle.execution_ended_at)
                        .is_some_and(|(started, ended)| ended >= started) =>
            {
                Fact::known(false, observed_at)
            }
            WorkerState::Completed | WorkerState::Stopped | WorkerState::Idle
                if lifecycle.state_changed_at.is_some() && history_known =>
            {
                Fact::known(false, observed_at)
            }
            _ => Fact::unavailable("turn_state_unavailable"),
        };
        let turn_started_at = if history_known || lifecycle.execution_started_at.is_some() {
            Fact::known(lifecycle.execution_started_at, observed_at)
        } else {
            Fact::unavailable("turn_start_unavailable")
        };
        let turn_ended_at = if history_known || lifecycle.execution_ended_at.is_some() {
            Fact::known(lifecycle.execution_ended_at, observed_at)
        } else {
            Fact::unavailable("turn_end_unavailable")
        };
        let last_record_at = if history_known || lifecycle.last_activity_at.is_some() {
            Fact::known(lifecycle.last_activity_at, observed_at)
        } else {
            Fact::unavailable("last_record_unavailable")
        };
        let open_tool_calls = if history_known || !lifecycle.calls.is_empty() {
            Fact::known(
                lifecycle
                    .calls
                    .values()
                    .map(|call| OpenCall {
                        name: call.name.clone(),
                        at: call.at,
                    })
                    .collect(),
                observed_at,
            )
        } else {
            Fact::unavailable("open_tool_calls_unavailable")
        };
        let live_children = if session.lifecycle_availability.complete {
            Fact::known(
                session
                    .workers
                    .iter()
                    .filter(|worker| worker.state.is_active())
                    .cloned()
                    .collect(),
                observed_at,
            )
        } else {
            Fact::unavailable("live_children_incomplete")
        };

        Self {
            session_id: Fact::known(session_id.to_owned(), observed_at),
            turn_open,
            turn_started_at,
            turn_ended_at,
            last_record_at,
            open_tool_calls,
            live_children,
        }
    }

    fn unknown(reason: &str) -> Self {
        Self {
            session_id: Fact::unavailable(reason),
            turn_open: Fact::unavailable(reason),
            turn_started_at: Fact::unavailable(reason),
            turn_ended_at: Fact::unavailable(reason),
            last_record_at: Fact::unavailable(reason),
            open_tool_calls: Fact::unavailable(reason),
            live_children: Fact::unavailable(reason),
        }
    }
}

#[implements("FR-053-AC-6")]
fn contract_rule(issue: &str) -> Option<crate::fleet::contract::Rule> {
    use crate::fleet::contract::Rule;
    [
        Rule::RolloutRecordDecode,
        Rule::RolloutSessionMetaMissing,
        Rule::RolloutTurnCloseWithoutOpen,
        Rule::TranscriptRecordDecode,
        Rule::TranscriptIdentityMissing,
        Rule::TranscriptTurnCloseWithoutOpen,
    ]
    .into_iter()
    .find(|rule| rule.as_str() == issue)
}

/// Per-lane configured build owners; a missing key uses the shared lane owner grammar.
pub type OwnerMap = BTreeMap<String, Vec<BuildOwner>>;

/// Whether one parsed ix-build owner belongs to a lane address.
#[implements("FR-034-AC-39")]
pub fn owner_matches_lane(owner: &BuildOwner, lane: &str) -> bool {
    owner.matches_lane(lane)
}

/// Whether an ix-build owner matches one of the lane's explicit owner aliases.
#[implements("FR-034-AC-39")]
pub fn owner_matches_configured(owner: &BuildOwner, configured: &[BuildOwner]) -> bool {
    configured.iter().any(
        |candidate| match (&owner.lane_address, &candidate.lane_address) {
            (Some(owner), Some(candidate)) => owner.eq_ignore_ascii_case(candidate),
            (None, None) => {
                owner.user.eq_ignore_ascii_case(&candidate.user)
                    && owner.host.eq_ignore_ascii_case(&candidate.host)
                    && owner.label.eq_ignore_ascii_case(&candidate.label)
            }
            _ => false,
        },
    )
}

#[cfg(test)]
#[path = "evidence/tests.rs"]
mod tests;
