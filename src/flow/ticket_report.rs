// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow ticket-report`: per ticket, the time in each stage, the builds, the review rounds and the
//! tokens, each read from its own record. A figure with no record prints "not recorded" and the
//! reason; nothing is guessed or defaulted to zero (FR-084).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use clap::Args;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::log::Observation;
use super::measures::{self, Segment, WorkWait};
use super::pack::time_text;
use super::{
    BUILD_RECORDS, FlowCode, FlowError, OBSERVATION_LOG, REVIEW_RECORDS, TICKET_PULLS,
    TOKEN_RECORDS, Unavailable, log, print,
};
use crate::flow::samples;
use crate::plan::lifecycle::Lifecycle;
use crate::review::stats::{self, TicketStats};
use crate::session_cost::{
    Counts, LocalRoots, SeriesKey, TokenRecord, TrackerKeys, read_local, read_token_records,
    read_token_state,
};
use crate::tracker::{LinearTracker, Tracker};

pub(super) const EXIT_HELP: &str = "\
Exit status:
  0  every source named was read
  1  a source named was not read; its figures say \"not recorded\" with the reason
  4  the arguments are invalid";

/// `flow ticket-report` inputs.
#[derive(Args, Debug)]
pub struct TicketReportArgs {
    /// Tracker ticket key, such as SWM-12; repeat for each ticket.
    #[arg(long = "ticket", required = true)]
    pub tickets: Vec<String>,
    /// Where each figure is read from.
    #[command(flatten)]
    pub sources: SourceArgs,
}

/// The records the per-ticket figures are read from.
#[derive(Args, Clone, Debug)]
pub struct SourceArgs {
    /// The change a ticket's stage time is read from, `TICKET=repository#number`; repeatable. The
    /// observation log names changes, not tickets. A ticket with no `--change` takes the pull
    /// requests attached to it in the tracker, when `--reviews` reads the tracker.
    #[arg(long = "change", value_name = "TICKET=CHANGE")]
    pub changes: Vec<String>,
    /// An observation log of the selected lifecycle.
    #[arg(long, value_name = "FILE")]
    pub log: Option<PathBuf>,
    /// The pack's lifecycle, the name its log lines carry; the change pack's by default.
    #[arg(long)]
    pub lifecycle: Option<String>,
    /// The change pack whose lifecycle says which states are working and which are waiting.
    #[arg(long, value_name = "DIR", env = "IX_BOARD_PLAN_CHANGE_PACK")]
    pub change_pack: Option<PathBuf>,
    /// An ix-build `builds.jsonl`; repeatable, one per host that ran builds.
    #[arg(long = "builds", value_name = "FILE")]
    pub builds: Vec<PathBuf>,
    /// A session-cost collector state file whose durable token records are read; repeatable, one
    /// per host.
    #[arg(long = "tokens", value_name = "FILE")]
    pub tokens: Vec<PathBuf>,
    /// Also read this host's session files for the calls of this long ago until now, such as 7d
    /// or 36h: the live series.
    #[arg(long, value_name = "DURATION", value_parser = parse_window)]
    pub live_since: Option<u64>,
    /// Read the review records on each ticket from the tracker.
    #[arg(long)]
    pub reviews: bool,
}

fn parse_window(text: &str) -> Result<u64, String> {
    match text.trim().strip_suffix('d') {
        Some(days) => days
            .parse::<u64>()
            .ok()
            .filter(|days| *days > 0)
            .and_then(|days| days.checked_mul(86_400))
            .ok_or_else(|| format!("duration {text:?} must be a positive number of days")),
        None => crate::agents::parse_duration(text).map_err(|error| format!("{error}, or d")),
    }
}

/// A figure with its record, or the reason it has none.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Figure<T> {
    /// Read from a record.
    Recorded {
        /// The figure.
        value: T,
    },
    /// No record: a source was not named, not read, or holds nothing for the ticket.
    NotRecorded {
        /// Why.
        reason: String,
    },
}

impl<T> Figure<T> {
    pub(crate) fn missing(reason: impl Into<String>) -> Self {
        Self::NotRecorded {
            reason: reason.into(),
        }
    }
}

/// Seconds in each state of a ticket's changes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageTimes {
    /// Seconds in each state that was left, summed over the changes. A reading with no state
    /// counts under `unknown`.
    pub seconds: BTreeMap<String, u64>,
    /// The state each change is in now (its last reading) and since when. Its time so far is not
    /// counted, because the log does not say when the reading ended.
    pub current: BTreeMap<String, Current>,
}

/// The last reading of one change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Current {
    /// The state, or `unknown`.
    pub state: String,
    /// When the change entered it.
    pub since: String,
}

/// The build figures of a ticket.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Builds {
    /// Finished requests recorded.
    pub count: usize,
    /// Seconds queued, all requests.
    pub queue_wait_seconds: f64,
    /// Seconds running, all requests.
    pub run_seconds: f64,
    /// Requests that ended with a failure code.
    pub failures: usize,
    /// Failure codes with the requests that ended in each.
    pub failure_codes: BTreeMap<String, usize>,
    /// The cause that held a request longest, with the requests it was that for.
    pub wait_causes: BTreeMap<String, usize>,
    /// Requests per host.
    pub hosts: BTreeMap<String, usize>,
    /// The requests counted, as `store_id/request_id`: a request shown against two tickets is
    /// counted once where tickets are added up.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub requests: BTreeSet<String>,
}

/// Tokens of one role and model.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TokenRow {
    /// Role of the agent, `unknown` when it was not told.
    pub role: String,
    /// Model id.
    pub model: String,
    /// Fresh input tokens.
    pub input: u64,
    /// Cache-write input tokens.
    pub cache_write: u64,
    /// Cache-read input tokens.
    pub cache_read: u64,
    /// Output tokens.
    pub output: u64,
    /// Model calls.
    pub calls: u64,
}

/// The tokens of a ticket from the two kinds of source.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tokens {
    /// From the durable records of series the collector has retired.
    pub durable: Figure<Vec<TokenRow>>,
    /// From the live series: calls in session files on this host in the window.
    pub live: Figure<Vec<TokenRow>>,
    /// The two cover different spans and may overlap, so they are not added.
    pub note: String,
}

/// One ticket's report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TicketReport {
    /// The ticket.
    pub ticket: String,
    /// Time per stage.
    pub stages: Figure<StageTimes>,
    /// Working and waiting time, by the lifecycle's states.
    pub work_wait: Figure<WorkWait>,
    /// Each stay as a timeline segment.
    pub segments: Figure<Vec<Segment>>,
    /// Builds.
    pub builds: Figure<Builds>,
    /// Review methods, rounds and findings.
    pub reviews: Figure<TicketStats>,
    /// Tokens by role and model.
    pub tokens: Tokens,
}

/// The report over every ticket asked for.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Report {
    /// `flow-ticket-report/1`.
    pub format: String,
    /// One entry per ticket, in the order asked.
    pub tickets: Vec<TicketReport>,
    /// The build records read: requests matched and not, and how fresh each host and file is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_sources: Option<BuildSources>,
    /// The token state files read and the latest record growth in each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub token_files: Vec<TokenFileFreshness>,
    /// Sources that were named and not read.
    pub unavailable: Vec<Unavailable>,
}

const NOTE: &str = "durable and live cover different spans and may overlap; they are not added";

/// Seconds per state of the readings of `items`, from a log's readings (any item, any lifecycle
/// already filtered).
#[implements("FR-084-AC-1", "FR-084-AC-2")]
pub(crate) fn stage_times(
    readings: &[(i64, Observation)],
    items: &BTreeSet<String>,
) -> Figure<StageTimes> {
    let mut seconds: BTreeMap<String, u64> = BTreeMap::new();
    let mut current = BTreeMap::new();
    for item in items {
        let mut entered: Option<(i64, String)> = None;
        for (at, observation) in readings.iter().filter(|(_, o)| &o.item == item) {
            let state = observation
                .state
                .clone()
                .unwrap_or_else(|| "unknown".to_owned());
            match entered.take() {
                // A change stays in its state across readings that repeat it.
                Some((since, held)) if held == state => entered = Some((since, held)),
                Some((since, held)) => {
                    // `readings` is sorted by time, so `at >= since`.
                    *seconds.entry(held).or_default() += (at - since).cast_unsigned();
                    entered = Some((*at, state));
                }
                None => entered = Some((*at, state)),
            }
        }
        if let Some((since, state)) = entered {
            current.insert(
                item.clone(),
                Current {
                    state,
                    since: time_text(since),
                },
            );
        }
    }
    if current.is_empty() {
        let named = items.iter().cloned().collect::<Vec<_>>().join(", ");
        return Figure::missing(format!("the log has no reading of {named}"));
    }
    Figure::Recorded {
        value: StageTimes { seconds, current },
    }
}

/// One `builds.jsonl` line: only the fields the report reads. The file is ix-build's; a field it
/// adds does not stop a read.
#[derive(Deserialize)]
struct BuildLine {
    store_id: String,
    request_id: String,
    ticket: String,
    host: String,
    queue_wait_seconds: f64,
    run_seconds: f64,
    failure_code: Option<String>,
    wait_cause: Option<String>,
    #[serde(default)]
    queued_at_ms: Option<i64>,
    #[serde(default)]
    ended_at_ms: Option<i64>,
}

impl BuildLine {
    /// When the request last moved: its end, else its queueing.
    fn at_ms(&self) -> Option<i64> {
        self.ended_at_ms.or(self.queued_at_ms)
    }
}

/// The member tickets of each landing group, by upper-case group name: a build submitted with
/// the group as its ticket belongs to each of them.
pub type GroupMembers = BTreeMap<String, BTreeSet<String>>;

/// What reading the build records found.
#[derive(Debug, Default)]
pub(crate) struct BuildRead {
    /// The figures per asked ticket.
    pub per_ticket: BTreeMap<String, Builds>,
    /// Requests that belong to an asked ticket or to a group with an asked member, once each.
    pub matched: usize,
    /// Requests that belong to neither.
    pub unmatched: usize,
    /// The latest record time, unix milliseconds, of each host's requests.
    pub hosts: BTreeMap<String, i64>,
    /// The first record time, unix milliseconds, of each host's requests.
    pub first: BTreeMap<String, i64>,
}

/// Build figures per ticket from the text of the `builds.jsonl` files. A request written twice
/// counts once; a line that does not parse is left out and counted nowhere. A request whose
/// ticket is a landing group is shown against each asked member of the group and counts once in
/// `matched`.
#[implements("FR-084-AC-3")]
pub(crate) fn builds(text: &str, tickets: &[String], groups: &GroupMembers) -> BuildRead {
    let wanted: BTreeSet<String> = tickets.iter().map(|ticket| ticket.to_uppercase()).collect();
    let mut seen = BTreeSet::new();
    let mut read = BuildRead::default();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let Ok(record) = serde_json::from_str::<BuildLine>(line) else {
            continue;
        };
        if let Some(at) = record.at_ms() {
            let latest = read.hosts.entry(record.host.clone()).or_insert(at);
            *latest = (*latest).max(at);
            let first = read.first.entry(record.host.clone()).or_insert(at);
            *first = (*first).min(at);
        }
        if !seen.insert((record.store_id.clone(), record.request_id.clone())) {
            continue;
        }
        let ticket = record.ticket.to_uppercase();
        let owners: Vec<String> = if wanted.contains(&ticket) {
            vec![ticket]
        } else {
            groups.get(&ticket).map_or_else(Vec::new, |members| {
                members.intersection(&wanted).cloned().collect()
            })
        };
        if owners.is_empty() {
            read.unmatched += 1;
            continue;
        }
        read.matched += 1;
        for owner in owners {
            let figure = read.per_ticket.entry(owner).or_default();
            figure.count += 1;
            figure.queue_wait_seconds += record.queue_wait_seconds;
            figure.run_seconds += record.run_seconds;
            if let Some(code) = &record.failure_code {
                figure.failures += 1;
                *figure.failure_codes.entry(code.clone()).or_default() += 1;
            }
            if let Some(cause) = &record.wait_cause {
                *figure.wait_causes.entry(cause.clone()).or_default() += 1;
            }
            *figure.hosts.entry(record.host.clone()).or_default() += 1;
            figure
                .requests
                .insert(format!("{}/{}", record.store_id, record.request_id));
        }
    }
    read
}

/// Where the build records came from and how fresh they are.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildSources {
    /// Requests that belong to an asked ticket or to a group with an asked member, once each.
    pub matched: usize,
    /// Requests that belong to neither.
    pub unmatched: usize,
    /// The latest record time of each host's requests, unix milliseconds.
    pub hosts: BTreeMap<String, i64>,
    /// Each file read.
    pub files: Vec<BuildFileFreshness>,
}

/// One `builds.jsonl` read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildFileFreshness {
    /// Its path.
    pub file: String,
    /// The latest record time in it, unix milliseconds; none when it holds no record.
    pub latest_ms: Option<i64>,
    /// When the file was last written, unix seconds.
    pub modified: Option<i64>,
}

/// One `builds.jsonl` read.
#[derive(Debug)]
struct BuildFile {
    path: PathBuf,
    text: String,
}

impl BuildFile {
    fn freshness(&self) -> BuildFileFreshness {
        let modified = std::fs::metadata(&self.path)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .and_then(|since| i64::try_from(since.as_secs()).ok());
        let latest_ms = self
            .text
            .lines()
            .filter_map(|line| serde_json::from_str::<BuildLine>(line).ok())
            .filter_map(|record| record.at_ms())
            .max();
        BuildFileFreshness {
            file: self.path.display().to_string(),
            latest_ms,
            modified,
        }
    }
}

fn add_row(rows: &mut BTreeMap<(String, String), TokenRow>, key: &SeriesKey, counts: &Counts) {
    let role = key.role.as_str().to_owned();
    let row = rows
        .entry((role.clone(), key.model.clone()))
        .or_insert_with(|| TokenRow {
            role,
            model: key.model.clone(),
            ..TokenRow::default()
        });
    row.input += counts.usage.input;
    row.cache_write += counts.usage.cache_write;
    row.cache_read += counts.usage.cache_read;
    row.output += counts.usage.output;
    row.calls += counts.calls;
}

fn rows_of<'a>(
    ticket: &str,
    series: impl Iterator<Item = (&'a SeriesKey, &'a Counts)>,
    none: &str,
) -> Figure<Vec<TokenRow>> {
    let mut rows = BTreeMap::new();
    for (key, counts) in series.filter(|(key, _)| key.ticket.eq_ignore_ascii_case(ticket)) {
        add_row(&mut rows, key, counts);
    }
    if rows.is_empty() {
        Figure::missing(format!("{none} holds no tokens for {ticket}"))
    } else {
        Figure::Recorded {
            value: rows.into_values().collect(),
        }
    }
}

/// A ticket's tokens by role and model: the durable records and the live series, side by side.
/// `None` for a source means it was not read, and says so.
#[implements("FR-084-AC-4", "FR-084-AC-5")]
pub(crate) fn tokens(
    ticket: &str,
    durable: Result<&[TokenRecord], &str>,
    live: Result<&BTreeMap<SeriesKey, Counts>, &str>,
) -> Tokens {
    Tokens {
        durable: match durable {
            Ok(records) => rows_of(
                ticket,
                records
                    .iter()
                    .map(|record| (&record.series, &record.counts)),
                "the durable token record",
            ),
            Err(reason) => Figure::missing(reason),
        },
        live: match live {
            Ok(series) => rows_of(ticket, series.iter(), "the live session series"),
            Err(reason) => Figure::missing(reason),
        },
        note: NOTE.to_owned(),
    }
}

fn invalid(message: impl Into<String>) -> FlowError {
    FlowError::new(FlowCode::Log, message)
}

/// The changes named per ticket, upper-cased: `TICKET=CHANGE` flags.
fn changes_by_ticket(flags: &[String]) -> Result<BTreeMap<String, BTreeSet<String>>, FlowError> {
    let mut by_ticket: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for flag in flags {
        let (ticket, change) = flag
            .split_once('=')
            .filter(|(ticket, change)| !ticket.is_empty() && !change.is_empty())
            .ok_or_else(|| invalid(format!("--change {flag:?} is not TICKET=CHANGE")))?;
        by_ticket
            .entry(ticket.to_uppercase())
            .or_default()
            .insert(change.to_owned());
    }
    Ok(by_ticket)
}

fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// The `builds.jsonl` files that could be read. A file that cannot be read is noted by name and
/// the rest are still used; the figure is missing only when none could be.
fn read_build_files(
    paths: &[PathBuf],
    note: &mut impl FnMut(&str, &str),
) -> Result<Vec<BuildFile>, String> {
    if paths.is_empty() {
        return Err("no --builds named".to_owned());
    }
    let mut files = Vec::new();
    let mut failures = Vec::new();
    for path in paths {
        match read_text(path) {
            Ok(text) => files.push(BuildFile {
                path: path.clone(),
                text,
            }),
            Err(reason) => {
                note(BUILD_RECORDS, &reason);
                failures.push(reason);
            }
        }
    }
    if failures.len() == paths.len() {
        return Err(failures.join("; "));
    }
    Ok(files)
}

/// The text of `files`, one after the other.
fn joined(files: &[BuildFile]) -> String {
    files
        .iter()
        .map(|file| file.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

/// One token state file read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenFileFreshness {
    /// Its path.
    pub file: String,
    /// The latest `last_grew` of its durable records; none when it holds none.
    pub latest_last_grew: Option<i64>,
}

/// The durable token records of the state files read.
#[derive(Debug, Default)]
struct TokenRead {
    records: Vec<TokenRecord>,
    files: Vec<TokenFileFreshness>,
}

/// The durable token records of every state file that could be read, with the same per-file
/// rule as [`read_build_files`]. A series life (its labels and `born`) found in two files counts
/// once per host, with the record that grew later.
fn read_token_files(
    paths: &[PathBuf],
    note: &mut impl FnMut(&str, &str),
) -> Result<TokenRead, String> {
    if paths.is_empty() {
        return Err("no --tokens named".to_owned());
    }
    let mut read = TokenRead::default();
    let mut at: HashMap<(String, SeriesKey, i64), usize> = HashMap::new();
    let mut failures = Vec::new();
    for path in paths {
        // The state file's live series and the records of the series that expired: a series
        // that expired since is the same host and life (labels and `born`) and counts once.
        let both = read_token_records(path).and_then(|mut found| {
            found.extend(read_token_state(path)?);
            Ok(found)
        });
        match both {
            // No record file is a collector that has retired nothing; with no state file either,
            // the path is a mistake.
            Ok(found) if found.is_empty() && !path.exists() => {
                let reason = format!("{} does not exist", path.display());
                note(TOKEN_RECORDS, &reason);
                failures.push(reason);
            }
            Ok(found) => {
                read.files.push(TokenFileFreshness {
                    file: path.display().to_string(),
                    latest_last_grew: found.iter().map(|record| record.last_grew).max(),
                });
                for record in found {
                    let key = (record.host.clone(), record.series.clone(), record.born);
                    match at.get(&key) {
                        Some(&index) if read.records[index].last_grew < record.last_grew => {
                            read.records[index] = record;
                        }
                        Some(_) => {}
                        None => {
                            at.insert(key, read.records.len());
                            read.records.push(record);
                        }
                    }
                }
            }
            Err(error) => {
                let reason = format!("{}: {error}", path.display());
                note(TOKEN_RECORDS, &reason);
                failures.push(reason);
            }
        }
    }
    if failures.len() == paths.len() {
        return Err(failures.join("; "));
    }
    Ok(read)
}

impl Report {
    fn clean(&self) -> bool {
        self.unavailable.is_empty()
    }

    fn render_text(&self) -> String {
        let mut lines = Vec::new();
        for ticket in &self.tickets {
            lines.push(ticket.ticket.clone());
            lines.push(match &ticket.stages {
                Figure::Recorded { value } => {
                    let mut parts: Vec<String> = value
                        .seconds
                        .iter()
                        .map(|(state, seconds)| format!("{state} {}", duration(*seconds)))
                        .collect();
                    parts.extend(value.current.iter().map(|(item, now)| {
                        format!("{item} now {} since {}", now.state, now.since)
                    }));
                    format!("  stages: {}", parts.join(", "))
                }
                Figure::NotRecorded { reason } => format!("  stages: not recorded ({reason})"),
            });
            lines.push(render_work_wait(&ticket.work_wait));
            lines.push(match &ticket.builds {
                Figure::Recorded { value } => format!(
                    "  builds: {} (queue wait {}, run {}, {} failed)",
                    value.count,
                    duration(value.queue_wait_seconds as u64),
                    duration(value.run_seconds as u64),
                    value.failures
                ),
                Figure::NotRecorded { reason } => format!("  builds: not recorded ({reason})"),
            });
            lines.push(match &ticket.reviews {
                Figure::Recorded { value } => format!(
                    "  reviews: {} records, {} rounds, {} heads reviewed, {} findings raised, {} introduced by fixes",
                    value.totals.reviews,
                    value.totals.rounds,
                    value.totals.heads,
                    value.totals.findings.high
                        + value.totals.findings.medium
                        + value.totals.findings.low,
                    value.totals.fix_introduced.high
                        + value.totals.fix_introduced.medium
                        + value.totals.fix_introduced.low
                ),
                Figure::NotRecorded { reason } => format!("  reviews: not recorded ({reason})"),
            });
            for (name, figure) in [
                ("tokens (durable)", &ticket.tokens.durable),
                ("tokens (live)", &ticket.tokens.live),
            ] {
                match figure {
                    Figure::Recorded { value } => {
                        for row in value {
                            lines.push(format!(
                                "  {name}: {} {} in {} cache-write {} cache-read {} out {} calls {}",
                                row.role,
                                row.model,
                                row.input,
                                row.cache_write,
                                row.cache_read,
                                row.output,
                                row.calls
                            ));
                        }
                    }
                    Figure::NotRecorded { reason } => {
                        lines.push(format!("  {name}: not recorded ({reason})"));
                    }
                }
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

/// The lines for the token state files read.
pub(super) fn render_token_files(files: &[TokenFileFreshness], prefix: &str) -> Vec<String> {
    files
        .iter()
        .map(|file| {
            format!(
                "{prefix}token file {}: latest record grew {}",
                file.file,
                file.latest_last_grew
                    .map_or_else(|| "never".to_owned(), |at| at.to_string())
            )
        })
        .collect()
}

/// The lines for the build records read, none when no file was read.
pub(super) fn render_build_sources(sources: Option<&BuildSources>, prefix: &str) -> Vec<String> {
    let Some(sources) = sources else {
        return Vec::new();
    };
    let mut lines = vec![format!(
        "{prefix}build records: {} matched, {} unmatched",
        sources.matched, sources.unmatched
    )];
    for (host, at) in &sources.hosts {
        lines.push(format!("{prefix}  host {host}: latest record {at} ms"));
    }
    for file in &sources.files {
        let at = |value: Option<i64>, unit: &str| {
            value.map_or_else(|| "none".to_owned(), |value| format!("{value} {unit}"))
        };
        lines.push(format!(
            "{prefix}  file {}: latest record {}, modified {}",
            file.file,
            at(file.latest_ms, "ms"),
            at(file.modified, "s")
        ));
    }
    lines
}

fn render_work_wait(figure: &Figure<WorkWait>) -> String {
    match figure {
        Figure::Recorded { value } => {
            let mut parts = vec![format!(
                "working {}, waiting {}",
                duration(value.working_seconds),
                duration(value.waiting_seconds)
            )];
            for stage in &value.stages {
                parts.push(match (&stage.kind, &stage.reason) {
                    (measures::Kind::NotRecorded, reason) => format!(
                        "{} not recorded ({})",
                        stage.stage,
                        reason.as_deref().unwrap_or("no reason")
                    ),
                    (kind, _) => format!("{} {kind:?} {}", stage.stage, duration(stage.seconds))
                        .to_lowercase(),
                });
            }
            format!("  working/waiting: {}", parts.join("; "))
        }
        Figure::NotRecorded { reason } => format!("  working/waiting: not recorded ({reason})"),
    }
}

pub(super) fn duration(seconds: u64) -> String {
    match seconds {
        0..60 => format!("{seconds}s"),
        60..3600 => format!("{}m", seconds / 60),
        _ => format!("{}h{:02}m", seconds / 3600, seconds % 3600 / 60),
    }
}

/// A ticket's review figures from the tracker, and the tracker's error when the ticket could not
/// be read. A ticket that holds no review record is not recorded, never a zero.
#[implements("FR-084-AC-6")]
pub(crate) fn reviews_of(
    tracker: &dyn Tracker,
    key: &str,
) -> (Figure<TicketStats>, Option<String>) {
    let mut report = stats::report(tracker, &[key.to_owned()]);
    match report.tickets.pop() {
        Some(value) if value.totals.reviews == 0 => (
            Figure::missing(format!("{key} holds no review record")),
            None,
        ),
        Some(value) => (Figure::Recorded { value }, None),
        None => {
            let error = report
                .unreadable
                .pop()
                .map_or_else(|| "not read".to_owned(), |u| u.error);
            (Figure::missing(error.clone()), Some(error))
        }
    }
}

/// Everything the named sources gave, read once for any number of tickets.
pub(super) struct Gathered {
    lifecycle: Option<Lifecycle>,
    changes: BTreeMap<String, BTreeSet<String>>,
    log: Result<Vec<(i64, Observation)>, String>,
    builds: Result<BTreeMap<String, Builds>, String>,
    build_sources: Option<BuildSources>,
    builds_from: Option<(String, i64)>,
    token_files: Vec<TokenFileFreshness>,
    durable: Result<Vec<TokenRecord>, String>,
    live: Result<BTreeMap<SeriesKey, Counts>, String>,
    tracker: Result<Box<dyn Tracker>, String>,
    /// Sources that were named and not read.
    pub(super) unavailable: Vec<Unavailable>,
}

fn latest(first: BTreeMap<String, i64>) -> Option<(String, i64)> {
    first.into_iter().max_by_key(|(_, at)| *at)
}

impl Gathered {
    pub(super) fn lifecycle(&self) -> Option<&Lifecycle> {
        self.lifecycle.as_ref()
    }

    /// Where the build records came from, when any file was read.
    pub(super) fn build_sources(&self) -> Option<BuildSources> {
        self.build_sources.clone()
    }

    /// The host whose first build record is the latest of the hosts', and its Unix seconds.
    pub(super) fn builds_from(&self) -> Option<(String, i64)> {
        self.builds_from.clone()
    }

    /// The host whose first token record is the latest of the hosts', and its Unix seconds.
    pub(super) fn tokens_from(&self) -> Option<(String, i64)> {
        let mut first = BTreeMap::new();
        for record in self.durable.as_ref().ok()? {
            let held = first.entry(record.host.clone()).or_insert(record.born);
            *held = (*held).min(record.born);
        }
        latest(first)
    }

    /// The token state files read and how fresh each is.
    pub(super) fn token_files(&self) -> Vec<TokenFileFreshness> {
        self.token_files.clone()
    }
}

fn gather_pack(
    args: &SourceArgs,
    note: &mut dyn FnMut(&str, &str),
) -> (Option<Lifecycle>, Option<String>) {
    let Some(dir) = &args.change_pack else {
        return (None, None);
    };
    let loaded = super::pack::Pack::load(dir)
        .map_err(|error| error.message)
        .and_then(|pack| {
            Lifecycle::load(&pack)
                .map(|lifecycle| (lifecycle, pack.lifecycle))
                .map_err(|error| error.to_string())
        });
    match loaded {
        Ok((lifecycle, name)) => (Some(lifecycle), Some(name)),
        Err(reason) => {
            note("change pack", &reason);
            (None, None)
        }
    }
}

/// Gives each ticket no `--change` names the pull requests attached to it in the tracker.
#[implements("FR-084-AC-7")]
pub(super) fn derive_changes(
    changes: &mut BTreeMap<String, BTreeSet<String>>,
    tracker: &dyn Tracker,
    tickets: &[String],
    note: &mut dyn FnMut(&str, &str),
) {
    for ticket in tickets {
        let key = ticket.to_uppercase();
        if changes.contains_key(&key) {
            continue;
        }
        match tracker.pull_requests(ticket) {
            Ok(found) if !found.is_empty() => {
                changes.insert(key, found.into_iter().collect());
            }
            Ok(_) => {}
            Err(reason) => note(TICKET_PULLS, &format!("{ticket}: {reason}")),
        }
    }
}

/// Reads the named sources.
///
/// # Errors
///
/// A `--change` that is not `TICKET=CHANGE`.
pub(super) fn gather(
    args: &SourceArgs,
    tickets: &[String],
    groups: &GroupMembers,
) -> Result<Gathered, FlowError> {
    let mut changes = changes_by_ticket(&args.changes)?;
    let mut unavailable = Vec::new();
    let mut note = |source: &str, reason: &str| {
        unavailable.push(Unavailable {
            source: source.to_owned(),
            reason: reason.to_owned(),
        });
    };
    let (lifecycle, pack_lifecycle) = gather_pack(args, &mut note);
    let lifecycle_name = args.lifecycle.clone().or(pack_lifecycle);
    let log: Result<Vec<(i64, Observation)>, String> = match (&args.log, &lifecycle_name) {
        (Some(path), Some(name)) => log::readings(path, name).map_err(|error| {
            note(OBSERVATION_LOG, &error.message);
            error.message
        }),
        (Some(_), None) => {
            let reason = "--log needs --lifecycle or a --change-pack".to_owned();
            note(OBSERVATION_LOG, &reason);
            Err(reason)
        }
        (None, _) => Err("no --log named".to_owned()),
    };
    let mut build_sources = None;
    let mut builds_from = None;
    let builds = read_build_files(&args.builds, &mut note).map(|files| {
        let read = self::builds(&joined(&files), tickets, groups);
        builds_from = latest(read.first).map(|(host, ms)| (host, ms.div_euclid(1000)));
        build_sources = Some(BuildSources {
            matched: read.matched,
            unmatched: read.unmatched,
            hosts: read.hosts,
            files: files.iter().map(BuildFile::freshness).collect(),
        });
        read.per_ticket
    });
    let (durable, token_files) = match read_token_files(&args.tokens, &mut note) {
        Ok(read) => (Ok(read.records), read.files),
        Err(reason) => (Err(reason), Vec::new()),
    };
    let live: Result<BTreeMap<SeriesKey, Counts>, String> = match args.live_since {
        Some(window) => {
            let until = super::sources::now();
            let since = until.saturating_sub(i64::try_from(window).unwrap_or(i64::MAX));
            let keys = TrackerKeys::new(
                tickets
                    .iter()
                    .filter_map(|ticket| ticket.split('-').next().map(str::to_uppercase)),
            );
            let usage = read_local(&LocalRoots::default(), &keys, since as f64, until as f64);
            match usage
                .sources
                .iter()
                .find_map(|(harness, (_, result))| result.as_ref().err().map(|e| (harness, e)))
            {
                Some((harness, reason)) => {
                    let reason = format!("{} session files: {reason}", harness.as_str());
                    note("live token series", &reason);
                    Err(reason)
                }
                None => Ok(usage.series),
            }
        }
        None => Err("no --live-since named".to_owned()),
    };
    let tracker: Result<Box<dyn Tracker>, String> = if args.reviews {
        crate::LinearGraphQlSource::from_env()
            .map(|source| Box::new(LinearTracker(source)) as Box<dyn Tracker>)
            .map_err(|error| error.to_string())
            .inspect_err(|reason| note(REVIEW_RECORDS, reason))
    } else {
        Err("no --reviews named".to_owned())
    };
    if let Ok(tracker) = &tracker {
        derive_changes(&mut changes, tracker.as_ref(), tickets, &mut note);
    }
    Ok(Gathered {
        lifecycle,
        changes,
        log,
        builds,
        build_sources,
        builds_from,
        token_files,
        durable,
        live,
        tracker,
        unavailable,
    })
}

/// The report of one ticket. `journeys` are the stays the working/waiting split and the segments
/// are read from, or the reason there are none.
pub(super) fn ticket_of(
    gathered: &mut Gathered,
    key: &str,
    journeys: Result<&[samples::Journey], String>,
) -> TicketReport {
    let upper = key.to_uppercase();
    let stages = match (&gathered.log, gathered.changes.get(&upper)) {
        (Err(reason), _) => Figure::missing(reason.clone()),
        (Ok(_), None) => Figure::missing(format!(
            "no --change names the change of {key} and no pull request is attached to it; the log is by change"
        )),
        (Ok(readings), Some(items)) => stage_times(readings, items),
    };
    let (work_wait, segments) = match journeys {
        Err(reason) => (Figure::missing(reason.clone()), Figure::missing(reason)),
        Ok(journeys) => {
            let found =
                measures::segments(journeys, gathered.lifecycle.as_ref(), super::sources::now());
            if found.is_empty() {
                let reason = format!("no stay of {key} is recorded");
                (Figure::missing(reason.clone()), Figure::missing(reason))
            } else {
                (
                    measures::work_wait(&found),
                    Figure::Recorded { value: found },
                )
            }
        }
    };
    let builds = match &gathered.builds {
        Err(reason) => Figure::missing(reason.clone()),
        Ok(found) => found.get(&upper).cloned().map_or_else(
            || Figure::missing(format!("builds.jsonl holds no request of {key}")),
            |value| Figure::Recorded { value },
        ),
    };
    let reviews = match &gathered.tracker {
        Err(reason) => Figure::missing(reason.clone()),
        Ok(tracker) => {
            let (figure, unread) = reviews_of(tracker.as_ref(), key);
            if let Some(error) = unread {
                gathered.unavailable.push(Unavailable {
                    source: REVIEW_RECORDS.to_owned(),
                    reason: format!("{key}: {error}"),
                });
            }
            figure
        }
    };
    let tokens = tokens(
        key,
        gathered.durable.as_deref().map_err(String::as_str),
        gathered.live.as_ref().map_err(String::as_str),
    );
    TicketReport {
        ticket: key.to_owned(),
        stages,
        work_wait,
        segments,
        builds,
        reviews,
        tokens,
    }
}

/// The journeys of `ticket`'s changes in the log, or why there are none.
pub(super) fn log_journeys(
    gathered: &Gathered,
    ticket: &str,
) -> Result<Vec<samples::Journey>, String> {
    let readings = gathered.log.as_ref().map_err(Clone::clone)?;
    let items = gathered
        .changes
        .get(&ticket.to_uppercase())
        .ok_or_else(|| format!("no --change names the change of {ticket} and no pull request is attached to it; the log is by change"))?;
    let own: Vec<(i64, Observation)> = readings
        .iter()
        .filter(|(_, observation)| items.contains(&observation.item))
        .cloned()
        .collect();
    Ok(samples::from_readings(&own, super::sources::now()))
}

/// Reads the named sources and prints the report; false when a source named was not read.
#[implements("FR-084-AC-6")]
pub(super) fn run(args: &TicketReportArgs, json: bool) -> Result<bool, FlowError> {
    let sources = super::round::report_sources(args.sources.clone(), None)?;
    let mut gathered = gather(&sources, &args.tickets, &GroupMembers::new())?;
    let mut tickets = Vec::new();
    let mut seen = BTreeSet::new();
    for key in args
        .tickets
        .iter()
        .filter(|key| seen.insert(key.to_uppercase()))
    {
        let journeys = log_journeys(&gathered, key);
        tickets.push(ticket_of(
            &mut gathered,
            key,
            journeys.as_deref().map_err(Clone::clone),
        ));
    }
    let report = Report {
        format: "flow-ticket-report/1".to_owned(),
        tickets,
        build_sources: gathered.build_sources(),
        token_files: gathered.token_files(),
        unavailable: gathered.unavailable,
    };
    print(&report, report.render_text(), json);
    Ok(report.clean())
}

#[cfg(test)]
mod tests;
