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
    gap: Option<String>,
}

impl ReviewRecords {
    /// Reads and parses each planned ticket's tracker comments.
    #[implements("FR-088-AC-6", "FR-088-AC-14")]
    pub fn from_tickets(tickets: &[String], tracker: &dyn Tracker) -> Result<Self, Unreadable> {
        let mut facts = Facts::default();
        let mut gap = None;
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
                let candidates = record::candidates(&records, disposition);
                let [review] = candidates.as_slice() else {
                    if candidates.len() > 1 {
                        facts.refused.push(super::super::log::Refused {
                            line: facts.refused.len() + 1,
                            error: FactoryErrorCode::Payload,
                            message: format!(
                                "review disposition {} binds to multiple reviews",
                                disposition.stamp.comment_id
                            ),
                        });
                    }
                    continue;
                };
                match disposition_event(ticket, &records, review, disposition) {
                    Ok(event) => facts.facts.push(event),
                    Err(error) => facts.refused.push(super::super::log::Refused {
                        line: facts.refused.len() + 1,
                        error: error.code,
                        message: error.message,
                    }),
                }
            }
            for invalid in records.invalid {
                if invalid.missing_run {
                    gap.get_or_insert_with(|| {
                        format!(
                            "{ticket} review comment {}: {}",
                            invalid.comment_id, invalid.reason
                        )
                    });
                    continue;
                }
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
            gap,
        })
    }

    /// Stores a tracker setup failure for the source-health transition.
    #[must_use]
    pub fn unreadable(reason: impl Into<String>) -> Self {
        Self {
            facts: Facts::default(),
            unreadable: Some(reason.into()),
            gap: None,
        }
    }
}

impl Adapter for ReviewRecords {
    fn source(&self) -> Source {
        Source::Review
    }

    fn gap(&self) -> Option<&str> {
        self.gap.as_deref()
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
        &review.stamp.comment_id,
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
    records: &record::Records,
    review: &record::ReviewRecord,
    disposition: &record::DispositionRecord,
) -> Result<NewEvent, FactoryError> {
    let (repository, number) = pull_request(&review.repo, &review.pr)?;
    let head = CommitId::new(disposition.head.clone())?;
    let method = ReviewMethod::new(review.method.clone())?;
    let bound: Vec<_> = record::bound(records, review)
        .into_iter()
        .filter(|prior| {
            prior.round < disposition.round
                || (prior.round == disposition.round
                    && prior.stamp.at_ms <= disposition.stamp.at_ms)
        })
        .collect();
    let outcomes = record::latest_outcomes(review, &bound, None);
    let resolved = outcomes
        .values()
        .all(|outcome| !matches!(outcome, None | Some(record::Outcome::StillOpen)));
    let mut event = NewEvent::exact(
        &disposition.stamp.comment_id,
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
