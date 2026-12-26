// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Open work in a program scope that belongs to no open batch.

use std::collections::BTreeSet;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::WorkspaceSnapshot;
use crate::program_registry::ProgramDefinition;

/// Tracker snapshot state used to build an unplanned work projection.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Tracker {
    /// A complete cached snapshot was available for the projection.
    Available {
        /// Source fetch time in Unix seconds, when known.
        fetched_at: i64,
        /// Whether the snapshot is too old to establish current membership.
        stale: bool,
    },
    /// No complete cached snapshot could be read.
    Unavailable {
        /// Why the local snapshot could not be read.
        reason: String,
    },
}

/// An open ticket outside the stored plan, or a plan entry absent from tracker evidence.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ticket {
    /// Linear identifier.
    pub identifier: String,
    /// Ticket title, empty when the tracker snapshot is unavailable or lacks the entry.
    pub title: String,
    /// Workflow state, empty when the tracker snapshot is unavailable or lacks the entry.
    pub state: String,
    /// True when this ticket is present in the plan but not in the available tracker snapshot.
    pub plan_only: bool,
}

/// Open tickets outside all open batches, with explicit tracker provenance.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Unplanned {
    /// Whether tracker evidence was available for this projection.
    pub tracker: Tracker,
    /// Unplanned open tickets and plan-only entries.
    pub tickets: Vec<Ticket>,
}

/// Read from the local snapshot cache and project unplanned open tickets.
pub(super) fn read(program: &ProgramDefinition) -> Unplanned {
    let snapshot = crate::LinearGraphQlSource::from_env()
        .and_then(crate::ReadService::open_default)
        .and_then(|service| service.cached_workspace_snapshot())
        .map_err(|error| error.to_string())
        .and_then(|snapshot| snapshot.ok_or_else(|| "no cached tracker snapshot".to_owned()));
    from_snapshot(program, snapshot.as_ref().map_err(String::as_str))
}

/// Identify loose changes and open tracker tickets, using just one scope snapshot.
#[implements("FR-055-AC-4", "FR-075-AC-16", "FR-090-AC-4")]
pub(crate) fn from_snapshot(
    program: &ProgramDefinition,
    snapshot: Result<&WorkspaceSnapshot, &str>,
) -> Unplanned {
    let plan = &program.scope().plan;
    let batched: BTreeSet<_> = plan
        .batches
        .iter()
        .filter(|b| !b.status.ended)
        .flat_map(|b| b.members.iter().map(|id| id.to_ascii_uppercase()))
        .collect();
    let mut tickets = std::collections::BTreeMap::new();
    for change in &plan.changes {
        let id = change.ticket.to_ascii_uppercase();
        if !change.status.ended && !batched.contains(&id) {
            tickets.insert(
                id,
                Ticket {
                    identifier: change.ticket.clone(),
                    title: String::new(),
                    state: change.status.state.clone(),
                    plan_only: true,
                },
            );
        }
    }
    let tracker = match snapshot {
        Ok(snapshot) => {
            let scope = program.scope().work_scope().members(snapshot);
            for issue in &snapshot.issues {
                let id = issue.identifier.to_ascii_uppercase();
                if batched.contains(&id) || !(scope.contains(&id) || tickets.contains_key(&id)) {
                    continue;
                }
                if crate::model::issue_is_open(issue) {
                    tickets.insert(
                        id,
                        Ticket {
                            identifier: issue.identifier.clone(),
                            title: issue.title.clone(),
                            state: issue.state.clone(),
                            plan_only: false,
                        },
                    );
                } else {
                    tickets.remove(&id);
                }
            }
            let age = (crate::work_scope::now_ms() / 1000).saturating_sub(snapshot.fetched_at);
            Tracker::Available {
                fetched_at: snapshot.fetched_at,
                stale: !(0..=crate::work_scope::MEMBERSHIP_MAX_AGE_SECONDS).contains(&age),
            }
        }
        Err(reason) => Tracker::Unavailable {
            reason: reason.to_owned(),
        },
    };
    Unplanned {
        tracker,
        tickets: tickets.into_values().collect(),
    }
}

pub(super) fn render(report: &Unplanned) -> String {
    use std::fmt::Write;
    let mut lines = match &report.tracker {
        Tracker::Available { fetched_at, stale } => format!(
            "Tracker cache at {fetched_at} (Unix seconds){}",
            if *stale { ", stale" } else { "" }
        ),
        Tracker::Unavailable { reason } => {
            format!("Tracker unknown ({reason}). Only stored changes are visible.")
        }
    };
    for row in &report.tickets {
        let origin = if row.plan_only { " (plan only)" } else { "" };
        let _ = write!(
            lines,
            "\n  {} [{}]{origin} {}",
            row.identifier, row.state, row.title
        );
    }
    lines
}
