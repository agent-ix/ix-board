// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow report`: the pack's measures, the bottlenecks and the standing of each owner, read from
//! an observation log (FR-077). The pack declares every measure, owner, source and target.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use clap::Args;
use ix_trace_rs::implements;
use serde::Serialize;

use super::log::{self, LoggedResult, Observation};
use super::pack::{Measure, MeasureKind, Pack, time_seconds, time_text};
use super::{FlowCode, FlowError, PackDir};

pub(super) const EXIT_HELP: &str = "\
Exit status:
  0  every measure is in range and complete
  1  a measure is out of range or incomplete
  3  the pack is missing or invalid
  4  the log could not be read, or holds no reading of the pack's lifecycle";

const FORMAT: &str = "flow-report/1";
const BRIEF_BOTTLENECKS: usize = 3;
const NO_OWNER: &str = "(no owner)";

/// `flow report` inputs.
#[derive(Args, Debug)]
pub struct ReportArgs {
    /// The observation log to read.
    #[arg(long, value_name = "FILE")]
    pub log: PathBuf,
    /// The pack that declares the measures.
    #[command(flatten)]
    pub dir: PackDir,
    /// Leave out readings before this RFC 3339 time.
    #[arg(long, value_name = "TIME")]
    pub from: Option<String>,
    /// Report on the readings from this RFC 3339 time and compare each measure with the readings
    /// before it: the improvement run.
    #[arg(long, value_name = "TIME")]
    pub baseline_until: Option<String>,
    /// Print only what is out of range, incomplete or the slowest, for a reader who decides.
    #[arg(long)]
    pub brief: bool,
}

/// Where a measure stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Its reading is at or below its target.
    InRange,
    /// Its reading is above its target.
    OutOfRange,
    /// It has no reading or no target.
    Incomplete,
}

/// A measure and its reading.
#[derive(Clone, Debug, Serialize)]
pub struct MeasureReading {
    /// The pack's measure.
    #[serde(flatten)]
    pub measure: Measure,
    /// The reading: seconds for a dwell, a count for violations; null when the log has none.
    pub value: Option<i64>,
    /// Where it stands.
    pub status: Status,
    /// What the pack or the log lacks: `owner`, `source`, `target`, `data`.
    pub missing: Vec<&'static str>,
}

/// The time subjects spent in one state.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Bottleneck {
    /// The state.
    pub state: String,
    /// How many stays there were.
    pub stays: usize,
    /// Stays that had not ended at the end of the log.
    pub open: usize,
    /// Seconds spent in it, all stays.
    pub total: i64,
    /// The median stay in seconds.
    pub median: i64,
    /// The longest stay in seconds.
    pub longest: i64,
    /// The subject of the longest stay.
    pub longest_item: String,
}

/// The measures of one owner.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct OwnerStanding {
    /// The owner the pack names, or `(no owner)`.
    pub owner: String,
    /// Measures in range.
    pub in_range: usize,
    /// Measures out of range.
    pub out_of_range: usize,
    /// Measures with no reading or target.
    pub incomplete: usize,
}

/// One measure before and after the baseline time.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Change {
    /// The measure's id.
    pub id: String,
    /// The reading before; null when there was none.
    pub before: Option<i64>,
    /// The reading since; null when there is none.
    pub after: Option<i64>,
    /// `after - before` when both exist.
    pub change: Option<i64>,
    /// Whether it fell: a lower reading is better for every kind of measure.
    pub better: Option<bool>,
}

/// The improvement run.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Improvement {
    /// The time that splits the log.
    pub baseline_until: String,
    /// One entry for each measure.
    pub measures: Vec<Change>,
}

/// The report.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    /// `flow-report/1`.
    pub format: &'static str,
    /// The lifecycle read.
    pub lifecycle: String,
    /// The first reading counted.
    pub from: String,
    /// The last reading of the log.
    pub until: String,
    /// How many readings were counted.
    pub readings: usize,
    /// How many subjects they are of.
    pub items: usize,
    /// The pack's measures, in pack order.
    pub measures: Vec<MeasureReading>,
    /// The states, the one with the most time first.
    pub bottlenecks: Vec<Bottleneck>,
    /// The owners, by name.
    pub owners: Vec<OwnerStanding>,
    /// Present with `--baseline-until`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub improvement: Option<Improvement>,
}

impl Report {
    /// Whether every measure is in range and complete.
    #[must_use]
    pub fn clean(&self) -> bool {
        self.measures
            .iter()
            .all(|reading| reading.status == Status::InRange)
    }
}

/// A stay of one subject in one state.
pub(crate) struct Stay {
    pub(crate) item: String,
    pub(crate) state: String,
    /// When the stay began, in Unix seconds.
    pub(crate) start: i64,
    pub(crate) seconds: i64,
    pub(crate) open: bool,
}

type Readings = [(i64, Observation)];

/// The stays of every subject. A reading with another state, or none, ends the stay before it; a
/// stay that no reading ended lasts to `end`.
pub(crate) fn stays(readings: &Readings, end: i64) -> Vec<Stay> {
    let mut by_item = BTreeMap::<&str, Vec<&(i64, Observation)>>::new();
    for reading in readings {
        by_item.entry(&reading.1.item).or_default().push(reading);
    }
    let mut stays = Vec::new();
    for (item, list) in by_item {
        let mut current: Option<(&str, i64)> = None;
        for (at, observation) in list {
            let state = observation.state.as_deref();
            if current.is_some_and(|(held, _)| Some(held) == state) {
                continue;
            }
            if let Some((held, since)) = current.take() {
                stays.push(Stay {
                    item: item.to_owned(),
                    state: held.to_owned(),
                    start: since,
                    seconds: at - since,
                    open: false,
                });
            }
            current = state.map(|state| (state, *at));
        }
        if let Some((held, since)) = current {
            stays.push(Stay {
                item: item.to_owned(),
                state: held.to_owned(),
                start: since,
                seconds: (end - since).max(0),
                open: true,
            });
        }
    }
    stays
}

fn median(sorted: &[i64]) -> i64 {
    let middle = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        (sorted[middle - 1] + sorted[middle]) / 2
    } else {
        sorted[middle]
    }
}

/// The states with their time, leaving out those no move leaves: work does not wait there.
fn bottlenecks(stays: &[Stay], finished: &BTreeSet<String>) -> Vec<Bottleneck> {
    let mut by_state = BTreeMap::<&str, Vec<&Stay>>::new();
    for stay in stays.iter().filter(|stay| !finished.contains(&stay.state)) {
        by_state.entry(&stay.state).or_default().push(stay);
    }
    let mut all = by_state
        .into_iter()
        .map(|(state, list)| {
            let mut seconds = list.iter().map(|stay| stay.seconds).collect::<Vec<_>>();
            seconds.sort_unstable();
            let longest = list
                .iter()
                .max_by_key(|stay| (stay.seconds, std::cmp::Reverse(&stay.item)))
                .expect("a state has a stay");
            Bottleneck {
                state: state.to_owned(),
                stays: list.len(),
                open: list.iter().filter(|stay| stay.open).count(),
                total: seconds.iter().sum(),
                median: median(&seconds),
                longest: longest.seconds,
                longest_item: longest.item.clone(),
            }
        })
        .collect::<Vec<_>>();
    all.sort_by(|a, b| b.total.cmp(&a.total).then_with(|| a.state.cmp(&b.state)));
    all
}

/// The reading of `measure`, `None` when the log has nothing to read.
fn value(measure: &Measure, readings: &Readings, stays: &[Stay]) -> Option<i64> {
    match measure.kind {
        MeasureKind::DwellMedian | MeasureKind::DwellMax => {
            let mut seconds = stays
                .iter()
                .filter(|stay| Some(&stay.state) == measure.state.as_ref())
                .map(|stay| stay.seconds)
                .collect::<Vec<_>>();
            seconds.sort_unstable();
            match (measure.kind, seconds.last()) {
                (_, None) => None,
                (MeasureKind::DwellMax, Some(longest)) => Some(*longest),
                _ => Some(median(&seconds)),
            }
        }
        MeasureKind::ViolatingItems => {
            if readings.is_empty() {
                return None;
            }
            let rule = measure.rule.as_ref()?;
            let broken = readings
                .iter()
                .filter(|(_, observation)| {
                    observation
                        .findings
                        .iter()
                        .any(|f| &f.rule == rule && f.result == LoggedResult::Violation)
                })
                .map(|(_, observation)| observation.item.as_str())
                .collect::<BTreeSet<_>>();
            Some(i64::try_from(broken.len()).unwrap_or(i64::MAX))
        }
    }
}

fn reading(measure: &Measure, readings: &Readings, stays: &[Stay]) -> MeasureReading {
    let value = value(measure, readings, stays);
    let mut missing = Vec::new();
    for (name, absent) in [
        ("owner", measure.owner.is_none()),
        ("source", measure.source.is_none()),
        ("target", measure.target.is_none()),
        ("data", value.is_none()),
    ] {
        if absent {
            missing.push(name);
        }
    }
    let status = match (value, measure.target) {
        (Some(value), Some(target)) if value > target => Status::OutOfRange,
        _ if !missing.is_empty() => Status::Incomplete,
        _ => Status::InRange,
    };
    MeasureReading {
        measure: measure.clone(),
        value,
        status,
        missing,
    }
}

fn readings_of(pack: &Pack, readings: &Readings, stays: &[Stay]) -> Vec<MeasureReading> {
    pack.measures
        .iter()
        .map(|measure| reading(measure, readings, stays))
        .collect()
}

/// The stays of the whole log before `until` that reach into the window from `start`, to `end`.
/// A stay keeps its real start and length, so one that began before the window is not made
/// shorter by it.
fn stays_in(readings: &Readings, start: Option<i64>, until: Option<i64>, end: i64) -> Vec<Stay> {
    let known = readings
        .iter()
        .take_while(|(at, _)| until.is_none_or(|until| *at < until))
        .cloned()
        .collect::<Vec<_>>();
    stays(&known, end)
        .into_iter()
        .filter(|stay| start.is_none_or(|start| stay.start + stay.seconds > start))
        .collect()
}

fn owners(measures: &[MeasureReading]) -> Vec<OwnerStanding> {
    let mut by_owner = BTreeMap::<&str, OwnerStanding>::new();
    for reading in measures {
        let owner = reading.measure.owner.as_deref().unwrap_or(NO_OWNER);
        let standing = by_owner.entry(owner).or_insert_with(|| OwnerStanding {
            owner: owner.to_owned(),
            in_range: 0,
            out_of_range: 0,
            incomplete: 0,
        });
        match reading.status {
            Status::InRange => standing.in_range += 1,
            Status::OutOfRange => standing.out_of_range += 1,
            Status::Incomplete => standing.incomplete += 1,
        }
    }
    by_owner.into_values().collect()
}

/// The readings from `start` up to, not including, `until`, and how many there are. A log holds a
/// line only when something changed, so a change that rests in a state has none inside the
/// window: its last reading before `start` stands in as a reading at `start`, with its findings,
/// because a rule it breaks is still broken. A change in a state in `finished` has ended, and a
/// rule it broke does not count in a later window.
fn window(
    readings: &Readings,
    start: Option<i64>,
    until: Option<i64>,
    finished: &BTreeSet<String>,
) -> (Vec<(i64, Observation)>, usize) {
    let mut carried = BTreeMap::<&str, &(i64, Observation)>::new();
    let mut inside = Vec::new();
    for reading in readings {
        let (at, observation) = reading;
        if until.is_some_and(|until| *at >= until) {
            break;
        }
        if start.is_none_or(|start| *at >= start) {
            inside.push(reading.clone());
        } else {
            carried.insert(&observation.item, reading);
        }
    }
    let count = inside.len();
    let mut all = Vec::with_capacity(carried.len() + count);
    for (_, observation) in carried.into_values() {
        let mut stands_in = observation.clone();
        if observation
            .state
            .as_ref()
            .is_some_and(|state| finished.contains(state))
        {
            stands_in.findings.clear();
        }
        all.push((start.unwrap_or_default(), stands_in));
    }
    all.extend(inside);
    (all, count)
}

/// The report of `readings` (oldest first) under `pack`. `from` leaves out earlier readings;
/// `baseline_until` makes the report cover the readings from it and compares them with those
/// before.
///
/// # Errors
///
/// [`FlowCode::Log`] when there is no reading to report on.
#[implements(
    "FR-077-AC-1",
    "FR-077-AC-2",
    "FR-077-AC-3",
    "FR-077-AC-4",
    "FR-077-AC-5"
)]
pub fn report(
    pack: &Pack,
    readings: &Readings,
    from: Option<i64>,
    baseline_until: Option<i64>,
) -> Result<Report, FlowError> {
    let end = readings.last().map_or(0, |(at, _)| *at);
    let start = baseline_until.or(from);
    let (current, current_new) = window(readings, start, None, &pack.final_states);
    if current_new == 0 {
        return Err(FlowError::new(
            FlowCode::Log,
            format!(
                "the log holds no reading of {} in the window",
                pack.lifecycle
            ),
        ));
    }
    let stays = stays_in(readings, start, None, end);
    let measures = readings_of(pack, &current, &stays);
    let improvement = baseline_until.map(|until| {
        let (before, _) = window(readings, from, Some(until), &pack.final_states);
        let before_stays = stays_in(readings, from, Some(until), until);
        let earlier = readings_of(pack, &before, &before_stays);
        Improvement {
            baseline_until: time_text(until),
            measures: measures
                .iter()
                .zip(&earlier)
                .map(|(now, then)| {
                    let change = now.value.zip(then.value).map(|(now, then)| now - then);
                    Change {
                        id: now.measure.id.clone(),
                        before: then.value,
                        after: now.value,
                        change,
                        better: change.map(|change| change < 0),
                    }
                })
                .collect(),
        }
    });
    Ok(Report {
        format: FORMAT,
        lifecycle: pack.lifecycle.clone(),
        from: time_text(current[0].0),
        until: time_text(end),
        readings: current_new,
        items: current
            .iter()
            .map(|(_, observation)| observation.item.as_str())
            .collect::<BTreeSet<_>>()
            .len(),
        owners: owners(&measures),
        bottlenecks: bottlenecks(&stays, &pack.final_states),
        measures,
        improvement,
    })
}

/// `3d 4h`, `5h 10m`, `12m` or `40s`.
fn span(seconds: i64) -> String {
    let (days, hours, minutes) = (
        seconds / 86_400,
        seconds % 86_400 / 3_600,
        seconds % 3_600 / 60,
    );
    if days > 0 {
        format!("{days}d {hours}h")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else if minutes > 0 {
        format!("{minutes}m")
    } else {
        format!("{seconds}s")
    }
}

fn shown(measure: &Measure, amount: i64) -> String {
    match measure.kind {
        MeasureKind::ViolatingItems => amount.to_string(),
        _ => span(amount),
    }
}

fn measure_line(reading: &MeasureReading) -> String {
    let measure = &reading.measure;
    let amount = |amount: Option<i64>| amount.map_or("-".to_owned(), |a| shown(measure, a));
    let status = match reading.status {
        Status::InRange => "in range",
        Status::OutOfRange => "OUT OF RANGE",
        Status::Incomplete => "INCOMPLETE",
    };
    let missing = if reading.missing.is_empty() {
        String::new()
    } else {
        format!("  missing: {}", reading.missing.join(", "))
    };
    format!(
        "  {} {}: {} of at most {}  [{status}]  owner {}  source {}{missing}",
        measure.id,
        measure.title,
        amount(reading.value),
        amount(measure.target),
        measure.owner.as_deref().unwrap_or("-"),
        measure.source.as_deref().unwrap_or("-"),
    )
}

fn bottleneck_line(bottleneck: &Bottleneck) -> String {
    format!(
        "  {}: {} in {} stays ({} not ended), median {}, longest {} ({})",
        bottleneck.state,
        span(bottleneck.total),
        bottleneck.stays,
        bottleneck.open,
        span(bottleneck.median),
        span(bottleneck.longest),
        bottleneck.longest_item,
    )
}

impl Report {
    /// The report as text; `brief` keeps what is out of range, incomplete or slowest.
    #[must_use]
    #[implements("FR-077-AC-6")]
    pub fn render_text(&self, brief: bool) -> String {
        let mut out = format!(
            "{} readings of {} items, {} to {}\n",
            self.readings, self.items, self.from, self.until
        );
        out.push_str("\nMeasures\n");
        for reading in &self.measures {
            if !brief || reading.status != Status::InRange {
                out.push_str(&measure_line(reading));
                out.push('\n');
            }
        }
        if self.measures.is_empty() {
            out.push_str("  the pack declares no measure\n");
        } else if brief && self.clean() {
            out.push_str("  every measure is in range\n");
        }
        out.push_str("\nBottlenecks\n");
        let shown_count = if brief { BRIEF_BOTTLENECKS } else { usize::MAX };
        for bottleneck in self.bottlenecks.iter().take(shown_count) {
            out.push_str(&bottleneck_line(bottleneck));
            out.push('\n');
        }
        out.push_str("\nOwners\n");
        for owner in &self.owners {
            if !brief || owner.out_of_range + owner.incomplete > 0 {
                out.push_str(&format!(
                    "  {}: {} in range, {} out of range, {} incomplete\n",
                    owner.owner, owner.in_range, owner.out_of_range, owner.incomplete
                ));
            }
        }
        if let Some(improvement) = &self.improvement {
            out.push_str(&format!("\nSince {}\n", improvement.baseline_until));
            for change in &improvement.measures {
                let word = match change.better {
                    Some(true) => "better",
                    Some(false) if change.change == Some(0) => "unchanged",
                    Some(false) => "worse",
                    None => "not comparable",
                };
                let measure = self.measures.iter().find(|m| m.measure.id == change.id);
                let amount = |amount: Option<i64>| {
                    amount.map_or("-".to_owned(), |a| {
                        measure.map_or(a.to_string(), |m| shown(&m.measure, a))
                    })
                };
                out.push_str(&format!(
                    "  {}: {} -> {}  {word}\n",
                    change.id,
                    amount(change.before),
                    amount(change.after)
                ));
            }
        }
        out.trim_end().to_owned()
    }
}

fn time_flag(name: &str, text: &str) -> Result<i64, FlowError> {
    time_seconds(text).ok_or_else(|| {
        FlowError::new(
            FlowCode::Log,
            format!("--{name} {text:?} is not an RFC 3339 time"),
        )
    })
}

/// Runs `flow report`. `Ok(false)` when a measure is out of range or incomplete.
///
/// # Errors
///
/// The pack is missing or invalid, or the log cannot be read or has no reading to report on.
#[implements("FR-077-AC-1", "FR-077-AC-7")]
pub fn run(args: &ReportArgs, json: bool) -> Result<bool, FlowError> {
    let pack = args.dir.load()?.ok_or_else(|| {
        FlowError::new(
            FlowCode::Pack,
            "no rule pack: give --pack or IX_BOARD_FLOW_PACK",
        )
    })?;
    let from = args
        .from
        .as_deref()
        .map(|t| time_flag("from", t))
        .transpose()?;
    let baseline = args
        .baseline_until
        .as_deref()
        .map(|t| time_flag("baseline-until", t))
        .transpose()?;
    let readings = log::readings(&args.log, &pack.lifecycle)?;
    let report = report(&pack, &readings, from, baseline)?;
    super::print(&report, report.render_text(args.brief), json);
    Ok(report.clean())
}
