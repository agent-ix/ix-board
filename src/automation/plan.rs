// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Pure checks over one complete tracker read. Filter the fixed list, never extend it.

use super::{ProgramScope, Queue, Start, StartState, WorkspaceSnapshot, matches_role};
use crate::work_scope::{Scope, ScopeRef, ScopeRefKind};
use crate::{Issue, Project, ProjectStatusCategory, WorkflowStateType};
use ix_trace_rs::implements;
use std::collections::{BTreeMap, BTreeSet};

/// Apply the manual assignment ownership rule to both the grant and each later use.
#[implements("FR-061-AC-1", "FR-061-AC-3", "FR-055-AC-11")]
pub(super) fn unique_owner(
    programs: &crate::program_registry::Programs,
    name: &str,
    lane: &str,
) -> Result<(), String> {
    if !programs.broken().is_empty() {
        return Err("cannot verify ownership with unreadable program records".into());
    }
    let owner =
        crate::program_registry::assignment_program(programs, lane).map_err(|e| e.to_string())?;
    if owner.name() != name {
        return Err(format!(
            "lane {lane} belongs to {} instead of {name}",
            owner.name()
        ));
    }
    delivery_lane(owner.scope(), lane)
}

#[implements("FR-061-AC-1", "FR-061-AC-2")]
pub(super) fn delivery_lane(p: &ProgramScope, lane: &str) -> Result<(), String> {
    let entry = p
        .lanes
        .iter()
        .find(|l| l.address.eq_ignore_ascii_case(lane))
        .ok_or("lane not on roster")?;
    if entry.binding.is_some() {
        return Err("request-only lanes cannot take general queue assignments".into());
    }
    Ok(())
}

#[implements("FR-061-AC-1", "FR-061-AC-2")]
pub(super) fn member<'a>(
    p: &ProgramScope,
    data: &'a WorkspaceSnapshot,
    id: &str,
) -> Result<&'a Issue, String> {
    let mut matches = data
        .issues
        .iter()
        .filter(|i| i.identifier.eq_ignore_ascii_case(id));
    let issue = matches
        .next()
        .ok_or_else(|| format!("unreadable ticket {id}"))?;
    if matches.next().is_some() || !p.scope.as_ref().is_some_and(|s| s.contains(data, id)) {
        return Err(format!("ambiguous or out-of-scope ticket {id}"));
    }
    Ok(issue)
}

#[implements("FR-061-AC-4")]
pub(super) fn project<'a>(
    p: &ProgramScope,
    data: &'a WorkspaceSnapshot,
    id: &str,
) -> Result<&'a Project, String> {
    let mut matches = data.projects.iter().filter(|v| v.id.0 == id);
    let proj = matches.next().ok_or("exact Linear project ID required")?;
    if matches.next().is_some()
        || !p
            .scope
            .as_ref()
            .is_some_and(|s| s.project_ids(data).contains(&proj.id))
    {
        return Err("ambiguous or out-of-scope project".into());
    }
    Ok(proj)
}

#[implements("FR-061-AC-4")]
pub(super) fn planned(proj: &Project) -> Result<&str, String> {
    if !matches!(
        proj.status_category,
        ProjectStatusCategory::Planned | ProjectStatusCategory::Backlog
    ) || proj.status.eq_ignore_ascii_case("paused")
        || proj
            .status_name
            .as_deref()
            .is_some_and(|name| name.eq_ignore_ascii_case("paused"))
    {
        return Err("only planned or backlog projects can start".into());
    }
    proj.updated_at
        .as_deref()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| "project version unknown".into())
}

#[implements("FR-061-AC-4")]
pub(super) fn start_ready(
    p: &ProgramScope,
    data: &WorkspaceSnapshot,
    start: &Start,
) -> Result<bool, String> {
    if !matches_role(&p.planner, &start.approved_by) {
        return Err("planner changed".into());
    }
    if start.state != StartState::Approved {
        return Err("prior start outcome uncertain, inspect before reauthorizing".into());
    }
    let current = project(p, data, &start.project)?;
    if planned(current)? != start.updated_at {
        return Err("project changed since approval".into());
    }
    for t in &start.after {
        if member(p, data, t)?.state_type != WorkflowStateType::Completed {
            return Ok(false);
        }
    }
    Ok(true)
}

/// After the live status read, validate the refreshed workspace again before claiming.
#[implements("FR-061-AC-4")]
pub(super) fn confirm_start(
    p: &ProgramScope,
    data: &WorkspaceSnapshot,
    start: &Start,
    now: i64,
) -> Result<(), String> {
    if !(0..=60).contains(&now.saturating_sub(data.fetched_at)) {
        return Err("expired project prerequisite evidence".into());
    }
    if !start_ready(p, data, start)? {
        return Err("project prerequisite reopened before claim".into());
    }
    Ok(())
}

#[derive(Debug, serde::Serialize)]
pub(super) struct Inventory {
    pub actionable: usize,
    pub append: Vec<String>,
    pub unavailable: BTreeMap<String, &'static str>,
}

#[implements("FR-061-AC-2")]
pub(super) fn inventory(
    p: &ProgramScope,
    q: &Queue,
    lane: &str,
    data: &WorkspaceSnapshot,
    held: &BTreeMap<String, Scope>,
    spent: &[String],
) -> Result<Inventory, String> {
    delivery_lane(p, lane)?;
    if !matches_role(&p.planner, &q.approved_by)
        || !q.lanes.iter().any(|l| l.eq_ignore_ascii_case(lane))
    {
        return Err("queue grant no longer applies".into());
    }
    let program_members = p.scope.as_ref().ok_or("no program scope")?.members(data);
    let delivery = crate::delivery_queue(data, &program_members)?;
    let ready: BTreeSet<_> = delivery
        .starts
        .into_iter()
        .map(|r| r.identifier.to_ascii_uppercase())
        .collect();
    let mut owned = BTreeSet::new();
    let mut occupied = BTreeSet::new();
    for (addr, s) in held {
        let members = s.members(data);
        if addr.eq_ignore_ascii_case(lane) {
            if s.refs.iter().any(|r| r.kind != ScopeRefKind::Ticket)
                || s.tickets()
                    .iter()
                    .any(|id| !program_members.contains(&id.to_ascii_uppercase()))
            {
                return Err("unresolved or non-ticket lane scope".into());
            }
            owned.clone_from(&members);
        }
        occupied.extend(members);
    }
    let actionable = owned.intersection(&delivery.actionable).count();
    let mut result = Inventory {
        actionable,
        append: vec![],
        unavailable: BTreeMap::new(),
    };
    let mut free = q.target_inventory.saturating_sub(actionable);
    for id in &q.tickets {
        let reason = if spent.contains(id) {
            "spent"
        } else if occupied.contains(id) {
            "owned"
        } else if !program_members.contains(id) {
            "outside scope or missing"
        } else if !ready.contains(id) {
            "not ready for coding"
        } else if !unclaimed(p, data, id) {
            "claimed, linked work or incomplete evidence"
        } else if free == 0 {
            "inventory full"
        } else {
            result.append.push(id.clone());
            free -= 1;
            continue;
        };
        result.unavailable.insert(id.clone(), reason);
    }
    Ok(result)
}

// A parent reference can implicitly authorize descendants. Grant only leaf starts.
#[implements("FR-061-AC-2")]
fn unclaimed(p: &ProgramScope, data: &WorkspaceSnapshot, id: &str) -> bool {
    data.issues
        .iter()
        .find(|i| i.identifier.eq_ignore_ascii_case(id))
        .is_some_and(|i| {
            i.assignee_id.is_none()
                && i.attachments_complete
                && i.attachment_urls.is_empty()
                && i.pull_requests.is_empty()
                && !data
                    .issues
                    .iter()
                    .any(|child| child.parent_id.as_ref() == Some(&i.id))
                && data.projects.iter().any(|project| {
                    Some(&project.id) == i.project_id.as_ref()
                        && project.status_category == ProjectStatusCategory::Started
                        && !p
                            .automation
                            .starts
                            .iter()
                            .any(|s| s.project == project.id.0)
                })
        })
}

#[implements("FR-061-AC-3", "FR-069-AC-3")]
pub(super) fn append(current: Option<&Scope>, additions: &[String], actor: &str) -> Scope {
    let mut next = Scope::new(
        current.map(|s| s.refs.clone()).unwrap_or_default(),
        crate::block::stripped(current.and_then(|s| s.description.as_deref())),
        actor,
    );
    next.refs.extend(additions.iter().map(|id| ScopeRef {
        kind: ScopeRefKind::Ticket,
        id: id.clone(),
        label: None,
    }));
    next
}
