// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The log of a program: one append-only stream in the relay that every host reads and appends
//! to (FR-088).

use ix_trace_rs::implements;
use serde::Serialize;

use super::error::{FactoryError, FactoryErrorCode};
use super::event::{Event, EventId, NewEvent, SourceConflict};
use super::model::{ProgramId, TimeQuality, Timestamp};
use super::stream::{Answer, Candidate};
use crate::program_store::ProgramStore;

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

/// The log of one program, in the relay `store` reaches.
pub struct FactoryLog<'a> {
    store: &'a mut dyn ProgramStore,
    program: ProgramId,
}

/// Facts as the writer gave them and the lines refused before them.
struct Pending {
    facts: Vec<(usize, NewEvent)>,
    refused: Vec<Refused>,
}

/// The event of `fact` as the stream takes it, with the time the log saw it. This is where
/// `observed_time` is set and the size limit applies.
///
/// # Errors
///
/// [`FactoryErrorCode::TooLarge`] over the line limit, [`FactoryErrorCode::Store`] when the
/// event cannot be written as JSON.
pub fn candidate(fact: &NewEvent, observed: Timestamp) -> Result<Candidate, FactoryError> {
    let line = Event {
        fact: fact.clone(),
        observed_time: observed,
    }
    .line()?;
    Ok(Candidate {
        id: fact.id.as_str().to_owned(),
        payload: fact.payload.to_value().to_string(),
        line,
    })
}

fn store_failure(error: &crate::program_store::StoreError) -> FactoryError {
    FactoryError::store(error.to_string())
}

impl<'a> FactoryLog<'a> {
    /// The log of `program`.
    pub fn new(store: &'a mut dyn ProgramStore, program: &ProgramId) -> Self {
        Self {
            store,
            program: program.clone(),
        }
    }

    /// Every event, in the order they were appended.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`] when the relay cannot be read or a line is not an event.
    pub fn read(&mut self) -> Result<Vec<Event>, FactoryError> {
        let lines = self
            .store
            .event_lines(self.program.as_str())
            .map_err(|error| store_failure(&error))?;
        parse_log(self.program.as_str(), &lines)
    }

    /// Appends the lines a source gave, each read as a [`NewEvent`]. A line that is refused is
    /// reported with its code and number and nothing of it is appended; the others are.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`] when the relay cannot be written.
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
        self.write(pending, observed, None)
            .map_err(|error| store_failure(&error))
    }

    /// Appends facts. See [`FactoryLog::append_lines`] for what is refused.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`] when the relay cannot be written.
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
        self.write(pending, observed, None)
            .map_err(|error| store_failure(&error))
    }

    /// Derive gap markers from the exact log prefix this batch follows. A competing writer
    /// invalidates only the derived part, so a retry never reads an adapter twice.
    #[implements("FR-088-AC-6", "FR-088-AC-13")]
    pub(super) fn append_derived(
        &mut self,
        facts: &[NewEvent],
        observed: Timestamp,
        mut derive: impl FnMut(&[Event]) -> Result<Vec<NewEvent>, FactoryError>,
    ) -> Result<Appended, FactoryError> {
        for _ in 0..8 {
            let held = self.read()?;
            let extra = derive(&held)?;
            let pending = Pending {
                facts: facts
                    .iter()
                    .cloned()
                    .chain(extra)
                    .enumerate()
                    .map(|(at, event)| (at + 1, event))
                    .collect(),
                refused: Vec::new(),
            };
            match self.write(pending, observed, Some(held.len())) {
                Err(crate::program_store::StoreError::StreamChanged) => continue,
                result => return result.map_err(|error| store_failure(&error)),
            }
        }
        Err(FactoryError::store(
            "the log kept changing during ingest; run ingest again",
        ))
    }

    /// Asks the stream to append, answers a conflict with a `source_conflict` event and counts
    /// the duplicates. `observed_time` is set here and nowhere else.
    #[implements("FR-088-AC-2", "FR-088-AC-3", "FR-088-AC-13")]
    fn write(
        &mut self,
        pending: Pending,
        observed: Timestamp,
        read_len: Option<usize>,
    ) -> Result<Appended, crate::program_store::StoreError> {
        let mut report = Appended {
            refused: pending.refused,
            ..Appended::default()
        };
        let mut sent: Vec<(&NewEvent, Candidate)> = Vec::new();
        for (number, fact) in &pending.facts {
            match candidate(fact, observed) {
                Ok(candidate) => sent.push((fact, candidate)),
                Err(error) => report.refused.push(Refused {
                    line: *number,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        let batch: Vec<Candidate> = sent
            .iter()
            .map(|(_, candidate)| candidate.clone())
            .collect();
        let answers = self
            .store
            .append_events(self.program.as_str(), &batch, read_len)?;
        for ((fact, _), answer) in sent.iter().zip(answers) {
            match answer {
                Answer::New => report.appended.push(fact.id.clone()),
                Answer::Duplicate => report.duplicates += 1,
                Answer::Conflict { nth, .. } => {
                    report.conflicts.push(fact.id.clone());
                    report
                        .appended
                        .push(conflict_id(&fact.id, nth).map_err(|error| {
                            crate::program_store::StoreError::Relay(error.to_string())
                        })?);
                }
            }
        }
        Ok(report)
    }
}

fn parse_log(program: &str, lines: &[String]) -> Result<Vec<Event>, FactoryError> {
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            Event::parse(line).map_err(|error| {
                FactoryError::store(format!(
                    "the log of {program} line {}: {}: {}",
                    index + 1,
                    error.code,
                    error.message
                ))
            })
        })
        .collect()
}

fn conflict_id(id: &EventId, nth: u64) -> Result<EventId, FactoryError> {
    EventId::new(
        super::model::Source::Log,
        &format!("{id}:source_conflict:{nth}"),
    )
}

/// Build the conflict records before the append commits. A lost reply must not leave the
/// conflict marked as answered without the record a second ingest would then skip.
pub(crate) fn conflicts_for(
    batch: &[Candidate],
    answers: &[Answer],
) -> Result<Vec<Candidate>, FactoryError> {
    let mut conflicts = Vec::new();
    for (fact, answer) in batch.iter().zip(answers) {
        if let Answer::Conflict { first, nth } = answer {
            let event = Event::parse(&fact.line)?;
            let first = serde_json::from_str(first)
                .map_err(|error| FactoryError::store(error.to_string()))?;
            let conflict = conflict_event(&event.fact, first, *nth, event.observed_time)?;
            conflicts.push(candidate(&conflict, event.observed_time)?);
        }
    }
    Ok(conflicts)
}

fn conflict_event(
    fact: &NewEvent,
    first: serde_json::Value,
    nth: u64,
    observed: Timestamp,
) -> Result<NewEvent, FactoryError> {
    Ok(NewEvent {
        id: conflict_id(&fact.id, nth)?,
        host: None,
        subject: fact.subject.clone(),
        related: Vec::new(),
        event_time: Some(observed),
        time_quality: TimeQuality::ObservedAfter,
        payload: super::event::Payload::LogSourceConflict(SourceConflict {
            conflicting: fact.id.clone(),
            first,
            other: fact.payload.to_value(),
        }),
    })
}
