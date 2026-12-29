// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow batch-report`: per batch of a program's plan, its time, builds, reviews, tokens, quality,
//! files and risk level, the plan's side next to the recorded one (FR-086).

use std::collections::{BTreeMap, BTreeSet};

use clap::Args;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::measures::{
    self, BatchTime, Comparison, RiskGroup, TicketLine, WorkWait, aggregate, batch_time,
};
use super::ticket_report::{
    BuildSources, Figure, GroupMembers, SourceArgs, TokenFileFreshness, duration, gather,
    log_journeys, render_build_sources, render_token_files, ticket_of,
};
use super::{FlowCode, FlowError, Unavailable, print, resolve_program};
use crate::flow::samples;
use crate::plan::document::Plan;

pub(super) const EXIT_HELP: &str = "\
Exit status:
  0  every source named was read
  1  a source named was not read; its figures say \"not recorded\" with the reason
  3  the program is unknown or a batch named is not in its plan";

/// `flow batch-report` inputs.
#[derive(Args, Debug)]
pub struct BatchReportArgs {
    /// The program whose plan holds the batches.
    #[arg(long)]
    pub program: String,
    /// A batch to report; repeat for each. All batches of the plan by default.
    #[arg(long = "batch", value_name = "NAME")]
    pub batches: Vec<String>,
    /// Where the recorded figures are read from. A ticket's stays come from the log when
    /// `--change` names its change, else from the plan's own history.
    #[command(flatten)]
    pub sources: SourceArgs,
}

/// One batch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatchLine {
    /// Its name.
    pub name: String,
    /// `owner/name`.
    pub repository: String,
    /// Its state in the plan.
    pub state: String,
    /// Whether its state is final.
    pub finished: bool,
    /// First member entering work to last member ending.
    pub time: Figure<BatchTime>,
    /// Working and waiting time of the members added.
    pub work_wait: Figure<WorkWait>,
    /// By the risk level the plan records for each ticket.
    pub by_risk: Vec<RiskGroup>,
    /// Tickets with no risk level recorded.
    pub risk_not_recorded: Vec<String>,
    /// The batch's figures.
    #[serde(flatten)]
    pub comparison: Comparison,
    /// Its tickets.
    pub tickets: Vec<TicketLine>,
}

/// The report over the batches asked for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    /// `flow-batch-report/1`.
    pub format: String,
    /// The program.
    pub program: String,
    /// One entry per batch.
    pub batches: Vec<BatchLine>,
    /// The build records read: requests matched and not, and how fresh each host and file is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_sources: Option<BuildSources>,
    /// The token state files read and the latest record growth in each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub token_files: Vec<TokenFileFreshness>,
    /// Sources that were named and not read.
    pub unavailable: Vec<Unavailable>,
}

fn show<T>(figure: &Figure<T>, text: impl Fn(&T) -> String) -> String {
    match figure {
        Figure::Recorded { value } => text(value),
        Figure::NotRecorded { reason } => format!("not recorded ({reason})"),
    }
}

fn seconds(figure: &Figure<u64>) -> String {
    show(figure, |value| duration(*value))
}

fn count(figure: &Figure<u64>) -> String {
    show(figure, u64::to_string)
}

fn comparison_lines(prefix: &str, c: &Comparison) -> Vec<String> {
    let files = |figure: &Figure<Vec<String>>| show(figure, |files| files.len().to_string());
    vec![
        format!(
            "{prefix}time: planned {} (high {}), actual {}",
            seconds(&c.time_seconds.planned),
            seconds(&c.planned_time_high_seconds),
            seconds(&c.time_seconds.actual)
        ),
        format!(
            "{prefix}builds: planned {}, actual {}",
            count(&c.builds.planned),
            count(&c.builds.actual)
        ),
        format!(
            "{prefix}tokens: planned {}, actual durable {}, actual live {}",
            count(&c.tokens.planned),
            count(&c.tokens.actual_durable),
            count(&c.tokens.actual_live)
        ),
        format!(
            "{prefix}files: planned {}, actual {}; unplanned {}, not touched {}",
            files(&c.files.planned),
            files(&c.files.actual),
            c.files.unplanned.len(),
            c.files.not_touched.len()
        ),
        format!(
            "{prefix}reviews: {}",
            show(&c.reviews, |r| format!(
                "{} records, {} rounds, {} heads reviewed, {} findings, {} introduced by fixes",
                r.reviews, r.rounds, r.heads, r.findings, r.fix_introduced
            ))
        ),
        format!("{prefix}quality: {}", show(&c.quality, u64::to_string)),
    ]
}

impl Report {
    fn render_text(&self) -> String {
        let mut lines = Vec::new();
        for batch in &self.batches {
            lines.push(format!(
                "batch {} ({}) {}{}",
                batch.name,
                batch.repository,
                batch.state,
                if batch.finished { ", finished" } else { "" }
            ));
            lines.push(format!(
                "  batch time: {}",
                show(&batch.time, |time| duration(time.seconds))
            ));
            lines.push(format!(
                "  working/waiting: {}",
                show(&batch.work_wait, |w| format!(
                    "working {}, waiting {}, not classified {}",
                    duration(w.working_seconds),
                    duration(w.waiting_seconds),
                    duration(w.not_recorded_seconds)
                ))
            ));
            lines.extend(comparison_lines("  ", &batch.comparison));
            for group in &batch.by_risk {
                lines.push(format!(
                    "  risk {}: {} ({})",
                    group.level,
                    group.tickets.join(", "),
                    comparison_lines("", &group.comparison)[0]
                ));
            }
            if !batch.risk_not_recorded.is_empty() {
                lines.push(format!(
                    "  risk: not recorded for {}",
                    batch.risk_not_recorded.join(", ")
                ));
            }
            for ticket in &batch.tickets {
                lines.push(format!(
                    "  {} risk {}",
                    ticket.ticket,
                    show(&ticket.risk, Clone::clone)
                ));
                lines.extend(comparison_lines("    ", &ticket.comparison));
            }
        }
        lines.extend(render_build_sources(self.build_sources.as_ref(), ""));
        lines.extend(render_token_files(&self.token_files, ""));
        for source in &self.unavailable {
            lines.push(format!("NOT READ {}: {}", source.source, source.reason));
        }
        lines.join("\n")
    }
}

/// The tickets of each landing group's batches and of each batch, by upper-case name, for the
/// builds a group or a batch was submitted as. A group wins over a batch of the same name.
fn group_members(plan: &Plan) -> GroupMembers {
    let mut map: GroupMembers = plan
        .batches
        .iter()
        .map(|batch| {
            let tickets = batch
                .members
                .iter()
                .map(|ticket| ticket.to_uppercase())
                .collect();
            (batch.name.to_uppercase(), tickets)
        })
        .collect();
    for group in &plan.landing_groups {
        let tickets = group
            .members
            .iter()
            .filter_map(|landing| plan.batch(&landing.batch))
            .flat_map(|batch| batch.members.iter().map(|ticket| ticket.to_uppercase()))
            .collect();
        map.insert(group.name.to_uppercase(), tickets);
    }
    map
}

/// The stays of a ticket: the log's when `--change` names its change and the log has them, else
/// the plan's own history.
pub(super) fn journeys_of(
    gathered: &super::ticket_report::Gathered,
    ticket: &str,
    plan_journeys: &[samples::Journey],
) -> Result<Vec<samples::Journey>, String> {
    let from_log = log_journeys(gathered, ticket);
    if let Ok(found) = &from_log
        && !found.is_empty()
    {
        return from_log;
    }
    let own: Vec<samples::Journey> = plan_journeys
        .iter()
        .filter(|journey| journey.item == ticket)
        .cloned()
        .collect();
    if own.is_empty() {
        Err(format!(
            "{}; the plan's history has no move of {ticket}",
            from_log
                .err()
                .unwrap_or_else(|| "the log has no reading".to_owned())
        ))
    } else {
        Ok(own)
    }
}

/// Builds the report and prints it; false when a source named was not read.
///
/// # Errors
///
/// The program is unknown, a batch named is not in its plan, or a `--change` is malformed.
pub(super) fn run(args: &BatchReportArgs, json: bool) -> Result<bool, FlowError> {
    let program = resolve_program(&args.program)?;
    let mut store = crate::program_registry::connect()
        .map_err(|error| FlowError::new(FlowCode::Program, error.to_string()))?;
    let program_id = crate::factory::model::ProgramId::new(&args.program)
        .map_err(|error| FlowError::new(FlowCode::Program, error.to_string()))?;
    let events = crate::factory::log::FactoryLog::new(&mut store, &program_id)
        .read()
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let filled = BatchReportArgs {
        program: args.program.clone(),
        batches: args.batches.clone(),
        sources: super::round::report_sources(args.sources.clone(), Some(&args.program))?,
    };
    let report = report_of_with_events(&filled, &program.scope().plan, &events)?;
    print(&report, report.render_text(), json);
    Ok(report.unavailable.is_empty())
}

/// The report of `plan`, the plan of the program `args` names.
///
/// # Errors
///
/// A batch named is not in the plan, or a `--change` is malformed.
#[implements("FR-086-AC-3", "FR-086-AC-4", "FR-086-AC-6")]
pub(super) fn report_of(args: &BatchReportArgs, plan: &Plan) -> Result<Report, FlowError> {
    report_of_with_events(args, plan, &[])
}

fn report_of_with_events(
    args: &BatchReportArgs,
    plan: &Plan,
    factory_events: &[crate::factory::event::Event],
) -> Result<Report, FlowError> {
    report_and_extent(args, plan, factory_events).map(|(report, _)| report)
}

/// What the report's records reach over.
#[derive(Debug, Default)]
pub(super) struct Extent {
    /// The course of each ticket whose work is over, as the plan recorded it.
    pub courses: BTreeMap<String, measures::Course>,
    /// The host whose first build record is the latest, and its Unix seconds: from then on every
    /// host that has build records has them.
    pub builds_from: Option<(String, i64)>,
    /// The same for token records.
    pub tokens_from: Option<(String, i64)>,
}

/// The report, and what its records reach over.
///
/// # Errors
///
/// As [`report_of`].
pub(super) fn report_and_extent(
    args: &BatchReportArgs,
    plan: &Plan,
    factory_events: &[crate::factory::event::Event],
) -> Result<(Report, Extent), FlowError> {
    let mut batches = Vec::new();
    if args.batches.is_empty() {
        batches.extend(plan.batches.iter());
    }
    for name in &args.batches {
        batches.push(plan.batch(name).ok_or_else(|| {
            FlowError::new(
                FlowCode::Program,
                format!("{} has no batch {name} in its plan", args.program),
            )
        })?);
    }
    let tickets: Vec<String> = batches
        .iter()
        .flat_map(|batch| &batch.members)
        .filter(|member| plan.change(member).is_some())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .cloned()
        .collect();
    let mut gathered = gather(&args.sources, &tickets, &group_members(plan))?;
    let plan_journeys = samples::from_factory_events(plan, factory_events);
    let mut lines = Vec::new();
    let extent = Extent {
        courses: gathered
            .lifecycle()
            .map_or_else(BTreeMap::new, |lifecycle| {
                plan_journeys
                    .iter()
                    .filter_map(|journey| {
                        let course = measures::course(journey, lifecycle)?;
                        Some((journey.item.clone(), course))
                    })
                    .collect()
            }),
        builds_from: gathered.builds_from(),
        tokens_from: gathered.tokens_from(),
    };
    for batch in batches {
        let mut tickets = Vec::new();
        let mut spans = Vec::new();
        for member in &batch.members {
            let Some(change) = plan.change(member) else {
                continue;
            };
            let journeys = journeys_of(&gathered, member, &plan_journeys);
            let report = ticket_of(
                &mut gathered,
                member,
                journeys.as_deref().map_err(Clone::clone),
            );
            let span = journeys
                .as_ref()
                .ok()
                .map(|journeys| measures::span(journeys, gathered.lifecycle()));
            spans.push((member.as_str(), span));
            let work_wait = report.work_wait.clone();
            tickets.push(measures::ticket_line(change, &report, span, work_wait));
        }
        let refs: Vec<&TicketLine> = tickets.iter().collect();
        let (by_risk, risk_not_recorded) = measures::by_risk(&tickets);
        lines.push(BatchLine {
            name: batch.name.clone(),
            repository: batch.repository.clone(),
            state: batch.status.state.clone(),
            finished: batch.status.ended,
            time: batch_time(&spans),
            work_wait: measures::sum_work_wait(&tickets),
            by_risk,
            risk_not_recorded,
            comparison: aggregate(&refs),
            tickets,
        });
    }
    let report = Report {
        format: "flow-batch-report/1".to_owned(),
        program: args.program.clone(),
        batches: lines,
        build_sources: gathered.build_sources(),
        token_files: gathered.token_files(),
        unavailable: gathered.unavailable,
    };
    Ok((report, extent))
}

#[cfg(test)]
mod tests;
