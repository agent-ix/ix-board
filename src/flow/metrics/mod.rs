// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow metrics`: a program's general metrics over one window, compared with the program's own
//! baseline and held to limits that move only in the better direction (FR-095). The change pack
//! declares the metrics; a line of the store holds each reading.

mod declaration;
mod facts;
mod queue;
mod store;

use std::collections::BTreeSet;
use std::path::PathBuf;

use clap::Args;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

pub use declaration::{Better, Declaration, Metric, ReadingKind};
use facts::Facts;
pub use facts::Value;

use super::batch_report::{self, BatchReportArgs};
use super::pack::{time_seconds, time_text};
use super::ticket_report::{Figure, SourceArgs, duration};
use super::{FlowCode, FlowError, Unavailable, print, resolve_program, round};
use crate::retro::defects;
use crate::retro::sources::DefectCandidate;

const FORMAT: &str = "flow-metrics-reading/1";

pub(super) const EXIT_HELP: &str = "\
Exit status:
  0  no metric is worse than its limit and every source named was read
  1  a metric is worse than its limit, or a source named was not read
  3  the program is unknown, or the change pack or its metrics are missing or invalid
  4  the store or the factory log could not be read or written, or --at is refused";

/// `flow metrics` inputs.
#[derive(Args, Debug)]
pub struct MetricsArgs {
    /// The program whose work is measured.
    #[arg(long)]
    pub program: String,
    /// The JSON-lines file of readings: the baseline and the limits come from its lines.
    #[arg(long, value_name = "FILE")]
    pub store: PathBuf,
    /// Append the reading to the store; without it the reading is only printed.
    #[arg(long)]
    pub record: bool,
    /// Make the reading for this past RFC 3339 time, later than the store's last line.
    #[arg(long, value_name = "TIME")]
    pub at: Option<String>,
    /// The change pack whose metrics.json declares the metrics; `[flow] pack` by default.
    #[arg(long, value_name = "DIR", env = "IX_BOARD_PLAN_CHANGE_PACK")]
    pub change_pack: Option<PathBuf>,
    /// An ix-build `builds.jsonl`; repeatable, one per host. Found as for `flow round` by default.
    #[arg(long = "builds", value_name = "FILE")]
    pub builds: Vec<PathBuf>,
    /// A session-cost collector state file; repeatable, one per host. Found as for `flow round` by
    /// default.
    #[arg(long = "tokens", value_name = "FILE")]
    pub tokens: Vec<PathBuf>,
}

/// Where a figure stands against its limit.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Not beyond the limit by more than the tolerance.
    Within,
    /// Beyond the limit by more than the tolerance.
    Worse,
    /// There is no figure.
    NotRecorded,
}

/// A figure and the time of the reading that gave it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    /// The figure.
    pub value: f64,
    /// RFC 3339 time of its reading.
    pub at: String,
}

/// One metric of a reading.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricLine {
    /// The record that defines the metric.
    pub id: String,
    /// Its title.
    pub title: String,
    /// What it reads.
    pub reading: ReadingKind,
    /// Which way it gets better.
    pub better: Better,
    /// How far beyond the limit a figure may be, as a fraction of the limit.
    pub tolerance: f64,
    /// The least a figure may be beyond the limit, in the unit of the reading.
    pub slack: f64,
    /// The figure over the window.
    pub figure: Figure<Value>,
    /// The program's first recorded figure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline: Option<Mark>,
    /// The figure minus the baseline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub change: Option<f64>,
    /// The worst figure that is still accepted, before the tolerance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<Mark>,
    /// Where the figure stands.
    pub status: Status,
    /// When the present run of worse figures began.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worse_since: Option<String>,
}

/// One reading of a program's general metrics.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reading {
    /// `flow-metrics-reading/1`.
    pub format: String,
    /// The program.
    pub program: String,
    /// RFC 3339 time the window ends.
    pub at: String,
    /// The final state of a ticket that landed.
    pub landed_state: String,
    /// The state of a batch that landed, when the pack declares it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landed_batch_state: Option<String>,
    /// The seconds of the window.
    pub window_seconds: i64,
    /// The metrics, in declared order.
    pub metrics: Vec<MetricLine>,
    /// Sources named and not read.
    pub unavailable: Vec<Unavailable>,
}

/// An earlier entry of one metric.
struct Past<'a> {
    at: i64,
    line: &'a MetricLine,
}

fn recorded(figure: &Figure<Value>) -> Option<f64> {
    match figure {
        Figure::Recorded { value } => Some(value.value),
        Figure::NotRecorded { .. } => None,
    }
}

/// The figure the limit may move to: the worst of the hold time that ends at `at`, when each
/// window of it has a recorded figure.
#[implements("FR-095-AC-5")]
fn held(declared: &Declaration, better: Better, figures: &[(i64, f64)], at: i64) -> Option<Mark> {
    let window = declared.window_seconds;
    let mut windows = 0..declared.hold_seconds / window;
    let covered = windows.all(|back| {
        let end = at - back * window;
        figures
            .iter()
            .any(|(time, _)| *time > end - window && *time <= end)
    });
    if !covered {
        return None;
    }
    figures
        .iter()
        .filter(|(time, _)| *time > at - declared.hold_seconds && *time <= at)
        .copied()
        .reduce(|worst, next| {
            if better.is_better(worst.1, next.1) {
                next
            } else {
                worst
            }
        })
        .map(|(time, value)| Mark {
            value,
            at: time_text(time),
        })
}

#[implements("FR-095-AC-3", "FR-095-AC-4", "FR-095-AC-5", "FR-095-AC-6")]
fn judge(
    declared: &Declaration,
    metric: &Metric,
    figure: Figure<Value>,
    past: &[Past<'_>],
    at: i64,
) -> MetricLine {
    let better = metric.reading.better();
    let now = recorded(&figure);
    let mark = |value| Mark {
        value,
        at: time_text(at),
    };
    let baseline = past
        .iter()
        .find_map(|entry| entry.line.baseline.clone())
        .or_else(|| {
            // Nothing can be worse than none of what should be high: it says no work was planned.
            now.filter(|value| better == Better::Lower || *value > 0.0)
                .map(mark)
        });
    let mut limit = past
        .iter()
        .rev()
        .find_map(|entry| entry.line.limit.clone())
        .or_else(|| baseline.clone());
    if metric.ratchet {
        let figures: Vec<(i64, f64)> = past
            .iter()
            .filter_map(|entry| Some((entry.at, recorded(&entry.line.figure)?)))
            .chain(now.map(|value| (at, value)))
            .collect();
        if let (Some(from), Some(to)) = (&limit, held(declared, better, &figures, at))
            && better.is_better(to.value, from.value)
        {
            limit = Some(to);
        }
    } else {
        limit.clone_from(&baseline);
    }
    let status = match (now, &limit) {
        (Some(value), Some(limit))
            if better.beyond(value, limit.value, metric.margin(limit.value)) =>
        {
            Status::Worse
        }
        (Some(_), _) => Status::Within,
        (None, _) => Status::NotRecorded,
    };
    let worse_since = (status == Status::Worse).then(|| {
        past.iter()
            .rev()
            .find(|entry| entry.line.status != Status::NotRecorded)
            .and_then(|entry| entry.line.worse_since.clone())
            .unwrap_or_else(|| time_text(at))
    });
    MetricLine {
        id: metric.id.clone(),
        title: metric.title.clone(),
        reading: metric.reading,
        better,
        tolerance: metric.tolerance,
        slack: metric.slack,
        change: now.zip(baseline.as_ref()).map(|(now, was)| now - was.value),
        figure,
        baseline,
        limit,
        status,
        worse_since,
    }
}

/// The reading of `program` at `at`, judged by the earlier readings of `history`.
#[must_use]
#[implements("FR-095-AC-4", "FR-095-AC-8")]
fn compute(
    program: &str,
    declared: &Declaration,
    facts: &Facts<'_>,
    history: &[Reading],
    at: i64,
) -> Reading {
    let earlier: Vec<(i64, &Reading)> = history
        .iter()
        .filter(|reading| {
            reading.landed_state == declared.landed_state
                && reading.window_seconds == declared.window_seconds
        })
        .filter_map(|reading| Some((reading.at_seconds()?, reading)))
        .collect();
    let metrics = declared
        .metrics
        .iter()
        .map(|metric| {
            let past: Vec<Past<'_>> = earlier
                .iter()
                .filter(|(_, reading)| {
                    !metric.reading.of_queue()
                        || reading.landed_batch_state == declared.landed_batch_state
                })
                .filter_map(|(at, reading)| {
                    reading
                        .metrics
                        .iter()
                        .find(|line| line.reading == metric.reading && line.id == metric.id)
                        .map(|line| Past { at: *at, line })
                })
                .collect();
            let figure = facts.figure(metric.reading, declared, at);
            judge(declared, metric, figure, &past, at)
        })
        .collect();
    Reading {
        format: FORMAT.to_owned(),
        program: program.to_owned(),
        at: time_text(at),
        landed_state: declared.landed_state.clone(),
        landed_batch_state: declared.landed_batch_state.clone(),
        window_seconds: declared.window_seconds,
        metrics,
        unavailable: facts.unavailable.clone(),
    }
}

fn shown(kind: ReadingKind, value: f64) -> String {
    match kind {
        ReadingKind::MergeTime
        | ReadingKind::WaitingTime
        | ReadingKind::BatchTime
        | ReadingKind::QueueTime => {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let seconds = value.max(0.0).round() as u64;
            duration(seconds)
        }
        ReadingKind::FilesOffPlan
        | ReadingKind::TimeOffPlan
        | ReadingKind::UnreviewedMerges
        | ReadingKind::RepeatedLandingTests
        | ReadingKind::EscapedDefects => {
            format!("{:.0}%", value * 100.0)
        }
        ReadingKind::LandedTickets | ReadingKind::Tokens => format!("{value:.0}"),
        ReadingKind::Builds | ReadingKind::ReviewRounds => format!("{value:.1}"),
        ReadingKind::EjectedLandings => format!("{value:.2}"),
    }
}

impl Reading {
    /// The time the window ends, Unix seconds.
    #[must_use]
    pub fn at_seconds(&self) -> Option<i64> {
        time_seconds(&self.at)
    }

    /// Whether no metric is worse than its limit and every source was read.
    #[must_use]
    #[implements("FR-095-AC-6")]
    pub fn clean(&self) -> bool {
        self.unavailable.is_empty()
            && self
                .metrics
                .iter()
                .all(|metric| metric.status != Status::Worse)
    }

    fn render_text(&self) -> String {
        let mut lines = vec![format!(
            "general metrics of {} at {}, over {}",
            self.program,
            self.at,
            duration(self.window_seconds.max(0).cast_unsigned())
        )];
        for metric in &self.metrics {
            let show = |value: f64| shown(metric.reading, value);
            let mut line = match &metric.figure {
                Figure::Recorded { value } => {
                    format!(
                        "{}: {} (over {})",
                        metric.title,
                        show(value.value),
                        value.samples
                    )
                }
                Figure::NotRecorded { reason } => {
                    format!("{}: not recorded ({reason})", metric.title)
                }
            };
            if let Some(baseline) = &metric.baseline {
                line.push_str(&format!(", before {}", show(baseline.value)));
            }
            if let Some(limit) = &metric.limit {
                line.push_str(&format!(", limit {} since {}", show(limit.value), limit.at));
            }
            if let Some(since) = &metric.worse_since {
                line = format!("WORSE {line}, worse since {since}");
            }
            lines.push(line);
        }
        for source in &self.unavailable {
            lines.push(format!("NOT READ {}: {}", source.source, source.reason));
        }
        lines.join("\n")
    }
}

/// The time of the reading: `--at`, else `now`.
///
/// # Errors
///
/// [`FlowCode::Log`] when `--at` is not a time, is after `now`, or the reading is not later than
/// the last one of `history`.
#[implements("FR-095-AC-7")]
fn reading_time(at: Option<&str>, history: &[Reading], now: i64) -> Result<i64, FlowError> {
    let refused = |reason: String| FlowError::new(FlowCode::Log, reason);
    let time = match at {
        None => now,
        Some(text) => time_seconds(text)
            .ok_or_else(|| refused(format!("--at {text:?} is not an RFC 3339 time")))?,
    };
    if time > now {
        return Err(refused(format!("--at {} is after now", time_text(time))));
    }
    match history.last() {
        Some(last) if last.at_seconds().is_some_and(|last| time <= last) => Err(refused(format!(
            "{} is not after the store's last reading, {}",
            time_text(time),
            last.at
        ))),
        _ => Ok(time),
    }
}

/// The defects filed from the first merge the window can hold up to `at`, in the program's Linear
/// team and the teams of its planned tickets.
fn filed_defects(
    scope: &crate::program_review::ProgramScope,
    declared: &Declaration,
    at: i64,
) -> Result<Vec<DefectCandidate>, String> {
    let teams: BTreeSet<String> = scope
        .linear_team
        .iter()
        .map(String::as_str)
        .chain(
            scope
                .plan
                .changes
                .iter()
                .filter_map(|change| Some(change.ticket.rsplit_once('-')?.0)),
        )
        .map(str::to_uppercase)
        .collect();
    let source = crate::LinearGraphQlSource::from_env().map_err(|error| error.to_string())?;
    defects::read_candidates(
        &source,
        &teams.into_iter().collect::<Vec<_>>(),
        (at - declared.window_seconds) as f64 - defects::FOLLOW_UP_SECONDS,
        at as f64,
    )
}

/// Makes the reading, prints it and, with `--record`, appends it to the store; false when a metric
/// is worse than its limit or a source named was not read.
///
/// # Errors
///
/// The program is unknown, the change pack declares no valid metrics, the store or the factory log
/// cannot be read, or `--at` is refused.
#[implements("FR-095-AC-7")]
pub(super) fn run(args: &MetricsArgs, json: bool) -> Result<bool, FlowError> {
    let program = resolve_program(&args.program)?;
    let plan = &program.scope().plan;
    let history = store::read(&args.store, &args.program)?;
    let now = crate::work_scope::now_ms().div_euclid(1000);
    let at = reading_time(args.at.as_deref(), &history, now)?;
    let config = super::declared_config()?;
    let home = std::env::home_dir();
    let flags = SourceArgs {
        changes: Vec::new(),
        log: None,
        lifecycle: None,
        change_pack: args.change_pack.clone(),
        builds: args.builds.clone(),
        tokens: args.tokens.clone(),
        live_since: None,
        reviews: true,
    };
    // The plan's own moves are the one record of a ticket's course: the observation log is not
    // read, so a pull request that was given up or replaced changes nothing.
    let mut sources = SourceArgs {
        log: None,
        ..round::report_sources(flags.clone(), Some(&args.program))?
    };
    let declared = Declaration::load(sources.change_pack.as_deref().ok_or_else(|| {
        FlowError::new(
            FlowCode::Pack,
            "no change pack: name its directory with --change-pack, or declare `[flow] pack` in the configuration file",
        )
    })?)?;
    let gaps = round::add_host_files_in(
        &format!("metrics/{}", args.program),
        &mut sources,
        &flags,
        config.as_ref(),
        home.as_deref(),
        &super::hosts::ssh_cat,
    )?;
    let mut events_store = crate::program_registry::connect()
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let program_id = crate::factory::model::ProgramId::new(&args.program)
        .map_err(|error| FlowError::new(FlowCode::Program, error.to_string()))?;
    let events = crate::factory::log::FactoryLog::new(&mut events_store, &program_id)
        .read()
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let (mut report, extent) = batch_report::report_and_extent(
        &BatchReportArgs {
            program: args.program.clone(),
            batches: Vec::new(),
            sources,
        },
        plan,
        &events,
    )?;
    // Only the observation log is read by pull request.
    report
        .unavailable
        .retain(|gap| gap.source != super::TICKET_PULLS);
    report.unavailable.extend(gaps);
    let mut facts = Facts::new(&report, &extent, plan, &events, &declared);
    if declared.reads(ReadingKind::EscapedDefects) {
        facts.defects(filed_defects(program.scope(), &declared, at));
    }
    let reading = compute(&args.program, &declared, &facts, &history, at);
    if args.record {
        store::append(&args.store, &reading)?;
    }
    print(&reading, reading.render_text(), json);
    Ok(reading.clean())
}

#[cfg(test)]
mod tests;
