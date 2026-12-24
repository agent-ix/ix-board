// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `schedule reviews` and `schedule obligations` (FR-073).
//!
//! Both read declared records and hold no plan, role, cadence or duty of their own.

mod duration;
pub mod obligations;
pub mod records;
pub mod review;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::process::ExitCode;

use chrono::{DateTime, NaiveDate, Utc};
use clap::{Args, Subcommand};
use ix_trace_rs::implements;

/// Schedule commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Which scheduled reviews are done, due or overdue, from the review plans and results in
    /// a directory of records.
    Reviews(ReviewArgs),
    /// Whether each declared obligation of a role is done.
    Obligations(ObligationArgs),
}

/// `schedule reviews` inputs.
#[derive(Args, Debug)]
pub struct ReviewArgs {
    /// Directory of records: `review_plan`, `review_result` and `corrective_action` files.
    #[arg(long, value_name = "DIR")]
    pub records: PathBuf,
    /// The evaluation date, `YYYY-MM-DD`; today (UTC) when omitted.
    #[arg(long, value_name = "DATE")]
    pub on: Option<String>,
}

/// `schedule obligations` inputs.
#[derive(Args, Debug)]
pub struct ObligationArgs {
    /// The declaration: `coordinator-obligations/1` JSON.
    #[arg(long, value_name = "FILE")]
    pub declared: PathBuf,
    /// Recorded actions, one JSON line each: `{"obligation": id, "at": RFC 3339}`.
    #[arg(long, value_name = "FILE")]
    pub actions: Option<PathBuf>,
    /// The time of the check, RFC 3339; now when omitted.
    #[arg(long, value_name = "TIME")]
    pub at: Option<String>,
}

#[implements("FR-073-AC-1")]
fn today(on: Option<&str>) -> Result<NaiveDate, String> {
    match on {
        Some(text) => NaiveDate::parse_from_str(text, "%Y-%m-%d")
            .map_err(|_| format!("`{text}` is not a date: use YYYY-MM-DD")),
        None => Ok(DateTime::<Utc>::from_timestamp_millis(crate::work_scope::now_ms())
            .map_or(NaiveDate::MIN, |time| time.date_naive())),
    }
}

fn reviews(args: &ReviewArgs, json: bool) -> Result<bool, String> {
    let on = today(args.on.as_deref())?;
    let records = records::load(&args.records)?;
    let schedule = review::evaluate(&records, on);
    print(json, &schedule, &render::schedule(&schedule));
    Ok(schedule.clean())
}

fn obligations(args: &ObligationArgs, json: bool) -> Result<bool, String> {
    let now = match args.at.as_deref() {
        Some(text) => crate::flow::pack::time_seconds(text)
            .ok_or_else(|| format!("`{text}` is not an RFC 3339 time"))?,
        None => crate::work_scope::now_ms().div_euclid(1000),
    };
    let report = obligations::check(&args.declared, args.actions.as_deref(), now)?;
    print(json, &report, &render::obligations(&report));
    Ok(report.clean())
}

fn print(json: bool, value: &impl serde::Serialize, text: &str) {
    if json {
        println!("{}", serde_json::to_string_pretty(value).unwrap_or_default());
    } else {
        println!("{text}");
    }
}

/// Runs a schedule command: 0 when everything is done, 1 when something is not, 3 when an
/// input cannot be read.
pub fn run(command: Command, json: bool) -> ExitCode {
    let result = match command {
        Command::Reviews(args) => reviews(&args, json),
        Command::Obligations(args) => obligations(&args, json),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(3)
        }
    }
}

mod render {
    use std::fmt::Write as _;

    use super::obligations::ObligationReport;
    use super::review::Schedule;

    pub(super) fn schedule(report: &Schedule) -> String {
        let mut out = format!("reviews as of {}\n", report.evaluated_on);
        for plan in &report.plans {
            let _ = writeln!(out, "{}", plan.plan);
            for fault in &plan.faults {
                let _ = writeln!(out, "  fault: {fault}");
            }
            for record in &plan.records {
                let due = record.next_due.map_or_else(
                    || format!("due unknown ({})", record.next_due_unknown.clone().unwrap_or_default()),
                    |date| format!("due {date}"),
                );
                let state = if record.overdue { "OVERDUE" } else { "ok" };
                let _ = writeln!(out, "  {}: {state}, {due}", record.record);
                for criterion in &record.criteria_not_checked {
                    let _ = writeln!(out, "    criterion not checked: {criterion}");
                }
                for finding in &record.open_findings {
                    let _ = writeln!(
                        out,
                        "    open {}#{} ({}{})",
                        finding.result,
                        finding.finding,
                        finding.reason,
                        if finding.result_counts { "" } else { "; its result does not count" }
                    );
                }
            }
        }
        for item in &report.unresolved_references {
            let _ = writeln!(out, "unresolved references: {item}");
        }
        for item in &report.unresolved_follow_ups {
            let _ = writeln!(out, "unresolved follow-up: {item}");
        }
        for item in &report.unread {
            let _ = writeln!(out, "unread: {item}");
        }
        out.trim_end().to_owned()
    }

    pub(super) fn obligations(report: &ObligationReport) -> String {
        let mut out = format!("{} obligations at {}\n", report.role, report.checked_at);
        for item in &report.obligations {
            let state = if item.done { "done" } else { "NOT DONE" };
            let last = item.last_action_at.as_deref().unwrap_or("never");
            let _ = writeln!(out, "  {}: {state} (last action {last}) {}", item.id, item.title);
        }
        for id in &report.unknown_actions {
            let _ = writeln!(out, "  action names no declared obligation: {id}");
        }
        out.trim_end().to_owned()
    }
}
