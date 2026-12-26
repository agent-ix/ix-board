// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Adapter for the review records `review post` writes to ticket comments (FR-088).

use ix_trace_rs::implements;

use crate::{review::record, tracker::Tracker};

use super::super::error::{FactoryError, FactoryErrorCode};
use super::super::event::{DispositionRecorded, NewEvent, Payload, ReviewRecorded, ReviewVerdict};
use super::super::model::{
    CommitId, PullRequestRef, RecordId, Repository, ReviewMethod, ReviewRef, Source, Subject,
    Ticket, Timestamp,
};
use super::{Adapter, Facts, Unreadable};

/// Reads review and disposition records from the tickets in the program plan.
pub struct ReviewRecords {
    facts: Facts,
    unreadable: Option<String>,
}

impl ReviewRecords {
    /// Reads and parses each planned ticket's tracker comments.
    pub fn from_tickets(tickets: &[String], tracker: &dyn Tracker) -> Result<Self, Unreadable> {
        let mut facts = Facts::default();
        for ticket in tickets {
            let source_ticket = tracker
                .ticket(ticket)
                .map_err(|error| Unreadable(format!("ticket {ticket}: {error}")))?;
            let records = record::read(&source_ticket.comments);
            for review in &records.reviews {
                match review_event(ticket, review) {
                    Ok(event) => facts.facts.push(event),
                    Err(error) => facts.refused.push(super::super::log::Refused {
                        line: facts.refused.len() + 1,
                        error: error.code,
                        message: error.message,
                    }),
                }
            }
            for disposition in &records.dispositions {
                let matching = records.reviews.iter().find(|review| {
                    review.repo == disposition.repo
                        && review.sr == disposition.sr
                        && disposition
                            .pr
                            .as_ref()
                            .is_none_or(|pull_request| pull_request == &review.pr)
                });
                let Some(review) = matching else { continue };
                match disposition_event(ticket, review, disposition) {
                    Ok(event) => facts.facts.push(event),
                    Err(error) => facts.refused.push(super::super::log::Refused {
                        line: facts.refused.len() + 1,
                        error: error.code,
                        message: error.message,
                    }),
                }
            }
            for invalid in records.invalid {
                facts.refused.push(super::super::log::Refused {
                    line: facts.refused.len() + 1,
                    error: FactoryErrorCode::Payload,
                    message: format!("review comment {}: {}", invalid.comment_id, invalid.reason),
                });
            }
        }
        Ok(Self {
            facts,
            unreadable: None,
        })
    }

    /// Stores a tracker setup failure for the source-health transition.
    #[must_use]
    pub fn unreadable(reason: impl Into<String>) -> Self {
        Self {
            facts: Facts::default(),
            unreadable: Some(reason.into()),
        }
    }
}

impl Adapter for ReviewRecords {
    fn source(&self) -> Source {
        Source::Review
    }

    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        if let Some(reason) = &self.unreadable {
            return Err(Unreadable(reason.clone()));
        }
        let mut facts = self.facts.clone();
        facts
            .facts
            .retain(|event| since.is_none_or(|since| event.event_time >= Some(since)));
        Ok(facts)
    }
}

#[implements("FR-088-AC-14")]
fn review_event(ticket: &str, review: &record::ReviewRecord) -> Result<NewEvent, FactoryError> {
    let (repository, number) = pull_request(&review.repo, &review.pr)?;
    let head = CommitId::new(review.head.clone())?;
    let method = ReviewMethod::new(review.method.clone())?;
    let findings = u32::try_from(review.data.findings.len()).map_err(|_| {
        FactoryError::new(
            FactoryErrorCode::Payload,
            "review findings count is out of range",
        )
        .from_source(Source::Review)
    })?;
    let review_ref = ReviewRef {
        repository: repository.clone(),
        number,
        head: head.clone(),
        method: method.clone(),
        record_id: RecordId::new(format!("SR-{:03}", review.sr))?,
    };
    let mut event = NewEvent::exact(
        &format!("{ticket}:SR-{:03}", review.sr),
        Timestamp::from_millis(review.stamp.at_ms)?,
        Subject::Review(review_ref),
        Payload::ReviewRecorded(ReviewRecorded {
            pull_request: PullRequestRef { repository, number },
            head,
            method,
            verdict: if review.data.findings.is_empty() {
                ReviewVerdict::Clean
            } else {
                ReviewVerdict::Findings
            },
            findings,
        }),
    )?;
    event.related.push(Subject::Change(Ticket::new(ticket)?));
    Ok(event)
}

#[implements("FR-088-AC-14")]
fn disposition_event(
    ticket: &str,
    review: &record::ReviewRecord,
    disposition: &record::DispositionRecord,
) -> Result<NewEvent, FactoryError> {
    let (repository, number) = pull_request(&review.repo, &review.pr)?;
    let head = CommitId::new(disposition.head.clone())?;
    let method = ReviewMethod::new(review.method.clone())?;
    let resolved = !disposition.data.dispositions.is_empty()
        && disposition.data.new_findings.is_empty()
        && disposition.data.dispositions.iter().all(|item| {
            matches!(
                item.outcome,
                record::Outcome::Fixed | record::Outcome::Rejected
            )
        });
    let mut event = NewEvent::exact(
        &format!(
            "{ticket}:SR-{:03}:round:{}",
            disposition.sr, disposition.round
        ),
        Timestamp::from_millis(disposition.stamp.at_ms)?,
        Subject::Review(ReviewRef {
            repository: repository.clone(),
            number,
            head: head.clone(),
            method: method.clone(),
            record_id: RecordId::new(format!("SR-{:03}", disposition.sr))?,
        }),
        Payload::ReviewDispositionRecorded(DispositionRecorded {
            pull_request: PullRequestRef { repository, number },
            head,
            method,
            resolved,
        }),
    )?;
    event.related.push(Subject::Change(Ticket::new(ticket)?));
    Ok(event)
}

fn pull_request(repository: &str, value: &str) -> Result<(Repository, u64), FactoryError> {
    let number = value
        .rsplit_once('#')
        .and_then(|(_, number)| number.parse::<u64>().ok())
        .ok_or_else(|| {
            FactoryError::new(FactoryErrorCode::Payload, "review pull request is invalid")
                .from_source(Source::Review)
        })?;
    Ok((Repository::new(repository.to_owned())?, number))
}
