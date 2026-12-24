// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `review merge-ready`: whether a pull request's review record allows a merge.

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

use ix_trace_rs::implements;
use serde::Serialize;

use super::{
    Code, ReviewError,
    diff::Diff,
    post::check_ticket_key,
    profile,
    record::{self, LeadKind, Outcome, Records, ReviewRecord, pr_key, sr_id},
};
use crate::fleet::github::MarkdownFile;
use crate::flow::pack::{Pack, RiskLevel};
use crate::program_registry::RecordedRisk;
use crate::tracker::Tracker;

/// Where a required method comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequiredBy {
    /// The rule pack's `required_reviews`.
    Pack,
    /// An assurance profile of the repository.
    AssuranceProfile,
    /// The risk level a program's plan records for the change.
    RiskLevel,
    /// A `--method` flag.
    Flag,
}

/// The risk level that sized the review, and the plan that records it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AppliedRisk {
    /// The level, as the pack's risk record declares it.
    pub level: String,
    /// The change whose radius records it.
    pub ticket: String,
    /// The program whose plan holds that change.
    pub program: String,
}

/// The highest of the levels `risks` records, by the rank the pack's risk record gives; none when
/// `risks` is empty.
///
/// # Errors
///
/// A recorded level is not one the pack declares, so what it requires cannot be told.
#[implements("FR-081-AC-6")]
pub(crate) fn highest<'p>(
    pack: &'p Pack,
    risks: &[RecordedRisk],
) -> Result<Option<(&'p RiskLevel, AppliedRisk)>, String> {
    let mut best: Option<(usize, &'p RiskLevel, &RecordedRisk)> = None;
    for risk in risks {
        let (rank, level) = pack.risk_level(&risk.level).ok_or_else(|| {
            format!(
                "program {} records {} at risk level {}, which the pack's risk record does not \
                 declare",
                risk.program, risk.ticket, risk.level
            )
        })?;
        if best.is_none_or(|(top, _, _)| rank > top) {
            best = Some((rank, level, risk));
        }
    }
    Ok(best.map(|(_, level, risk)| {
        (
            level,
            AppliedRisk {
                level: level.name.clone(),
                ticket: risk.ticket.clone(),
                program: risk.program.clone(),
            },
        )
    }))
}

/// A method the review must have run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Required {
    /// The method, as review records name it.
    pub method: String,
    /// What requires it.
    pub from: RequiredBy,
}

/// Whether the required methods are declared or only what the caller named.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequiredFrom {
    /// A rule pack was read.
    Pack,
    /// No pack was named.
    #[default]
    Flags,
}

/// The methods a review must have run, and what they were read from.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Requirements {
    /// Whether a rule pack was read.
    #[serde(rename = "required_from")]
    pub from: RequiredFrom,
    /// The methods, each once.
    #[serde(rename = "required_methods")]
    pub methods: Vec<Required>,
    /// Whether the repository's own assurance profiles were read.
    pub assurance_profile_read: bool,
    /// The risk level whose methods were added, when a plan records one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub risk_level: Option<AppliedRisk>,
}

/// The methods `pack` requires of every change.
#[implements("FR-067-AC-9", "FR-071-AC-14")]
pub(crate) fn declared(pack: &Pack) -> Vec<Required> {
    pack.required_reviews
        .iter()
        .map(|method| Required {
            method: method.clone(),
            from: RequiredBy::Pack,
        })
        .collect()
}

impl Requirements {
    /// The methods of `pack`, of the assurance profiles among the files `records` reads and of
    /// the highest risk level `risks` reads, then `flags`. Without a pack only the flags count
    /// and neither `records` nor `risks` is called; `risks` is called only when the pack declares
    /// risk levels. A level or a flag adds methods and never removes one.
    ///
    /// # Errors
    ///
    /// The assurance profiles, or the plans that record the risk, were not read; or a recorded
    /// level is not one the pack declares.
    #[implements("FR-067-AC-9", "FR-067-AC-11", "FR-081-AC-6")]
    pub(crate) fn read(
        pack: Option<&Pack>,
        records: impl FnOnce() -> Result<Vec<MarkdownFile>, String>,
        risks: impl FnOnce() -> Result<Vec<RecordedRisk>, String>,
        flags: &[String],
    ) -> Result<Self, ReviewError> {
        let mut requirements = Self::default();
        if let Some(pack) = pack {
            requirements.from = RequiredFrom::Pack;
            requirements.methods = declared(pack);
            let operations = records()
                .and_then(|files| profile::required_operations(&files))
                .map_err(|error| {
                    ReviewError::new(
                        Code::AssuranceProfile,
                        format!("the assurance profiles were not read: {error}"),
                    )
                })?;
            requirements.add(&operations, RequiredBy::AssuranceProfile);
            requirements.assurance_profile_read = true;
            if !pack.risk_levels.is_empty() {
                let recorded = risks().map_err(|error| {
                    ReviewError::new(
                        Code::Plan,
                        format!("the program plans that record risk levels were not read: {error}"),
                    )
                })?;
                if let Some((level, applied)) = highest(pack, &recorded)
                    .map_err(|error| ReviewError::new(Code::Invalid, error))?
                {
                    requirements.add(&level.review_methods, RequiredBy::RiskLevel);
                    requirements.risk_level = Some(applied);
                }
            }
        }
        requirements.add(flags, RequiredBy::Flag);
        Ok(requirements)
    }

    fn add(&mut self, methods: &[String], from: RequiredBy) {
        for method in methods {
            if self.methods.iter().all(|known| known.method != *method) {
                self.methods.push(Required {
                    method: method.clone(),
                    from,
                });
            }
        }
    }
}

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
    pub requirements: Requirements,
}

/// Why a pull request is not ready to merge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Reason {
    /// No `reviewer` record names the pull request.
    NoReviewRecord,
    /// A required method has no `reviewer` record for the pull request, or a declared one has
    /// none for the head.
    MethodNotReviewed {
        /// The method.
        method: String,
        /// The head of its latest review, when there is one that does not cover the head.
        #[serde(skip_serializing_if = "Option::is_none")]
        reviewed_head: Option<String>,
    },
    /// A record for the pull request cannot be read as a complete record.
    InvalidRecord {
        /// The comment.
        comment_id: String,
        /// What is wrong.
        detail: String,
    },
    /// A reviewer record of this pull request lost its SR id to an earlier record and
    /// its method has not been posted again under its own id.
    SrIdLost {
        /// The SR id it lost.
        sr: String,
        /// The losing record.
        comment_id: String,
        /// The record that owns the SR id.
        winner_comment_id: String,
    },
    /// A dispositions record naming this pull request binds to no live review.
    UnboundDispositions {
        /// The SR id it names.
        sr: String,
        /// The dispositions comment.
        comment_id: String,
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

impl fmt::Display for Reason {
    #[implements("FR-072-AC-4")]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoReviewRecord => f.write_str("no review record names the pull request"),
            Self::MethodNotReviewed {
                method,
                reviewed_head: None,
            } => write!(f, "the required review {method} has no record"),
            Self::MethodNotReviewed {
                method,
                reviewed_head: Some(head),
            } => write!(
                f,
                "the required review {method} has no record for this head, only for {head}"
            ),
            Self::InvalidRecord { comment_id, detail } => {
                write!(f, "review record {comment_id} is not valid: {detail}")
            }
            Self::SrIdLost {
                sr,
                comment_id,
                winner_comment_id,
            } => write!(
                f,
                "review record {comment_id} lost {sr} to {winner_comment_id}: post it again"
            ),
            Self::UnboundDispositions { sr, comment_id } => {
                write!(f, "dispositions {comment_id} of {sr} bind to no review")
            }
            Self::ArtifactWithoutDispositions { sr } => {
                write!(f, "{sr} has findings and no dispositions")
            }
            Self::FindingOpen { sr, fnd, latest } => match latest {
                Some(outcome) => write!(f, "finding {sr}/{fnd} is {}", outcome.as_str()),
                None => write!(f, "finding {sr}/{fnd} has no outcome"),
            },
            Self::HeadNotCovered {
                reviewed_head,
                detail,
                ..
            } => {
                write!(
                    f,
                    "the head is not covered: the review is of {reviewed_head}"
                )?;
                for why in detail {
                    write!(f, "; {why}")?;
                }
                Ok(())
            }
        }
    }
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
    /// The methods that were required.
    #[serde(flatten)]
    pub requirements: Requirements,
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

/// Whether some review of `reviews` by `method` reaches the head: `None` when one does, else the
/// head of the latest. A disposition round checks the whole pull request, so it stands for every
/// review recorded before it; a review by another method does not.
#[implements("FR-067-AC-10")]
fn unreached<'a>(
    method: &str,
    reviews: &[&'a ReviewRecord],
    records: &'a Records,
    reaches: &dyn Fn(&str) -> bool,
) -> Option<&'a str> {
    let rounds: Vec<_> = reviews
        .iter()
        .flat_map(|review| record::bound(records, review))
        .collect();
    let mut latest: Option<&ReviewRecord> = None;
    for review in reviews.iter().filter(|review| review.method == method) {
        let later = rounds
            .iter()
            .filter(|round| round.stamp.at_ms >= review.stamp.at_ms)
            .map(|round| round.head.as_str());
        if std::iter::once(review.head.as_str())
            .chain(later)
            .any(reaches)
        {
            return None;
        }
        if latest.is_none_or(|other| review.stamp.at_ms >= other.stamp.at_ms) {
            latest = Some(*review);
        }
    }
    latest.map(|review| review.head.as_str())
}

/// The required methods that no ticket has a record of, each with the head of an older record
/// when a ticket has one. `judged` holds the reasons of each ticket.
#[implements("FR-071-AC-14", "FR-072-AC-4")]
pub(crate) fn unreviewed(
    required: &[Required],
    judged: &[Vec<Reason>],
) -> Vec<(String, Option<String>)> {
    required
        .iter()
        .filter_map(|required| {
            let mut older = None;
            for reasons in judged {
                let head = reasons.iter().find_map(|reason| match reason {
                    Reason::MethodNotReviewed {
                        method,
                        reviewed_head,
                    } if *method == required.method => Some(reviewed_head),
                    _ => None,
                })?;
                older = older.or_else(|| head.clone());
            }
            Some((required.method.clone(), older))
        })
        .collect()
}

/// Why the pull request is not ready, judged on every ticket whose records name it. A review on
/// one ticket is not missing on another.
#[implements("FR-072-AC-4")]
pub(crate) fn reasons_across(
    request: &ReadyRequest,
    tickets: &BTreeMap<String, Records>,
    diff: &dyn Diff,
) -> Result<Vec<Reason>, ReviewError> {
    let judged = tickets
        .iter()
        .map(|(ticket, records)| {
            evaluate(request, ticket, records, diff).map(|readiness| readiness.reasons)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut reasons = Vec::new();
    if judged
        .iter()
        .all(|reasons| reasons.contains(&Reason::NoReviewRecord))
    {
        reasons.push(Reason::NoReviewRecord);
    }
    reasons.extend(
        unreviewed(&request.requirements.methods, &judged)
            .into_iter()
            .map(|(method, reviewed_head)| Reason::MethodNotReviewed {
                method,
                reviewed_head,
            }),
    );
    reasons.extend(judged.into_iter().flatten().filter(|reason| {
        !matches!(
            reason,
            Reason::NoReviewRecord | Reason::MethodNotReviewed { .. }
        )
    }));
    Ok(reasons)
}

/// Judge the pull request from the ticket's records.
#[implements(
    "FR-067-AC-1",
    "FR-067-AC-2",
    "FR-067-AC-3",
    "FR-067-AC-4",
    "FR-067-AC-7",
    "FR-067-AC-8",
    "FR-067-AC-9",
    "FR-067-AC-10"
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
    for Required { method, from } in &request.requirements.methods {
        let older = if !reviews.iter().any(|r| &r.method == method) {
            None
        } else if *from == RequiredBy::Flag {
            continue;
        } else {
            let reaches = |from: &str| covers(from, &request.head, &pr, records, diff).is_ok();
            let Some(older) = unreached(method, &reviews, records, &reaches) else {
                continue;
            };
            Some(older.to_owned())
        };
        reasons.push(Reason::MethodNotReviewed {
            method: method.clone(),
            reviewed_head: older,
        });
    }
    for lost in &records.lost {
        let ours =
            lost.pr.as_deref() == Some(pr.as_str()) && owner_repo.is_none_or(|o| lost.repo == o);
        let reposted = lost
            .method
            .as_ref()
            .is_some_and(|m| reviews.iter().any(|r| &r.method == m));
        if ours && !reposted {
            reasons.push(Reason::SrIdLost {
                sr: sr_id(lost.sr),
                comment_id: lost.comment_id.clone(),
                winner_comment_id: lost.winner_comment_id.clone(),
            });
        }
    }
    for d in &records.dispositions {
        if d.pr.as_deref() == Some(pr.as_str()) && record::candidates(records, d).is_empty() {
            reasons.push(Reason::UnboundDispositions {
                sr: sr_id(d.sr),
                comment_id: d.stamp.comment_id.clone(),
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
        requirements: request.requirements.clone(),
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
