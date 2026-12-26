// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The log of a program: one append-only JSON-lines file that every writer takes one lock on
//! (FR-088).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use ix_trace_rs::implements;
use serde::Serialize;

use super::error::{FactoryError, FactoryErrorCode};
use super::event::{Event, EventId, NewEvent, Payload, SourceConflict};
use super::model::{ProgramId, TimeQuality, Timestamp};
use crate::fleet::ledger::LedgerError;
use crate::fleet::ledger::lock::WriterLock;

/// How long a writer waits for the lock when the configuration does not say.
pub const DEFAULT_LOCK_WAIT: Duration = Duration::from_secs(30);

/// Where the log is and how the writers of it behave: the `[factory]` table of the configuration
/// file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FactoryConfig {
    /// The log file of the program.
    pub log: PathBuf,
    /// The longest a writer waits for the lock.
    pub lock_wait: Duration,
    /// Whether `factory advance` may write back.
    pub advance: bool,
}

impl FactoryConfig {
    /// The configuration of `program`: `[factory] log` with `{program}` replaced (default
    /// `~/.ix/ix-board/factory/{program}.jsonl`), `lock_wait` in seconds (default 30) and
    /// `advance` (default off).
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`] when the configuration file cannot be read, names a key
    /// `[factory]` does not have, or the program name cannot name a file.
    pub fn load(program: &str) -> Result<Self, FactoryError> {
        let program = ProgramId::for_file(program)?;
        let config = crate::settings::load()
            .map_err(|_| FactoryError::store("the configuration file cannot be read"))?;
        let table = config
            .as_ref()
            .and_then(|config| config.get("factory"))
            .map(|value| {
                value
                    .as_table()
                    .ok_or_else(|| FactoryError::store("[factory] is not a table"))
            })
            .transpose()?;
        if let Some(key) = table.and_then(|table| {
            table
                .keys()
                .find(|key| !matches!(key.as_str(), "log" | "lock_wait" | "advance"))
        }) {
            return Err(FactoryError::store(format!("[factory] has no key {key}")));
        }
        let template = match table.and_then(|table| table.get("log")) {
            Some(value) => value
                .as_str()
                .ok_or_else(|| FactoryError::store("[factory] log is not text"))?
                .to_owned(),
            None => default_template()?,
        };
        let lock_wait = match table.and_then(|table| table.get("lock_wait")) {
            Some(value) => value
                .as_integer()
                .and_then(|seconds| u64::try_from(seconds).ok())
                .map(Duration::from_secs)
                .ok_or_else(|| FactoryError::store("[factory] lock_wait is whole seconds"))?,
            None => DEFAULT_LOCK_WAIT,
        };
        let advance = match table.and_then(|table| table.get("advance")) {
            Some(value) => value
                .as_bool()
                .ok_or_else(|| FactoryError::store("[factory] advance is true or false"))?,
            None => false,
        };
        Ok(Self {
            log: PathBuf::from(template.replace("{program}", program.as_str())),
            lock_wait,
            advance,
        })
    }

    /// The log this configuration names.
    #[must_use]
    pub fn open(&self) -> FactoryLog {
        FactoryLog::new(self.log.clone(), self.lock_wait)
    }
}

fn default_template() -> Result<String, FactoryError> {
    let home = std::env::var_os("HOME")
        .ok_or_else(|| FactoryError::store("HOME is not set, so the log has no default path"))?;
    Ok(Path::new(&home)
        .join(".ix/ix-board/factory/{program}.jsonl")
        .to_string_lossy()
        .into_owned())
}

/// The log file of one program.
#[derive(Clone, Debug)]
pub struct FactoryLog {
    path: PathBuf,
    lock_wait: Duration,
}

/// One line a writer gave that the log refused.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Refused {
    /// The line, counted from 1.
    pub line: usize,
    /// Why.
    pub error: FactoryErrorCode,
    /// What happened.
    pub message: String,
}

/// What an append did.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Appended {
    /// The events appended, conflict events included.
    pub appended: Vec<EventId>,
    /// Facts whose id was in the log with the same payload.
    pub duplicates: usize,
    /// The ids that arrived with another payload; the first stayed.
    pub conflicts: Vec<EventId>,
    /// The lines refused, with their codes.
    pub refused: Vec<Refused>,
}

impl FactoryLog {
    /// The log at `path`.
    #[must_use]
    pub fn new(path: PathBuf, lock_wait: Duration) -> Self {
        Self { path, lock_wait }
    }

    /// The log file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Every event, in the order they were appended. An unterminated last line is a write that
    /// was cut short and is not an event.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`] when the file cannot be read or a line is not an event.
    pub fn read(&self) -> Result<Vec<Event>, FactoryError> {
        let mut text = String::new();
        match std::fs::File::open(&self.path) {
            Ok(mut file) => {
                file.read_to_string(&mut text)
                    .map_err(|error| self.io(&error))?;
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(self.io(&error)),
        }
        parse_log(&self.path, &text)
    }

    /// Takes the lock for a writer that appends no event, when the log file exists, so it waits for
    /// the writers that do; a program with no log has none to wait for. The lock is held until the
    /// returned guard is dropped.
    ///
    /// # Errors
    ///
    /// As [`FactoryLog::lock`].
    pub fn hold_if_present(&self) -> Result<Option<LogGuard>, FactoryError> {
        if !self.path.exists() {
            return Ok(None);
        }
        self.lock().map(|writer| {
            Some(LogGuard {
                _lock: writer._lock,
            })
        })
    }

    /// Takes the lock every writer takes.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::LogLocked`] when it is not free within the wait,
    /// [`FactoryErrorCode::Store`] when the lock file cannot be made.
    #[implements("FR-088-AC-13")]
    pub fn lock(&self) -> Result<LogWriter<'_>, FactoryError> {
        if let Some(directory) = self.path.parent() {
            std::fs::create_dir_all(directory).map_err(|error| self.io(&error))?;
        }
        let lock =
            WriterLock::acquire(&self.path, self.lock_wait).map_err(|error| match error {
                LedgerError::LockTimeout { .. } => FactoryError::new(
                    FactoryErrorCode::LogLocked,
                    format!("{}: another writer holds the log lock", self.path.display()),
                ),
                other => FactoryError::store(other.to_string()),
            })?;
        Ok(LogWriter {
            log: self,
            _lock: lock,
        })
    }

    fn io(&self, error: &std::io::Error) -> FactoryError {
        FactoryError::store(format!("{}: {error}", self.path.display()))
    }
}

fn parse_log(path: &Path, text: &str) -> Result<Vec<Event>, FactoryError> {
    let complete = text.rfind('\n').map_or("", |end| &text[..end]);
    if complete.is_empty() {
        return Ok(Vec::new());
    }
    complete
        .split('\n')
        .enumerate()
        .map(|(index, line)| {
            Event::parse(line).map_err(|error| {
                FactoryError::store(format!(
                    "{} line {}: {}: {}",
                    path.display(),
                    index + 1,
                    error.code,
                    error.message
                ))
            })
        })
        .collect()
}

/// The lock of the log, held by a writer that appends nothing.
pub struct LogGuard {
    _lock: WriterLock,
}

/// The log, locked: the only way to append.
pub struct LogWriter<'a> {
    log: &'a FactoryLog,
    _lock: WriterLock,
}

/// Facts as the writer gave them and the lines refused before them.
struct Pending {
    facts: Vec<(usize, NewEvent)>,
    refused: Vec<Refused>,
}

impl LogWriter<'_> {
    /// Every event now in the log. A write cut short at the end of the file is cut off, since it
    /// was never acknowledged.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`].
    pub fn events(&self) -> Result<Vec<Event>, FactoryError> {
        let path = self.log.path();
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(self.log.io(&error)),
        };
        let kept = text.rfind('\n').map_or(0, |end| end + 1);
        if kept < text.len() {
            self.truncate(kept)?;
        }
        parse_log(path, &text[..kept])
    }

    /// The size of the log in bytes, whole lines only: the point [`LogWriter::rollback`] returns
    /// to.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`].
    pub fn mark(&self) -> Result<usize, FactoryError> {
        self.events()?;
        match std::fs::metadata(self.log.path()) {
            Ok(meta) => usize::try_from(meta.len())
                .map_err(|_| FactoryError::store("the log is larger than memory can address")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
            Err(error) => Err(self.log.io(&error)),
        }
    }

    /// Cuts the log back to `mark`, taking out what this writer appended since: a command whose
    /// plan was then not written leaves no event.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`].
    pub fn rollback(&self, mark: usize) -> Result<(), FactoryError> {
        match std::fs::metadata(self.log.path()) {
            Ok(_) => self.truncate(mark),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(self.log.io(&error)),
        }
    }

    fn truncate(&self, length: usize) -> Result<(), FactoryError> {
        let length = u64::try_from(length)
            .map_err(|_| FactoryError::store("the log length does not fit a file offset"))?;
        std::fs::OpenOptions::new()
            .write(true)
            .open(self.log.path())
            .and_then(|file| file.set_len(length).and_then(|()| file.sync_data()))
            .map_err(|error| self.log.io(&error))
    }

    /// Appends the lines a source gave, each read as a [`NewEvent`]. A line that is refused is
    /// reported with its code and number and nothing of it is appended; the others are.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`] when the log cannot be read or written.
    #[implements("FR-088-AC-1")]
    pub fn append_lines(
        &mut self,
        lines: &[&str],
        observed: Timestamp,
    ) -> Result<Appended, FactoryError> {
        let mut pending = Pending {
            facts: Vec::new(),
            refused: Vec::new(),
        };
        for (index, line) in lines.iter().enumerate() {
            match NewEvent::parse(line) {
                Ok(fact) => pending.facts.push((index + 1, fact)),
                Err(error) => pending.refused.push(Refused {
                    line: index + 1,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        self.write(pending, observed)
    }

    /// Appends facts. See [`LogWriter::append_lines`] for what is refused.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`] when the log cannot be read or written.
    pub fn append(
        &mut self,
        facts: Vec<NewEvent>,
        observed: Timestamp,
    ) -> Result<Appended, FactoryError> {
        let pending = Pending {
            facts: facts
                .into_iter()
                .enumerate()
                .map(|(i, fact)| (i + 1, fact))
                .collect(),
            refused: Vec::new(),
        };
        self.write(pending, observed)
    }

    /// Dedupes, answers a conflict with a `source_conflict` event and writes whole lines in one
    /// synced append. `observed_time` is set here and nowhere else.
    #[implements("FR-088-AC-2", "FR-088-AC-3", "FR-088-AC-13")]
    fn write(&mut self, pending: Pending, observed: Timestamp) -> Result<Appended, FactoryError> {
        let existing = self.events()?;
        let mut kept: BTreeMap<EventId, Payload> = BTreeMap::new();
        let mut known_conflicts: Vec<(EventId, serde_json::Value)> = Vec::new();
        let mut conflict_count: BTreeMap<EventId, usize> = BTreeMap::new();
        for event in &existing {
            if let Payload::LogSourceConflict(conflict) = &event.payload {
                known_conflicts.push((conflict.conflicting.clone(), conflict.other.clone()));
                *conflict_count
                    .entry(conflict.conflicting.clone())
                    .or_default() += 1;
            }
            kept.entry(event.id.clone())
                .or_insert_with(|| event.payload.clone());
        }
        let mut report = Appended {
            refused: pending.refused,
            ..Appended::default()
        };
        let mut out = String::new();
        for (number, fact) in pending.facts {
            let line = match (Event {
                fact: fact.clone(),
                observed_time: observed,
            })
            .line()
            {
                Ok(line) => line,
                Err(error) => {
                    report.refused.push(Refused {
                        line: number,
                        error: error.code,
                        message: error.message,
                    });
                    continue;
                }
            };
            match kept.get(&fact.id) {
                None => {
                    kept.insert(fact.id.clone(), fact.payload.clone());
                    out.push_str(&line);
                    out.push('\n');
                    report.appended.push(fact.id);
                }
                Some(first) if *first == fact.payload => report.duplicates += 1,
                Some(first) => {
                    let other = fact.payload.to_value();
                    if known_conflicts.contains(&(fact.id.clone(), other.clone())) {
                        report.duplicates += 1;
                        continue;
                    }
                    let nth = conflict_count.entry(fact.id.clone()).or_default();
                    *nth += 1;
                    let conflict = conflict_event(&fact, first, other.clone(), *nth, observed)?;
                    known_conflicts.push((fact.id.clone(), other));
                    out.push_str(
                        &Event {
                            fact: conflict.clone(),
                            observed_time: observed,
                        }
                        .line()?,
                    );
                    out.push('\n');
                    kept.insert(conflict.id.clone(), conflict.payload);
                    report.appended.push(conflict.id);
                    report.conflicts.push(fact.id);
                }
            }
        }
        if !out.is_empty() {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(self.log.path())
                .map_err(|error| self.log.io(&error))?;
            file.write_all(out.as_bytes())
                .and_then(|()| file.sync_data())
                .map_err(|error| self.log.io(&error))?;
        }
        Ok(report)
    }
}

fn conflict_event(
    fact: &NewEvent,
    first: &Payload,
    other: serde_json::Value,
    nth: usize,
    observed: Timestamp,
) -> Result<NewEvent, FactoryError> {
    Ok(NewEvent {
        id: EventId::new(
            super::model::Source::Log,
            &format!("{}:source_conflict:{nth}", fact.id),
        )?,
        host: None,
        subject: fact.subject.clone(),
        related: Vec::new(),
        event_time: Some(observed),
        time_quality: TimeQuality::ObservedAfter,
        payload: Payload::LogSourceConflict(SourceConflict {
            conflicting: fact.id.clone(),
            first: first.to_value(),
            other,
        }),
    })
}
