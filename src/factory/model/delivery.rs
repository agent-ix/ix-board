// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What a program delivers, which tickets deliver it, what each ticket needs, and the milestones
//! and targets that point at it (FR-097).

use serde::{Deserialize, Serialize};

use super::{Timestamp, handoff::OutputId};

/// How far along a deliverable is. A higher level includes the lower ones.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    Deserialize,
    Eq,
    Ord,
    PartialEq,
    PartialOrd,
    Serialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum Level {
    /// What it will be is settled, so others can rely on that.
    Agreed,
    /// It exists and can be used.
    #[default]
    InPlace,
    /// It was shown to do what it should.
    Proven,
}

impl Level {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl std::fmt::Display for Level {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Agreed => "agreed",
            Self::InPlace => "in place",
            Self::Proven => "proven",
        })
    }
}

/// A named thing that others can use or check.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Deliverable {
    /// Its id.
    pub name: String,
    /// What people call it.
    pub title: String,
    /// The test that it is done.
    pub done_when: String,
    /// The level at which it counts as done.
    #[serde(default, skip_serializing_if = "Level::is_default")]
    pub level: Level,
    /// Who answers for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The architecture component it belongs to, when it belongs to one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
}

/// A ticket brings a deliverable, or one part of it, to a level.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Delivers {
    /// The ticket.
    pub ticket: String,
    /// The deliverable.
    pub deliverable: String,
    /// The part; absent when the ticket contributes to the whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// The level the ticket brings it to.
    #[serde(default, skip_serializing_if = "Level::is_default")]
    pub level: Level,
    /// The named output that shows it, in place of the state of the ticket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<OutputId>,
    /// The ticket was cancelled.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dropped: bool,
}

/// A ticket cannot start before a deliverable, or one part of it, is at a level.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Need {
    /// The ticket.
    pub ticket: String,
    /// The deliverable.
    pub deliverable: String,
    /// The part; absent for the whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// The level it must have reached.
    #[serde(default, skip_serializing_if = "Level::is_default")]
    pub level: Level,
    /// Versioned dependency. Absent only on a historical record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<super::dependency::Why>,
    /// Original free text, preserved verbatim for historical readback.
    #[serde(default, rename = "reason", skip_serializing_if = "Option::is_none")]
    pub historical_reason: Option<String>,
}

/// A deliverable, or one part of it, that a milestone is made of.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Content {
    /// The deliverable.
    pub deliverable: String,
    /// The part; absent for the whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// The level it must have reached; absent for the one the deliverable declares.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<Level>,
}

/// Work that waits for a milestone.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Opens {
    /// One ticket.
    Ticket(String),
    /// Every member of a batch.
    Batch(String),
    /// Every member of a delivery wave.
    Wave(String),
}

/// What makes a milestone a release.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    /// The version it ships as.
    pub version: String,
    /// The ticket that carries the release out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
}

/// A point the plan reaches when its deliverables are done.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Milestone {
    /// Its id.
    pub name: String,
    /// What people call it.
    pub title: String,
    /// What it is made of.
    pub contents: Vec<Content>,
    /// The project it belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The work that waits for it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opens: Vec<Opens>,
    /// Present when it ships.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<Release>,
}

/// What a target is on.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum On {
    /// A deliverable.
    Deliverable(String),
    /// A milestone.
    Milestone(String),
}

/// A wanted date.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// Its id.
    pub name: String,
    /// What people call it.
    pub title: String,
    /// What should be done by then.
    pub on: On,
    /// The date and time.
    pub by: Timestamp,
}

/// A level that someone recorded because no ticket brings it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    /// The deliverable.
    pub deliverable: String,
    /// The part; absent for the whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// The level reached.
    pub level: Level,
    /// What shows it.
    pub evidence: String,
    /// Who recorded it.
    pub by: String,
    /// Unix milliseconds it was recorded.
    pub at_ms: i64,
}

/// A row named by a ticket's delivery declaration.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveryKey {
    /// Change that owns the row.
    pub ticket: String,
    /// Name within the plan.
    pub deliverable: String,
    /// The entire deliverable when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    /// Required or supplied level.
    #[serde(default)]
    pub level: Level,
}

/// Both lists are mandatory, including a declaration of no dependencies.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TicketDelivery {
    /// Planned change.
    pub ticket: String,
    /// Complete set of delivery rows.
    pub delivers: Vec<DeliveryKey>,
    /// Complete set of need rows.
    pub needs: Vec<DeliveryKey>,
}

/// The delivery records of a plan. A plan without any leaves them out.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Delivery {
    /// Explicit change declarations. Historical documents lack this section.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ticket_delivery: Vec<TicketDelivery>,
    /// Materialized typed constraints supplied by plan owners.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependency_edges: Vec<super::dependency::DependencyEdge>,
    /// Additional reason definitions supplied by the program.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reason_kinds: Vec<super::dependency::ReasonKind>,
    /// What the program delivers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deliverables: Vec<Deliverable>,
    /// Which ticket delivers what.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub delivers: Vec<Delivers>,
    /// What each ticket needs, and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub needs: Vec<Need>,
    /// The milestones, in plan order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub milestones: Vec<Milestone>,
    /// The targets.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<Target>,
    /// The levels recorded by hand.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
}

impl Delivery {
    /// Whether the plan records nothing of what it delivers.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The deliverable named `name`.
    #[must_use]
    pub fn deliverable(&self, name: &str) -> Option<&Deliverable> {
        self.deliverables.iter().find(|item| item.name == name)
    }

    /// The milestone named `name`.
    #[must_use]
    pub fn milestone(&self, name: &str) -> Option<&Milestone> {
        self.milestones.iter().find(|item| item.name == name)
    }
}
