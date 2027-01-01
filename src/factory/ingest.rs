// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `factory ingest` (FR-088): reads sources from where they live and appends the facts they give
//! as events. An adapter defines no state of its own; the log is the only record ix-board keeps.

use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::error::{FactoryError, FactoryErrorCode};
use super::event::{
    Admitted, BuildOutcome, BuildSubject, BuildSubjectKind, Ended, EventId, NewEvent, Payload,
    Queued, RepoGap, SourceGap, SourceResumed, Started,
};
use super::log::{Appended, FactoryLog, Refused};
use super::model::{
    BuildRef, HostName, ItemId, ProgramId, RequestId, Source, StoreId, Subject, TimeQuality,
    Timestamp,
};

pub mod build;
pub mod controller;
pub mod lane;
pub mod repo;
pub mod review;
pub mod token;
pub mod tracker;

pub use build::BuildRecords;
pub use build::HostCapacity;
pub use controller::ControllerRecords;
pub use lane::LaneRecords;
pub use review::ReviewRecords;
pub use token::TokenRecords;

/// The format of one line of ix-build's `build-events.jsonl`.
const BUILD_EVENT_FORMAT: &str = "build-event/1";

/// A source that could not be read, and why.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unreadable(pub String);

/// Why the positives from this read cannot establish coverage on their own.
#[derive(Clone, Debug)]
pub enum ReadGap {
    /// A requested operation failed. Its interval must remain open.
    Interrupted(String),
    /// All snapshot requests returned, but independent history evidence is required.
    Snapshot(String),
}

/// What an adapter read.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    /// Read-specific reason for incomplete coverage alongside verified facts.
    pub gap: Option<ReadGap>,
    /// The facts, each with the time the source gave it.
    pub facts: Vec<NewEvent>,
    /// Lines of the source that were refused.
    pub refused: Vec<Refused>,
}

/// Reads one source. It keeps no state: what is new is told by the log's dedupe.
pub trait Adapter {
    /// The source it reads.
    fn source(&self) -> Source;

    /// Original Repo request, available even when resolving the ticket scope failed.
    fn repo_request(&self, _since: Option<Timestamp>, _through: Timestamp) -> Option<RepoGap> {
        None
    }

    /// Whether this adapter was explicitly named and must be readable for a source to resume.
    fn required(&self) -> bool {
        false
    }

    /// Why a successful read supplied only partial coverage of this source.
    fn gap(&self) -> Option<&str> {
        None
    }

    /// The facts the source dates at `since` or later; all of them without it.
    ///
    /// # Errors
    ///
    /// [`Unreadable`] when the source cannot be read.
    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable>;
}

/// What an ingest did.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct IngestReport {
    /// Events appended, gap, resume and conflict events included.
    pub appended: usize,
    /// Facts the log already held.
    pub duplicates: usize,
    /// Ids that arrived with another payload.
    pub conflicts: Vec<EventId>,
    /// Lines refused.
    pub refused: Vec<Refused>,
    /// Sources that could not be read completely.
    pub unread: Vec<Source>,
}

/// One phase of a build request as ix-build records it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuildLine {
    format: String,
    event_id: String,
    store_id: String,
    request_id: String,
    phase: Phase,
    at_ms: i64,
    #[serde(default)]
    host: Option<HostName>,
    subjects: Vec<BuildSubject>,
    #[serde(default)]
    class: Option<String>,
    #[serde(default)]
    units: Option<u32>,
    #[serde(default)]
    memory_bytes: Option<u64>,
    #[serde(default)]
    queue_position: Option<u32>,
    #[serde(default)]
    wait_cause: Option<String>,
    #[serde(default)]
    outcome: Option<BuildOutcome>,
    #[serde(default)]
    ran: Option<bool>,
    #[serde(default)]
    failure_code: Option<String>,
    #[serde(default)]
    failure_class: Option<build::FailureClass>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Phase {
    Queued,
    Admitted,
    Started,
    Ended,
}

impl BuildLine {
    fn into_event(self) -> Result<NewEvent, FactoryError> {
        let _failure_class = self.failure_class;
        if self.format != BUILD_EVENT_FORMAT {
            return Err(FactoryError::new(
                FactoryErrorCode::Format,
                format!("format {:?} is not {BUILD_EVENT_FORMAT}", self.format),
            )
            .from_source(Source::Build));
        }
        let missing = |field: &str| {
            FactoryError::new(
                FactoryErrorCode::Payload,
                format!("a {} line needs {field}", phase_name(self.phase)),
            )
            .from_source(Source::Build)
        };
        let payload = match self.phase {
            Phase::Queued => Payload::BuildQueued(Queued {
                subjects: self.subjects.clone(),
                class: self.class.clone(),
                units: self.units.ok_or_else(|| missing("units"))?,
                memory_bytes: self.memory_bytes,
                queue_position: self
                    .queue_position
                    .ok_or_else(|| missing("queue_position"))?,
            }),
            Phase::Admitted => Payload::BuildAdmitted(Admitted {
                subjects: self.subjects.clone(),
                wait_cause: self.wait_cause.clone(),
            }),
            Phase::Started => Payload::BuildStarted(Started {
                subjects: self.subjects.clone(),
            }),
            Phase::Ended => Payload::BuildEnded(Ended {
                subjects: self.subjects.clone(),
                outcome: self.outcome.ok_or_else(|| missing("outcome"))?,
                ran: self.ran.ok_or_else(|| missing("ran"))?,
                failure_code: self.failure_code.clone(),
            }),
        };
        let mut event = NewEvent::exact(
            &self.event_id,
            Timestamp::from_millis(self.at_ms)?,
            Subject::Build(BuildRef {
                store_id: StoreId::new(self.store_id.clone())?,
                request_id: RequestId::new(self.request_id.clone())?,
            }),
            payload,
        )?;
        event.host = self.host.clone();
        event.related = self
            .subjects
            .iter()
            .map(related)
            .collect::<Result<_, _>>()?;
        Ok(event)
    }
}

fn phase_name(phase: Phase) -> &'static str {
    match phase {
        Phase::Queued => "queued",
        Phase::Admitted => "admitted",
        Phase::Started => "started",
        Phase::Ended => "ended",
    }
}

fn related(subject: &BuildSubject) -> Result<Subject, FactoryError> {
    let id: &ItemId = &subject.id;
    Ok(match subject.kind {
        BuildSubjectKind::Ticket => Subject::Change(id.to_ticket()?),
        BuildSubjectKind::Batch => Subject::Batch(id.to_batch()?),
        BuildSubjectKind::LandingGroup => Subject::LandingGroup(id.to_group()?),
    })
}

/// ix-build's `build-events.jsonl`, read with the contract of ix-build FR-023.
pub struct BuildEvents {
    path: PathBuf,
    subjects: Option<std::collections::BTreeSet<Subject>>,
    required: bool,
}

impl BuildEvents {
    /// Keep a shared request intact when any of its subjects belongs to this program.
    #[must_use]
    pub(crate) fn for_subjects(mut self, subjects: std::collections::BTreeSet<Subject>) -> Self {
        self.subjects = Some(subjects);
        self
    }

    /// The record at `path`.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            subjects: None,
            required: false,
        }
    }

    /// Marks the path as an explicit input that must be readable.
    #[must_use]
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Where ix-build keeps the record by default: `~/.ix/ix-build/state/build-events.jsonl`.
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .map(|home| Path::new(&home).join(".ix/ix-build/state/build-events.jsonl"))
    }

    pub(crate) fn exists(&self) -> bool {
        self.path.exists()
    }
}

impl Adapter for BuildEvents {
    fn source(&self) -> Source {
        Source::Build
    }

    fn required(&self) -> bool {
        self.required
    }

    #[implements("FR-088-AC-15")]
    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let text = std::fs::read_to_string(&self.path)
            .map_err(|error| Unreadable(format!("{}: {error}", self.path.display())))?;
        let complete = text.rfind('\n').map_or("", |end| &text[..end]);
        let mut read = Facts::default();
        for (index, line) in complete
            .split('\n')
            .enumerate()
            .filter(|(_, l)| !l.is_empty())
        {
            let parsed = serde_json::from_str::<BuildLine>(line)
                .map_err(|error| {
                    // A field the contract does not name is told from the rest by trying the
                    // line as a generic object against the names the type declares.
                    let unknown = build::line_has_unknown_fields(line, &BUILD_LINE_FIELDS);
                    let code = if unknown {
                        FactoryErrorCode::UnknownField
                    } else {
                        FactoryErrorCode::Payload
                    };
                    FactoryError::new(code, error.to_string()).from_source(Source::Build)
                })
                .and_then(BuildLine::into_event);
            match parsed {
                Ok(event)
                    if self.subjects.as_ref().is_some_and(|subjects| {
                        !event
                            .related
                            .iter()
                            .any(|subject| subjects.contains(subject))
                    }) => {}
                Ok(event) if since.is_none_or(|since| event.event_time >= Some(since)) => {
                    read.facts.push(event);
                }
                Ok(_) => {}
                Err(error) => read.refused.push(Refused {
                    line: index + 1,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        Ok(read)
    }
}

const BUILD_LINE_FIELDS: [&str; 17] = [
    "format",
    "event_id",
    "store_id",
    "request_id",
    "phase",
    "at_ms",
    "host",
    "subjects",
    "class",
    "units",
    "memory_bytes",
    "queue_position",
    "wait_cause",
    "outcome",
    "ran",
    "failure_code",
    "failure_class",
];

/// Reads each adapter and appends what it gave, to the log. A source that cannot be
/// read gives one `source_gap` event while it stays unreadable and one `source_resumed` when it
/// is read again.
///
/// `since` bounds how far back the adapters read; without it each reads the whole source, and the
/// id of each fact decides whether it is new, so a fact that arrives late is appended.
///
/// # Errors
///
/// [`FactoryErrorCode::Store`] when the log cannot be read or written.
#[implements(
    "FR-088-AC-2",
    "FR-088-AC-6",
    "FR-088-AC-11",
    "FR-088-AC-28",
    "FR-088-AC-31"
)]
pub fn ingest(
    log: &mut FactoryLog<'_>,
    program: &ProgramId,
    adapters: &[&dyn Adapter],
    since: Option<Timestamp>,
    now: Timestamp,
) -> Result<IngestReport, FactoryError> {
    let mut report = IngestReport::default();
    let mut facts = Vec::new();
    let mut readable = Vec::new();
    let mut unread = Vec::new();
    let mut required_unread = Vec::new();
    let mut repo_request = None;
    let mut repo_refused = false;
    let mut snapshot = false;
    let mut interrupted = false;
    for adapter in adapters {
        let source = adapter.source();
        if source == Source::Repo {
            repo_request = adapter.repo_request(since, now);
        }
        match adapter.read(since) {
            Ok(read) => {
                if source == Source::Repo {
                    repo_refused |= !read.refused.is_empty();
                }
                report.refused.extend(read.refused);
                facts.extend(read.facts);
                let reason = match &read.gap {
                    Some(ReadGap::Interrupted(reason)) => {
                        interrupted |= source == Source::Repo;
                        Some(reason.as_str())
                    }
                    Some(ReadGap::Snapshot(reason)) => {
                        snapshot |= source == Source::Repo;
                        Some(reason.as_str())
                    }
                    None => adapter.gap(),
                };
                if let Some(reason) = reason {
                    eprintln!("factory ingest: {source} was partially read: {reason}");
                    unread.push(source);
                    required_unread.push(source);
                } else if !readable.contains(&source) {
                    readable.push(source);
                }
            }
            Err(Unreadable(reason)) => {
                interrupted |= source == Source::Repo;
                eprintln!("factory ingest: {source} was not read: {reason}");
                unread.push(source);
                if adapter.required() && !required_unread.contains(&source) {
                    required_unread.push(source);
                }
            }
        }
    }
    readable.retain(|source| !required_unread.contains(source));
    report.unread = unread
        .into_iter()
        .filter(|source| required_unread.contains(source) || !readable.contains(source))
        .fold(Vec::new(), |mut unique, source| {
            if !unique.contains(&source) {
                unique.push(source);
            }
            unique
        });
    // History for a snapshot can only come from the independent scoped producer.
    if snapshot
        && !interrupted
        && repo_request
            .as_ref()
            .is_some_and(|request| log.covers_snapshot(request, now))
    {
        report.unread.retain(|source| *source != Source::Repo);
        readable.push(Source::Repo);
    }
    let mut unresolved = false;
    let written = log.append_derived(&facts, now, |held| {
        // A bounded observation supplies no authenticated interval-repair receipt.
        // Recheck on every retry, including a gap opened by a competing writer.
        unresolved = readable.contains(&Source::Repo) && gap_open(held, Source::Repo);
        source_changes(
            held,
            program,
            now,
            &report.unread,
            &readable,
            repo_request.as_ref(),
        )
    })?;
    if unresolved && !report.unread.contains(&Source::Repo) {
        report.unread.push(Source::Repo);
    }
    let Appended {
        appended,
        duplicates,
        conflicts,
        refused,
    } = written;
    report.appended = appended.len();
    report.duplicates = duplicates;
    report.conflicts = conflicts;
    report.refused.extend(refused);
    if readable.contains(&Source::Repo)
        && report.unread.contains(&Source::Repo)
        && !repo_refused
        && !report
            .conflicts
            .iter()
            .any(|id| id.as_str().starts_with("repo:"))
        && let Some(request) = repo_request.as_ref()
        && log.settle_repo(request, now)?
    {
        report.appended += 1;
        report.unread.retain(|source| *source != Source::Repo);
    }
    Ok(report)
}

/// Mark only the source transitions since the last committed read.
#[implements("FR-088-AC-6", "FR-088-AC-31")]
pub(super) fn source_changes(
    held: &[super::event::Event],
    program: &ProgramId,
    now: Timestamp,
    unreadable: &[Source],
    readable: &[Source],
    repo_request: Option<&RepoGap>,
) -> Result<Vec<NewEvent>, FactoryError> {
    let mut extra = Vec::new();
    for &source in unreadable {
        let repo = repo_request.filter(|_| source == Source::Repo);
        let additional_scope = repo.is_some_and(|request| {
            let last_resume = held
                .iter()
                .filter(|e| {
                    matches!(&e.payload,
                Payload::LogSourceResumed(r) if r.source == Source::Repo)
                })
                .map(super::fold::sort_key)
                .max();
            !held.iter().any(|event| matches!(&event.payload,
                Payload::LogSourceGap(SourceGap { source: Source::Repo, repo: Some(original), .. })
                if event.subject == Subject::Program(program.clone())
                    && last_resume.is_none_or(|end| super::fold::sort_key(event) > end)
                    && original == request
            ))
        });
        if !gap_open(held, source) || additional_scope {
            extra.push(log_event(
                program,
                now,
                source,
                "source_gap",
                Payload::LogSourceGap(SourceGap {
                    source,
                    since: repo.map_or(now, |request| request.through),
                    code: FactoryErrorCode::SourceUnreadable,
                    repo: repo.cloned(),
                }),
            )?);
        }
    }
    for &source in readable {
        if source != Source::Repo && gap_open(held, source) {
            extra.push(log_event(
                program,
                now,
                source,
                "source_resumed",
                Payload::LogSourceResumed(SourceResumed {
                    prospective: None,
                    source,
                    receipts: Vec::new(),
                }),
            )?);
        }
    }
    Ok(extra)
}

/// Use replay order. A slower host can append a resume dated before the gap.
#[implements("FR-088-AC-6")]
pub(crate) fn gap_open(events: &[super::event::Event], source: Source) -> bool {
    events
        .iter()
        .filter(|event| match &event.payload {
            Payload::LogSourceGap(gap) => gap.source == source,
            Payload::LogSourceResumed(resumed) => resumed.source == source,
            _ => false,
        })
        .max_by_key(|event| super::fold::sort_key(event))
        .is_some_and(|event| matches!(event.payload, Payload::LogSourceGap(_)))
}

pub(super) fn log_event(
    program: &ProgramId,
    now: Timestamp,
    source: Source,
    what: &str,
    payload: Payload,
) -> Result<NewEvent, FactoryError> {
    Ok(NewEvent {
        id: EventId::new(Source::Log, &format!("{source}:{what}:{}", now.millis()))?,
        host: None,
        subject: Subject::Program(program.clone()),
        related: Vec::new(),
        event_time: Some(now),
        time_quality: TimeQuality::Exact,
        payload,
    })
}
