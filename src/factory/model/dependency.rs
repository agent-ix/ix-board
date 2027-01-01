// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Versioned reasons shared by plan writes, journal replay and delivery projections.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::delivery::{Delivery, Level, Need};

/// A declaration may give another name to a supported subject and evaluator pair.
/// Unsupported revisions never select an evaluator by name alone.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReasonKind {
    /// Program-local kind identity.
    pub id: String,
    /// Immutable revision of the declaration.
    pub revision: u64,
    /// Subject contract.
    pub subject_schema: String,
    /// Version of that contract.
    pub subject_revision: u64,
    /// Whether a specific producer must be identified.
    pub producer_required: bool,
    /// Issuer of the original facts.
    pub evidence_owner: String,
    /// The qualified evaluation rule.
    pub evaluator: String,
    /// Version of the rule.
    pub evaluator_revision: u64,
}

impl ReasonKind {
    /// The built-in FR-097 delivery evaluator permits jointly supplied work and marks.
    #[must_use]
    #[implements("FR-097-AC-11")]
    pub fn supports_delivery(&self) -> bool {
        !self.id.trim().is_empty()
            && self.revision > 0
            && self.subject_schema == "deliverable"
            && self.subject_revision == 1
            && !self.producer_required
            && self.evidence_owner == "M04"
            && self.evaluator == "FR-097"
            && self.evaluator_revision == 1
    }
}

/// The exact piece that releases a need.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeliverySubject {
    /// Deliverable identity within the governing plan.
    pub deliverable: String,
    /// The whole deliverable when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// Required level.
    pub level: Level,
}

/// Typed subject and exact definition pin for a delivery dependency.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Why {
    /// Identity of the declared kind.
    pub kind: String,
    /// Exact revision.
    pub kind_revision: u64,
    /// Checked against the containing need before evaluation.
    pub subject: DeliverySubject,
    /// Display only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl Need {
    /// Text retained for historical reports does not participate in satisfaction.
    #[must_use]
    pub fn description(&self) -> String {
        self.why.as_ref().map_or_else(
            || self.historical_reason.clone().unwrap_or_default(),
            |why| {
                why.note
                    .clone()
                    .unwrap_or_else(|| format!("{}@{}", why.kind, why.kind_revision))
            },
        )
    }

    /// Resolve the exact evaluator and subject. A legacy row stays readable and unresolved.
    #[must_use]
    #[implements("FR-097-AC-11", "FR-097-CON-1")]
    pub fn qualified(&self, delivery: &Delivery) -> bool {
        let Some(why) = &self.why else {
            return false;
        };
        if self.historical_reason.is_some()
            || why.subject.deliverable != self.deliverable
            || why.subject.part != self.part
            || why.subject.level != self.level
            || delivery.deliverable(&self.deliverable).is_none()
        {
            return false;
        }
        let mut matching = delivery
            .reason_kinds
            .iter()
            .filter(|kind| kind.id == why.kind && kind.revision == why.kind_revision);
        if why.kind == "deliverable" {
            return why.kind_revision == 1 && matching.next().is_none();
        }
        matching.next().is_some_and(ReasonKind::supports_delivery) && matching.next().is_none()
    }
}
