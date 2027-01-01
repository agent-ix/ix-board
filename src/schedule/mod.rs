// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `schedule reviews` and `schedule obligations` (FR-079).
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
    /// Record that a declared obligation was acted on.
    Record(RecordArgs),
    /// Advance one original authorized obligation decision.
    Reconcile(ReconcileArgs),
}

/// Identifies an original duty instance under its program.
#[derive(Args, Debug)]
pub struct ReconcileArgs {
    /// Registered program.
    #[arg(long)]
    program: String,
    /// Exact original instance or request key.
    #[arg(long)]
    instance: String,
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
    /// The kb note that declares the obligations: its `## Obligations` table.
    #[arg(long, value_name = "FILE", conflicts_with = "program")]
    pub declared: Option<PathBuf>,
    /// Recorded actions, one JSON line each: `{"obligation": id, "at": RFC 3339}`. A file that
    /// does not exist holds none. Without it, the program's own file is read (`--program`).
    #[arg(long, value_name = "FILE", conflicts_with = "program")]
    pub actions: Option<PathBuf>,
    /// The program whose recorded actions are read when `--actions` is not given.
    #[arg(long)]
    pub program: Option<String>,
    /// The time of the check, RFC 3339; now when omitted.
    #[arg(long, value_name = "TIME")]
    pub at: Option<String>,
    /// Only the obligations of this role.
    #[arg(long)]
    pub role: Option<String>,
    /// Limit live readback to one exact obligation instance.
    #[arg(long, requires = "program")]
    pub instance: Option<String>,
}

#[implements("FR-079-AC-1")]
fn today(on: Option<&str>) -> Result<NaiveDate, String> {
    match on {
        Some(text) => records::date(text),
        None => Ok(
            DateTime::<Utc>::from_timestamp_millis(crate::work_scope::now_ms())
                .map_or(NaiveDate::MIN, |time| time.date_naive()),
        ),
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
    if let Some(program) = &args.program {
        use crate::plan::authority::outcomes::{self, Machine};
        return if let Some(instance) = args.instance.as_deref() {
            let report = outcomes::inspect(program, Machine::Obligation, instance)
                .map_err(|error| format!("Obligation held ({error:?})"))?;
            println!("{report}");
            Ok(true)
        } else {
            let (report, done) = outcomes::list_duties(program, args.role.as_deref())
                .map_err(|error| format!("Obligations held ({error:?})"))?;
            println!("{report}");
            Ok(done)
        };
    }
    let now = time_arg(args.at.as_deref())?;
    let declared = historical_declaration(args.declared.as_ref())?;
    let report = obligations::check(
        &declared,
        args.actions.as_deref(),
        now,
        args.role.as_deref(),
    )?;
    print(json, &report, &render::obligations(&report));
    Ok(report.clean())
}

/// `schedule record` inputs.
#[derive(Args, Debug)]
pub struct RecordArgs {
    /// The kb note that declares the obligations.
    #[arg(long, value_name = "FILE", conflicts_with = "program")]
    pub declared: Option<PathBuf>,
    /// The actions file the line is appended to; created when missing.
    #[arg(long, value_name = "FILE", conflicts_with = "program")]
    pub actions: Option<PathBuf>,
    /// The program whose own actions file is used when `--actions` is not given.
    #[arg(long)]
    pub program: Option<String>,
    /// The id of the obligation that was acted on.
    pub obligation: String,
    /// When it was acted on, RFC 3339; now when omitted.
    #[arg(long, value_name = "TIME")]
    pub at: Option<String>,
}

fn record(args: &RecordArgs) -> Result<(), String> {
    if let Some(program) = &args.program {
        if args.at.is_some() {
            return Err("live submission uses the original artifact time".into());
        }
        let report = crate::plan::authority::outcomes::submit(program, &args.obligation)
            .map_err(|error| format!("Submission held ({error:?})"))?;
        println!("{report}");
        return Ok(());
    }
    let at = time_arg(args.at.as_deref())?;
    let actions = args
        .actions
        .as_deref()
        .ok_or("name --actions or --program")?;
    let declared = historical_declaration(args.declared.as_ref())?;
    obligations::record(&declared, actions, &args.obligation, at)
}

fn historical_declaration(declared: Option<&PathBuf>) -> Result<PathBuf, String> {
    declared
        .cloned()
        .or_else(|| std::env::var_os("IX_BOARD_OBLIGATIONS").map(PathBuf::from))
        .ok_or_else(|| "historical mode needs --declared".into())
}

fn reconcile(program: &str, instance: &str) -> Result<(), String> {
    use crate::plan::authority::outcomes::{self, Machine};
    let report = outcomes::advance(program, Machine::Obligation, instance)
        .map_err(|error| format!("Obligation held ({error:?})"))?;
    println!("{report}");
    Ok(())
}

fn time_arg(text: Option<&str>) -> Result<i64, String> {
    match text {
        Some(text) => crate::flow::pack::time_seconds(text)
            .ok_or_else(|| format!("`{text}` is not an RFC 3339 time")),
        None => Ok(crate::work_scope::now_ms().div_euclid(1000)),
    }
}

fn print(json: bool, value: &impl serde::Serialize, text: &str) {
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(value).unwrap_or_default()
        );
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
        Command::Record(args) => record(&args).map(|()| true),
        Command::Reconcile(args) => reconcile(&args.program, &args.instance).map(|()| true),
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
        if report.plans.is_empty() {
            out.push_str("no review plan found\n");
        }
        for plan in &report.plans {
            let _ = writeln!(out, "{}", plan.plan);
            for fault in &plan.faults {
                let _ = writeln!(out, "  fault: {fault}");
            }
            for record in &plan.records {
                let due = record.next_due.map_or_else(
                    || {
                        format!(
                            "due unknown ({})",
                            record.next_due_unknown.clone().unwrap_or_default()
                        )
                    },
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
                        if finding.result_counts {
                            ""
                        } else {
                            "; its result does not count"
                        }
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
        let mut out = format!("obligations at {}\n", report.checked_at);
        for item in &report.obligations {
            let state = if item.done { "done" } else { "NOT DONE" };
            let last = item.last_action_at.as_deref().unwrap_or("never");
            let _ = writeln!(
                out,
                "  {} ({}): {state} (last action {last}) {}",
                item.id, item.role, item.title
            );
        }
        for id in &report.unknown_actions {
            let _ = writeln!(out, "  action names no declared obligation: {id}");
        }
        out.trim_end().to_owned()
    }
}

/// The actions file of a program, beside the fleet ledger in the user state directory.
pub(crate) fn program_actions(program: &str) -> Result<PathBuf, String> {
    let ledger = crate::fleet::ledger::default_path().map_err(|e| e.to_string())?;
    actions_in(ledger.parent().unwrap_or(&ledger), program)
}

fn actions_in(state: &std::path::Path, program: &str) -> Result<PathBuf, String> {
    let plain = !program.is_empty()
        && program
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !program.starts_with('.');
    if !plain {
        return Err(format!("`{program}` is not a plain program name"));
    }
    Ok(state.join("obligations").join(format!("{program}.jsonl")))
}
