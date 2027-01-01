// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Single Rust representation of the published SWM-1545 operating bindings. The source adapter
//! still verifies the official module schema, approved revision and owning semantic-model joins.
//! Decoding these supplemental bindings grants no actor or effect authority.

use std::collections::BTreeSet;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::{Validate, error::ContractError, text};

/// Original owning transition guard mode.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineGuardMode {
    /// The existing row is unconditional.
    Unconditional,
    /// The existing row names a clause.
    Clause,
}

/// Closed response to unavailable owner evidence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MachineUnknownDisposition {
    /// Refuse the guarded move.
    Refuse,
    /// Wait for the exact missing source.
    WaitForEvidence,
    /// Preserve custody through reconciliation.
    Reconcile,
}

/// Existing local actor and its qualified authority declaration.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MachineActorBinding {
    /// Original local identifier.
    pub id: String,
    /// Authority SemanticId.
    pub authority: String,
}

/// Supplemental binding for one existing owning semantic transition.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MachineTransitionBinding {
    /// Actual stable source row ID, never an index or tuple hash.
    pub id: String,
    /// Exact operation joining one semantic trigger row.
    pub operation: String,
    /// Admitted event SemanticId.
    pub event: String,
    /// Existing local actor identifier.
    pub actor: String,
    /// Declared guard mode.
    pub guard_mode: MachineGuardMode,
    /// Effect SemanticIds; parsing does not grant permission.
    pub permitted_effects: Vec<String>,
    /// Completion event SemanticIds.
    pub emitted_events: Vec<String>,
}

/// Actual source and optional freshness rule for a guard fact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MachineGuardEvidence {
    /// Existing fact SemanticId.
    pub fact: String,
    /// Actual owning producer SemanticId.
    pub authority: String,
    /// Independently declared freshness rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub freshness_rule: Option<String>,
}

/// Named guard and its exact source requirements.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MachineGuardBinding {
    /// Existing clause identifier.
    pub clause: String,
    /// Original attributable sources.
    pub evidence: Vec<MachineGuardEvidence>,
    /// Declared unknown behavior.
    pub on_unknown: MachineUnknownDisposition,
}

/// Original clock declaration, without converting foreign clock readings.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MachineClockBinding {
    /// Existing local identifier.
    pub id: String,
    /// Clock owner SemanticId.
    pub authority: String,
    /// Original start event.
    pub starts_on: String,
    /// Original expiry event.
    pub expires_as: String,
    /// Owner rule defining source, domain, lifetime, scope and replacement.
    pub duration_rule: String,
    /// Original cancellation events.
    pub cancel_on: Vec<String>,
}

/// Supplemental bindings; the owning typed model supplies pre/post/guard rows separately.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MachineOperatingContract {
    /// Machine owner SemanticId.
    pub owner: String,
    /// Subject SemanticId.
    pub subject: String,
    /// Common contract SemanticId.
    pub common_contract: String,
    /// Common revision, separate from the owning model revision.
    pub common_revision: String,
    /// Existing initial state.
    pub initial_state: String,
    /// Existing terminal states.
    pub terminal_states: Vec<String>,
    /// Original actors.
    pub actors: Vec<MachineActorBinding>,
    /// Original transition bindings.
    pub transitions: Vec<MachineTransitionBinding>,
    /// Original guard/source bindings.
    pub guards: Vec<MachineGuardBinding>,
    /// Original clocks.
    pub clocks: Vec<MachineClockBinding>,
}

fn unique(values: &[String]) -> Result<(), ContractError> {
    if values.len() > 4096 {
        return Err(ContractError::invalid(
            "machine reference count exceeds its bound",
        ));
    }
    let mut seen = BTreeSet::new();
    for value in values {
        text(value)?;
        if !seen.insert(value) {
            return Err(ContractError::invalid("duplicate machine reference"));
        }
    }
    Ok(())
}

impl Validate for MachineOperatingContract {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        for value in [
            &self.owner,
            &self.subject,
            &self.common_contract,
            &self.common_revision,
            &self.initial_state,
        ] {
            text(value)?;
        }
        unique(&self.terminal_states)?;
        if self.actors.is_empty()
            || self.transitions.is_empty()
            || self.actors.len() > 4096
            || self.transitions.len() > 4096
            || self.guards.len() > 4096
            || self.clocks.len() > 4096
        {
            return Err(ContractError::invalid(
                "machine binding count is empty or exceeds its bound",
            ));
        }
        let mut actors = BTreeSet::new();
        for actor in &self.actors {
            text(&actor.id)?;
            text(&actor.authority)?;
            if !actors.insert(&actor.id) {
                return Err(ContractError::invalid("duplicate machine actor"));
            }
        }
        let mut rows = BTreeSet::new();
        let mut operations = BTreeSet::new();
        for row in &self.transitions {
            for value in [&row.id, &row.operation, &row.event, &row.actor] {
                text(value)?;
            }
            if !rows.insert(&row.id)
                || !operations.insert(&row.operation)
                || !actors.contains(&row.actor)
            {
                return Err(ContractError::invalid(
                    "machine transition identity or actor is inconsistent",
                ));
            }
            unique(&row.permitted_effects)?;
            unique(&row.emitted_events)?;
        }
        let mut clauses = BTreeSet::new();
        for guard in &self.guards {
            text(&guard.clause)?;
            if !clauses.insert(&guard.clause)
                || guard.evidence.is_empty()
                || guard.evidence.len() > 4096
            {
                return Err(ContractError::invalid(
                    "machine guard clause or evidence is inconsistent",
                ));
            }
            for evidence in &guard.evidence {
                text(&evidence.fact)?;
                text(&evidence.authority)?;
                if let Some(rule) = &evidence.freshness_rule {
                    text(rule)?;
                }
            }
        }
        let mut clocks = BTreeSet::new();
        for clock in &self.clocks {
            for value in [
                &clock.id,
                &clock.authority,
                &clock.starts_on,
                &clock.expires_as,
                &clock.duration_rule,
            ] {
                text(value)?;
            }
            if !clocks.insert(&clock.id) {
                return Err(ContractError::invalid("duplicate machine clock"));
            }
            unique(&clock.cancel_on)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

/// WorkRequest verification and attributed criterion contracts.
pub mod feature;
/// Original forecast populations, clocks and outcome contracts.
pub mod forecast;
/// Immutable improvement evidence exchanged with the Board owner.
pub mod improvement;
/// Original-key duty request and principal contracts.
pub mod obligation;
