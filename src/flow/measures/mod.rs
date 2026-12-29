// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Working and waiting time per stage, the time of a batch, and planned against actual figures
//! (FR-086). Each function takes what it reads as arguments; a figure with no record is
//! [`Figure::NotRecorded`] with the reason and is never a zero.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::ticket_report::{Builds, Figure, TicketReport, Tokens};
use crate::flow::samples::Journey;
use crate::plan::document::Change;
use crate::plan::lifecycle::Lifecycle;

/// Whether a stage is time at work or time waiting.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// A state of the lifecycle that is neither a wait nor final.
    Working,
    /// A wait state of the lifecycle: one that has an operation back to where it came from, or
    /// its start state, where nothing has begun.
    Waiting,
    /// The lifecycle does not say, with the reason in `reason`.
    NotRecorded,
}

/// The kind of `state` by the lifecycle, and why it is not recorded when it is not.
#[must_use]
#[implements("FR-086-AC-1")]
pub fn classify(lifecycle: Option<&Lifecycle>, state: &str) -> (Kind, Option<String>) {
    let Some(lifecycle) = lifecycle else {
        return (
            Kind::NotRecorded,
            Some("no change pack names the lifecycle".to_owned()),
        );
    };
    if !lifecycle.states.iter().any(|declared| declared == state) {
        return (
            Kind::NotRecorded,
            Some(format!(
                "{state} is not a state of lifecycle {}",
                lifecycle.id
            )),
        );
    }
    if lifecycle.is_final(state) {
        return (Kind::NotRecorded, Some(format!("{state} is a final state")));
    }
    if lifecycle.return_operation(state).is_some() || lifecycle.start() == state {
        (Kind::Waiting, None)
    } else {
        (Kind::Working, None)
    }
}

/// One stay of a change or ticket in a state: a bar of the timeline.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    /// The change of the log, or the ticket of the plan's history.
    pub item: String,
    /// The state.
    pub state: String,
    /// Working, waiting, or not recorded.
    pub kind: Kind,
    /// Why the kind is not recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Unix milliseconds it began.
    pub start_ms: i64,
    /// Unix milliseconds it ended; absent while it lasts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<i64>,
    /// Seconds so far when open, else its length.
    pub seconds: u64,
}

/// The stays of `journeys` as segments, oldest first; `now` (Unix seconds) ends an open one.
#[must_use]
#[implements("FR-086-AC-1")]
pub fn segments(journeys: &[Journey], lifecycle: Option<&Lifecycle>, now: i64) -> Vec<Segment> {
    let mut found: Vec<Segment> = journeys
        .iter()
        .flat_map(|journey| {
            journey.visits.iter().map(|visit| {
                let (kind, reason) = classify(lifecycle, &visit.stage);
                Segment {
                    item: journey.item.clone(),
                    state: visit.stage.clone(),
                    kind,
                    reason,
                    start_ms: visit.start * 1000,
                    end_ms: visit.end.map(|end| end * 1000),
                    seconds: (visit.end.unwrap_or(now) - visit.start)
                        .max(0)
                        .cast_unsigned(),
                }
            })
        })
        .collect();
    found.sort_by(|a, b| (a.start_ms, &a.item).cmp(&(b.start_ms, &b.item)));
    found
}

/// Seconds of one stage.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StageSplit {
    /// The state.
    pub stage: String,
    /// Working, waiting, or not recorded.
    pub kind: Kind,
    /// Why the kind is not recorded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Seconds in it, over the stays that ended.
    pub seconds: u64,
}

/// The time of finished stays split into working and waiting.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorkWait {
    /// Seconds in working stages.
    pub working_seconds: u64,
    /// Seconds in waiting stages.
    pub waiting_seconds: u64,
    /// Seconds in stages the lifecycle does not classify.
    pub not_recorded_seconds: u64,
    /// Each stage.
    pub stages: Vec<StageSplit>,
}

impl WorkWait {
    fn add(&mut self, stage: &str, kind: Kind, reason: Option<&str>, seconds: u64) {
        match kind {
            Kind::Working => self.working_seconds += seconds,
            Kind::Waiting => self.waiting_seconds += seconds,
            Kind::NotRecorded => self.not_recorded_seconds += seconds,
        }
        match self.stages.iter_mut().find(|split| split.stage == stage) {
            Some(split) => split.seconds += seconds,
            None => self.stages.push(StageSplit {
                stage: stage.to_owned(),
                kind,
                reason: reason.map(str::to_owned),
                seconds,
            }),
        }
    }
}

/// The split of the stays in `segments` that ended. The stay in progress is not counted, as in
/// FR-084.
#[must_use]
#[implements("FR-086-AC-1", "FR-086-AC-2")]
pub fn work_wait(segments: &[Segment]) -> Figure<WorkWait> {
    let mut split = WorkWait::default();
    let mut any = false;
    for segment in segments.iter().filter(|segment| segment.end_ms.is_some()) {
        any = true;
        split.add(
            &segment.state,
            segment.kind,
            segment.reason.as_deref(),
            segment.seconds,
        );
    }
    if any {
        Figure::Recorded { value: split }
    } else {
        Figure::NotRecorded {
            reason: "no stage has ended yet".to_owned(),
        }
    }
}

/// When a ticket's work began and when it ended.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Span {
    /// Unix seconds of the first working stage.
    pub work_start: Option<i64>,
    /// Unix seconds it entered a final state.
    pub ended_at: Option<i64>,
}

/// The course of a ticket's work that is over.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Course {
    /// Unix seconds of the first working stage; none when the work was not seen from its start.
    pub work_start: Option<i64>,
    /// Unix seconds it entered the final state it is in.
    pub ended_at: i64,
    /// That state.
    pub ended_in: String,
    /// Whether it was first seen when it was over, so that `ended_at` is when that was.
    pub seen_over: bool,
}

/// The course of `journey`; none while it has not ended.
#[must_use]
#[implements("FR-095-AC-2")]
pub fn course(journey: &Journey, lifecycle: &Lifecycle) -> Option<Course> {
    let end = journey
        .last()
        .filter(|visit| lifecycle.is_final(&visit.stage))?;
    let working: Vec<usize> = (0..journey.visits.len())
        .filter(|index| {
            let visit = &journey.visits[*index];
            visit.start < end.start && classify(Some(lifecycle), &visit.stage).0 == Kind::Working
        })
        .collect();
    let start = |index: &usize| journey.visits[*index].start;
    let work_start = match working.as_slice() {
        [] => None,
        // Several stages entered at once were passed before the plan saw them.
        [first, .., last] if start(first) == start(last) => None,
        // So was the work before a stage that no declared move enters from the one before it, as
        // when a change merged outside the plan is found.
        [first, ..] => first
            .checked_sub(1)
            .filter(|before| {
                lifecycle.declares(
                    &journey.visits[*before].stage,
                    &journey.visits[*first].stage,
                )
            })
            .map(|_| start(first)),
    };
    Some(Course {
        work_start,
        ended_at: end.start,
        ended_in: end.stage.clone(),
        seen_over: working.is_empty(),
    })
}

/// The span of `journeys`: the first working stage and the last entry into a final state.
#[must_use]
pub fn span(journeys: &[Journey], lifecycle: Option<&Lifecycle>) -> Span {
    let Some(lifecycle) = lifecycle else {
        return Span::default();
    };
    let visits = journeys.iter().flat_map(|journey| &journey.visits);
    Span {
        work_start: visits
            .clone()
            .filter(|visit| classify(Some(lifecycle), &visit.stage).0 == Kind::Working)
            .map(|visit| visit.start)
            .min(),
        ended_at: visits
            .filter(|visit| lifecycle.is_final(&visit.stage))
            .map(|visit| visit.start)
            .max(),
    }
}

/// A batch's time.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BatchTime {
    /// Unix milliseconds the first member entered work.
    pub start_ms: i64,
    /// Unix milliseconds the last member ended.
    pub end_ms: i64,
    /// `end_ms - start_ms` in seconds.
    pub seconds: u64,
}

/// The time of a batch: from the first member entering work to the last member ending.
#[must_use]
#[implements("FR-086-AC-3")]
pub fn batch_time(members: &[(&str, Option<Span>)]) -> Figure<BatchTime> {
    let Some(start) = members
        .iter()
        .filter_map(|(_, span)| span.and_then(|span| span.work_start))
        .min()
    else {
        return Figure::missing("no member has a recorded working stage");
    };
    let mut end = start;
    for (ticket, span) in members {
        match span {
            None => return Figure::missing(format!("{ticket} has no recorded stages")),
            Some(Span {
                ended_at: Some(at), ..
            }) => end = end.max(*at),
            Some(_) => return Figure::missing(format!("{ticket} has not ended")),
        }
    }
    Figure::Recorded {
        value: BatchTime {
            start_ms: start * 1000,
            end_ms: end * 1000,
            seconds: (end - start).cast_unsigned(),
        },
    }
}

/// A planned and an actual figure side by side.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Side<T> {
    /// What the plan recorded before the work.
    pub planned: Figure<T>,
    /// What was recorded after.
    pub actual: Figure<T>,
}

/// Tokens: planned, and the actual of each source, which are not added.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TokenSide {
    /// The plan's likely tokens.
    pub planned: Figure<u64>,
    /// Durable records, all roles and models.
    pub actual_durable: Figure<u64>,
    /// The live series, all roles and models.
    pub actual_live: Figure<u64>,
}

/// Files: what the plan named, what was recorded, and how they differ when both are known.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Files {
    /// The files the plan's radius names.
    pub planned: Figure<Vec<String>>,
    /// The files recorded when the ticket closed.
    pub actual: Figure<Vec<String>>,
    /// Recorded and not planned.
    pub unplanned: Vec<String>,
    /// Planned and not recorded.
    pub not_touched: Vec<String>,
}

/// Review figures summed.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReviewSum {
    /// Review records.
    pub reviews: u64,
    /// Disposition rounds.
    pub rounds: u64,
    /// Distinct (pull request, head) pairs reviewed.
    pub heads: u64,
    /// Those pairs, so a pull request shared by two tickets counts its heads once.
    pub head_keys: BTreeSet<String>,
    /// Findings raised.
    pub findings: u64,
    /// Findings the fix rounds introduced.
    pub fix_introduced: u64,
}

/// What is measured of a ticket or of a batch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Comparison {
    /// Seconds: the likely estimate against the time recorded or measured.
    pub time_seconds: Side<u64>,
    /// The high estimate, seconds.
    pub planned_time_high_seconds: Figure<u64>,
    /// Builds: expected against finished requests.
    pub builds: Side<u64>,
    /// Tokens.
    pub tokens: TokenSide,
    /// Files.
    pub files: Files,
    /// Review records, rounds and findings.
    pub reviews: Figure<ReviewSum>,
    /// Defects after merge: no record of them exists.
    pub quality: Figure<u64>,
}

/// One ticket of a batch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TicketLine {
    /// The ticket.
    pub ticket: String,
    /// `owner/name`.
    pub repository: String,
    /// The plan's risk level.
    pub risk: Figure<String>,
    /// Whether its stays reach a final state of the lifecycle, whatever state the plan holds the
    /// change in: a change merged outside the plan is still Planned there.
    #[serde(default)]
    pub ended: bool,
    /// Working and waiting time.
    pub work_wait: Figure<WorkWait>,
    /// Planned against actual.
    #[serde(flatten)]
    pub comparison: Comparison,
    /// The build requests behind `builds.actual`, so a request shown against two tickets counts
    /// once where tickets are added up.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub build_requests: BTreeSet<String>,
}

const NO_DEFECT_RECORD: &str = "no record of defects after merge exists";

fn total(rows: &[super::ticket_report::TokenRow]) -> u64 {
    rows.iter()
        .map(|row| row.input + row.cache_write + row.cache_read + row.output)
        .sum()
}

fn tokens_total(figure: &Figure<Vec<super::ticket_report::TokenRow>>) -> Figure<u64> {
    match figure {
        Figure::Recorded { value } => Figure::Recorded {
            value: total(value),
        },
        Figure::NotRecorded { reason } => Figure::missing(reason.clone()),
    }
}

fn or_missing<T>(value: Option<T>, reason: impl Into<String>) -> Figure<T> {
    value.map_or_else(
        || Figure::missing(reason),
        |value| Figure::Recorded { value },
    )
}

fn review_sum(figure: &Figure<crate::review::stats::TicketStats>) -> Figure<ReviewSum> {
    match figure {
        Figure::Recorded { value } => {
            let findings = |by: &crate::review::stats::BySeverity| by.high + by.medium + by.low;
            Figure::Recorded {
                value: ReviewSum {
                    reviews: value.totals.reviews,
                    rounds: value.totals.rounds,
                    heads: value.totals.heads,
                    head_keys: value.totals.head_keys.clone(),
                    findings: findings(&value.totals.findings),
                    fix_introduced: findings(&value.totals.fix_introduced),
                },
            }
        }
        Figure::NotRecorded { reason } => Figure::missing(reason.clone()),
    }
}

fn files_of(planned: Figure<Vec<String>>, actual: Figure<Vec<String>>) -> Files {
    let (unplanned, not_touched) = match (&planned, &actual) {
        (Figure::Recorded { value: planned }, Figure::Recorded { value: actual }) => (
            actual
                .iter()
                .filter(|file| !planned.contains(file))
                .cloned()
                .collect(),
            planned
                .iter()
                .filter(|file| !actual.contains(file))
                .cloned()
                .collect(),
        ),
        _ => (Vec::new(), Vec::new()),
    };
    Files {
        planned,
        actual,
        unplanned,
        not_touched,
    }
}

/// The line of one ticket: the plan's side from `change`, the actual from `report` and the
/// ticket's measured `span`.
#[must_use]
#[implements("FR-086-AC-4", "FR-086-AC-5")]
pub fn ticket_line(
    change: &Change,
    report: &TicketReport,
    span: Option<Span>,
    work_wait: Figure<WorkWait>,
) -> TicketLine {
    let ticket = &change.ticket;
    let radius = change.radius.as_ref();
    let estimate = radius.and_then(|radius| radius.estimate.as_ref());
    let actuals = radius.and_then(|radius| radius.actuals.as_ref());
    let measured = span
        .and_then(|span| span.work_start.zip(span.ended_at))
        .map(|(start, end)| (end - start).max(0).cast_unsigned());
    let actual_time = match (actuals.and_then(|actuals| actuals.time_s), measured) {
        (Some(recorded), _) => Figure::Recorded { value: recorded },
        (None, Some(measured)) => Figure::Recorded { value: measured },
        (None, None) => Figure::missing(format!(
            "the plan records no actual time of {ticket} and it has not ended with a working stage recorded"
        )),
    };
    let planned_files = match radius.map(|radius| &radius.files) {
        Some(files) if !files.is_empty() => Figure::Recorded {
            value: files.clone(),
        },
        _ => Figure::missing(format!("the plan records no files for {ticket}")),
    };
    let actual_files = match actuals.map(|actuals| &actuals.files) {
        Some(files) if !files.is_empty() => Figure::Recorded {
            value: files.clone(),
        },
        _ => Figure::missing(format!(
            "no record of the files {ticket} touched: record them with plan radius set --actual-file; reading them from GitHub takes a request per pull request"
        )),
    };
    let builds_actual = match &report.builds {
        Figure::Recorded {
            value: Builds { count, .. },
        } => Figure::Recorded {
            value: *count as u64,
        },
        Figure::NotRecorded { reason } => Figure::missing(reason.clone()),
    };
    TicketLine {
        ticket: ticket.clone(),
        repository: change.repository.clone(),
        risk: or_missing(
            radius
                .and_then(|radius| radius.risk.as_ref())
                .map(|risk| risk.level.clone()),
            format!("the plan records no risk level for {ticket}"),
        ),
        ended: span.is_some_and(|span| span.ended_at.is_some()),
        work_wait,
        comparison: Comparison {
            time_seconds: Side {
                planned: or_missing(
                    estimate.and_then(|estimate| estimate.time_likely_s),
                    format!("the plan records no time estimate for {ticket}"),
                ),
                actual: actual_time,
            },
            planned_time_high_seconds: or_missing(
                estimate.and_then(|estimate| estimate.time_high_s),
                format!("the plan records no time estimate for {ticket}"),
            ),
            builds: Side {
                planned: or_missing(
                    radius
                        .and_then(|radius| radius.expected_builds)
                        .map(u64::from),
                    format!("the plan records no expected builds for {ticket}"),
                ),
                actual: builds_actual,
            },
            tokens: token_side(
                estimate.and_then(|estimate| estimate.tokens_likely),
                &report.tokens,
                ticket,
            ),
            files: files_of(planned_files, actual_files),
            reviews: review_sum(&report.reviews),
            quality: Figure::missing(NO_DEFECT_RECORD),
        },
        build_requests: match &report.builds {
            Figure::Recorded { value } => value.requests.clone(),
            Figure::NotRecorded { .. } => BTreeSet::new(),
        },
    }
}

fn token_side(planned: Option<u64>, actual: &Tokens, ticket: &str) -> TokenSide {
    TokenSide {
        planned: or_missing(
            planned,
            format!("the plan records no token estimate for {ticket}"),
        ),
        actual_durable: tokens_total(&actual.durable),
        actual_live: tokens_total(&actual.live),
    }
}

/// The sum of the figures of every member, or why one is missing.
fn sum<'a, I>(parts: I) -> Figure<u64>
where
    I: IntoIterator<Item = (&'a str, &'a Figure<u64>)>,
{
    let mut total = 0;
    let mut missing = Vec::new();
    let mut count = 0;
    for (ticket, figure) in parts {
        count += 1;
        match figure {
            Figure::Recorded { value } => total += value,
            Figure::NotRecorded { reason } => missing.push(format!("{ticket}: {reason}")),
        }
    }
    if count == 0 {
        Figure::missing("the batch has no ticket in the plan")
    } else if missing.is_empty() {
        Figure::Recorded { value: total }
    } else {
        Figure::missing(missing.join("; "))
    }
}

/// The union of the file lists of every member, or why one is missing.
fn union<'a, I>(parts: I) -> Figure<Vec<String>>
where
    I: IntoIterator<Item = (&'a str, &'a Figure<Vec<String>>)>,
{
    let mut files = BTreeSet::new();
    let mut missing = Vec::new();
    for (ticket, figure) in parts {
        match figure {
            Figure::Recorded { value } => files.extend(value.iter().cloned()),
            Figure::NotRecorded { reason } => missing.push(format!("{ticket}: {reason}")),
        }
    }
    if files.is_empty() && missing.is_empty() {
        Figure::missing("the batch has no ticket in the plan")
    } else if missing.is_empty() {
        Figure::Recorded {
            value: files.into_iter().collect(),
        }
    } else {
        Figure::missing(missing.join("; "))
    }
}

fn sum_reviews(lines: &[&TicketLine]) -> Figure<ReviewSum> {
    let mut total = ReviewSum::default();
    let mut missing = Vec::new();
    for line in lines {
        match &line.comparison.reviews {
            Figure::Recorded { value } => {
                total.reviews += value.reviews;
                total.rounds += value.rounds;
                total.head_keys.extend(value.head_keys.iter().cloned());
                total.heads = total.head_keys.len() as u64;
                total.findings += value.findings;
                total.fix_introduced += value.fix_introduced;
            }
            Figure::NotRecorded { reason } => missing.push(format!("{}: {reason}", line.ticket)),
        }
    }
    if lines.is_empty() {
        Figure::missing("the batch has no ticket in the plan")
    } else if missing.is_empty() {
        Figure::Recorded { value: total }
    } else {
        Figure::missing(missing.join("; "))
    }
}

/// The builds of a set of tickets: the requests behind them, each once, where every ticket has a
/// figure; `summed` says what is missing when one has not. A request shown against two tickets
/// is one build.
fn distinct_builds(lines: &[&TicketLine], summed: Figure<u64>) -> Figure<u64> {
    match summed {
        Figure::Recorded { .. } => Figure::Recorded {
            value: lines
                .iter()
                .flat_map(|line| &line.build_requests)
                .collect::<BTreeSet<_>>()
                .len() as u64,
        },
        missing => missing,
    }
}

/// The comparison of a set of tickets: each figure is the sum over all of them, or not recorded
/// naming the tickets that lack it.
#[must_use]
#[implements("FR-086-AC-4")]
pub fn aggregate(lines: &[&TicketLine]) -> Comparison {
    let pick = |f: fn(&Comparison) -> &Figure<u64>| {
        sum(lines
            .iter()
            .map(|line| (line.ticket.as_str(), f(&line.comparison))))
    };
    let files = |f: fn(&Comparison) -> &Figure<Vec<String>>| {
        union(
            lines
                .iter()
                .map(|line| (line.ticket.as_str(), f(&line.comparison))),
        )
    };
    Comparison {
        time_seconds: Side {
            planned: pick(|c| &c.time_seconds.planned),
            actual: pick(|c| &c.time_seconds.actual),
        },
        planned_time_high_seconds: pick(|c| &c.planned_time_high_seconds),
        builds: Side {
            planned: pick(|c| &c.builds.planned),
            actual: distinct_builds(lines, pick(|c| &c.builds.actual)),
        },
        tokens: TokenSide {
            planned: pick(|c| &c.tokens.planned),
            actual_durable: pick(|c| &c.tokens.actual_durable),
            actual_live: pick(|c| &c.tokens.actual_live),
        },
        files: files_of(files(|c| &c.files.planned), files(|c| &c.files.actual)),
        reviews: sum_reviews(lines),
        quality: Figure::missing(NO_DEFECT_RECORD),
    }
}

/// The tickets at one risk level and what they add up to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RiskGroup {
    /// The level, as the plan records it.
    pub level: String,
    /// Its tickets.
    pub tickets: Vec<String>,
    /// Their figures.
    #[serde(flatten)]
    pub comparison: Comparison,
}

/// The risk groups of `lines`, by level in name order, and the tickets with no level.
#[must_use]
#[implements("FR-086-AC-4")]
pub fn by_risk(lines: &[TicketLine]) -> (Vec<RiskGroup>, Vec<String>) {
    let mut groups: BTreeMap<&str, Vec<&TicketLine>> = BTreeMap::new();
    let mut none = Vec::new();
    for line in lines {
        match &line.risk {
            Figure::Recorded { value } => groups.entry(value).or_default().push(line),
            Figure::NotRecorded { .. } => none.push(line.ticket.clone()),
        }
    }
    let groups = groups
        .into_iter()
        .map(|(level, lines)| RiskGroup {
            level: level.to_owned(),
            tickets: lines.iter().map(|line| line.ticket.clone()).collect(),
            comparison: aggregate(&lines),
        })
        .collect();
    (groups, none)
}

/// The working and waiting time of every member added, or why one is missing.
#[must_use]
pub fn sum_work_wait(lines: &[TicketLine]) -> Figure<WorkWait> {
    let mut total = WorkWait::default();
    let mut missing = Vec::new();
    for line in lines {
        match &line.work_wait {
            Figure::Recorded { value } => {
                for stage in &value.stages {
                    total.add(
                        &stage.stage,
                        stage.kind,
                        stage.reason.as_deref(),
                        stage.seconds,
                    );
                }
            }
            Figure::NotRecorded { reason } => missing.push(format!("{}: {reason}", line.ticket)),
        }
    }
    if lines.is_empty() {
        Figure::missing("the batch has no ticket in the plan")
    } else if missing.is_empty() {
        Figure::Recorded { value: total }
    } else {
        Figure::missing(missing.join("; "))
    }
}

#[cfg(test)]
mod tests;
