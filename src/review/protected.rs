// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Provider boundary for the runtime-owned original review operation.

#[cfg(target_os = "linux")]
mod socket;

use std::{
    collections::BTreeSet,
    time::{SystemTime, UNIX_EPOCH},
};

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::{Value, json};
#[cfg(target_os = "linux")]
pub(super) use socket::serve;

use super::record::{self, Records, ReviewRecord};
use crate::{
    MarkerComment,
    fleet::github::parse_pull_request_url,
    tracker::{GraphQl, LinearTracker, ReviewCommentBinding, Tracker},
};

const SCHEMA: u8 = 1;
const MAX_BODY: usize = 32 * 1024;
const MAX_REQUEST_AGE_MS: u64 = 120_000;

#[derive(Clone, Copy, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Writer,
    Reader,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scope {
    workspace_id: String,
    issue_id: String,
    author_id: String,
    ticket: String,
    repository: String,
    pr_number: u64,
    candidate: String,
    method: String,
}

impl Scope {
    fn pr_url(&self) -> String {
        format!(
            "https://github.com/{}/pull/{}",
            self.repository, self.pr_number
        )
    }

    fn valid(&self) -> bool {
        [
            self.workspace_id.as_str(),
            &self.issue_id,
            &self.author_id,
            &self.ticket,
            &self.method,
        ]
        .into_iter()
        .all(identifier)
            && self.pr_number > 0
            && parse_pull_request_url(&self.pr_url()).is_ok()
            && record::is_full_hash(&self.candidate)
    }
}

// ix-runtime owns the full OriginalReviewOperation. These deserializers project
// the fields used at the provider boundary; native authority stays in the runtime.
#[derive(Deserialize)]
struct Operation<'a> {
    schema: u8,
    id: &'a str,
    #[serde(borrow)]
    checkpoint: Checkpoint<'a>,
    #[serde(borrow)]
    target: Target<'a>,
    expires_at_ms: u64,
}

#[derive(Deserialize)]
struct Checkpoint<'a> {
    ticket: &'a str,
    repository: &'a str,
    candidate: &'a str,
    method: &'a str,
    findings: BTreeSet<String>,
}

#[derive(Deserialize)]
struct Target<'a> {
    workspace_id: &'a str,
    issue_id: &'a str,
    author_id: &'a str,
    pr_number: u64,
    pr_url: &'a str,
    body: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Posted<'a> {
    operation_id: &'a str,
    issue_id: &'a str,
    comment_id: &'a str,
    author_id: &'a str,
    submitted_body: String,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Request<'a> {
    PostReservedReview {
        #[serde(borrow)]
        operation: Operation<'a>,
    },
    ReadReviewSnapshot {
        #[serde(borrow)]
        operation: Operation<'a>,
        #[serde(borrow)]
        posted: Posted<'a>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<'a> {
    schema: u8,
    challenge: &'a str,
    #[serde(borrow)]
    request: Request<'a>,
}

#[derive(Debug, thiserror::Error)]
pub(super) enum Refusal {
    #[error("protected review request is invalid or outside the host scope")]
    Scope,
    #[error("protected review operation expired")]
    Expired,
    #[error("exact GitHub pull request head is unavailable or changed")]
    Candidate,
    #[error("protected Linear provider evidence is unavailable or changed")]
    Linear,
    #[error("protected Linear review record is invalid or conflicts with issue history")]
    Record,
}

fn identifier(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 256
        && id.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'/' | b':')
        })
}

impl Operation<'_> {
    fn check_scope(&self, scope: &Scope) -> Result<(), Refusal> {
        let checkpoint = &self.checkpoint;
        let target = &self.target;
        if self.schema != SCHEMA
            || !identifier(self.id)
            || checkpoint.ticket != scope.ticket
            || checkpoint.repository != scope.repository
            || checkpoint.candidate != scope.candidate
            || checkpoint.method != scope.method
            || target.workspace_id != scope.workspace_id
            || target.issue_id != scope.issue_id
            || target.author_id != scope.author_id
            || target.pr_number != scope.pr_number
            || target.pr_url != scope.pr_url()
            || target.body.is_empty()
            || target.body.len() > MAX_BODY
        {
            return Err(Refusal::Scope);
        }
        self.check_expiry()
    }

    fn check_expiry(&self) -> Result<(), Refusal> {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|elapsed| u64::try_from(elapsed.as_millis()).ok())
            .ok_or(Refusal::Expired)?;
        if self.expires_at_ms <= now_ms || self.expires_at_ms - now_ms > MAX_REQUEST_AGE_MS {
            return Err(Refusal::Expired);
        }
        Ok(())
    }

    fn check_head(
        &self,
        read_head: &impl Fn(&str) -> Result<String, String>,
    ) -> Result<String, Refusal> {
        read_head(self.target.pr_url)
            .ok()
            .filter(|head| head == self.checkpoint.candidate)
            .ok_or(Refusal::Candidate)
    }

    fn review<'a>(
        &self,
        records: &'a Records,
        comment_id: &str,
    ) -> Result<&'a ReviewRecord, Refusal> {
        let review = records
            .reviews
            .iter()
            .find(|review| review.stamp.comment_id == comment_id)
            .ok_or(Refusal::Record)?;
        let pr = format!("{}#{}", self.checkpoint.repository, self.target.pr_number);
        let findings: BTreeSet<_> = review
            .data
            .findings
            .iter()
            .map(|finding| &finding.fnd)
            .collect();
        if review.repo != self.checkpoint.repository
            || Some(&review.pr) != record::pr_key(&pr).as_ref()
            || review.method != self.checkpoint.method
            || review.head != self.checkpoint.candidate
            || record::check_review(&review.data).is_err()
            || !findings.into_iter().eq(self.checkpoint.findings.iter())
        {
            return Err(Refusal::Record);
        }
        Ok(review)
    }
}

fn has_conflict(records: &Records, original: &ReviewRecord) -> bool {
    records.reviews.iter().any(|review| {
        review.stamp.comment_id != original.stamp.comment_id
            && review.repo == original.repo
            && (review.sr == original.sr
                || (review.pr == original.pr && review.method == original.method))
    }) || records.lost.iter().any(|lost| {
        lost.repo == original.repo
            && (lost.sr == original.sr
                || (lost.pr.as_ref() == Some(&original.pr)
                    && lost.method.as_ref() == Some(&original.method)))
    }) || records
        .dispositions
        .iter()
        .any(|round| round.repo == original.repo && round.sr == original.sr)
        || records.invalid.iter().any(|invalid| {
            invalid.pr.as_ref() == Some(&original.pr)
                || invalid
                    .artifact
                    .as_ref()
                    .is_some_and(|(repo, sr)| repo == &original.repo && *sr == original.sr)
        })
}

#[implements("FR-066-AC-12")]
fn post(
    operation: &Operation<'_>,
    tracker: &LinearTracker<impl GraphQl>,
    read_head: &impl Fn(&str) -> Result<String, String>,
) -> Result<Value, Refusal> {
    let target = &operation.target;
    let ticket = operation.checkpoint.ticket;
    // A synthetic stamp is sufficient to parse the approved body before posting.
    let draft_id = "protected-review-draft";
    let draft = record::read(&[MarkerComment {
        id: Some(draft_id.to_owned()),
        created_at: Some("2000-01-01T00:00:00Z".to_owned()),
        body: target.body.clone(),
    }]);
    let original = operation.review(&draft, draft_id)?;
    tracker
        .verify_review_post_target(
            target.workspace_id,
            target.issue_id,
            ticket,
            target.author_id,
        )
        .map_err(|_| Refusal::Linear)?;
    let history = tracker
        .ticket(target.issue_id)
        .map_err(|_| Refusal::Linear)?;
    if history.id != target.issue_id || history.identifier != ticket {
        return Err(Refusal::Linear);
    }
    if has_conflict(&record::read(&history.comments), original) {
        return Err(Refusal::Record);
    }
    operation.check_head(read_head)?;
    operation.check_expiry()?;
    let cache_lock = crate::flow::sources::ControllerReviewCacheLock::acquire(None)
        .map_err(|_| Refusal::Linear)?;
    cache_lock.invalidate().map_err(|_| Refusal::Linear)?;
    operation.check_head(read_head)?;
    operation.check_expiry()?;
    let comment_id = tracker
        .post_comment(target.issue_id, &target.body)
        .map_err(|_| Refusal::Linear)?;
    if !identifier(&comment_id) {
        return Err(Refusal::Linear);
    }
    Ok(json!({
        "operation_id": operation.id,
        "issue_id": target.issue_id,
        "comment_id": comment_id,
        "author_id": target.author_id,
        "submitted_body": target.body,
    }))
}

#[implements("FR-066-AC-12")]
fn read_snapshot(
    operation: &Operation<'_>,
    posted: &Posted<'_>,
    tracker: &LinearTracker<impl GraphQl>,
    read_head: &impl Fn(&str) -> Result<String, String>,
) -> Result<Value, Refusal> {
    let target = &operation.target;
    if posted.operation_id != operation.id
        || posted.issue_id != target.issue_id
        || posted.author_id != target.author_id
        || posted.submitted_body != target.body
        || !identifier(posted.comment_id)
    {
        return Err(Refusal::Scope);
    }
    let history = tracker
        .read_review_comment(&ReviewCommentBinding {
            workspace_id: target.workspace_id,
            issue_id: target.issue_id,
            ticket: operation.checkpoint.ticket,
            comment_id: posted.comment_id,
            author_id: target.author_id,
            body: &target.body,
        })
        .map_err(|_| Refusal::Linear)?;
    let records = record::read(&history.comments);
    let original = operation.review(&records, posted.comment_id)?;
    if has_conflict(&records, original) {
        return Err(Refusal::Record);
    }
    let head = operation.check_head(read_head)?;
    operation.check_expiry()?;
    Ok(json!({
        "complete": true,
        "workspace_id": target.workspace_id,
        "issue_id": target.issue_id,
        "ticket": operation.checkpoint.ticket,
        "pr_url": target.pr_url,
        "head": head,
        "method": original.method,
        "marker_repository": original.repo,
        "marker_pr_number": target.pr_number,
        "marker_head": original.head,
        "findings": original.data.findings.iter().map(|finding| &finding.fnd).collect::<BTreeSet<_>>(),
        "comments": [{
            "id": history.original.id,
            "issue_id": target.issue_id,
            "author_id": history.author_id,
            "created_at": history.original.created_at,
            "body": history.original.body,
        }],
    }))
}

#[implements("FR-066-AC-12")]
fn dispatch(
    frame: &[u8],
    mode: Mode,
    scope: &Scope,
    tracker: &LinearTracker<impl GraphQl>,
    read_head: &impl Fn(&str) -> Result<String, String>,
) -> Result<Value, Refusal> {
    let envelope: Envelope<'_> = serde_json::from_slice(frame).map_err(|_| Refusal::Scope)?;
    if envelope.schema != SCHEMA || !identifier(envelope.challenge) || !scope.valid() {
        return Err(Refusal::Scope);
    }
    let result = match (mode, envelope.request) {
        (Mode::Writer, Request::PostReservedReview { operation }) => {
            operation.check_scope(scope)?;
            post(&operation, tracker, read_head)?
        }
        (Mode::Reader, Request::ReadReviewSnapshot { operation, posted }) => {
            operation.check_scope(scope)?;
            read_snapshot(&operation, &posted, tracker, read_head)?
        }
        _ => return Err(Refusal::Scope),
    };
    Ok(json!({"schema": SCHEMA, "challenge": envelope.challenge, "result": result}))
}

#[cfg(test)]
mod tests;
