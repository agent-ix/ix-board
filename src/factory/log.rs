// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The log of a program: one append-only stream in the relay that every host reads and appends
//! to (FR-088).

mod repo_recovery;

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::Serialize;

use super::error::{FactoryError, FactoryErrorCode};
use super::event::{Event, EventId, NewEvent, Payload, SourceConflict};
use super::model::{ProgramId, TimeQuality, Timestamp};
use super::stream::{Answer, Candidate};
use crate::program_store::{ProgramStore, StoreError};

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
    repo_recovery: Option<repo_recovery::QualifiedRecovery>,
    repo_completion: Option<super::ingest::repo::Completion>,
}

pub(in crate) mod board_facts;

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

/// What this batch must have written immediately after the prefix used for derivation.
/// Later writers may extend it. They cannot fill a hole or replace an original record.
struct ExpectedAppend {
    answers: Vec<Answer>,
    lines: Vec<String>,
    repeated_conflicts: Vec<EventId>,
}

impl ExpectedAppend {
    #[implements("FR-088-AC-30")]
    fn derive(held: &[Event], batch: &[Candidate]) -> Result<Self, FactoryError> {
        let mut originals = BTreeMap::new();
        let mut conflicts = BTreeMap::<String, BTreeSet<String>>::new();
        let relevant: BTreeSet<_> = batch.iter().map(|c| c.id.as_str()).collect();
        for event in held {
            let id = event.id.as_str();
            if relevant.contains(id)
                && originals
                    .insert(id.to_owned(), event.payload.to_value().to_string())
                    .is_some()
            {
                return Err(FactoryError::store("ambiguous factory event position"));
            }
            if let Payload::LogSourceConflict(marker) = &event.payload
                && relevant.contains(marker.conflicting.as_str())
            {
                let id = marker.conflicting.as_str();
                let known = conflicts.entry(id.to_owned()).or_default();
                let nth = u64::try_from(known.len())
                    .ok()
                    .and_then(|n| n.checked_add(1))
                    .ok_or_else(|| FactoryError::store("conflict position overflow"))?;
                if originals.get(id) != Some(&marker.first.to_string())
                    || conflict_id(&marker.conflicting, nth)? != event.id
                    || !known.insert(marker.other.to_string())
                {
                    return Err(FactoryError::store("unverified conflict position"));
                }
            }
        }
        let mut answers = Vec::with_capacity(batch.len());
        let mut lines = Vec::new();
        let mut repeated_conflicts = Vec::new();
        for fact in batch {
            let answer = match originals.get(&fact.id) {
                None => {
                    originals.insert(fact.id.clone(), fact.payload.clone());
                    lines.push(fact.line.clone());
                    Answer::New
                }
                Some(first) if first == &fact.payload => Answer::Duplicate,
                Some(first) => {
                    let known = conflicts.entry(fact.id.clone()).or_default();
                    if known.insert(fact.payload.clone()) {
                        let nth = u64::try_from(known.len())
                            .map_err(|_| FactoryError::store("conflict position overflow"))?;
                        Answer::Conflict {
                            first: first.clone(),
                            nth,
                        }
                    } else {
                        repeated_conflicts.push(Event::parse(&fact.line)?.fact.id);
                        Answer::Duplicate
                    }
                }
            };
            answers.push(answer);
        }
        lines.extend(conflicts_for(batch, &answers)?.into_iter().map(|c| c.line));
        Ok(Self {
            answers,
            lines,
            repeated_conflicts,
        })
    }

    #[implements("FR-088-AC-30")]
    fn verify(&self, prefix: &[String], actual: &[String]) -> Result<(), StoreError> {
        if !actual
            .strip_prefix(prefix)
            .is_some_and(|tail| tail.starts_with(&self.lines))
        {
            return Err(StoreError::Relay(
                "factory append readback differs at the admitted positions".into(),
            ));
        }
        Ok(())
    }
}

impl<'a> FactoryLog<'a> {
    /// The log of `program`.
    pub fn new(store: &'a mut dyn ProgramStore, program: &ProgramId) -> Self {
        Self {
            store,
            program: program.clone(),
            repo_recovery: None,
            repo_completion: None,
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
    #[implements("FR-088-AC-6", "FR-088-AC-13", "FR-088-AC-30")]
    pub(super) fn append_derived(
        &mut self,
        facts: &[NewEvent],
        observed: Timestamp,
        mut derive: impl FnMut(&[Event]) -> Result<Vec<NewEvent>, FactoryError>,
    ) -> Result<Appended, FactoryError> {
        for _ in 0..8 {
            let prefix = self
                .store
                .event_lines(self.program.as_str())
                .map_err(|e| store_failure(&e))?;
            let held = parse_log(self.program.as_str(), &prefix)?;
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
            match self.write(pending, observed, Some((&held, &prefix))) {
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
    #[implements("FR-088-AC-2", "FR-088-AC-3", "FR-088-AC-13", "FR-088-AC-30")]
    fn write(
        &mut self,
        pending: Pending,
        observed: Timestamp,
        prior: Option<(&[Event], &[String])>,
    ) -> Result<Appended, crate::program_store::StoreError> {
        let mut report = Appended {
            refused: pending.refused,
            ..Appended::default()
        };
        let mut sent: Vec<(&NewEvent, Candidate)> = Vec::new();
        for (number, fact) in &pending.facts {
            if matches!(fact.payload, Payload::LogRepoDisposition(_))
                || matches!(&fact.payload,Payload::LogSourceResumed(r) if r.source==super::model::Source::Repo || r.prospective.is_some())
            {
                report.refused.push(Refused {
                    line: *number,
                    error: FactoryErrorCode::Payload,
                    message: "Repo authority records require a protected publication".into(),
                });
                continue;
            }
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
        let answers = if let Some((held, prefix)) = prior {
            let expected = ExpectedAppend::derive(held, &batch)
                .map_err(|error| StoreError::Relay(error.to_string()))?;
            let program = self.program.as_str();
            match self.store.append_at_prefix(program, &batch, prefix) {
                Ok(reply) if reply != expected.answers => {
                    return Err(StoreError::Relay("factory append receipt mismatch".into()));
                }
                Ok(_) => {
                    self.store
                        .verify_event_positions(program, prefix.len(), &expected.lines)?
                }
                Err(StoreError::Relay(_)) => {
                    expected.verify(prefix, &self.store.event_lines(program)?)?;
                }
                Err(error) => return Err(error),
            }
            // The prior compare and readback proved the original physical bytes.
            // Only the owner can join this append to an immutable source result.
            if let Some(complete) = self.repo_completion.take() {
                let disputed = expected.repeated_conflicts.iter().any(|id| {
                    id.as_str().starts_with("repo:") || id.as_str().starts_with("log:repo:")
                }) || batch.iter().zip(&expected.answers).any(|(c, a)| {
                    (c.id.starts_with("repo:") || c.id.starts_with("log:repo:"))
                        && matches!(a, Answer::Conflict { .. })
                });
                let selected = |id: &str| id.starts_with("repo:") || id.starts_with("log:repo:");
                let ids: BTreeSet<_> = batch
                    .iter()
                    .map(|c| c.id.as_str())
                    .filter(|id| selected(id))
                    .collect();
                let mut positions = BTreeMap::new();
                for (i, event) in held.iter().enumerate() {
                    if ids.contains(event.id.as_str()) {
                        positions.insert(i, prefix[i].as_str());
                    }
                }
                for (offset, line) in expected.lines.iter().enumerate() {
                    let event =
                        Event::parse(line).map_err(|error| StoreError::Relay(error.to_string()))?;
                    if ids.contains(event.id.as_str()) {
                        positions.insert(prefix.len() + offset, line.as_str());
                    }
                }
                if disputed
                    || positions.len() != ids.len()
                    || !report.refused.is_empty()
                    || !complete(&super::ingest::repo::Readback { program, positions })
                {
                    self.repo_recovery = None;
                }
            }
            report.conflicts.extend(expected.repeated_conflicts);
            expected.answers
        } else {
            self.store
                .append_events(self.program.as_str(), &batch, None)?
        };
        if answers.len() != sent.len() {
            return Err(StoreError::Relay(
                "incomplete factory append receipt".into(),
            ));
        }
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

#[cfg(test)]
mod receipt_tests {
    use super::*;
    use crate::factory::event::Pushed;
    use crate::factory::model::{CommitId, PullRequestRef, Repository, Subject};
    use crate::program_store::MemoryStore;
    use ix_trace_rs::trace;

    fn push(id: &str, head: &str) -> NewEvent {
        NewEvent::exact(
            id,
            Timestamp::from_millis(1000).unwrap(),
            Subject::PullRequest(PullRequestRef {
                repository: Repository::new("o/r").unwrap(),
                number: 7,
            }),
            Payload::RepoPushed(Pushed {
                head: CommitId::new(head).unwrap(),
            }),
        )
        .unwrap()
    }

    #[test]
    #[trace("FR-088-AC-29", "FR-088-AC-30")]
    fn owner_sees_committed_positions_after_lost_reply_and_no_conflict_progress() {
        let mut store = MemoryStore::default();
        let program = ProgramId::new("p").unwrap();
        let early = Timestamp::from_millis(2000).unwrap();
        let late = Timestamp::from_millis(3000).unwrap();
        let a = push("a", "first");
        let b = push("b", "second");
        FactoryLog::new(&mut store, &program)
            .append(vec![a.clone()], early)
            .unwrap();
        store.lose_next_append_reply();
        let mut log = FactoryLog::new(&mut store, &program);
        let old = candidate(&a, early).unwrap().line;
        let new = candidate(&b, late).unwrap().line;
        let called = std::rc::Rc::new(std::cell::Cell::new(false));
        let signal = called.clone();
        log.repo_completion = Some(Box::new(move |read| {
            assert_eq!(
                read.positions,
                BTreeMap::from([(0, old.as_str()), (1, new.as_str())])
            );
            signal.set(true);
            true
        }));
        log.append_derived(&[a, b], late, |_| Ok(vec![])).unwrap();
        assert!(called.get());
        log.repo_completion = Some(Box::new(|_| panic!("conflict is not progress")));
        log.append_derived(&[push("a", "changed")], late, |_| Ok(vec![]))
            .unwrap();
    }

    #[trace("FR-088-AC-30", "FR-088-AC-2")]
    #[test]
    fn derived_lost_reply_recovers_exact_records_and_preserves_conflict() {
        let mut store = MemoryStore::default();
        let program = ProgramId::new("p").unwrap();
        let first = push("a", "first");
        let changed = push("a", "changed");
        let now = Timestamp::from_millis(2000).unwrap();
        store.lose_next_append_reply();
        let mut log = FactoryLog::new(&mut store, &program);
        let result = log
            .append_derived(&[first, changed.clone()], now, |_| Ok(vec![push("b", "b")]))
            .unwrap();
        assert_eq!(result.appended.len(), 3);
        assert_eq!(result.conflicts, [changed.id.clone()]);
        let held = log.read().unwrap();
        let retry = log
            .append_derived(&[changed], Timestamp::from_millis(3000).unwrap(), |_| {
                Ok(vec![])
            })
            .unwrap();
        assert_eq!(retry.conflicts, result.conflicts);
        assert!(retry.appended.is_empty());
        assert_eq!(held, log.read().unwrap());
    }

    #[trace("FR-088-AC-30")]
    #[test]
    fn equal_length_recreated_program_cannot_accept_a_stale_derived_append() {
        let mut store = MemoryStore::default();
        let now = Timestamp::from_millis(2000).unwrap();
        let original = candidate(&push("p", "before"), now).unwrap();
        let replacement = candidate(&push("p", "after"), now).unwrap();
        store
            .append_events("p", &[replacement.clone()], None)
            .unwrap();
        let next = candidate(&push("n", "next"), now).unwrap();
        assert_eq!(
            store.append_at_prefix("p", &[next], &[original.line]),
            Err(StoreError::StreamChanged)
        );
        assert_eq!(store.event_lines("p").unwrap(), [replacement.line]);
    }

    #[trace("FR-088-AC-30")]
    #[test]
    fn derived_receipt_checks_every_position_including_prior_bytes() {
        let now = Timestamp::from_millis(2000).unwrap();
        let prefix = vec![candidate(&push("p", "p"), now).unwrap().line];
        let batch = [
            candidate(&push("a", "a"), now).unwrap(),
            candidate(&push("b", "b"), now).unwrap(),
        ];
        let proof = ExpectedAppend::derive(&parse_log("p", &prefix).unwrap(), &batch).unwrap();
        let mut lines = vec![
            prefix[0].clone(),
            batch[0].line.clone(),
            batch[1].line.clone(),
        ];
        assert!(proof.verify(&prefix, &lines[..2]).is_err());
        lines.swap(1, 2);
        assert!(proof.verify(&prefix, &lines).is_err());
        lines.swap(1, 2);
        lines.push("later writer".into());
        proof.verify(&prefix, &lines).unwrap();
        lines[0].push(' ');
        assert!(proof.verify(&prefix, &lines).is_err());
    }
}
