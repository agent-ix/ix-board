// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Explicit grants for the recovery watcher. Readiness never grants authority.

mod live;
mod plan;
#[cfg(test)]
mod tests;
pub(crate) use live::tick_observer;

use crate::program_registry::{self, ProgramDefinition};
use crate::program_review::ProgramScope;
use crate::program_store::ProgramStore;
use crate::work_scope::is_ticket_identifier;
use crate::{LinearGraphQlSource, ReadPolicy, ReadService, WorkspaceSnapshot};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, time::Duration};

/// Optional extension to the program record. Empty grants are omitted on write.
#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// Each listed ticket may be assigned once under its grant.
    #[serde(default)]
    pub queues: Vec<Queue>,
    /// Outstanding one-shot project starts.
    #[serde(default)]
    pub starts: Vec<Start>,
}

/// An explicit inventory supply. The same ticket or lane cannot be in two queues.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Queue {
    pub name: String,
    pub approval_id: String,
    pub approved_by: String,
    pub lanes: Vec<String>,
    pub tickets: Vec<String>,
    pub target_inventory: usize,
    #[serde(default)]
    pub shortage_reported: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StartState {
    Approved,
    /// A write might have happened. Never retry it on a timeout or after a pause.
    Claimed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub project: String,
    pub approved_by: String,
    pub updated_at: String,
    pub after: Vec<String>,
    pub state: StartState,
}

impl Policy {
    #[implements("FR-061-AC-1")]
    pub fn is_empty(&self) -> bool {
        self.queues.is_empty() && self.starts.is_empty()
    }

    #[implements("FR-061-AC-1")]
    pub(crate) fn validate(&self) -> Result<(), String> {
        let mut names = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut tickets = BTreeSet::new();
        let mut lanes = BTreeSet::new();
        let mut projects = BTreeSet::new();
        for q in &self.queues {
            if !relay_core::program::is_program_name(&q.name)
                || !names.insert(q.name.to_ascii_lowercase())
                || q.approval_id.trim().is_empty()
                || !ids.insert(&q.approval_id)
                || !crate::relay_address::is_valid(&q.approved_by)
                || q.target_inventory == 0
                || q.tickets.is_empty()
                || q.lanes.is_empty()
                || q.lanes
                    .iter()
                    .any(|l| !crate::relay_address::is_valid(l) || !lanes.insert(l.to_lowercase()))
                || q.tickets
                    .iter()
                    .any(|t| !canonical(t) || !tickets.insert(t))
            {
                return Err(
                    "invalid queue, duplicate lane or duplicate ticket in approvals".into(),
                );
            }
        }
        for start in &self.starts {
            if start.project.is_empty()
                || start.updated_at.is_empty()
                || !projects.insert(&start.project)
                || !crate::relay_address::is_valid(&start.approved_by)
                || start.after.iter().any(|t| !canonical(t))
            {
                return Err("invalid or duplicate project approval".into());
            }
        }
        Ok(())
    }
}

#[implements("FR-061-AC-1")]
fn canonical(id: &str) -> bool {
    is_ticket_identifier(id) && id == id.to_ascii_uppercase()
}

/// Planner actions. A changed list requires revocation followed by approval.
#[derive(Debug, clap::Subcommand)]
pub enum Approval {
    /// Approve only these tickets, in order, for general delivery lanes.
    ApproveQueue {
        program: String,
        name: String,
        #[arg(long = "lane", required = true)]
        lanes: Vec<String>,
        #[arg(long, default_value_t = 2)]
        target_inventory: usize,
        #[arg(required = true)]
        tickets: Vec<String>,
    },
    /// Retire a queue without recalling assignments.
    RevokeQueue { program: String, name: String },
    /// Approve one start of this exact planned or backlog project UUID.
    ApproveStart {
        program: String,
        project: String,
        /// Require completion of this prerequisite ticket. Repeat for each prerequisite.
        #[arg(long)]
        after: Vec<String>,
    },
    /// Cancel an outstanding project approval. An in-flight write cannot be recalled.
    RevokeStart { program: String, project: String },
}

#[implements("FR-061-AC-2", "FR-061-AC-4")]
fn snapshot(max_age: Duration) -> Result<WorkspaceSnapshot, String> {
    LinearGraphQlSource::from_env()
        .and_then(ReadService::open_default)
        .and_then(|mut service| {
            service.workspace_snapshot_bounded(&ReadPolicy {
                max_age,
                deadline: Duration::from_secs(15),
            })
        })
        .map_err(|e| e.to_string())
}

#[implements("FR-058-AC-2", "FR-062-AC-3")]
fn cached_snapshot(max_age: Duration) -> Result<WorkspaceSnapshot, String> {
    let service = LinearGraphQlSource::from_env()
        .and_then(ReadService::open_default)
        .map_err(|error| error.to_string())?;
    let snapshot = service
        .cached_workspace_snapshot()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "fresh tracker snapshot unavailable in local cache".to_owned())?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_secs()).unwrap_or(i64::MAX)
        });
    let age = now.saturating_sub(snapshot.fetched_at);
    if age < 0 || age > i64::try_from(max_age.as_secs()).unwrap_or(i64::MAX) {
        return Err("fresh tracker snapshot unavailable in local cache".into());
    }
    Ok(snapshot)
}

impl Approval {
    /// Validate the verified caller and store one revision-checked edit.
    ///
    /// # Errors
    /// Refuses unverified planners, stale revisions, invalid grants and missing evidence.
    #[implements("FR-061-AC-1")]
    pub fn apply(self) -> Result<ProgramDefinition, String> {
        let program = match &self {
            Self::ApproveQueue { program, .. }
            | Self::RevokeQueue { program, .. }
            | Self::ApproveStart { program, .. }
            | Self::RevokeStart { program, .. } => program,
        };
        let mut store = program_registry::connect().map_err(|e| e.to_string())?;
        let def = program_registry::fetch(&mut store, program).map_err(|e| e.to_string())?;
        let caller = program_registry::caller_address()?;
        self.write(&mut store, &def, &caller, || snapshot(Duration::ZERO))
    }

    #[implements("FR-061-AC-1", "FR-061-AC-4")]
    fn write(
        self,
        store: &mut dyn ProgramStore,
        def: &ProgramDefinition,
        caller: &str,
        read: impl FnOnce() -> Result<WorkspaceSnapshot, String>,
    ) -> Result<ProgramDefinition, String> {
        let mut program = def.scope().clone();
        if !matches_role(&program.planner, caller) {
            return Err("only the verified program planner can change approvals".into());
        }
        match self {
            Self::ApproveQueue {
                name,
                lanes,
                tickets,
                target_inventory,
                ..
            } => {
                let data = read()?;
                let programs =
                    program_registry::Programs::read(store).map_err(|e| e.to_string())?;
                for lane in &lanes {
                    plan::unique_owner(&programs, def.name(), lane)?;
                }
                let tickets: Vec<_> = tickets
                    .into_iter()
                    .map(|t| t.to_ascii_uppercase())
                    .collect();
                for ticket in &tickets {
                    plan::member(&program, &data, ticket)?;
                }
                program.automation.queues.push(Queue {
                    name,
                    lanes,
                    tickets,
                    target_inventory,
                    shortage_reported: false,
                    approved_by: caller.into(),
                    approval_id: format!("{}-{}", def.revision(), crate::work_scope::now_ms()),
                });
            }
            Self::RevokeQueue { name, .. } => {
                let queues = &mut program.automation.queues;
                let i = queues
                    .iter()
                    .position(|q| q.name == name)
                    .ok_or("unknown queue")?;
                queues.remove(i);
            }
            Self::ApproveStart { project, after, .. } => {
                let data = read()?;
                let current = plan::project(&program, &data, &project)?;
                let updated_at = plan::planned(current)?.to_owned();
                let after: Vec<_> = after.into_iter().map(|t| t.to_ascii_uppercase()).collect();
                for t in &after {
                    plan::member(&program, &data, t)?;
                }
                program.automation.starts.push(Start {
                    project,
                    after,
                    approved_by: caller.into(),
                    updated_at,
                    state: StartState::Approved,
                });
            }
            Self::RevokeStart { project, .. } => {
                let starts = &mut program.automation.starts;
                let i = starts
                    .iter()
                    .position(|s| s.project == project)
                    .ok_or("unknown project grant")?;
                starts.remove(i);
            }
        }
        let body = program.to_body().map_err(|e| e.to_string())?;
        let record = store
            .put(def.name(), Some(def.revision()), &body, caller)
            .map_err(|e| e.to_string())?;
        if !crate::plan::authority::program::published(&program, def.revision(), &record) {
            return Err("approval write returned a different program document or revision".into());
        }
        Ok(ProgramDefinition::new(record.revision, program))
    }
}

#[implements("FR-061-AC-1")]
fn matches_role(role: &Option<String>, caller: &str) -> bool {
    role.as_deref()
        .is_some_and(|r| r.eq_ignore_ascii_case(caller))
}
