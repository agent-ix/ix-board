// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `review merge-ready`: whether a pull request's review record allows a merge.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::Serialize;

use super::{
    Code, ReviewError,
    post::check_ticket_key,
    record::{self, LeadKind, Outcome, Records, ReviewRecord, pr_key, sr_id},
    tracker::{Diff, Tracker},
};

/// One `review merge-ready` invocation.
#[derive(Clone, Debug)]
pub struct ReadyRequest {
    /// Tracker key such as `TEAM-12`.
    pub ticket: String,
    /// `<repo>#<n>` or `<owner>/<repo>#<n>`.
    pub pr: String,
    /// The head to merge.
    pub head: String,
    /// Methods the review must have run.
    pub methods: Vec<String>,
}

/// Why a pull request is not ready to merge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Reason {
    /// No `reviewer` record names the pull request.
    NoReviewRecord,
    /// A required method has no `reviewer` record for the pull request.
    MethodNotReviewed {
        /// The method.
        method: String,
    },
    /// A record for the pull request cannot be read as a complete record.
    InvalidRecord {
        /// The comment.
        comment_id: String,
        /// What is wrong.
        detail: String,
    },
    /// Another reviewer record on the ticket carries the SR id of one of this PR's reviews.
    SrIdCollision {
        /// The shared SR id.
        sr: String,
        /// Every reviewer record carrying it.
        comment_ids: Vec<String>,
    },
    /// A dispositions record with one of this PR's SR ids binds to no single review.
    UnboundDispositions {
        /// The SR id it names.
        sr: String,
        /// The dispositions comment.
        comment_id: String,
        /// How many reviewer records it could belong to.
        candidates: usize,
    },
    /// An artifact with findings has no dispositions record.
    ArtifactWithoutDispositions {
        /// The artifact.
        sr: String,
    },
    /// A finding's latest outcome is `still-open` or missing.
    FindingOpen {
        /// The artifact.
        sr: String,
        /// The finding.
        fnd: String,
        /// The latest outcome; absent when none is recorded.
        latest: Option<Outcome>,
    },
    /// The head is not covered from the reviewed head.
    HeadNotCovered {
        /// The head of the latest review or dispositions record.
        reviewed_head: String,
        /// The head asked about.
        head: String,
        /// Lead records that could not extend coverage, and why.
        detail: Vec<String>,
    },
}

/// One review artifact of the pull request.
#[derive(Clone, Debug, Serialize)]
pub struct Artifact {
    /// SR identifier.
    pub sr: String,
    /// Review method.
    pub method: String,
    /// Head the review named.
    pub head: String,
    /// Whether the review found nothing.
    pub clean: bool,
    /// Disposition rounds recorded.
    pub rounds: Vec<u64>,
    /// The reviewer's `mergeable` in the latest round, if any.
    pub mergeable: Option<bool>,
    /// The review comment.
    pub comment_id: String,
}

/// The merge-ready answer.
#[derive(Clone, Debug, Serialize)]
pub struct Readiness {
    /// True when no reason applies.
    pub ready: bool,
    /// Ticket identifier.
    pub ticket: String,
    /// `<repo>#<n>`.
    pub pr: String,
    /// The head asked about.
    pub head: String,
    /// The head of the latest review or dispositions record.
    pub reviewed_head: Option<String>,
    /// Review artifacts of the pull request.
    pub artifacts: Vec<Artifact>,
    /// Every reason the pull request is not ready.
    pub reasons: Vec<Reason>,
}

/// Coverage from the reviewed head through passing rebase and one-line final-fix
/// records. On success, the findings closed by the final-fix records on the chain
/// that reaches `head`.
#[implements("FR-067-AC-3", "FR-067-AC-4")]
fn covers(
    reviewed: &str,
    head: &str,
    pr: &str,
    records: &Records,
    diff: &dyn Diff,
) -> Result<BTreeSet<(u64, String)>, Vec<String>> {
    // Each covered commit maps to the lead record that first reached it.
    let mut covered: BTreeMap<String, Option<usize>> =
        BTreeMap::from([(reviewed.to_owned(), None)]);
    let mut detail = BTreeSet::new();
    loop {
        let mut grew = false;
        for (index, lead) in records.lead.iter().enumerate() {
            if lead.pr != pr
                || !covered.contains_key(&lead.from)
                || covered.contains_key(&lead.head)
            {
                continue;
            }
            let step = match &lead.kind {
                LeadKind::Rebase { exit: 0 } => Ok(()),
                LeadKind::Rebase { exit } => Err(format!(
                    "rebase record {} has exit={exit}",
                    lead.stamp.comment_id
                )),
                LeadKind::FinalFix { .. } => match diff.numstat(&lead.from, &lead.head) {
                    Ok((added, deleted)) if added <= 1 && deleted <= 1 => Ok(()),
                    Ok((added, deleted)) => Err(format!(
                        "final-fix record {} adds {added} and deletes {deleted} lines",
                        lead.stamp.comment_id
                    )),
                    Err(e) => Err(format!("final-fix record {}: {e}", lead.stamp.comment_id)),
                },
            };
            match step {
                Ok(()) => {
                    covered.insert(lead.head.clone(), Some(index));
                    grew = true;
                }
                Err(e) => {
                    detail.insert(e);
                }
            }
        }
        if !grew {
            break;
        }
    }
    let mut closes = BTreeSet::new();
    let mut at = covered
        .get(head)
        .ok_or_else(|| detail.into_iter().collect::<Vec<_>>())?;
    while let Some(index) = at {
        let Some(lead) = records.lead.get(*index) else {
            break;
        };
        if let LeadKind::FinalFix { closes: named } = &lead.kind {
            closes.extend(named.iter().cloned());
        }
        at = covered.get(&lead.from).unwrap_or(&None);
    }
    Ok(closes)
}

/// Judge the pull request from the ticket's records.
#[implements(
    "FR-067-AC-1",
    "FR-067-AC-2",
    "FR-067-AC-3",
    "FR-067-AC-4",
    "FR-067-AC-7"
)]
pub(crate) fn evaluate(
    request: &ReadyRequest,
    ticket: &str,
    records: &Records,
    diff: &dyn Diff,
) -> Result<Readiness, ReviewError> {
    let pr = pr_key(&request.pr).ok_or_else(|| {
        ReviewError::new(
            Code::Invalid,
            format!("pr {} is not <repo>#<n>", request.pr),
        )
    })?;
    if !record::is_full_hash(&request.head) {
        return Err(ReviewError::new(
            Code::Invalid,
            "head must be a full lowercase 40-character commit hash",
        ));
    }
    let owner_repo = request
        .pr
        .rsplit_once('#')
        .map(|(r, _)| r)
        .filter(|r| r.contains('/'));
    let mut reasons = Vec::new();
    let reviews: Vec<&ReviewRecord> = records
        .reviews
        .iter()
        .filter(|r| r.pr == pr && owner_repo.is_none_or(|o| r.repo == o))
        .collect();
    let artifacts: BTreeSet<(String, u64)> =
        reviews.iter().map(|r| (r.repo.clone(), r.sr)).collect();
    for bad in &records.invalid {
        if bad.pr.as_deref() == Some(pr.as_str())
            || bad.artifact.as_ref().is_some_and(|a| artifacts.contains(a))
        {
            reasons.push(Reason::InvalidRecord {
                comment_id: bad.comment_id.clone(),
                detail: bad.reason.clone(),
            });
        }
    }
    if reviews.is_empty() {
        reasons.insert(0, Reason::NoReviewRecord);
    }
    for method in &request.methods {
        if !reviews.iter().any(|r| &r.method == method) {
            reasons.push(Reason::MethodNotReviewed {
                method: method.clone(),
            });
        }
    }
    for (repo, sr) in &artifacts {
        let sharing: Vec<String> = records
            .reviews
            .iter()
            .filter(|r| &r.repo == repo && r.sr == *sr)
            .map(|r| r.stamp.comment_id.clone())
            .collect();
        if sharing.len() > 1 {
            reasons.push(Reason::SrIdCollision {
                sr: sr_id(*sr),
                comment_ids: sharing,
            });
        }
    }
    for d in &records.dispositions {
        if !artifacts.contains(&(d.repo.clone(), d.sr)) && d.pr.as_deref() != Some(pr.as_str()) {
            continue;
        }
        let candidates = record::candidates(records, d);
        let ours = candidates.iter().any(|r| r.pr == pr);
        if candidates.len() != 1 && (ours || d.pr.as_deref() == Some(pr.as_str())) {
            reasons.push(Reason::UnboundDispositions {
                sr: sr_id(d.sr),
                comment_id: d.stamp.comment_id.clone(),
                candidates: candidates.len(),
            });
        }
    }
    let mut latest: Option<(i64, &str)> = None;
    let mut per_review = Vec::new();
    for review in &reviews {
        let rounds = record::bound(records, review);
        let stamps = std::iter::once((review.stamp.at_ms, review.head.as_str()))
            .chain(rounds.iter().map(|d| (d.stamp.at_ms, d.head.as_str())));
        for (at, head) in stamps {
            if latest.is_none_or(|(t, _)| at >= t) {
                latest = Some((at, head));
            }
        }
        per_review.push((*review, rounds));
    }
    let reviewed_head = latest.map(|(_, h)| h.to_owned());
    let mut closed_by_fix = BTreeSet::new();
    if let Some(reviewed) = &reviewed_head {
        match covers(reviewed, &request.head, &pr, records, diff) {
            Ok(closes) => closed_by_fix = closes,
            Err(detail) => reasons.push(Reason::HeadNotCovered {
                reviewed_head: reviewed.clone(),
                head: request.head.clone(),
                detail,
            }),
        }
    }
    let mut summary = Vec::new();
    for (review, rounds) in per_review {
        let id = sr_id(review.sr);
        if !review.data.findings.is_empty() && rounds.is_empty() {
            reasons.push(Reason::ArtifactWithoutDispositions { sr: id.clone() });
        }
        for (fnd, outcome) in record::latest_outcomes(review, &rounds, None) {
            if matches!(outcome, None | Some(Outcome::StillOpen))
                && !closed_by_fix.contains(&(review.sr, fnd.clone()))
            {
                reasons.push(Reason::FindingOpen {
                    sr: id.clone(),
                    fnd,
                    latest: outcome,
                });
            }
        }
        let mut numbers: Vec<u64> = rounds.iter().map(|d| d.round).collect();
        numbers.sort_unstable();
        let mergeable = rounds
            .iter()
            .max_by_key(|d| (d.round, d.stamp.at_ms))
            .map(|d| d.mergeable);
        summary.push(Artifact {
            sr: id,
            method: review.method.clone(),
            head: review.head.clone(),
            clean: review.data.findings.is_empty(),
            rounds: numbers,
            mergeable,
            comment_id: review.stamp.comment_id.clone(),
        });
    }
    Ok(Readiness {
        ready: reasons.is_empty(),
        ticket: ticket.to_owned(),
        pr,
        head: request.head.clone(),
        reviewed_head,
        artifacts: summary,
        reasons,
    })
}

/// Read the ticket and judge the pull request.
#[implements("FR-067-AC-5")]
pub(crate) fn merge_ready(
    request: &ReadyRequest,
    tracker: &dyn Tracker,
    diff: &dyn Diff,
) -> Result<Readiness, ReviewError> {
    check_ticket_key(&request.ticket)?;
    let ticket = tracker
        .ticket(&request.ticket)
        .map_err(|e| ReviewError::new(Code::Tracker, e))?;
    if !ticket.identifier.eq_ignore_ascii_case(&request.ticket) {
        return Err(ReviewError::new(
            Code::Invalid,
            format!(
                "the tracker resolved {} to {}",
                request.ticket, ticket.identifier
            ),
        ));
    }
    evaluate(
        request,
        &ticket.identifier,
        &record::read(&ticket.comments),
        diff,
    )
}
