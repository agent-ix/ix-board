// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Rewind recorded intent to the same event and knowledge limits as replay (FR-090).
use std::borrow::Cow;

use ix_trace_rs::implements;

use crate::{
    factory::{
        event::{Event, Payload},
        fold::{self, Cut},
    },
    plan::document::{Plan, Wait},
};

/// Intent present before logging began stays visible. For a field with a logged write,
/// rewind the first excluded change and then play the selected writes forward.
#[implements("FR-090-AC-12")]
pub(crate) fn intent<'a>(
    current: &'a Plan,
    log: &[Event],
    events: &[&Event],
    cut: Cut,
    revision: u64,
) -> Cow<'a, Plan> {
    if cut.at.is_none() && cut.known_at.is_none() {
        return Cow::Borrowed(current);
    }
    let mut plan = current.clone();
    for change in &mut plan.changes {
        if let Some(radius) = &mut change.radius {
            radius.actuals = None;
        }
    }
    let mut changes = log
        .iter()
        .filter(|e| fold::plan_revision(&e.payload).is_some_and(|rev| rev <= revision))
        .collect::<Vec<_>>();
    changes.sort_by(|a, b| fold::sort_key(a).cmp(&fold::sort_key(b)));
    for event in changes
        .into_iter()
        .rev()
        .filter(|e| !events.iter().any(|taken| taken.id == e.id))
    {
        match &event.payload {
            Payload::PlanHandoffRecorded(p) => p.apply(&mut plan, false),
            Payload::PlanActivityRecorded(p) => {
                crate::plan::handoff::apply_activity(&mut plan, &p.activity, false)
            }
            Payload::PlanItemAdded(p) => {
                let id = p.item.as_str();
                plan.changes.retain(|c| c.ticket != id);
                plan.batches.retain(|b| b.name != id);
                plan.landing_groups.retain(|g| g.name != id);
                for b in &mut plan.batches {
                    b.members.retain(|t| t != id);
                }
                for g in &mut plan.landing_groups {
                    g.members.retain(|m| m.batch != id);
                }
            }
            Payload::PlanRadiusSet(p) => {
                if let Some(c) = plan
                    .changes
                    .iter_mut()
                    .find(|c| c.ticket == p.ticket.as_str())
                {
                    c.radius = None;
                }
            }
            Payload::PlanVerifySet(p) => {
                if let Some(b) = plan.batches.iter_mut().find(|b| b.name == p.item.as_str()) {
                    b.verification = None;
                }
            }
            Payload::PlanWaitsSet(p) => {
                if let Some(b) = plan.batches.iter_mut().find(|b| b.name == p.item.as_str()) {
                    b.waits_on.clear();
                }
            }
            Payload::PlanDispatchRecorded(p) => {
                if let Some(b) = plan.batches.iter_mut().find(|b| b.name == p.item.as_str()) {
                    b.dispatch = None;
                }
            }
            Payload::PlanOrderSet(p) => {
                if let Some(b) = plan.batches.iter_mut().find(|b| b.name == p.item.as_str()) {
                    b.members.clear();
                }
                if let Some(g) = plan
                    .landing_groups
                    .iter_mut()
                    .find(|g| g.name == p.item.as_str())
                {
                    g.members.clear();
                }
            }
            Payload::PlanMoved(p) => {
                if let Some(s) = plan.status_mut(p.item.as_str()) {
                    s.state.clone_from(&p.from);
                    s.ended = false;
                    s.since_ms = super::time(event).millis().min(s.since_ms);
                }
            }
            Payload::PlanAssigned(p) => {
                if let Some(s) = plan.status_mut(p.item.as_str()) {
                    s.lane = None;
                }
            }
            Payload::PlanHoldReleased(p) => {
                if let Some(status) = plan.status_mut(p.item.as_str()) {
                    status.wait = Some(Wait {
                        kind: None,
                        reason: "hold predates recorded history".into(),
                        on: None,
                        since_ms: status.since_ms,
                        by: "unknown".into(),
                        resumes_to: status.state.clone(),
                    });
                }
            }
            Payload::PlanHoldSet(p) => {
                if let Some(s) = plan.status_mut(p.item.as_str()) {
                    s.wait = None;
                }
            }
            _ => {}
        }
    }
    for event in events {
        match &event.payload {
            Payload::PlanHandoffRecorded(p) => p.apply(&mut plan, true),
            Payload::PlanActivityRecorded(p) => {
                crate::plan::handoff::apply_activity(&mut plan, &p.activity, true)
            }
            Payload::PlanMoved(p) => {
                if let Some(s) = plan.status_mut(p.item.as_str()) {
                    s.state.clone_from(&p.to);
                    s.ended = p.r#final;
                    s.since_ms = super::time(event).millis();
                }
            }
            Payload::PlanAssigned(p) => {
                if let Some(s) = plan.status_mut(p.item.as_str()) {
                    s.lane = p.lane.as_ref().map(ToString::to_string);
                }
            }
            Payload::PlanHoldSet(p) => {
                if let Some(s) = plan.status_mut(p.item.as_str()) {
                    s.wait = Some(Wait {
                        kind: p.kind,
                        reason: p.reason.clone(),
                        on: p.on.clone(),
                        by: "plan".into(),
                        since_ms: super::time(event).millis(),
                        resumes_to: s.state.clone(),
                    });
                }
            }
            Payload::PlanHoldReleased(p) => {
                if let Some(s) = plan.status_mut(p.item.as_str()) {
                    s.wait = None;
                }
            }
            Payload::PlanRadiusSet(p) => {
                if let Some(c) = plan
                    .changes
                    .iter_mut()
                    .find(|c| c.ticket == p.ticket.as_str())
                {
                    c.radius = Some(p.radius.clone());
                }
            }
            Payload::PlanVerifySet(p) => {
                if let Some(b) = plan.batches.iter_mut().find(|b| b.name == p.item.as_str()) {
                    b.verification = Some(p.verification.clone());
                }
            }
            Payload::PlanWaitsSet(p) => {
                if let Some(b) = plan.batches.iter_mut().find(|b| b.name == p.item.as_str()) {
                    b.waits_on = p.waits_on.iter().map(ToString::to_string).collect();
                }
            }
            Payload::PlanOrderSet(p) => {
                if let Some(b) = plan.batches.iter_mut().find(|b| b.name == p.item.as_str()) {
                    b.members = p
                        .order
                        .iter()
                        .filter(|id| current.change(id.as_str()).is_some())
                        .map(ToString::to_string)
                        .collect();
                } else if let Some(g) = plan
                    .landing_groups
                    .iter_mut()
                    .find(|g| g.name == p.item.as_str())
                {
                    g.members = p
                        .order
                        .iter()
                        .map(|id| crate::plan::document::Landing {
                            batch: id.to_string(),
                            joined_ms: super::time(event).millis(),
                        })
                        .collect();
                }
            }
            _ => {}
        }
    }
    Cow::Owned(plan)
}
