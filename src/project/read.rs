// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `plan project`: reads what the projection needs and prints it.

use std::path::{Path, PathBuf};

use clap::Args;

use crate::fleet::github::ChangePullRequest;
use crate::flow::pack::Pack;
use crate::flow::sources;
use crate::plan::PlanError;
use crate::plan::lifecycle::Lifecycle;
use crate::program_registry::ProgramDefinition;

use super::build::build_with_evidence;
use super::{Input, ProjectError, Projection, forecast, render, samples};
use crate::factory::view::Evidence;

/// `plan project` inputs.
#[derive(Args, Debug)]
pub struct ProjectArgs {
    /// An observation log (`flow watch` or `flow history`) whose stays give stage durations;
    /// repeatable.
    #[arg(long, value_name = "FILE")]
    pub log: Vec<PathBuf>,
    /// How many tickets may work at once; by default the program's lanes, each with its slots.
    #[arg(long, value_name = "N")]
    pub lanes: Option<u32>,
    /// Read pull requests that merged within this time, such as 720h.
    #[arg(long, default_value = "720h", value_parser = crate::agents::parse_duration)]
    pub merged_within: u64,
    /// Do not read GitHub: tickets are listed without pull requests.
    #[arg(long)]
    pub no_pull_requests: bool,
    /// Do not save the issued ranges or score earlier ones.
    #[arg(long)]
    pub no_record: bool,
}

fn lanes_of(program: &ProgramDefinition, flag: Option<u32>) -> (u32, &'static str, Option<String>) {
    if let Some(lanes) = flag {
        return (lanes.max(1), "flag", None);
    }
    let roster = program
        .scope()
        .lanes
        .iter()
        .map(|lane| lane.slots.unwrap_or(1))
        .sum::<u32>();
    if roster == 0 {
        return (
            1,
            "assumed",
            Some(
                "the program names no lanes and --lanes was not given: one lane is assumed"
                    .to_owned(),
            ),
        );
    }
    (roster, "roster", None)
}

fn pull_requests(
    program: &ProgramDefinition,
    args: &ProjectArgs,
    now_ms: i64,
    notes: &mut Vec<String>,
) -> Vec<ChangePullRequest> {
    if args.no_pull_requests {
        notes.push("pull requests were not read (--no-pull-requests)".to_owned());
        return Vec::new();
    }
    let since = now_ms.div_euclid(1000) - i64::try_from(args.merged_within).unwrap_or(i64::MAX);
    let mut unavailable = Vec::new();
    let found = sources::listed(
        &sources::github(),
        &program.repositories(),
        since,
        &mut unavailable,
    );
    notes.extend(
        unavailable
            .iter()
            .map(|source| format!("not read: {}: {}", source.source, source.reason)),
    );
    match found {
        Ok(found) => found.into_iter().map(|(_, pr)| pr).collect(),
        Err(error) => {
            notes.push(format!("not read: GitHub pull requests: {}", error.message));
            Vec::new()
        }
    }
}

/// The projection of `program`'s plan.
///
/// # Errors
///
/// The change pack is missing or malformed, or a log cannot be read.
pub fn project(
    program: &ProgramDefinition,
    change_pack: Option<&Path>,
    args: &ProjectArgs,
) -> Result<Projection, ProjectError> {
    project_with_evidence(program, change_pack, args, &Evidence::default())
}

pub(crate) fn project_with_evidence(
    program: &ProgramDefinition,
    change_pack: Option<&Path>,
    args: &ProjectArgs,
    evidence: &Evidence,
) -> Result<Projection, ProjectError> {
    let dir = change_pack.ok_or_else(|| {
        ProjectError::Rules(
            "no change pack: name its directory with --change-pack or IX_BOARD_PLAN_CHANGE_PACK"
                .to_owned(),
        )
    })?;
    let pack = Pack::load(dir).map_err(|error| ProjectError::Rules(error.message))?;
    let lifecycle = Lifecycle::load(&pack).map_err(|error| ProjectError::Rules(error.message))?;
    let now_ms = crate::work_scope::now_ms();
    let plan = &program.scope().plan;
    let mut log_journeys = Vec::new();
    for path in &args.log {
        log_journeys.extend(samples::from_log(
            path,
            &pack.lifecycle,
            now_ms.div_euclid(1000),
        )?);
    }
    let (lanes, lanes_source, lane_note) = lanes_of(program, args.lanes);
    let mut notes = lane_note.into_iter().collect::<Vec<_>>();
    if args.log.is_empty() {
        notes.push(
            "no observation log was given: stays come from the plan's history only".to_owned(),
        );
    }
    let pull_requests = pull_requests(program, args, now_ms, &mut notes);
    Ok(build_with_evidence(
        &Input {
            program: program.name(),
            revision: program.revision(),
            plan,
            lifecycle: &lifecycle,
            lanes,
            lanes_source,
            plan_journeys: samples::from_plan(plan),
            log_journeys,
            pull_requests: &pull_requests,
            notes,
            now_ms,
        },
        evidence,
    ))
}

/// Projects and prints, as JSON or text.
///
/// # Errors
///
/// As [`project`].
pub fn run(
    program: &ProgramDefinition,
    change_pack: Option<&Path>,
    args: &ProjectArgs,
    json: bool,
) -> Result<(), PlanError> {
    let projection = project(program, change_pack, args)?;
    print_projection(&projection, args, json)
}

pub(crate) fn print_projection(
    projection: &Projection,
    args: &ProjectArgs,
    json: bool,
) -> Result<(), PlanError> {
    if !args.no_record {
        let forecasts = |error: forecast::ForecastError| ProjectError::Forecasts(error.to_string());
        let path = forecast::default_path().map_err(forecasts)?;
        forecast::update(&path, projection).map_err(forecasts)?;
        let history = forecast::read(&path).map_err(forecasts)?;
        let summary = forecast::summarize(&history, &projection.program);
        if !json {
            println!(
                "forecast history: {} scored ({} within range, median error {}s), {} open",
                summary.scored,
                summary.within_range,
                summary
                    .median_abs_error_seconds
                    .map_or_else(|| "n/a".to_owned(), |s| s.to_string()),
                summary.open
            );
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&projection).unwrap_or_default()
        );
    } else {
        println!("{}", render::text(projection));
    }
    Ok(())
}
