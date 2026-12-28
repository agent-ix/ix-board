// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What the estimates are read from: the states changes were in and for how long, from the
//! plan's own history and from observation logs.

use crate::flow::report;
use crate::plan::document::Plan;
use std::collections::BTreeMap;

/// A completed stay in a lifecycle state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Stay {
    /// The item.
    pub item: String,
    /// The state.
    pub stage: String,
    /// Seconds spent in the state.
    pub seconds: i64,
}

/// One stay of an item in a state; `end` is absent while it lasts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Visit {
    /// The state.
    pub stage: String,
    /// Unix seconds it began.
    pub start: i64,
    /// Unix seconds it ended.
    pub end: Option<i64>,
}

/// The states one item went through, in order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Journey {
    /// A ticket, or a pull request of a log.
    pub item: String,
    /// Its stays, oldest first.
    pub visits: Vec<Visit>,
}

impl Journey {
    /// The state it is in, when it has not ended.
    #[must_use]
    pub fn last(&self) -> Option<&Visit> {
        self.visits.last()
    }

    /// The time it spent in each state it has left, revisits added: what a ticket costs in a
    /// state, not what one stay of it does. The state it is in is left out, as it is not over.
    #[must_use]
    pub fn totals(&self) -> Vec<Stay> {
        let current = self.last().filter(|visit| visit.end.is_none());
        let mut by_stage = std::collections::BTreeMap::<&str, i64>::new();
        for stay in self.visits.iter().filter_map(|visit| {
            let end = visit.end?;
            Some((visit.stage.as_str(), (end - visit.start).max(0)))
        }) {
            *by_stage.entry(stay.0).or_default() += stay.1;
        }
        by_stage
            .into_iter()
            .filter(|(stage, _)| current.is_none_or(|current| current.stage != *stage))
            .map(|(stage, seconds)| Stay {
                item: self.item.clone(),
                stage: stage.to_owned(),
                seconds,
            })
            .collect()
    }

    /// Its finished stays.
    pub fn finished(&self) -> impl Iterator<Item = Stay> + '_ {
        self.visits.iter().filter_map(|visit| {
            visit.end.map(|end| Stay {
                item: self.item.clone(),
                stage: visit.stage.clone(),
                seconds: (end - visit.start).max(0),
            })
        })
    }
}

/// The journeys of the plan's changes, from the moves its history records. A change enters a
/// state at the time of the command that put it there and leaves it at the next command that
/// named it.
#[must_use]
#[cfg(test)]
pub fn from_plan(plan: &Plan) -> Vec<Journey> {
    from_history(plan, &plan.history)
}

/// The journeys of the plan's changes from durable plan activities.
#[must_use]
pub fn from_factory_events(
    plan: &Plan,
    factory_events: &[crate::factory::event::Event],
) -> Vec<Journey> {
    let activities = crate::plan::events::activities(factory_events);
    from_history(
        plan,
        if activities.is_empty() {
            &plan.history
        } else {
            &activities
        },
    )
}

fn from_history(plan: &Plan, history: &[crate::plan::document::Event]) -> Vec<Journey> {
    plan.changes
        .iter()
        .filter_map(|change| {
            let mut visits: Vec<Visit> = Vec::new();
            for event in history.iter().filter(|event| event.item == change.ticket) {
                // A radius event holds the radius in `to`, not a state.
                let Some(to) = event
                    .to
                    .as_deref()
                    .filter(|_| event.command != crate::plan::edit::RADIUS_SET)
                else {
                    continue;
                };
                let at = event.at_ms.div_euclid(1000);
                if let Some(held) = visits.last_mut() {
                    if held.stage == to {
                        continue;
                    }
                    held.end = Some(at);
                }
                visits.push(Visit {
                    stage: to.to_owned(),
                    start: at,
                    end: None,
                });
            }
            (!visits.is_empty()).then(|| Journey {
                item: change.ticket.clone(),
                visits,
            })
        })
        .collect()
}

/// The journeys of the items of `readings`, read as of `end`.
#[must_use]
pub fn from_readings(readings: &[(i64, crate::flow::log::Observation)], end: i64) -> Vec<Journey> {
    let mut by_item = BTreeMap::<String, Vec<Visit>>::new();
    for stay in report::stays(readings, end) {
        by_item.entry(stay.item).or_default().push(Visit {
            end: (!stay.open).then_some(stay.start + stay.seconds),
            stage: stay.state,
            start: stay.start,
        });
    }
    by_item
        .into_iter()
        .map(|(item, mut visits)| {
            visits.sort_by_key(|visit| visit.start);
            Journey { item, visits }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::document::{Change, Event, Status};

    fn event(at_ms: i64, item: &str, to: &str) -> Event {
        Event {
            at_ms,
            item: item.to_owned(),
            to: Some(to.to_owned()),
            ..Event::default()
        }
    }

    #[test]
    fn plan_history_gives_one_stay_per_state_and_leaves_the_last_open() {
        let plan = Plan {
            changes: vec![Change {
                ticket: "T-1".to_owned(),
                repository: "o/r".to_owned(),
                radius: None,
                status: Status {
                    lifecycle: "L".to_owned(),
                    state: "Building".to_owned(),
                    since_ms: 30_000,
                    lane: None,
                    wait: None,
                    ended: false,
                },
            }],
            history: vec![
                event(10_000, "T-1", "Planned"),
                event(20_000, "T-1", "Ready"),
                event(30_000, "T-1", "Building"),
            ],
            ..Plan::default()
        };
        let journeys = from_plan(&plan);
        let stays = journeys[0].finished().collect::<Vec<_>>();
        assert_eq!(
            stays
                .iter()
                .map(|s| (s.stage.as_str(), s.seconds))
                .collect::<Vec<_>>(),
            [("Planned", 10), ("Ready", 10)]
        );
        assert_eq!(journeys[0].last().unwrap().end, None);
    }
}
