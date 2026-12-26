// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Landing order with evidence from the stream, including work outside it (FR-090).
use std::collections::BTreeMap;

use super::Context;
use crate::factory::event::{BuildOutcome, Payload};
use crate::factory::model::{BuildRef, Subject};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

/// A group's position and the exact test of its base.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    /// Position, starting at one.
    pub position: usize,
    /// Group identifier.
    pub group: String,
    /// Tested base.
    pub base: Option<String>,
    /// Batches in landing order, position one first.
    pub batches: Vec<String>,
    /// The submitted request.
    pub submitted: Option<String>,
    /// Its globally unique identity when read.
    pub build: Option<BuildRef>,
    /// The last observed outcome.
    pub outcome: Option<BuildOutcome>,
    /// Failure retained by the plan after pruning.
    pub failed: Option<String>,
}

/// Reserved places and work still seeking a place.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MergeQueue {
    /// Active groups in landing order.
    pub groups: Vec<Slot>,
    /// Eligible batches in stored order.
    pub eligible: Vec<String>,
    /// Eligible tickets outside those batches.
    pub loose: Vec<String>,
}

#[implements("FR-090-AC-10")]
pub(super) fn merge_queue(cx: &Context<'_>) -> MergeQueue {
    // The last build.ended supplies the outcome, even if a queue or start observation
    // sorts after it. Keep its subjects apart from those of a pending request.
    let subjects: BTreeMap<_, _> = cx
        .events
        .iter()
        .filter_map(|event| {
            let Subject::Build(request) = &event.subject else {
                return None;
            };
            let ended = matches!(event.payload, Payload::BuildEnded(_));
            Some(((request, ended), event.payload.build_subjects()?))
        })
        .collect();
    let mut groups = Vec::new();
    for group in cx.plan.landing_groups.iter().filter(|g| !g.status.ended) {
        let test = cx
            .builds
            .requests
            .iter()
            .filter(|b| {
                subjects
                    .get(&(&b.request, b.outcome.is_some()))
                    .is_some_and(|named| named.iter().any(|subject| subject.tests_group(group)))
                    && group
                        .submitted
                        .as_ref()
                        .is_none_or(|id| id == b.request.request_id.as_str())
            })
            .max_by_key(|b| b.ended.or(b.started));
        groups.push(Slot {
            position: groups.len() + 1,
            group: group.name.clone(),
            base: group.base.clone(),
            batches: group.members.iter().map(|m| m.batch.clone()).collect(),
            submitted: group.submitted.clone(),
            build: test.map(|b| b.request.clone()),
            outcome: test.and_then(|b| b.outcome),
            failed: group.failed.clone(),
        });
    }
    let eligible = cx
        .plan
        .batches
        .iter()
        .filter(|b| {
            !b.status.ended
                && !b.members.is_empty()
                && b.other_repositories.is_empty()
                && b.members.iter().all(|id| cx.plan.change(id).is_some())
                && cx
                    .rules
                    .of(crate::factory::fold::FoldKind::Batch)
                    .is_some_and(|rules| {
                        rules
                            .lifecycle
                            .moves(&b.status.state, crate::plan::edit::JOIN)
                            .next()
                            .is_some()
                    })
                && !cx.holds.contains_key(&b.name)
                && !groups.iter().any(|g| g.batches.contains(&b.name))
        })
        .map(|b| b.name.clone())
        .collect();
    let loose = cx
        .plan
        .changes
        .iter()
        .filter(|c| {
            !c.status.ended
                && cx
                    .rules
                    .of(crate::factory::fold::FoldKind::Change)
                    .is_some_and(|rules| {
                        !rules.lifecycle.is_final(&c.status.state)
                            && rules.lifecycle.return_operation(&c.status.state).is_none()
                            && crate::plan::queue::can_assign(&rules.lifecycle, &c.status.state)
                    })
                && !cx.holds.contains_key(&c.ticket)
                && !cx
                    .plan
                    .batches
                    .iter()
                    .any(|b| b.members.contains(&c.ticket))
        })
        .map(|c| c.ticket.clone())
        .collect();
    MergeQueue {
        groups,
        eligible,
        loose,
    }
}
