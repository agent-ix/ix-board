// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `review post`: build, validate, deduplicate, post and verify the review records of a ticket.

use std::collections::BTreeSet;

use chrono::{DateTime, TimeDelta};
use ix_trace_rs::implements;
use serde::Serialize;

use super::{
    Code, ReviewError,
    record::{
        self, DispositionData, MarkerKind, Outcome, Provenance, ReviewData, check_dispositions,
        check_review, data_block, latest_outcomes, marker, pr_key, sr_id,
    },
    sr_file::{self, SrFile, is_placeholder},
};
use crate::MarkerComment;
use crate::tracker::{CallFailure, LabelChange, Ticket, Tracker};

/// One `review post` invocation.
#[derive(Clone, Debug)]
pub struct PostRequest {
    /// Tracker key such as `TEAM-12`.
    pub ticket: String,
    /// `<repo>#<n>` or `<owner>/<repo>#<n>`.
    pub pr: String,
    /// The review method.
    pub method: String,
    /// The full commit hash reviewed or checked.
    pub head: String,
    /// Primary language reviewed; required for a review.
    pub lang: Option<String>,
    /// Shared marker fields.
    pub provenance: Provenance,
    /// The first SR number of the brief's range.
    pub first_id: Option<u64>,
    /// The disposition round; absent for a review.
    pub round: Option<u64>,
    /// Whole-PR mergeability after a disposition round.
    pub mergeable: Option<bool>,
}

/// The kind of record posted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A `reviewer` record.
    Reviewer,
    /// A `reviewer-dispositions` record.
    ReviewerDispositions,
}

/// What happened after the comment was posted and read back.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PostOutcome {
    /// Posted, verified, SR id unique, SR file id written. Exit 0.
    Posted,
    /// Posted, but an earlier reviewer record owns the SR id, so readers ignore this one. Exit 6.
    SrIdCollision,
    /// Posted and verified, but the allocated id could not be written to the SR file. Exit 7.
    SrFileNotUpdated,
}

impl PostOutcome {
    /// The process exit status.
    pub fn exit(self) -> u8 {
        match self {
            Self::Posted => 0,
            Self::SrIdCollision => 6,
            Self::SrFileNotUpdated => 7,
        }
    }
}

/// The result of a post that reached the tracker.
#[derive(Clone, Debug, Serialize)]
pub struct Posted {
    /// The outcome; anything but `posted` exits non-zero.
    pub outcome: PostOutcome,
    /// The ticket identifier.
    pub ticket: String,
    /// The record kind.
    pub kind: Kind,
    /// The artifact's SR identifier.
    pub sr_id: String,
    /// The disposition round.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round: Option<u64>,
    /// The tracker comment id.
    pub comment_id: String,
    /// `<repo>#<n>`.
    pub pr: String,
    /// The head named in the marker.
    pub head: String,
    /// Whether `has-review` was already present.
    pub label: LabelChange,
    /// Always `passed`; a failed read-back is an error.
    pub read_back: &'static str,
    /// Whether the SR file's frontmatter id was set to the allocated id.
    pub sr_file_id_updated: bool,
    /// Why the SR file id could not be written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sr_file_error: Option<String>,
    /// The earlier record that owns this record's SR id, when this record lost it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collision: Option<Collision>,
    /// The SR file text to write back when its id changed.
    #[serde(skip)]
    pub sr_file_text: Option<String>,
}

/// A comment ready to post.
#[derive(Clone, Debug)]
pub(crate) struct Plan {
    pub kind: Kind,
    pub sr_id: String,
    pub body: String,
    pub sr_file_text: Option<String>,
}

fn refuse(code: Code, message: impl Into<String>) -> ReviewError {
    ReviewError::new(code, message)
}

fn invalid(message: impl Into<String>) -> ReviewError {
    refuse(Code::Invalid, message)
}

/// Refuse a GitHub target or anything but a tracker key `TEAM-n`.
#[implements("FR-066-AC-6", "FR-067-AC-5")]
pub(crate) fn check_ticket_key(key: &str) -> Result<(), ReviewError> {
    let lower = key.to_ascii_lowercase();
    if lower.contains("github") || key.contains('/') || key.contains('#') {
        return Err(refuse(
            Code::GithubTarget,
            "review records go to the tracker ticket only; a GitHub target is refused",
        ));
    }
    let valid = key.split_once('-').is_some_and(|(team, n)| {
        team.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && team.chars().all(|c| c.is_ascii_alphanumeric())
            && !n.is_empty()
            && n.bytes().all(|b| b.is_ascii_digit())
    });
    if valid {
        Ok(())
    } else {
        Err(invalid(format!("ticket {key} is not a tracker key TEAM-n")))
    }
}

/// `name#n` for the request's pull request, checked against `--repo`.
#[implements("FR-066-AC-3")]
fn request_pr(request: &PostRequest) -> Result<(String, u64), ReviewError> {
    let key = pr_key(&request.pr)
        .ok_or_else(|| invalid(format!("pr {} is not <repo>#<n>", request.pr)))?;
    let (name, number) = key
        .split_once('#')
        .and_then(|(n, d)| Some((n, d.parse::<u64>().ok()?)))
        .ok_or_else(|| invalid("pr number"))?;
    let repo = &request.provenance.repo;
    let repo_name = repo
        .split_once('/')
        .map(|(_, n)| n)
        .filter(|n| !n.is_empty())
        .ok_or_else(|| invalid(format!("repo {repo} is not <owner>/<name>")))?;
    let given_owner = request
        .pr
        .rsplit_once('#')
        .map(|(r, _)| r)
        .filter(|r| r.contains('/'));
    if repo_name != name || given_owner.is_some_and(|r| r != repo) {
        return Err(invalid(format!(
            "pr {} does not belong to repo {repo}",
            request.pr
        )));
    }
    Ok((key, number))
}

/// Prose may not carry anything the tracker or the record readers treat as structure.
#[implements("FR-066-AC-3")]
pub(crate) fn check_prose(text: &str, what: &str) -> Result<(), ReviewError> {
    for line in text.lines() {
        let t = line.trim();
        let fence = t.trim_start_matches('`');
        if (t.len() >= 3 && t.chars().all(|c| c == '-'))
            || t.starts_with("+++")
            || t.starts_with("<!--")
            || (t.len() - fence.len() >= 3 && matches!(fence.trim(), "yaml" | "yml"))
        {
            return Err(invalid(format!(
                "{what} has a line the record format reserves: {t}"
            )));
        }
    }
    Ok(())
}

fn cell(text: &str) -> String {
    text.replace('\n', " ").replace('|', "\\|")
}

fn heading(sr: &str, number: u64, pass: bool) -> String {
    format!(
        "**{sr} · #{number} · {}**",
        if pass { "PASS" } else { "FAIL" }
    )
}

fn findings_table(rows: &[(String, &str, &str, String)]) -> String {
    let mut table =
        String::from("| FND | Severity | Check | Summary |\n| --- | --- | --- | --- |\n");
    for (fnd, severity, check, summary) in rows {
        table.push_str(&format!(
            "| {fnd} | {severity} | {check} | {} |\n",
            cell(summary)
        ));
    }
    table
}

/// Table rows must name exactly the data block's findings, with the same severity.
#[implements("FR-066-AC-1", "FR-066-AC-5")]
fn match_table(
    rows: &[sr_file::Row],
    findings: &[record::Finding],
    heading: &str,
) -> Result<Vec<(String, &'static str, &'static str, String)>, ReviewError> {
    let real: Vec<_> = rows.iter().filter(|r| !is_placeholder(r)).collect();
    if !findings.is_empty() && real.len() != rows.len() {
        return Err(invalid(format!(
            "## {heading} has a placeholder row next to real findings"
        )));
    }
    let table: BTreeSet<&str> = real.iter().map(|r| r.fnd.as_str()).collect();
    let data: BTreeSet<&str> = findings.iter().map(|f| f.fnd.as_str()).collect();
    if table != data || real.len() != findings.len() {
        return Err(invalid(format!(
            "## {heading} lists {table:?} but the data block lists {data:?}"
        )));
    }
    findings
        .iter()
        .map(|f| {
            let row = real
                .iter()
                .find(|r| r.fnd == f.fnd)
                .ok_or_else(|| invalid(format!("{} missing from ## {heading}", f.fnd)))?;
            if !row.severity.eq_ignore_ascii_case(f.severity.as_str()) {
                return Err(invalid(format!(
                    "{} is {} in ## {heading} but {} in the data block",
                    f.fnd,
                    row.severity,
                    f.severity.as_str()
                )));
            }
            if row.summary.trim().is_empty() {
                return Err(invalid(format!("{} has no summary in ## {heading}", f.fnd)));
            }
            Ok((
                f.fnd.clone(),
                f.severity.as_str(),
                f.check.as_str(),
                row.summary.clone(),
            ))
        })
        .collect()
}

/// Build the comment for a review or a disposition round from the ticket's records.
#[implements(
    "FR-066-AC-1",
    "FR-066-AC-2",
    "FR-066-AC-3",
    "FR-066-AC-4",
    "FR-066-AC-5"
)]
pub(crate) fn plan(
    request: &PostRequest,
    sr: &SrFile,
    comments: &[MarkerComment],
) -> Result<Plan, ReviewError> {
    let (pr, number) = request_pr(request)?;
    let records = record::read(comments);
    let repo = &request.provenance.repo;
    let reviewed: Vec<_> = records
        .reviews
        .iter()
        .filter(|r| r.pr == pr && r.method == request.method && &r.repo == repo)
        .collect();
    let Some(round) = request.round else {
        if let Some(existing) = reviewed.first() {
            let id = sr_id(existing.sr);
            let mut error = if existing.head == request.head {
                refuse(
                    Code::Duplicate,
                    format!(
                        "{id} already records {} for {pr} at this head",
                        request.method
                    ),
                )
            } else {
                refuse(
                    Code::AlreadyReviewed,
                    format!(
                        "{id} already records {} for {pr} at {}; record later heads with a disposition round",
                        request.method, existing.head
                    ),
                )
            };
            error.sr_id = Some(id);
            error.comment_id = Some(existing.stamp.comment_id.clone());
            return Err(error);
        }
        let lang = request
            .lang
            .as_deref()
            .ok_or_else(|| invalid("a review needs --lang"))?;
        let next = records.max_sr.map_or(1, |n| n + 1);
        let id = sr_id(next.max(request.first_id.unwrap_or(1)));
        let section = sr.section(sr_file::REVIEW_DATA).ok_or_else(|| {
            invalid(format!(
                "SR file has no ## {} section",
                sr_file::REVIEW_DATA
            ))
        })?;
        let data: ReviewData = data_block(section).map_err(invalid)?;
        check_review(&data).map_err(invalid)?;
        let rows = match_table(
            &sr.table("Findings").map_err(invalid)?,
            &data.findings,
            "Findings",
        )?;
        let mut body = marker(
            &request.provenance,
            &id,
            &request.head,
            &MarkerKind::Review {
                method: &request.method,
                lang,
                pr: &pr,
            },
        )
        .map_err(invalid)?;
        body.push_str("\n\n");
        body.push_str(&heading(&id, number, data.clean));
        body.push_str("\n\n");
        if let Some(summary) = sr.section("Summary") {
            check_prose(summary, "## Summary")?;
            body.push_str(summary);
            body.push_str("\n\n");
        }
        if !rows.is_empty() {
            body.push_str(&findings_table(&rows));
            body.push('\n');
        }
        if let Some(notes) = sr.section("Notes") {
            check_prose(notes, "## Notes")?;
            let line = notes.split_whitespace().collect::<Vec<_>>().join(" ");
            body.push_str(&format!("Notes: {line}\n\n"));
        }
        body.push_str(&record::data_section(&data).map_err(invalid)?);
        return Ok(Plan {
            kind: Kind::Reviewer,
            sr_file_text: (sr.id != id).then(|| sr.with_id(&id)),
            sr_id: id,
            body,
        });
    };
    let review = match reviewed.as_slice() {
        [] => {
            return Err(refuse(
                Code::NoReview,
                format!(
                    "the ticket has no reviewer record for {} on {pr}",
                    request.method
                ),
            ));
        }
        [one] => *one,
        _ => {
            return Err(invalid(format!(
                "the ticket has more than one reviewer record for {} on {pr}",
                request.method
            )));
        }
    };
    let id = sr_id(review.sr);
    if sr.id != id {
        return Err(invalid(format!(
            "SR file id {} is not the ticket's {id} for {} on {pr}",
            sr.id, request.method
        )));
    }
    let earlier = record::bound(&records, review);
    if let Some(existing) = earlier.iter().find(|d| d.round == round) {
        let mut error = refuse(
            Code::Duplicate,
            format!("{id} already has a disposition record for round {round}"),
        );
        error.sr_id = Some(id);
        error.comment_id = Some(existing.stamp.comment_id.clone());
        return Err(error);
    }
    if let Some(latest) = earlier.iter().map(|d| d.round).max()
        && latest >= round
    {
        return Err(refuse(
            Code::Round,
            format!("round {round} is not above {id}'s latest round {latest}"),
        ));
    }
    let mergeable = request
        .mergeable
        .ok_or_else(|| invalid("a disposition round needs --mergeable yes|no"))?;
    let heading_text = sr_file::dispositions_heading(round);
    let section = sr
        .section(&heading_text)
        .ok_or_else(|| invalid(format!("SR file has no ## {heading_text} section")))?;
    let data: DispositionData = data_block(section).map_err(invalid)?;
    check_dispositions(&data).map_err(invalid)?;
    let before = latest_outcomes(review, &earlier, None);
    let open: BTreeSet<&str> = before
        .iter()
        .filter(|(_, o)| matches!(o, None | Some(Outcome::StillOpen)))
        .map(|(f, _)| f.as_str())
        .collect();
    let rows: BTreeSet<&str> = data.dispositions.iter().map(|d| d.fnd.as_str()).collect();
    if rows != open {
        return Err(invalid(format!(
            "round {round} must dispose exactly the open findings {open:?}, not {rows:?}"
        )));
    }
    if let Some(f) = data
        .new_findings
        .iter()
        .find(|f| before.contains_key(&f.fnd))
    {
        return Err(invalid(format!(
            "new finding {} reuses an id of {id}",
            f.fnd
        )));
    }
    let new_rows = if data.new_findings.is_empty() {
        Vec::new()
    } else {
        let table = sr_file::new_findings_heading(round);
        match_table(
            &sr.table(&table).map_err(invalid)?,
            &data.new_findings,
            &table,
        )?
    };
    let still_open = data
        .dispositions
        .iter()
        .any(|d| d.outcome == Outcome::StillOpen);
    if mergeable && (still_open || !data.new_findings.is_empty()) {
        return Err(invalid(
            "--mergeable yes is refused while this round leaves a finding still-open or adds one",
        ));
    }
    let mut body = marker(
        &request.provenance,
        &id,
        &request.head,
        &MarkerKind::Dispositions {
            pr: &pr,
            round,
            mergeable,
        },
    )
    .map_err(invalid)?;
    body.push_str("\n\n");
    body.push_str(&heading(&id, number, mergeable));
    body.push_str("\n\n");
    if !data.dispositions.is_empty() {
        body.push_str("| FND | Outcome | Reason |\n| --- | --- | --- |\n");
        for d in &data.dispositions {
            body.push_str(&format!(
                "| {} | {} | {} |\n",
                d.fnd,
                d.outcome.as_str(),
                cell(d.reason.as_deref().unwrap_or("-"))
            ));
        }
        body.push('\n');
    }
    if !new_rows.is_empty() {
        body.push_str(&findings_table(&new_rows));
        body.push('\n');
    }
    body.push_str(&record::data_section(&data).map_err(invalid)?);
    Ok(Plan {
        kind: Kind::ReviewerDispositions,
        sr_id: id,
        body,
        sr_file_text: None,
    })
}

/// The tracker's copy must be the body as sent and read back as one complete record.
#[implements("FR-066-AC-3", "FR-066-AC-7")]
pub(crate) fn verify(comment_id: &str, sent: &str, returned: &str) -> Result<(), String> {
    if returned.trim_end() != sent.trim_end() {
        return Err("the tracker returned a different body".into());
    }
    let read = record::read(&[MarkerComment {
        id: Some(comment_id.to_owned()),
        created_at: Some("1970-01-01T00:00:00Z".into()),
        body: returned.to_owned(),
    }]);
    if let Some(bad) = read.invalid.first() {
        return Err(bad.reason.clone());
    }
    if read.reviews.len() + read.dispositions.len() != 1 {
        return Err("the comment is not exactly one review record".into());
    }
    Ok(())
}

/// After posting, the posted reviewer record is a collision loser when an
/// earlier reviewer record on the ticket carries the same repository and SR id.
/// Readers ignore a loser; its poster runs `review post` again, which allocates
/// the next free id.
#[implements("FR-066-AC-9")]
pub(crate) fn collision(comment_id: &str, comments: &[MarkerComment]) -> Option<Collision> {
    let records = record::read(comments);
    let winner = records.losers.get(comment_id)?;
    Some(Collision {
        winner_comment_id: winner.clone(),
        loser_comment_id: comment_id.to_owned(),
    })
}

/// An earlier reviewer record owns the SR id this record was posted with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Collision {
    /// The earlier record that owns the SR id.
    pub winner_comment_id: String,
    /// This record, which every reader ignores.
    pub loser_comment_id: String,
}

/// How far before the newest record of the first read the last one asks for changes. It covers
/// records the tracker lists late.
const OVERLAP: TimeDelta = TimeDelta::minutes(10);

/// The records of one call, in the order given.
pub(crate) struct Batch {
    /// The ticket's native id.
    pub issue_id: String,
    /// What became of each record.
    pub results: Vec<Result<Posted, ReviewError>>,
    /// The comments posted and verified, as the tracker returned them.
    pub comments: Vec<MarkerComment>,
}

/// What became of one planned record when it was sent.
enum Sent {
    /// Refused, or not sent; nothing is on the ticket.
    Not(ReviewError),
    /// The tracker gave the comment this id.
    Created(Plan, String),
    /// The tracker gave no id. The comment may be on the ticket all the same.
    Unconfirmed(Plan, CallFailure),
}

/// Plans every record against one read of the ticket, so that a record that breaks a rule stops
/// the call before anything is posted. Each review takes an SR id above those before it. A record
/// the ticket already holds keeps its refusal and does not stop the others: a call that was cut
/// short is completed by giving it again.
#[implements("FR-066-AC-2", "FR-066-AC-4", "FR-066-AC-16")]
fn plan_all(
    records: &[(&PostRequest, &SrFile)],
    comments: &[MarkerComment],
) -> Result<Vec<Result<Plan, ReviewError>>, ReviewError> {
    let mut methods = BTreeSet::new();
    let mut next = None;
    let mut planned = Vec::new();
    for (request, sr) in records {
        let method = &request.method;
        if !methods.insert(method) {
            return Err(invalid(format!("method {method} is given twice")));
        }
        let request = PostRequest {
            first_id: request.first_id.max(next),
            ..(*request).clone()
        };
        match plan(&request, sr, comments) {
            Ok(plan) => {
                next = record::sr_number(&plan.sr_id).map(|id| id.saturating_add(1));
                planned.push(Ok(plan));
            }
            Err(error) if error.code == Code::Duplicate => planned.push(Err(error)),
            Err(mut error) => {
                if records.len() > 1 {
                    error.message = format!("{method}: {}", error.message);
                }
                return Err(error);
            }
        }
    }
    Ok(planned)
}

/// Sends each planned record once, and none after one that failed: what stopped it would stop
/// the next one too.
#[implements("FR-066-AC-16", "FR-066-AC-17")]
fn send_all(
    planned: Vec<Result<Plan, ReviewError>>,
    issue_id: &str,
    tracker: &dyn Tracker,
) -> Vec<Sent> {
    let mut stopped = false;
    planned
        .into_iter()
        .map(|plan| match plan {
            Err(refusal) => Sent::Not(refusal),
            Ok(_) if stopped => Sent::Not(refuse(
                Code::Tracker,
                "not posted: an earlier record of this call failed",
            )),
            Ok(plan) => match tracker.try_post_comment(issue_id, &plan.body) {
                Ok(id) => Sent::Created(plan, id),
                Err(failure) => {
                    stopped = true;
                    match failure {
                        CallFailure::Held(message) => Sent::Not(refuse(
                            Code::Tracker,
                            format!("not posted: a request limit held it back ({message})"),
                        )),
                        failure => Sent::Unconfirmed(plan, failure),
                    }
                }
            },
        })
        .collect()
}

/// The comment of a record that was sent: its id, its body as the tracker returns it, and its
/// creation time where `changes` lists it.
#[implements("FR-066-AC-7", "FR-066-AC-17")]
fn find_sent(
    plan: &Plan,
    sent: Result<&str, &CallFailure>,
    changes: &Result<Vec<MarkerComment>, String>,
    tracker: &dyn Tracker,
) -> Result<MarkerComment, ReviewError> {
    let listed = changes.as_deref().unwrap_or_default();
    let error = |code, message| {
        let mut error = refuse(code, message);
        error.sr_id = Some(plan.sr_id.clone());
        error
    };
    match sent {
        Ok(id) => {
            if let Some(found) = listed.iter().find(|c| c.id.as_deref() == Some(id)) {
                return Ok(found.clone());
            }
            let read_back = match changes {
                // The list was made before the tracker knew the comment.
                Ok(_) => tracker.comment_body(id),
                Err(failure) => Err(failure.clone()),
            };
            read_back
                .map(|body| MarkerComment {
                    id: Some(id.to_owned()),
                    created_at: None,
                    body,
                })
                .map_err(|message| {
                    let mut error = error(Code::ReadBack, message);
                    error.comment_id = Some(id.to_owned());
                    error
                })
        }
        // The body names the SR id and the run, so no other comment has it.
        Err(failure) => listed
            .iter()
            .find(|c| c.id.is_some() && c.body.trim_end() == plan.body.trim_end())
            .cloned()
            .ok_or_else(|| match (failure, changes) {
                (CallFailure::Refused(message), Ok(_)) => error(Code::Tracker, message.clone()),
                (failure, _) => error(
                    Code::WriteUnknown,
                    format!(
                        "the tracker did not confirm the comment, which may still appear on the \
                         ticket ({}); it was not sent again: check the ticket, then run \
                         the same command, which refuses a record the ticket holds",
                        failure.clone().into_message()
                    ),
                ),
            }),
    }
}

/// Post the records of one ticket: read its review history once, refuse, plan, post each, then
/// verify them all and that their SR ids are unique with one more read, and label the ticket.
#[implements(
    "FR-066-AC-4",
    "FR-066-AC-6",
    "FR-066-AC-7",
    "FR-066-AC-9",
    "FR-066-AC-14",
    "FR-066-AC-15",
    "FR-066-AC-16"
)]
pub(crate) fn post_all(
    records: &[(&PostRequest, &SrFile)],
    tracker: &dyn Tracker,
) -> Result<Batch, ReviewError> {
    let Some((first, _)) = records.first() else {
        return Err(invalid("no record to post"));
    };
    check_ticket_key(&first.ticket)?;
    if records.iter().any(|(r, _)| r.ticket != first.ticket) {
        return Err(invalid("the records of one call go to one ticket"));
    }
    let ticket: Ticket = tracker
        .review_ticket(&first.ticket)
        .map_err(|e| refuse(Code::Tracker, e))?;
    if !ticket.identifier.eq_ignore_ascii_case(&first.ticket) {
        return Err(invalid(format!(
            "the tracker resolved {} to {}",
            first.ticket, ticket.identifier
        )));
    }
    let sent = send_all(plan_all(records, &ticket.comments)?, &ticket.id, tracker);
    let mut batch = Batch {
        issue_id: ticket.id.clone(),
        results: Vec::new(),
        comments: Vec::new(),
    };
    let changes = if sent.iter().all(|sent| matches!(sent, Sent::Not(_))) {
        Ok(Vec::new())
    } else {
        // The tracker's own times decide, never this host's clock. A record that takes one of
        // the new SR ids is a change: the first read had none that carries them.
        let since = ticket
            .comments
            .iter()
            .filter_map(|c| DateTime::parse_from_rfc3339(c.created_at.as_deref()?).ok())
            .max()
            .map(|newest| newest.to_utc() - OVERLAP);
        tracker.review_changes(&ticket.id, since)
    };
    let mut label = None;
    for ((request, _), sent) in records.iter().zip(sent) {
        let (plan, found) = match sent {
            Sent::Not(refusal) => {
                batch.results.push(Err(refusal));
                continue;
            }
            Sent::Created(plan, id) => {
                let found = find_sent(&plan, Ok(&id), &changes, tracker);
                (plan, found)
            }
            Sent::Unconfirmed(plan, failure) => {
                let found = find_sent(&plan, Err(&failure), &changes, tracker);
                (plan, found)
            }
        };
        let on_ticket = match &found {
            Ok(_) => true,
            Err(error) => error.comment_id.is_some(),
        };
        if on_ticket && label.is_none() {
            label = Some(tracker.ensure_label(&ticket, record::LABEL));
        }
        let result = found.and_then(|comment| {
            let changes = changes.as_deref().unwrap_or_default();
            settle(request, plan, &ticket, &comment, changes, label.as_ref())
                .inspect(|_| batch.comments.push(comment))
        });
        batch.results.push(result);
    }
    Ok(batch)
}

/// The result of a record whose comment is on the ticket.
#[implements("FR-066-AC-7", "FR-066-AC-9")]
fn settle(
    request: &PostRequest,
    plan: Plan,
    ticket: &Ticket,
    comment: &MarkerComment,
    changes: &[MarkerComment],
    label: Option<&Result<LabelChange, String>>,
) -> Result<Posted, ReviewError> {
    let comment_id = comment.id.clone().unwrap_or_default();
    let with_comment = |code: Code, message: String| {
        let mut error = refuse(code, message);
        error.comment_id = Some(comment_id.clone());
        error.sr_id = Some(plan.sr_id.clone());
        error
    };
    verify(&comment_id, &plan.body, &comment.body).map_err(|e| with_comment(Code::ReadBack, e))?;
    let label = match label {
        Some(Ok(change)) => *change,
        Some(Err(error)) => return Err(with_comment(Code::Tracker, error.clone())),
        None => return Err(with_comment(Code::Tracker, "the label was not set".into())),
    };
    let found = match plan.kind {
        Kind::Reviewer if comment.created_at.is_some() => collision(&comment_id, changes),
        // Not listed yet, so every record that is listed with this SR id came before it.
        Kind::Reviewer => {
            let mut all = changes.to_vec();
            all.push(MarkerComment {
                created_at: Some("9999-12-31T23:59:59Z".into()),
                ..comment.clone()
            });
            collision(&comment_id, &all)
        }
        Kind::ReviewerDispositions => None,
    };
    let lost = found.is_some();
    Ok(Posted {
        outcome: if lost {
            PostOutcome::SrIdCollision
        } else {
            PostOutcome::Posted
        },
        collision: found,
        ticket: ticket.identifier.clone(),
        kind: plan.kind,
        sr_id: plan.sr_id,
        round: request.round,
        comment_id,
        pr: pr_key(&request.pr).unwrap_or_default(),
        head: request.head.clone(),
        label,
        read_back: "passed",
        sr_file_id_updated: false,
        sr_file_error: None,
        // A loser keeps the SR file's old id; the re-post sets the new one.
        sr_file_text: plan.sr_file_text.filter(|_| !lost),
    })
}

/// Write the allocated id into the SR file, recording a failure as its own outcome.
#[implements("FR-066-AC-2", "FR-066-AC-10")]
pub(crate) fn write_sr_file(posted: &mut Posted, write: impl FnOnce(&str) -> Result<(), String>) {
    let Some(text) = posted.sr_file_text.take() else {
        return;
    };
    match write(&text) {
        Ok(()) => posted.sr_file_id_updated = true,
        Err(e) => {
            posted.sr_file_error = Some(e);
            if posted.outcome == PostOutcome::Posted {
                posted.outcome = PostOutcome::SrFileNotUpdated;
            }
        }
    }
}
