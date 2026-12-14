// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `review post`: build, validate, deduplicate, post and verify one review record.

use std::collections::BTreeSet;

use ix_trace_rs::implements;
use serde::Serialize;

use super::{
    Code, ReviewError,
    record::{
        self, DispositionData, MarkerKind, Outcome, Provenance, ReviewData, check_dispositions,
        check_review, data_block, latest_outcomes, marker, pr_key, sr_id,
    },
    sr_file::{self, SrFile, is_placeholder},
    tracker::{LabelChange, Ticket, Tracker},
};
use crate::MarkerComment;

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
    /// Comment id of this method's colliding reviewer record that this review replaces.
    pub supersedes: Option<String>,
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
    /// Posted, but another reviewer record carries the same SR id. Exit 6.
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
    /// Another reviewer record with the same SR id, when one was found.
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
    let supersedes = request.supersedes.as_deref();
    if let Some(target) = supersedes {
        if request.round.is_some() {
            return Err(invalid(
                "--supersedes applies to a review, not a disposition round",
            ));
        }
        if !records.reviews.iter().any(|r| {
            r.stamp.comment_id == target
                && r.pr == pr
                && r.method == request.method
                && &r.repo == repo
                && !record::same_id(&records, r).is_empty()
        }) {
            return Err(invalid(format!(
                "--supersedes {target} names no colliding reviewer record for {} on {pr}",
                request.method
            )));
        }
    }
    let reviewed: Vec<_> = records
        .reviews
        .iter()
        .filter(|r| {
            r.pr == pr
                && r.method == request.method
                && &r.repo == repo
                && Some(r.stamp.comment_id.as_str()) != supersedes
        })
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
                supersedes,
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
    if let Some(other) = record::same_id(&records, review).first() {
        let mut error = invalid(format!(
            "{id} is also carried by reviewer record {}; resolve the collision with --supersedes first",
            other.stamp.comment_id
        ));
        error.sr_id = Some(id);
        error.comment_id = Some(review.stamp.comment_id.clone());
        error.other_comment_id = Some(other.stamp.comment_id.clone());
        return Err(error);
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

/// After posting, another reviewer record carrying the same repository and SR id
/// is a collision. The later record (by creation time, then comment id) is the
/// one to supersede: its poster re-posts with `--supersedes <its comment id>`.
#[implements("FR-066-AC-9")]
pub(crate) fn collision(comment_id: &str, comments: &[MarkerComment]) -> Option<Collision> {
    let records = record::read(comments);
    let ours = records
        .reviews
        .iter()
        .find(|r| r.stamp.comment_id == comment_id)?;
    let others = record::same_id(&records, ours);
    let other = others.first()?;
    let loser = std::iter::once(ours)
        .chain(others.iter().copied())
        .max_by(|a, b| {
            (a.stamp.at_ms, &a.stamp.comment_id).cmp(&(b.stamp.at_ms, &b.stamp.comment_id))
        })?;
    Some(Collision {
        other_comment_id: other.stamp.comment_id.clone(),
        supersede_comment_id: loser.stamp.comment_id.clone(),
        repost: loser.stamp.comment_id == comment_id,
    })
}

/// Another reviewer record took the same SR id.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Collision {
    /// A colliding record's comment id.
    pub other_comment_id: String,
    /// The later record, the one to re-post with `--supersedes`.
    pub supersede_comment_id: String,
    /// True when the record to re-post is this one.
    pub repost: bool,
}

/// Post one record: refuse, plan, post, label, read back, check the SR id is unique.
#[implements("FR-066-AC-4", "FR-066-AC-6", "FR-066-AC-7")]
pub(crate) fn post(
    request: &PostRequest,
    sr: &SrFile,
    tracker: &dyn Tracker,
) -> Result<Posted, ReviewError> {
    check_ticket_key(&request.ticket)?;
    let ticket: Ticket = tracker
        .ticket(&request.ticket)
        .map_err(|e| refuse(Code::Tracker, e))?;
    if !ticket.identifier.eq_ignore_ascii_case(&request.ticket) {
        return Err(invalid(format!(
            "the tracker resolved {} to {}",
            request.ticket, ticket.identifier
        )));
    }
    let plan = plan(request, sr, &ticket.comments)?;
    let comment_id = tracker
        .post_comment(&ticket.id, &plan.body)
        .map_err(|e| refuse(Code::Tracker, e))?;
    let with_comment = |code: Code, message: String| {
        let mut error = refuse(code, message);
        error.comment_id = Some(comment_id.clone());
        error.sr_id = Some(plan.sr_id.clone());
        error
    };
    let label = tracker
        .ensure_label(&ticket, record::LABEL)
        .map_err(|e| with_comment(Code::Tracker, e))?;
    let returned = tracker
        .comment_body(&comment_id)
        .map_err(|e| with_comment(Code::ReadBack, e))?;
    verify(&comment_id, &plan.body, &returned).map_err(|e| with_comment(Code::ReadBack, e))?;
    let found = if plan.kind == Kind::Reviewer {
        let after = tracker
            .ticket(&request.ticket)
            .map_err(|e| with_comment(Code::Tracker, e))?;
        collision(&comment_id, &after.comments)
    } else {
        None
    };
    let repost = found.as_ref().is_some_and(|c| c.repost);
    Ok(Posted {
        outcome: if found.is_some() {
            PostOutcome::SrIdCollision
        } else {
            PostOutcome::Posted
        },
        collision: found,
        ticket: ticket.identifier,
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
        // A record that must be re-posted keeps the SR file's old id; the re-post sets it.
        sr_file_text: plan.sr_file_text.filter(|_| !repost),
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
