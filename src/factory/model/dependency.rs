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

/// Exact task at the governing cut. The revision is issued by the case owner.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRef {
    /// Declared task kind.
    pub kind: String,
    /// Stable task identifier.
    pub id: String,
    /// Owner revision, independent of the plan's document revision.
    pub revision: u64,
}

/// The authority or declaration that introduced an explicit edge.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum EdgeSource {
    /// A held tracker relation, identified independently of mutable state.
    Tracker { reference: String },
    /// An existing batch wait and the exact members it orders.
    Batch { waiting: String, producing: String },
    /// A required output and its immutable declaration revision.
    Named {
        output: super::handoff::OutputId,
        declared_at: u64,
    },
    /// An explicit plan constraint.
    Plan,
}

/// Structured reason subjects. Each shape has a distinct set of required keys.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(untagged, deny_unknown_fields)]
pub enum Subject {
    /// Deliverable, optional part and required level.
    Delivery(DeliverySubject),
    /// Exact paths in one repository.
    SameFiles {
        repository: String,
        files: Vec<String>,
    },
    /// A decision and the disposition needed.
    Decision {
        decision: String,
        disposition: String,
    },
    /// A capability of one environment.
    Environment {
        environment: String,
        capability: String,
    },
    /// One test result at a pinned subject revision.
    Test {
        obligation: String,
        subject_revision: u64,
        result: String,
    },
    /// A queue or allocation condition at the declared scope.
    Workload {
        queue: String,
        condition: String,
        scope: String,
    },
}

impl Subject {
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::Delivery(_) => "deliverable",
            Self::SameFiles { .. } => "same_files",
            Self::Decision { .. } => "decision",
            Self::Environment { .. } => "environment",
            Self::Test { .. } => "test",
            Self::Workload { .. } => "workload",
        }
    }

    pub(crate) fn valid(&self) -> bool {
        let present = |items: &[&String]| items.iter().all(|s| !s.trim().is_empty());
        match self {
            Self::Delivery(d) => {
                present(&[&d.deliverable]) && d.part.as_ref().is_none_or(|p| !p.trim().is_empty())
            }
            Self::SameFiles { repository, files } => {
                present(&[repository])
                    && !files.is_empty()
                    && files
                        .iter()
                        .all(|p| p.split('/').all(|s| !matches!(s, "" | "." | "..")))
                    && files
                        .iter()
                        .collect::<std::collections::BTreeSet<_>>()
                        .len()
                        == files.len()
            }
            Self::Decision {
                decision,
                disposition,
            } => present(&[decision, disposition]),
            Self::Environment {
                environment,
                capability,
            } => present(&[environment, capability]),
            Self::Test {
                obligation,
                subject_revision,
                result,
            } => *subject_revision > 0 && present(&[obligation, result]),
            Self::Workload {
                queue,
                condition,
                scope,
            } => present(&[queue, scope, condition]),
        }
    }
}

/// The exact reason declaration and validated subject.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EdgeReason {
    /// Declared evaluator name.
    pub kind: String,
    /// Version of that evaluator declaration.
    pub kind_revision: u64,
    /// Exact release condition.
    pub subject: Subject,
    /// Explanatory text has no bearing on evaluation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// One materialized dependency. Joint delivery retains the shared release test.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DependencyEdge {
    /// Stable identity across journalling and replay.
    pub id: String,
    /// Case that depends on this edge.
    pub waiting_task: TaskRef,
    /// Original producing case, if a task is required.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub producing_task: Option<TaskRef>,
    /// Revisioned structured release condition.
    pub why: EdgeReason,
    /// Origin of the edge, never evidence of satisfaction.
    pub source: EdgeSource,
}

impl DependencyEdge {
    pub(crate) fn qualified(&self, delivery: &Delivery) -> bool {
        let subject = &self.why.subject;
        let reason = &self.why;
        let task = |t: &TaskRef| t.kind == "change" && t.revision > 0 && !t.id.trim().is_empty();
        if !task(&self.waiting_task)
            || self
                .producing_task
                .as_ref()
                .is_some_and(|p| !task(p) || p.id == self.waiting_task.id)
            || !subject.valid()
            || self.id.trim().is_empty()
        {
            return false;
        }
        let builtin = reason.kind == subject.kind() && reason.kind_revision == 1;
        let alias = delivery
            .reason_kinds
            .iter()
            .filter(|d| d.id == reason.kind && d.revision == reason.kind_revision)
            .collect::<Vec<_>>();
        let producer = match (builtin, alias.as_slice()) {
            (true, []) => matches!(subject, Subject::SameFiles { .. }),
            (false, [d]) if d.supports_delivery() && matches!(subject, Subject::Delivery(_)) => {
                d.producer_required
            }
            _ => return false,
        };
        (!producer || self.producing_task.is_some())
            && !matches!(&self.source,EdgeSource::Tracker{reference} if reference.trim().is_empty() || self.producing_task.is_none())
    }
}
