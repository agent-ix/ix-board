// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Adapter for durable `review-record/1` lines (FR-088).

use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::super::error::{FactoryError, FactoryErrorCode};
use super::super::event::{NewEvent, Payload, ReviewRecorded, ReviewVerdict};
use super::super::model::{
    CommitId, PullRequestRef, RecordId, Repository, ReviewMethod, ReviewRef, Source, Subject,
    Ticket, Timestamp,
};
use super::build::{complete_lines, parse_error};
use super::{Adapter, Facts, Unreadable};

/// Reads review records written by `review post` on this host.
pub struct ReviewRecords {
    path: PathBuf,
}

impl ReviewRecords {
    /// Reads `path` as newline separated `review-record/1` values.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    /// Default local review record feed.
    #[must_use]
    pub fn default_path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .map(|home| Path::new(&home).join(".ix/ix-board/review-records.jsonl"))
    }
}

impl Adapter for ReviewRecords {
    fn source(&self) -> Source {
        Source::Review
    }

    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let lines = complete_lines(&self.path)?;
        let mut facts = Facts::default();
        for (line_number, line) in lines {
            let result = serde_json::from_str::<ReviewRecordLine>(&line)
                .map_err(|error| {
                    parse_error(&line, error.to_string(), &REVIEW_FIELDS, Source::Review)
                })
                .and_then(ReviewRecordLine::into_event);
            match result {
                Ok(event) if since.is_none_or(|since| event.event_time >= Some(since)) => {
                    facts.facts.push(event)
                }
                Ok(_) => {}
                Err(error) => facts.refused.push(super::super::log::Refused {
                    line: line_number,
                    error: error.code,
                    message: error.message,
                }),
            }
        }
        Ok(facts)
    }
}

/// Shared wire type for a review result accepted by this adapter.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReviewRecordLine {
    format: String,
    record_id: String,
    at_ms: i64,
    repository: String,
    number: u64,
    ticket: String,
    head: String,
    method: String,
    verdict: ReviewVerdict,
    findings: u32,
}

impl ReviewRecordLine {
    #[implements("FR-088-AC-14")]
    fn into_event(self) -> Result<NewEvent, FactoryError> {
        if self.format != "review-record/1" {
            return Err(FactoryError::new(
                FactoryErrorCode::Format,
                format!("format {:?} is not review-record/1", self.format),
            )
            .from_source(Source::Review));
        }
        let at = Timestamp::from_millis(self.at_ms)?;
        let repository = Repository::new(self.repository)?;
        let head = CommitId::new(self.head)?;
        let method = ReviewMethod::new(self.method)?;
        let review = ReviewRef {
            repository: repository.clone(),
            number: self.number,
            head: head.clone(),
            method: method.clone(),
            record_id: RecordId::new(self.record_id.clone())?,
        };
        let mut event = NewEvent::exact(
            &self.record_id,
            at,
            Subject::Review(review),
            Payload::ReviewRecorded(ReviewRecorded {
                pull_request: PullRequestRef {
                    repository,
                    number: self.number,
                },
                head,
                method,
                verdict: self.verdict,
                findings: self.findings,
            }),
        )?;
        event
            .related
            .push(Subject::Change(Ticket::new(self.ticket)?));
        Ok(event)
    }
}

const REVIEW_FIELDS: [&str; 10] = [
    "format",
    "record_id",
    "at_ms",
    "repository",
    "number",
    "ticket",
    "head",
    "method",
    "verdict",
    "findings",
];

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-088-AC-14")]
    fn a_review_record_becomes_the_review_lifecycle_event() {
        let record: ReviewRecordLine = serde_json::from_value(serde_json::json!({
            "format": "review-record/1",
            "record_id": "sr-012",
            "at_ms": 50,
            "repository": "agent-ix/ix-board",
            "number": 318,
            "ticket": "SWM-1",
            "head": "head-a",
            "method": "code-review",
            "verdict": "findings",
            "findings": 2
        }))
        .unwrap();
        let event = record.into_event().unwrap();
        assert_eq!(event.id.as_str(), "review:sr-012");
        assert_eq!(event.kind().as_str(), "review_recorded");
        assert_eq!(event.event_time, Some(Timestamp::from_millis(50).unwrap()));
        assert_eq!(
            event.related,
            [Subject::Change(Ticket::new("SWM-1").unwrap())]
        );
    }

    #[test]
    #[trace("FR-089-AC-1")]
    fn a_review_record_refuses_unknown_fields() {
        let value = serde_json::json!({
            "format": "review-record/1",
            "record_id": "sr-012",
            "at_ms": 50,
            "repository": "agent-ix/ix-board",
            "number": 318,
            "ticket": "SWM-1",
            "head": "head-a",
            "method": "code-review",
            "verdict": "clean",
            "findings": 0,
            "surprise": true
        });
        assert!(serde_json::from_value::<ReviewRecordLine>(value).is_err());
    }
}
