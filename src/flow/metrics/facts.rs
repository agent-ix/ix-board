// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The figures of a window, read from the batch report and the factory log. A figure that rests on
//! too little, or on records only partly read, is not recorded with the reason.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{Declaration, ReadingKind};
use crate::factory::event::{Event, Payload};
use crate::factory::model::{PullRequestRef, Subject};
use crate::flow::batch_report::{BatchLine, Report};
use crate::flow::measures::{Ended, Side, TicketLine};
use crate::flow::pack::time_text;
use crate::flow::ticket_report::Figure;
use crate::flow::{
    BUILD_RECORDS, OBSERVATION_LOG, REVIEW_RECORDS, TICKET_PULLS, TOKEN_RECORDS, Unavailable,
};
use crate::plan::document::Plan;

/// A metric's figure and the items it is over.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Value {
    /// The figure: seconds, a count or a fraction.
    pub value: f64,
    /// The tickets, batches or pull requests behind it.
    pub samples: u64,
}

/// The pull requests of the factory log.
#[derive(Debug, Default)]
struct Pulls {
    opened: BTreeMap<PullRequestRef, i64>,
    merged: BTreeMap<PullRequestRef, i64>,
    /// The first review record of each.
    reviewed: BTreeMap<PullRequestRef, i64>,
}

/// What the readings of a program are made from.
#[derive(Debug)]
pub struct Facts<'a> {
    tickets: BTreeMap<&'a str, &'a TicketLine>,
    /// The last entry of each ticket into a final state.
    ends: &'a BTreeMap<String, Ended>,
    batches: &'a [BatchLine],
    pulls: Pulls,
    /// The first record of the plan or the log, Unix seconds.
    plan_from: Option<i64>,
    /// The first record of the log, Unix seconds.
    log_from: Option<i64>,
    /// Sources named and not read.
    pub unavailable: Vec<Unavailable>,
}

fn seconds(event: &Event) -> i64 {
    event
        .event_time
        .unwrap_or(event.observed_time)
        .millis()
        .div_euclid(1000)
}

fn median(mut values: Vec<f64>) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    match values.len() {
        0 => None,
        count if count.is_multiple_of(2) => Some(f64::midpoint(values[middle - 1], values[middle])),
        _ => Some(values[middle]),
    }
}

/// Seconds, builds, tokens and rounds are far below 2^52.
#[allow(clippy::cast_precision_loss)]
fn number(value: u64) -> f64 {
    value as f64
}

fn count(figure: &Figure<u64>) -> Option<f64> {
    match figure {
        Figure::Recorded { value } => Some(number(*value)),
        Figure::NotRecorded { .. } => None,
    }
}

/// How far the actual figure is from the planned one, as a fraction of the planned one.
fn off_plan(planned: Option<f64>, actual: Option<f64>) -> Option<f64> {
    let planned = planned.filter(|planned| *planned > 0.0)?;
    Some((actual? / planned - 1.0).abs())
}

impl Pulls {
    fn read(events: &[Event]) -> Self {
        let mut pulls = Self::default();
        let first = |map: &mut BTreeMap<PullRequestRef, i64>, key: PullRequestRef, at: i64| {
            map.entry(key)
                .and_modify(|held| *held = (*held).min(at))
                .or_insert(at);
        };
        for event in events {
            let at = seconds(event);
            match (&event.subject, &event.payload) {
                (Subject::PullRequest(pull), Payload::RepoPullOpened(_)) => {
                    first(&mut pulls.opened, pull.clone(), at);
                }
                (Subject::PullRequest(pull), Payload::RepoPullMerged(_)) => {
                    first(&mut pulls.merged, pull.clone(), at);
                }
                (_, Payload::ReviewRecorded(record)) => {
                    first(&mut pulls.reviewed, record.pull_request.clone(), at);
                }
                _ => {}
            }
        }
        pulls
    }
}

impl<'a> Facts<'a> {
    /// The facts of `report`, the batch report over every batch of `plan` with the `ends` of its
    /// tickets, and of `events`.
    #[must_use]
    pub fn new(
        plan: &Plan,
        report: &'a Report,
        ends: &'a BTreeMap<String, Ended>,
        events: &[Event],
    ) -> Self {
        let log_from = events.iter().map(seconds).min();
        Self {
            tickets: report
                .batches
                .iter()
                .flat_map(|batch| &batch.tickets)
                .map(|line| (line.ticket.as_str(), line))
                .collect(),
            ends,
            batches: &report.batches,
            pulls: Pulls::read(events),
            plan_from: plan
                .history
                .iter()
                .map(|event| event.at_ms.div_euclid(1000))
                .chain(log_from)
                .min(),
            log_from,
            unavailable: report.unavailable.clone(),
        }
    }

    /// The reason a source the reading rests on was not read, if one was not.
    fn unread(&self, kind: ReadingKind) -> Option<String> {
        let tickets = [OBSERVATION_LOG, TICKET_PULLS];
        let own = match kind {
            ReadingKind::MergeTime | ReadingKind::UnreviewedMerges => return None,
            ReadingKind::Builds => Some(BUILD_RECORDS),
            ReadingKind::Tokens => Some(TOKEN_RECORDS),
            ReadingKind::ReviewRounds => Some(REVIEW_RECORDS),
            _ => None,
        };
        self.unavailable
            .iter()
            .find(|gap| tickets.contains(&gap.source.as_str()) || Some(gap.source.as_str()) == own)
            .map(|gap| format!("{} not read: {}", gap.source, gap.reason))
    }

    /// The figure of `kind` over the declared window that ends at `at`.
    #[must_use]
    #[implements("FR-095-AC-2", "FR-095-AC-3")]
    pub fn figure(&self, kind: ReadingKind, declared: &Declaration, at: i64) -> Figure<Value> {
        if let Some(reason) = self.unread(kind) {
            return Figure::missing(reason);
        }
        let from = at - declared.window_seconds;
        let inside = |time: i64| time > from && time <= at;
        let landed: Vec<&TicketLine> = self
            .tickets
            .values()
            .copied()
            .filter(|line| {
                self.ends
                    .get(&line.ticket)
                    .is_some_and(|end| end.state == declared.landed_state && inside(end.at))
            })
            .collect();
        let of_tickets = |read: &dyn Fn(&TicketLine) -> Option<f64>| {
            middle(
                landed.iter().filter_map(|line| read(line)).collect(),
                declared.minimum,
                "landed tickets",
            )
        };
        let merged = || self.pulls.merged.iter().filter(|(_, time)| inside(**time));
        let side = |side: &Side<u64>| off_plan(count(&side.planned), count(&side.actual));
        match kind {
            ReadingKind::LandedTickets => counted(landed.len(), landed.len(), self.plan_from, from),
            ReadingKind::MergeTime => middle(
                merged()
                    .filter_map(|(pull, time)| {
                        let opened = self.pulls.opened.get(pull)?;
                        Some(number((time - opened).max(0).cast_unsigned()))
                    })
                    .collect(),
                declared.minimum,
                "merged pull requests",
            ),
            ReadingKind::WaitingTime => of_tickets(&|line| match &line.work_wait {
                Figure::Recorded { value } => Some(number(value.waiting_seconds)),
                Figure::NotRecorded { .. } => None,
            }),
            ReadingKind::BatchTime => middle(
                self.batches
                    .iter()
                    .filter_map(|batch| match &batch.time {
                        Figure::Recorded { value } if inside(value.end_ms.div_euclid(1000)) => {
                            Some(number(value.seconds))
                        }
                        _ => None,
                    })
                    .collect(),
                declared.minimum,
                "ended batches",
            ),
            ReadingKind::Builds => of_tickets(&|line| count(&line.comparison.builds.actual)),
            ReadingKind::Tokens => {
                of_tickets(&|line| count(&line.comparison.tokens.actual_durable))
            }
            ReadingKind::ReviewRounds => of_tickets(&|line| match &line.comparison.reviews {
                Figure::Recorded { value } => Some(number(value.rounds)),
                Figure::NotRecorded { .. } => None,
            }),
            ReadingKind::FilesOffPlan => of_tickets(&|line| {
                let files = |figure: &Figure<Vec<String>>| match figure {
                    Figure::Recorded { value } => {
                        Some(number(value.iter().collect::<BTreeSet<_>>().len() as u64))
                    }
                    Figure::NotRecorded { .. } => None,
                };
                let compared = &line.comparison.files;
                off_plan(files(&compared.planned), files(&compared.actual))
            }),
            ReadingKind::TimeOffPlan => of_tickets(&|line| side(&line.comparison.time_seconds)),
            ReadingKind::UnreviewedMerges => {
                if !self.pulls.reviewed.values().any(|time| *time <= at) {
                    return Figure::missing(format!(
                        "the factory log holds no review record up to {}",
                        time_text(at)
                    ));
                }
                let unreviewed = merged()
                    .filter(|(pull, _)| {
                        self.pulls.reviewed.get(*pull).is_none_or(|time| *time > at)
                    })
                    .count();
                counted(unreviewed, merged().count(), self.log_from, from)
            }
        }
    }
}

fn middle(values: Vec<f64>, minimum: u64, what: &str) -> Figure<Value> {
    let samples = values.len() as u64;
    match median(values) {
        Some(value) if samples >= minimum => Figure::Recorded {
            value: Value { value, samples },
        },
        _ => Figure::missing(format!(
            "{samples} {what} have it recorded and a median needs {minimum}"
        )),
    }
}

/// A count over a window that starts at `from`, when the records reach back to it.
fn counted(count: usize, samples: usize, records: Option<i64>, from: i64) -> Figure<Value> {
    match records {
        Some(first) if first <= from => Figure::Recorded {
            value: Value {
                value: number(count as u64),
                samples: samples as u64,
            },
        },
        Some(first) => Figure::missing(format!(
            "the records start at {}, inside the window",
            time_text(first)
        )),
        None => Figure::missing("there are no records of the program"),
    }
}
