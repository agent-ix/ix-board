// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Resolve both ends before asking the protected owner for an original decision.
use super::{DependencyEdge, First};
use crate::{
    factory::model::dependency::{EdgeSource, Subject},
    plan::document::Plan,
};
use ix_trace_rs::implements;

#[implements("FR-097-AC-11")]
pub(crate) fn valid(plan: &Plan, edge: &DependencyEdge) -> bool {
    if !edge.qualified(&plan.delivery)
        || plan
            .delivery
            .dependency_edges
            .iter()
            .filter(|e| e.id == edge.id)
            .count()
            != 1
    {
        return false;
    }
    let waiting = &edge.waiting_task.id;
    let producer = edge.producing_task.as_ref().map(|p| &p.id);
    let unique = |id: &String| {
        plan.changes
            .iter()
            .filter(|change| &change.ticket == id)
            .count()
            == 1
    };
    if !unique(waiting) || producer.is_some_and(|id| !unique(id)) {
        return false;
    }
    match &edge.why.subject {
        Subject::Delivery(d) => {
            if plan.delivery.deliverable(&d.deliverable).is_none()
                || producer.is_some_and(|id| {
                    !plan.delivery.delivers.iter().any(|entry| {
                        entry.ticket == *id
                            && entry.deliverable == d.deliverable
                            && (d.part.is_none() || entry.part.is_none() || entry.part == d.part)
                    })
                })
            {
                return false;
            }
        }
        Subject::SameFiles { repository, files } => {
            if ![Some(waiting), producer].into_iter().all(|id| {
                id.and_then(|key| plan.change(key)).is_some_and(|change| {
                    change.repositories().contains(&repository.as_str())
                        && change
                            .radius
                            .as_ref()
                            .is_some_and(|r| files.iter().all(|f| r.files.contains(f)))
                })
            }) {
                return false;
            }
        }
        _ => {}
    }
    match &edge.source {
        EdgeSource::Batch {
            waiting: w,
            producing: p,
        } => {
            w != p
                && plan
                    .batch(w)
                    .is_some_and(|b| b.members.contains(waiting) && b.waits_on.contains(p))
                && plan
                    .batch(p)
                    .is_some_and(|b| producer.is_some_and(|id| b.members.contains(id)))
        }
        EdgeSource::Named {
            output,
            declared_at,
        } => {
            *declared_at > 0
                && plan.handoffs.output(output).is_some_and(|d| {
                    d.revision == *declared_at
                        && !d.output.owner.trim().is_empty()
                        && !d.output.issuer.trim().is_empty()
                        && d.output.produced_at.as_ref().map(|op| &op.change) == producer
                })
                && plan
                    .handoffs
                    .uses
                    .iter()
                    .any(|u| u.input == *output && u.operation.change == *waiting)
        }
        EdgeSource::Tracker { .. } | EdgeSource::Plan => true,
    }
}

pub(super) fn predecessor(edge: &DependencyEdge) -> Option<First> {
    match &edge.source {
        EdgeSource::Named { output, .. } => Some(First::Output(output.clone())),
        _ => edge
            .producing_task
            .as_ref()
            .map(|p| First::Ticket(p.id.clone())),
    }
}
