// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What a plan delivers: deliverables, needs, milestones and targets (FR-097 to FR-099).

pub(crate) mod edges;
mod report;
mod state;
mod write;

pub use report::{
    DeliverableRow, DelivererRow, GapRow, HeldRow, MilestoneRow, NeedRow, PartRow, Progress,
    ReleaseRow, Report, TargetRow, TicketRow,
};
pub(crate) use report::{about, report, text};
pub use state::{Cause, Gap, OpenMilestone, OpenNeed};
pub(crate) use state::{First, Held, State};
pub(crate) use write::{Command, anchored, settle, valid_candidate};

pub use crate::factory::model::delivery::{
    Content, Deliverable, Delivers, Delivery, Level, Mark, Milestone, Need, On, Opens, Release,
    Target, TicketDelivery,
};
pub use crate::factory::model::dependency::{DependencyEdge, ReasonKind, Why};
