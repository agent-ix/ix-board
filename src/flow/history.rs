// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow history`: the past states of a program's changes as a new observation log (FR-078).

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use clap::Args;
use ix_trace_rs::implements;
use serde::Serialize;

use super::check::PackUsed;
use super::evaluate::evaluate;
use super::fsl::Evaluator;
use super::log::{self, LoggedResult, Observation};
use super::observe::Read;
use super::pack::{Pack, time_text};
use super::past::{self, PastReading, Records};
use super::{FlowError, PackArgs, Unavailable, sources};
use crate::LinearGraphQlSource;
use crate::fleet::github::{ChangePullRequest, DraftChanges, PullRequestReads};

pub(super) const EXIT_HELP: &str = "\
Exit status:
  0  the log was written and every source was read
  1  the log was written and a source was not read
  3  the pack, the program or the fsl binary is missing or invalid
  4  an fsl run failed, no repository could be read, or the log exists or could not be written";

const SECONDS_PER_DAY: u64 = 86_400;

/// Parses a duration flag: a number followed by `s`, `m`, `h` or `d`.
pub(crate) fn parse_duration(text: &str) -> Result<u64, String> {
    match text.trim().strip_suffix('d') {
        Some(days) => days
            .parse::<u64>()
            .ok()
            .filter(|days| *days > 0)
            .and_then(|days| days.checked_mul(SECONDS_PER_DAY))
            .ok_or_else(|| format!("duration {text:?} must be a positive number of days")),
        None => crate::agents::parse_duration(text).map_err(|error| format!("{error}, or d")),
    }
}

/// `flow history` inputs.
#[derive(Args, Debug)]
pub struct HistoryArgs {
    /// The program whose changes are read.
    #[arg(long)]
    pub program: String,
    /// How far back to go, such as 7d or 36h.
    #[arg(long, value_name = "DURATION", value_parser = parse_duration)]
    pub since: u64,
    /// The log to write. It must not exist.
    #[arg(long, value_name = "FILE")]
    pub log: PathBuf,
    /// The pack and the evaluator.
    #[command(flatten)]
    pub pack: PackArgs,
}

/// What `flow history` wrote.
#[derive(Clone, Debug, Serialize)]
pub struct HistoryReport {
    /// `flow-history/1`.
    pub format: &'static str,
    /// The program.
    pub program: String,
    /// The start of the window.
    pub from: String,
    /// The end of the window: the time of the reads.
    pub to: String,
    /// The repositories of the program.
    pub repositories: Vec<String>,
    /// The pack used.
    pub pack: PackUsed,
    /// The `fsl` binary used.
    pub evaluator: Evaluator,
    /// The log written.
    pub log: PathBuf,
    /// The changes read.
    pub changes: usize,
    /// The lines written.
    pub readings: usize,
    /// The time of the first and the last line.
    pub span: Option<(String, String)>,
    /// Lines per state.
    pub states: BTreeMap<String, usize>,
    /// Lines without a state, per reason.
    pub unknown: BTreeMap<String, usize>,
    /// Broken rules in the lines, per rule.
    pub broken: BTreeMap<String, usize>,
    /// Sources that were not read.
    pub unavailable: Vec<Unavailable>,
}

impl HistoryReport {
    /// Whether every source was read.
    #[implements("FR-078-AC-8")]
    pub(super) fn clean(&self) -> bool {
        self.unavailable.is_empty()
    }

    #[implements("FR-078-AC-8")]
    pub(super) fn render_text(&self) -> String {
        let mut lines = vec![format!(
            "{} from {} to {}: {} readings of {} changes written to {}",
            self.program,
            self.from,
            self.to,
            self.readings,
            self.changes,
            self.log.display()
        )];
        if let Some((first, last)) = &self.span {
            lines.push(format!("First reading {first}, last {last}"));
        }
        for source in &self.unavailable {
            lines.push(format!("NOT READ {}: {}", source.source, source.reason));
        }
        for (title, counts) in [
            ("States", &self.states),
            ("State not known", &self.unknown),
            ("Broken rules", &self.broken),
        ] {
            lines.push(format!("\n{title}:"));
            for (name, count) in counts {
                lines.push(format!("  {count:>5}  {name}"));
            }
            if counts.is_empty() {
                lines.push("  (none)".to_owned());
            }
        }
        lines.join("\n")
    }
}

/// Runs the pack on every reading and returns the lines in time order. A finding is a rule the
/// facts of the moment break; one they cannot decide is left out.
#[implements("FR-078-AC-1", "FR-078-AC-5", "FR-078-AC-6")]
pub(super) fn observations(
    pack: &Pack,
    evaluator: &Evaluator,
    readings: Vec<Vec<PastReading>>,
) -> Result<Vec<Observation>, FlowError> {
    let mut readings = readings
        .into_iter()
        .enumerate()
        .flat_map(|(change, readings)| {
            readings
                .into_iter()
                .map(move |reading| (reading.at, change, reading.subject))
        })
        .collect::<Vec<_>>();
    readings.sort_by_key(|(at, change, _)| (*at, *change));
    let mut items = Vec::with_capacity(readings.len());
    let mut subjects = Vec::with_capacity(readings.len());
    for (index, (at, _, mut subject)) in readings.into_iter().enumerate() {
        // A change has many readings, and an id is unique in one evaluation.
        let item = std::mem::replace(&mut subject.subject, index.to_string());
        items.push((at, item));
        subjects.push(subject);
    }
    let assessment = evaluate(pack, evaluator, subjects)?;
    Ok(items
        .into_iter()
        .zip(&assessment.subjects)
        .map(|((at, item), subject)| {
            let mut line = log::observation(pack, &assessment, subject, at);
            line.item = item;
            line.findings
                .retain(|finding| finding.result == LoggedResult::Violation);
            line
        })
        .collect())
}

/// The draft changes of each listed pull request. One that never changed needs no read. When the
/// others cannot be read, the last change is known from the list and none before it.
#[implements("FR-078-AC-2", "FR-078-AC-8")]
fn drafts(
    github: &PullRequestReads,
    listed: &[(i64, ChangePullRequest)],
    unavailable: &mut Vec<Unavailable>,
) -> Vec<DraftChanges> {
    let mut changed = BTreeMap::<&str, Vec<u64>>::new();
    for (_, pr) in listed.iter().filter(|(_, pr)| pr.draft_change.is_some()) {
        changed.entry(&pr.repository).or_default().push(pr.number);
    }
    let mut read = BTreeMap::new();
    for (repository, numbers) in changed {
        match github.draft_changes(repository, &numbers) {
            Ok(found) => read.extend(
                found
                    .into_iter()
                    .map(|(number, changes)| ((repository, number), changes)),
            ),
            Err(reason) => unavailable.push(Unavailable {
                source: format!("GitHub draft events of {repository}"),
                reason,
            }),
        }
    }
    listed
        .iter()
        .map(|(_, pr)| {
            read.remove(&(pr.repository.as_str(), pr.number))
                .unwrap_or_else(|| DraftChanges {
                    changes: pr.draft_change.into_iter().collect(),
                    complete: pr.draft_change.is_none(),
                })
        })
        .collect()
}

/// Reads every record once. A source that fails is listed in `unavailable`.
#[implements("FR-078-AC-8")]
fn live(
    repositories: &[String],
    checked_at: i64,
    since: i64,
    unavailable: &mut Vec<Unavailable>,
) -> Result<Records, FlowError> {
    let github = sources::github();
    let listed = sources::listed(&github, repositories, since, unavailable)?;
    let drafts = drafts(&github, &listed, unavailable);
    let pushes = sources::pushes(&github, &listed);
    let pull_requests = sources::with_last_push(listed, &pushes);
    let comments = sources::of_tickets(&pull_requests, sources::review_comments);
    let reviews = Read {
        at: comments.at,
        value: comments
            .value
            .as_ref()
            .map(sources::records)
            .map_err(Clone::clone),
    };
    let evidence = sources::of_changes(pull_requests, reviews, checked_at, unavailable);
    let involved = evidence.snapshot.as_ref().map_or_else(
        |_| BTreeSet::new(),
        |snapshot| past::involved_tickets(&evidence.pull_requests, snapshot),
    );
    let tickets: Read<_> = sources::read(
        LinearGraphQlSource::from_env()
            .map_err(|error| error.to_string())
            .and_then(|linear| past::ticket_pasts(&linear, &involved)),
    );
    if let Err(reason) = &tickets.value {
        unavailable.push(Unavailable {
            source: "Linear ticket history".to_owned(),
            reason: reason.clone(),
        });
    }
    Ok(Records {
        evidence,
        pushes,
        drafts,
        comments,
        tickets,
    })
}

fn count(names: impl Iterator<Item = String>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for name in names {
        *counts.entry(name).or_default() += 1;
    }
    counts
}

/// Writes the log and prints the report; false when a source was not read.
#[implements("FR-078-AC-7", "FR-078-AC-8")]
pub(super) fn run(args: &HistoryArgs, json: bool) -> Result<bool, FlowError> {
    log::absent(&args.log)?;
    let (pack, evaluator) = args.pack.open()?;
    let program = super::resolve_program(&args.program)?;
    let repositories = program.repositories();
    let checked_at = sources::now();
    let since = checked_at.saturating_sub(i64::try_from(args.since).unwrap_or(i64::MAX));
    let mut unavailable = Vec::new();
    let records = live(&repositories, checked_at, since, &mut unavailable)?;
    let lines = observations(&pack, &evaluator, past::readings(&pack, &records, since))?;
    log::create(&args.log, &lines)?;
    let report = HistoryReport {
        format: "flow-history/1",
        program: program.name().to_owned(),
        from: time_text(since),
        to: time_text(checked_at),
        repositories,
        pack: (&pack).into(),
        evaluator,
        log: args.log.clone(),
        changes: records.evidence.pull_requests.len(),
        readings: lines.len(),
        span: lines
            .first()
            .zip(lines.last())
            .map(|(first, last)| (first.at.clone(), last.at.clone())),
        states: count(lines.iter().filter_map(|line| line.state.clone())),
        unknown: count(lines.iter().filter_map(|line| line.state_reason.clone())),
        broken: count(
            lines
                .iter()
                .flat_map(|line| &line.findings)
                .map(|finding| finding.title.clone()),
        ),
        unavailable,
    };
    super::print(&report, report.render_text(), json);
    Ok(report.clean())
}
