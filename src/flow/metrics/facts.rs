// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The figures of a window, read from the batch report and the factory log. A figure that rests on
//! too little, or on records only partly read, is not recorded with the reason.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::queue::Queue;
use super::{Declaration, ReadingKind};
use crate::factory::event::{Event, Payload};
use crate::factory::ingest::gap_open;
use crate::factory::model::{PullRequestRef, Source, Subject};
use crate::flow::batch_report::{BatchLine, Extent, Report};
use crate::flow::measures::{Course, TicketLine};
use crate::flow::pack::time_text;
use crate::flow::ticket_report::Figure;
use crate::flow::{BUILD_RECORDS, TOKEN_RECORDS, Unavailable};
use crate::plan::document::Plan;
use crate::retro::defects::{FOLLOW_UP_SECONDS, escaped};
use crate::retro::sources::DefectCandidate;

const DEFECT_RECORDS: &str = "defect issues";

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
    /// Those the log relates to a ticket of the plan. Reviews are read for these only.
    planned: BTreeSet<PullRequestRef>,
}

/// What the readings of a program are made from.
#[derive(Debug)]
pub struct Facts<'a> {
    tickets: BTreeMap<&'a str, &'a TicketLine>,
    /// The batch a ticket is in: the last of the plan that holds it.
    batch_of: BTreeMap<&'a str, &'a str>,
    batches: &'a [BatchLine],
    extent: &'a Extent,
    pulls: Pulls,
    queue: Queue,
    /// The defects filed since the first merge they can name.
    defects: Vec<DefectCandidate>,
    /// The first move the plan records, Unix seconds.
    plan_from: Option<i64>,
    /// Sources named and not read.
    pub unavailable: Vec<Unavailable>,
}

pub(super) fn seconds(event: &Event) -> i64 {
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

/// The name of a source of the factory log as a source of a reading.
fn log_source(source: Source) -> String {
    format!("factory log: {source}")
}

/// How far the actual figure is from the planned one, as a fraction of the planned one.
fn off_plan(planned: Option<f64>, actual: Option<f64>) -> Option<f64> {
    let planned = planned.filter(|planned| *planned > 0.0)?;
    Some((actual? / planned - 1.0).abs())
}

impl Pulls {
    fn read(events: &[Event], tickets: &BTreeMap<&str, &TicketLine>) -> Self {
        let mut pulls = Self::default();
        let first = |map: &mut BTreeMap<PullRequestRef, i64>, key: PullRequestRef, at: i64| {
            map.entry(key)
                .and_modify(|held| *held = (*held).min(at))
                .or_insert(at);
        };
        for event in events {
            let at = seconds(event);
            if let Subject::PullRequest(pull) = &event.subject {
                let planned = event.related.iter().any(|related| {
                    matches!(related, Subject::Change(ticket) if tickets.contains_key(ticket.as_str()))
                });
                if planned {
                    pulls.planned.insert(pull.clone());
                }
                match &event.payload {
                    Payload::RepoPullOpened(_) => first(&mut pulls.opened, pull.clone(), at),
                    Payload::RepoPullMerged(_) => first(&mut pulls.merged, pull.clone(), at),
                    _ => {}
                }
            }
            if let Payload::ReviewRecorded(record) = &event.payload {
                first(&mut pulls.reviewed, record.pull_request.clone(), at);
            }
        }
        pulls
    }
}

impl<'a> Facts<'a> {
    /// The facts of `report`, the batch report over every batch of `plan` that reaches over
    /// `extent`, and of `events`.
    #[must_use]
    pub(super) fn new(
        report: &'a Report,
        extent: &'a Extent,
        plan: &Plan,
        events: &[Event],
        declared: &Declaration,
    ) -> Self {
        let lines = || {
            report
                .batches
                .iter()
                .flat_map(|batch| batch.tickets.iter().map(move |line| (batch, line)))
        };
        let tickets = lines()
            .map(|(_, line)| (line.ticket.as_str(), line))
            .collect();
        let mut unavailable = report.unavailable.clone();
        let builds = declared
            .reads(ReadingKind::RepeatedLandingTests)
            .then_some(Source::Build);
        for source in [Source::Repo, Source::Review].into_iter().chain(builds) {
            if gap_open(events, source) {
                unavailable.push(Unavailable {
                    source: log_source(source),
                    reason: "the log records a gap that has not ended".to_owned(),
                });
            }
        }
        let moves = crate::plan::events::activities(events);
        let moves = if moves.is_empty() {
            &plan.history
        } else {
            &moves
        };
        Self {
            pulls: Pulls::read(events, &tickets),
            tickets,
            batch_of: lines()
                .map(|(batch, line)| (line.ticket.as_str(), batch.name.as_str()))
                .collect(),
            batches: &report.batches,
            queue: Queue::read(moves, plan, events, declared.landed_batch_state.as_deref()),
            defects: Vec::new(),
            extent,
            plan_from: moves.iter().map(|event| event.at_ms.div_euclid(1000)).min(),
            unavailable,
        }
    }

    /// Takes the defects that were filed, or why they could not be read.
    pub(super) fn defects(&mut self, read: Result<Vec<DefectCandidate>, String>) {
        match read {
            Ok(found) => self.defects = found,
            Err(reason) => self.unavailable.push(Unavailable {
                source: DEFECT_RECORDS.to_owned(),
                reason,
            }),
        }
    }

    /// The reason a source the reading rests on was not read, if one was not. A ticket whose
    /// reviews could not be read has none, and is left out by itself.
    fn unread(&self, kind: ReadingKind) -> Option<String> {
        let own = match kind {
            ReadingKind::Builds => vec![BUILD_RECORDS.to_owned()],
            ReadingKind::Tokens => vec![TOKEN_RECORDS.to_owned()],
            ReadingKind::MergeTime => vec![log_source(Source::Repo)],
            ReadingKind::UnreviewedMerges => {
                vec![log_source(Source::Repo), log_source(Source::Review)]
            }
            ReadingKind::RepeatedLandingTests => vec![log_source(Source::Build)],
            ReadingKind::EscapedDefects => {
                vec![log_source(Source::Repo), DEFECT_RECORDS.to_owned()]
            }
            _ => Vec::new(),
        };
        self.unavailable
            .iter()
            .find(|gap| own.contains(&gap.source))
            .map(|gap| format!("{} not read: {}", gap.source, gap.reason))
    }

    /// The course of a ticket that landed.
    fn landed(&self, ticket: &str, declared: &Declaration) -> Option<&Course> {
        self.extent
            .courses
            .get(ticket)
            .filter(|course| course.ended_in == declared.landed_state)
    }

    /// The seconds of a batch and when it ended: the landing of a ticket that is in no later
    /// batch. None when a ticket that landed in it was not seen from its start.
    fn batch_end(&self, batch: &BatchLine, declared: &Declaration) -> Option<(f64, i64)> {
        let Figure::Recorded { value } = &batch.time else {
            return None;
        };
        let end = value.end_ms.div_euclid(1000);
        let landed: Vec<(&TicketLine, &Course)> = batch
            .tickets
            .iter()
            .filter_map(|line| Some((line, self.landed(&line.ticket, declared)?)))
            .collect();
        let whole = landed.iter().all(|(_, course)| course.work_start.is_some());
        let ends_it = landed.iter().any(|(line, course)| {
            course.ended_at == end
                && self.batch_of.get(line.ticket.as_str()) == Some(&batch.name.as_str())
        });
        (whole && ends_it).then(|| (number(value.seconds), end))
    }

    /// The figure of `kind` over the declared window that ends at `at`.
    #[must_use]
    #[implements(
        "FR-095-AC-2",
        "FR-095-AC-3",
        "FR-095-AC-9",
        "FR-095-AC-10",
        "FR-095-AC-11",
        "FR-095-AC-12"
    )]
    pub fn figure(&self, kind: ReadingKind, declared: &Declaration, at: i64) -> Figure<Value> {
        if let Some(reason) = self.unread(kind) {
            return Figure::missing(reason);
        }
        let from = at - declared.window_seconds;
        let inside = |time: i64| time > from && time <= at;
        let landed: Vec<(&TicketLine, &Course)> = self
            .tickets
            .values()
            .filter_map(|line| Some((*line, self.landed(&line.ticket, declared)?)))
            .filter(|(_, course)| inside(course.ended_at))
            .collect();
        let of_tickets = |read: &dyn Fn(&TicketLine, &Course) -> Option<f64>| {
            middle(
                landed
                    .iter()
                    .filter(|(_, course)| course.work_start.is_some())
                    .filter_map(|(line, course)| read(line, course))
                    .collect(),
                declared.minimum,
                "landed tickets",
            )
        };
        // Work that began before a source did has only a part of its records.
        let of_records = |records: &Option<(String, i64)>,
                          read: &dyn Fn(&TicketLine) -> Option<f64>| {
            let figure = of_tickets(&|line, course| {
                let (_, from) = records.as_ref()?;
                course.work_start.filter(|start| from <= start)?;
                read(line)
            });
            match (figure, records) {
                (Figure::NotRecorded { reason }, Some((host, from))) => Figure::missing(format!(
                    "{reason}; the records of {host} start at {}",
                    time_text(*from)
                )),
                (figure, _) => figure,
            }
        };
        let merged = |planned: bool| -> Vec<(&PullRequestRef, i64)> {
            self.pulls
                .merged
                .iter()
                .filter(|(pull, time)| {
                    inside(**time) && (!planned || self.pulls.planned.contains(*pull))
                })
                .map(|(pull, time)| (pull, *time))
                .collect()
        };
        if kind.of_queue()
            && let Some(reason) = self.queue.partial(inside)
        {
            return Figure::missing(reason);
        }
        // The batches that landed from the queue in the window.
        let from_queue = || {
            let landed = self.queue.landed.iter();
            landed.filter(|landing| inside(landing.at))
        };
        match kind {
            ReadingKind::LandedTickets => {
                let late = landed.iter().filter(|(_, course)| course.seen_over).count();
                match self.plan_from {
                    Some(_) if late > 0 => Figure::missing(format!(
                        "{late} of {} tickets were first seen when they had ended",
                        landed.len()
                    )),
                    Some(first) if first <= from => {
                        recorded(number(landed.len() as u64), landed.len())
                    }
                    first => short(first, "the plan's records"),
                }
            }
            ReadingKind::MergeTime => {
                let merged = merged(false);
                let times: Vec<f64> = merged
                    .iter()
                    .filter_map(|(pull, time)| {
                        let opened = self.pulls.opened.get(pull)?;
                        Some(number((time - opened).max(0).cast_unsigned()))
                    })
                    .collect();
                let without = merged.len() - times.len();
                if without * 10 > merged.len() {
                    return Figure::missing(format!(
                        "{without} of {} merged pull requests have no recorded opening",
                        merged.len()
                    ));
                }
                middle(times, declared.minimum, "merged pull requests")
            }
            ReadingKind::WaitingTime => of_tickets(&|line, _| match &line.work_wait {
                Figure::Recorded { value } => Some(number(value.waiting_seconds)),
                Figure::NotRecorded { .. } => None,
            }),
            ReadingKind::BatchTime => middle(
                self.batches
                    .iter()
                    .filter_map(|batch| self.batch_end(batch, declared))
                    .filter(|(_, end)| inside(*end))
                    .map(|(seconds, _)| seconds)
                    .collect(),
                declared.minimum,
                "ended batches",
            ),
            ReadingKind::Builds => of_records(&self.extent.builds_from, &|line| {
                count(&line.comparison.builds.actual)
            }),
            ReadingKind::Tokens => of_records(&self.extent.tokens_from, &|line| {
                count(&line.comparison.tokens.actual_durable)
            }),
            ReadingKind::ReviewRounds => of_tickets(&|line, _| match &line.comparison.reviews {
                Figure::Recorded { value } => Some(number(value.rounds)),
                Figure::NotRecorded { .. } => None,
            }),
            ReadingKind::FilesOffPlan => of_tickets(&|line, _| {
                let files = |figure: &Figure<Vec<String>>| match figure {
                    Figure::Recorded { value } => {
                        Some(number(value.iter().collect::<BTreeSet<_>>().len() as u64))
                    }
                    Figure::NotRecorded { .. } => None,
                };
                let compared = &line.comparison.files;
                off_plan(files(&compared.planned), files(&compared.actual))
            }),
            ReadingKind::TimeOffPlan => of_tickets(&|line, _| {
                let time = &line.comparison.time_seconds;
                off_plan(count(&time.planned), count(&time.actual))
            }),
            ReadingKind::UnreviewedMerges => {
                let first = |map: &BTreeMap<PullRequestRef, i64>| map.values().min().copied();
                // Both kinds of record reach back to the later of their first ones.
                let start = first(&self.pulls.merged)
                    .zip(first(&self.pulls.reviewed))
                    .map(|(merge, review)| merge.max(review));
                if start.is_none_or(|start| start > from) {
                    return short(start, "the log's merge and review records");
                }
                let merged = merged(true);
                if merged.is_empty() {
                    return Figure::missing("no pull request of a planned ticket merged");
                }
                let unreviewed = merged
                    .iter()
                    .filter(|(pull, _)| {
                        self.pulls.reviewed.get(*pull).is_none_or(|time| *time > at)
                    })
                    .count();
                recorded(
                    number(unreviewed as u64) / number(merged.len() as u64),
                    merged.len(),
                )
            }
            ReadingKind::QueueTime => middle(
                from_queue()
                    .map(|landing| number(landing.waited.cast_unsigned()))
                    .collect(),
                declared.minimum,
                "batches landed from the queue",
            ),
            ReadingKind::EjectedLandings => {
                if self.plan_from.is_none_or(|first| first > from) {
                    return short(self.plan_from, "the plan's records");
                }
                let landed = from_queue().count();
                if landed == 0 {
                    return Figure::missing("no batch landed from the queue");
                }
                let ejected = self.queue.ejected.iter().filter(|time| inside(**time));
                recorded(
                    number(ejected.count() as u64) / number(landed as u64),
                    landed,
                )
            }
            ReadingKind::RepeatedLandingTests => {
                let first = self.queue.tests.first().map(|test| test.at);
                if first.is_none_or(|first| first > from) {
                    return short(first, "the log's landing group tests");
                }
                let groups: BTreeSet<&str> =
                    from_queue().map(|landing| landing.group.as_str()).collect();
                let untested = groups
                    .iter()
                    .filter(|group| !self.queue.tests.iter().any(|test| test.group == **group))
                    .count();
                if untested * 10 > groups.len() {
                    return Figure::missing(format!(
                        "{untested} of {} landing groups that landed have no recorded test",
                        groups.len()
                    ));
                }
                match self.queue.repeats(inside) {
                    (0, ..) => Figure::missing("no test of a landing group ended"),
                    (tests, _, untold) if untold > 0 => Figure::missing(format!(
                        "{untold} of {tests} landing group tests cannot be compared with an \
                         earlier one: the main head or a pull request head is not recorded"
                    )),
                    (tests, repeats, _) => {
                        recorded(number(repeats as u64) / number(tests as u64), tests)
                    }
                }
            }
            ReadingKind::EscapedDefects => {
                #[allow(clippy::cast_possible_truncation)]
                let reaches = from - FOLLOW_UP_SECONDS as i64;
                let first = self.pulls.merged.values().min().copied();
                if first.is_none_or(|first| first > reaches) {
                    return first.map_or_else(
                        || Figure::missing("the log's merge records are empty"),
                        |first| {
                            Figure::missing(format!(
                                "the log's merge records start at {}, after the first merge the \
                                 window can hold",
                                time_text(first)
                            ))
                        },
                    );
                }
                let merged = self
                    .pulls
                    .merged
                    .iter()
                    .filter(|(pull, _)| self.pulls.planned.contains(*pull))
                    .map(|(pull, time)| (pull.repository.as_str(), pull.number, *time));
                match escaped(at, declared.window_seconds, merged, self.defects.clone()) {
                    Ok((share, pulls)) => recorded(share, pulls),
                    Err(reason) => Figure::missing(reason),
                }
            }
        }
    }
}

/// A figure, to a ten-thousandth: enough for each unit, and it reads back as the same value.
fn recorded(value: f64, samples: usize) -> Figure<Value> {
    Figure::Recorded {
        value: Value {
            value: (value * 10_000.0).round() / 10_000.0,
            samples: samples as u64,
        },
    }
}

fn middle(values: Vec<f64>, minimum: u64, what: &str) -> Figure<Value> {
    let samples = values.len();
    match median(values) {
        Some(value) if samples as u64 >= minimum => recorded(value, samples),
        _ => Figure::missing(format!(
            "{samples} {what} have the whole figure recorded and a median needs {minimum}"
        )),
    }
}

/// A count or a share over a window that `what` does not reach back to the start of.
fn short(first: Option<i64>, what: &str) -> Figure<Value> {
    first.map_or_else(
        || Figure::missing(format!("{what} are empty")),
        |first| {
            Figure::missing(format!(
                "{what} start at {}, inside the window",
                time_text(first)
            ))
        },
    )
}
