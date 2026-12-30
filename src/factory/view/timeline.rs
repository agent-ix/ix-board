// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Recorded intent and observed activity are separate evidence (FR-090).

use super::{Context, Hold};
use crate::factory::event::{Event, EventId, Payload};
use crate::factory::fold::{ItemReport, LateRecord};
use crate::factory::model::{PullRequestRef, Source, Subject, Timestamp};
use crate::plan::document::Status;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A dated fact that explains the row.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    /// Stable identity in the stream.
    pub event: EventId,
    /// Source and operation.
    pub kind: String,
    /// Source time, absent for an undated fact.
    pub at: Option<Timestamp>,
    /// When the relay received it.
    pub observed: Timestamp,
}

impl From<&Event> for Activity {
    fn from(event: &Event) -> Self {
        Self {
            event: event.id.clone(),
            kind: event.kind().trigger(),
            at: event.event_time,
            observed: event.observed_time,
        }
    }
}

/// An observed contradiction and both clocks.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Difference {
    /// What differs.
    pub message: String,
    /// When the recorded state began.
    pub recorded_ms: i64,
    /// What the log saw.
    pub evidence: Option<Activity>,
}

/// One item in stored order.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// Batch, group or ticket id.
    pub item: String,
    /// The state, start, lane and manual wait as recorded.
    pub recorded: Status,
    /// At the view cut, independent of the reader's clock.
    pub age_seconds: u64,
    /// Replay result, absent where no pack or evidence is available.
    pub derived: Option<String>,
    /// Most recent observation.
    pub last_activity: Option<Activity>,
    /// PRs of this change.
    pub pull_requests: Vec<PullRequestRef>,
    /// What the item waits on.
    pub holds: Vec<Hold>,
    /// Person or lane expected to answer.
    pub wait_owner: Option<String>,
    /// Reason the log supplies no range.
    pub forecast: String,
    /// Every discrepancy, without moving anything.
    pub disagreements: Vec<Difference>,
    /// Late discoveries that changed this row.
    pub late_events: Vec<LateRecord>,
    /// Per-batch direct prerequisites.
    pub waits_on: Vec<String>,
    /// Changes in merge order.
    pub tickets: Vec<Row>,
}

/// Rows for grouped and independent items.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Timeline {
    /// Batches in plan order.
    pub batches: Vec<Row>,
    /// Tickets without a batch.
    pub loose: Vec<Row>,
    /// Landing groups in landing order.
    pub groups: Vec<Row>,
    /// Plan revision mismatches and unavailable evidence.
    pub notes: Vec<String>,
}

impl Context<'_> {
    pub(super) fn item(&self, id: &str) -> Option<&ItemReport> {
        self.fold.items.iter().find(|row| row.id == id)
    }

    #[implements("FR-090-AC-2")]
    pub(super) fn touches(&self, event: &Event, id: &str) -> bool {
        let direct = |item: &str| {
            item == id
                || self
                    .plan
                    .batch(id)
                    .is_some_and(|b| b.members.iter().any(|t| t == item))
        };
        if matches!(
            event.payload,
            Payload::LaneTurnEnded(_) | Payload::LaneWentQuiet(_)
        ) {
            // Assignment replay has already excluded stale related tickets.
            return self
                .lane_items
                .get(&event.id)
                .is_some_and(|items| items.iter().any(|item| direct(item)));
        }
        if std::iter::once(&event.subject)
            .chain(&event.related)
            .any(|s| match s {
                Subject::Change(t) => direct(t.as_str()),
                Subject::Batch(b) => direct(b.as_str()),
                Subject::LandingGroup(g) => direct(g.as_str()),
                Subject::Build(request) => {
                    self.by_request.get(request).is_some_and(|b| b.serves(id))
                }
                _ => false,
            })
        {
            return true;
        }
        if let Some(pr) = super::pull(event)
            && self
                .evidence
                .pulls
                .iter()
                .any(|(ticket, pulls)| direct(ticket) && pulls.contains(&pr))
        {
            return true;
        }
        self.moved
            .get(&event.id)
            .is_some_and(|items| items.contains(&id))
    }

    #[implements("FR-090-AC-2", "FR-090-AC-3", "FR-090-AC-12")]
    fn row(&self, id: &str, status: &Status) -> Row {
        let events = self
            .events
            .iter()
            .copied()
            .filter(|e| self.touches(e, id))
            .collect::<Vec<_>>();
        let last = events
            .iter()
            .copied()
            .filter(|e| e.source() != Source::Plan)
            .max_by_key(|e| e.observed_time);
        let derived = self.item(id).map(|item| item.state.clone());
        let mut disagreements = Vec::new();
        let mut add = |message: String, fact: Option<&Event>| {
            disagreements.push(Difference {
                message,
                recorded_ms: status.since_ms,
                evidence: fact.map(Activity::from),
            })
        };
        let merged = events.iter().copied().rev().find(|e| {
            matches!(
                e.payload,
                Payload::RepoPullMerged(_) | Payload::ControllerMergeObserved(_)
            )
        });
        if let Some(merge) = merged.filter(|_| self.plan.change(id).is_some() && !status.ended) {
            add(
                format!("merge observed, plan still {}", status.state),
                Some(merge),
            );
        } else if let Some(other) = &derived
            && other != &status.state
        {
            let cause = self
                .fold
                .moves
                .iter()
                .rev()
                .find(|m| m.item.id == id)
                .and_then(|m| events.iter().copied().find(|e| e.id == m.event));
            add(format!("fold {other}, plan {}", status.state), cause);
        }
        if self.plan.batch(id).is_some() && last.is_none() && events.iter().any(|e|matches!(&e.payload,Payload::PlanMoved(m) if matches!(m.operation.as_str(),"start"|"begin"))){
            add("started, no activity observed".into(),events.last().copied());
        }
        if self.plan.landing_group(id).is_some() && status.state.eq_ignore_ascii_case("landing") && let Some(failed)=events.iter().copied().rev().find(|e|matches!(&e.payload,Payload::BuildEnded(end) if end.outcome==crate::factory::event::BuildOutcome::Failed)){
            add("landing while test failed".into(),Some(failed));
        }
        let holds = self.holds.get(id).cloned().unwrap_or_default();
        let wait_owner = status.wait.as_ref().and_then(|w| w.on.clone()).or_else(|| {
            holds.iter().find_map(|h| {
                let other = match h {
                    Hold::WaitsOnBatch { batch } => batch,
                    Hold::DependencyOpen { ticket, .. } => ticket,
                    Hold::DeliverableOpen { need } => need.tickets.first()?,
                    Hold::MilestoneOpen { milestone } => milestone.tickets.first()?,
                    Hold::FileConflict { with, .. } => with,
                    Hold::LaneBusy { lane, .. } => return Some(lane.clone()),
                    _ => return None,
                };
                self.plan
                    .status(other)
                    .and_then(|s| s.lane.clone())
                    .or_else(|| Some(other.clone()))
            })
        });
        let late_events = self
            .late
            .iter()
            .filter(|l| events.iter().any(|e| e.id == l.event))
            .cloned()
            .collect();
        Row {
            item: id.into(),
            recorded: status.clone(),
            age_seconds: self
                .at
                .millis()
                .saturating_sub(status.since_ms)
                .max(0)
                .unsigned_abs()
                / 1000,
            derived,
            last_activity: last.map(Activity::from),
            pull_requests: self
                .evidence
                .pulls
                .get(id)
                .into_iter()
                .flatten()
                .cloned()
                .collect(),
            holds,
            wait_owner,
            forecast: self.forecast(id),
            disagreements,
            late_events,
            waits_on: self
                .plan
                .batch(id)
                .map(|b| {
                    crate::plan::waves::waits_of(self.plan, b, self.evidence.at)
                        .into_iter()
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default(),
            tickets: Vec::new(),
        }
    }

    fn forecast(&self, id: &str) -> String {
        for event in self.events.iter().rev() {
            let Subject::Forecast(forecast) = &event.subject else {
                continue;
            };
            if !self.forecast_issuances.contains(forecast) {
                continue;
            }
            match &event.payload {
                Payload::FactoryForecastVoided(f) if f.item.as_str() == id => {
                    return "no estimate: forecast voided".into();
                }
                Payload::FactoryForecastIssued(f) | Payload::FactoryOperationForecastIssued(f)
                    if f.items.iter().any(|item| item.as_str() == id) =>
                {
                    if let Some(reason) = self.forecast_gap {
                        return format!("no estimate: forecast read failed ({reason})");
                    }
                    let Some(issued) = self
                        .issued
                        .iter()
                        .rev()
                        .find(|record| event.subject == Subject::Forecast(record.id.clone()))
                    else {
                        return "no estimate: issued forecast range and revision not recorded"
                            .into();
                    };
                    let Some(revision) = self.revision else {
                        return "no estimate: historical plan revision unknown".into();
                    };
                    if issued.plan_revision != revision {
                        return format!(
                            "no estimate: forecast revision {}, plan revision {}",
                            issued.plan_revision, revision
                        );
                    }
                    if let Some((_, finish)) =
                        issued.items.iter().find(|(item, _)| item.as_str() == id)
                    {
                        return match finish {
                            crate::factory::forecast::Finish::Range { range, .. } => format!(
                                "{} to {} ms (median {} ms)",
                                range.low_ms, range.high_ms, range.median_ms
                            ),
                            crate::factory::forecast::Finish::NoEstimate { reason, .. } => {
                                format!("no estimate: {reason}")
                            }
                        };
                    }
                    return "no estimate: item absent from issued record".into();
                }
                _ => {}
            }
        }
        "no estimate: no issued forecast".into()
    }
}

#[implements("FR-090-AC-2", "FR-090-AC-4")]
pub(super) fn timeline(cx: &Context<'_>) -> Timeline {
    let mut notes = Vec::new();
    let mut changes = BTreeMap::new();
    for change in &cx.plan.changes {
        changes.insert(
            change.ticket.as_str(),
            cx.row(&change.ticket, &change.status),
        );
    }
    let mut batches = Vec::new();
    for batch in &cx.plan.batches {
        let mut row = cx.row(&batch.name, &batch.status);
        row.tickets = batch
            .members
            .iter()
            .filter_map(|ticket| changes.get(ticket.as_str()).cloned())
            .collect();
        batches.push(row);
    }
    let groups = cx
        .plan
        .landing_groups
        .iter()
        .map(|g| cx.row(&g.name, &g.status))
        .collect();
    let loose = cx
        .plan
        .changes
        .iter()
        .filter(|c| {
            !cx.plan
                .batches
                .iter()
                .any(|b| b.members.contains(&c.ticket))
        })
        .filter_map(|c| changes.remove(c.ticket.as_str()))
        .collect();
    for event in &cx.fold.unapplied {
        notes.push(format!("plan revision mismatch at {}", event.as_str()));
    }
    Timeline {
        batches,
        groups,
        loose,
        notes,
    }
}
