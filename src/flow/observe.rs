// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The pull-request fact source: turns what GitHub, the tracker and the relay returned into the
//! facts of each change, by name, for whatever pack asks for them. Nothing here knows a rule or
//! judges a change: a fact is a value with its source, or it is missing with the reason.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::evaluate::Subject;
use super::pack::FactValue;
use crate::fleet::github::ChangePullRequest;
use crate::fleet::pr_identity::{self, BlockIdentity};
use crate::review::ready::{self, ReadyRequest, Reason};
use crate::review::record::{self, Records};
use crate::{Issue, IssueId, WorkflowStateType, WorkspaceSnapshot};

/// What one source returned, and when it was read.
#[derive(Clone, Debug)]
pub struct Read<T> {
    /// Unix seconds of the read.
    pub at: i64,
    /// The answer, or why there is none.
    pub value: Result<T, String>,
}

/// One pull request with its last push.
#[derive(Clone, Debug)]
pub struct PullRequestRead {
    /// Unix seconds the pull request was read.
    pub at: i64,
    /// The pull request.
    pub pr: ChangePullRequest,
    /// The last push to its head branch.
    pub last_push: Read<i64>,
}

/// An unresolved escalation in the relay.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OpenEscalation {
    /// Its id.
    pub id: String,
    /// The ticket it is filed on.
    pub ticket: String,
}

/// Everything read for one check.
pub struct Evidence {
    /// Unix seconds the check started.
    pub checked_at: i64,
    /// The pull requests observed.
    pub pull_requests: Vec<PullRequestRead>,
    /// The tracker snapshot.
    pub snapshot: Result<WorkspaceSnapshot, String>,
    /// The review and lead records of every ticket whose records name an observed pull request,
    /// by native ticket id.
    pub reviews: Read<BTreeMap<String, Records>>,
    /// The tickets each lane scope lists, by lane.
    pub lanes: Read<BTreeMap<String, Vec<String>>>,
    /// The unresolved escalations.
    pub escalations: Read<Vec<OpenEscalation>>,
}

/// A fact on its way into a change: the value, the source and the Unix seconds of the read.
type Fact = Result<(FactValue, String, i64), String>;

fn set(change: &mut Subject, name: &str, fact: Fact) {
    match fact {
        Ok((value, source, at)) => change.observe(name, value, source, at),
        Err(reason) => change.leave_out(name, reason),
    }
}

fn terminal(issue: &Issue) -> bool {
    matches!(
        issue.state_type,
        WorkflowStateType::Completed | WorkflowStateType::Canceled | WorkflowStateType::Duplicate
    )
}

/// The tickets of a pull request: those FR-069 matches to it, else those labelled with the Block
/// its title or branch names.
#[implements("FR-071-AC-5")]
fn tickets<'a>(pr: &ChangePullRequest, issues: &[&'a Issue]) -> Vec<&'a Issue> {
    let (mut matched, _) = pr_identity::matched_tickets(&pr.url, &pr.title, &pr.head_ref, issues);
    if matched.is_empty()
        && let BlockIdentity::Block { slug, .. } =
            pr_identity::block_identity(&pr.title, &pr.head_ref)
    {
        matched = issues
            .iter()
            .copied()
            .filter(|issue| {
                crate::block::single_block(&issue.labels, issue.labels_complete).as_ref()
                    == Some(&slug)
            })
            .collect();
    }
    matched.sort_by(|a, b| a.identifier.cmp(&b.identifier));
    matched
}

/// The direct blockers of the change's open tickets that are outside the change and not done.
/// A blocker with no record counts, as in FR-070.
#[implements("FR-071-AC-5")]
fn open_blockers(tickets: &[&Issue], by_id: &BTreeMap<&IssueId, &Issue>) -> BTreeSet<String> {
    let own = tickets
        .iter()
        .map(|issue| &issue.id)
        .collect::<BTreeSet<_>>();
    tickets
        .iter()
        .filter(|issue| !terminal(issue))
        .flat_map(|issue| &issue.blocked_by)
        .filter(|id| !own.contains(id))
        .filter_map(|id| match by_id.get(id) {
            Some(blocker) if terminal(blocker) => None,
            Some(blocker) => Some(blocker.identifier.clone()),
            None => Some(format!("unknown ticket {}", id.0)),
        })
        .collect()
}

/// What the review records say about one head.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Reviewed {
    /// A review covers the head.
    recorded: bool,
    /// A finding of a review covering the head is open.
    open: bool,
    /// Distinct heads the records name.
    heads: i64,
    /// Unix seconds of the latest record of the reviews covering the head.
    latest: Option<i64>,
}

/// Refuses to measure, and remembers that it was asked: `flow check` has no checkout.
#[derive(Default)]
struct Unmeasured(Cell<bool>);

impl crate::review::Diff for Unmeasured {
    fn numstat(&self, _: &str, _: &str) -> Result<(u64, u64), String> {
        self.0.set(true);
        Err("not measured".to_owned())
    }
}

/// Reads the records of every ticket for `pr`. The coverage and finding rules are those of
/// `review merge-ready`.
#[implements("FR-071-AC-6")]
fn reviewed(
    pr: &ChangePullRequest,
    records: &BTreeMap<String, Records>,
) -> Result<Reviewed, String> {
    let key = format!("{}#{}", pr.repository, pr.number);
    let short = record::pr_key(&key).ok_or("the pull request has no record key")?;
    let mut heads = BTreeSet::new();
    let mut result = Reviewed::default();
    for (ticket, records) in records {
        let diff = Unmeasured::default();
        let request = ReadyRequest {
            ticket: ticket.clone(),
            pr: key.clone(),
            head: pr.head.clone(),
            methods: Vec::new(),
        };
        let readiness =
            ready::evaluate(&request, ticket, records, &diff).map_err(|error| error.to_string())?;
        let mut none = false;
        let mut covered = true;
        let mut open = false;
        for reason in &readiness.reasons {
            match reason {
                Reason::NoReviewRecord => none = true,
                Reason::HeadNotCovered { .. } => covered = false,
                Reason::FindingOpen { .. } | Reason::ArtifactWithoutDispositions { .. } => {
                    open = true;
                }
                Reason::InvalidRecord { .. } => {
                    return Err("a review record of the pull request is incomplete".to_owned());
                }
                Reason::SrIdLost { .. } => {
                    return Err("a review record of the pull request lost its SR id".to_owned());
                }
                Reason::UnboundDispositions { .. } => {
                    return Err("a disposition record binds to no review".to_owned());
                }
                Reason::MethodNotReviewed { .. } => {}
            }
        }
        if none {
            continue;
        }
        if !covered && diff.0.get() {
            return Err("coverage depends on a final fix whose diff was not measured".to_owned());
        }
        let mut latest = None;
        for review in records
            .reviews
            .iter()
            .filter(|review| review.pr == short && review.repo == pr.repository)
        {
            let rounds = record::bound(records, review);
            for (stamp, head) in std::iter::once((&review.stamp, &review.head))
                .chain(rounds.iter().map(|round| (&round.stamp, &round.head)))
            {
                heads.insert(head.clone());
                latest = latest.max(Some(stamp.at_ms));
            }
        }
        if covered {
            // A rebase record that reached this head is what let the review stand for it.
            for lead in &records.lead {
                if lead.pr == short && lead.head == pr.head {
                    latest = latest.max(Some(lead.stamp.at_ms));
                }
            }
            result.recorded = true;
            result.open |= open;
            result.latest = result.latest.max(latest.map(|at| at.div_euclid(1000)));
        }
    }
    result.heads = i64::try_from(heads.len()).unwrap_or(i64::MAX);
    Ok(result)
}

/// When the pull request was marked ready, or created if it never was a draft.
fn ready_at(pr: &ChangePullRequest) -> Result<i64, String> {
    match pr.draft_change {
        None => Ok(pr.created_at),
        Some((true, at)) => Ok(at),
        Some((false, _)) => Err("GitHub shows it ready but last made a draft".to_owned()),
    }
}

/// When the pull request became a draft.
fn draft_since(pr: &ChangePullRequest) -> Result<i64, String> {
    match pr.draft_change {
        None => Ok(pr.created_at),
        Some((false, at)) => Ok(at),
        Some((true, _)) => Err("GitHub shows it a draft but last marked ready".to_owned()),
    }
}

/// The facts of one pull request with its tickets.
struct Observer<'a> {
    evidence: &'a Evidence,
    issues: Vec<&'a Issue>,
    by_id: BTreeMap<&'a IssueId, &'a Issue>,
}

impl Observer<'_> {
    #[implements("FR-071-AC-5", "FR-071-AC-6", "FR-071-AC-7")]
    fn change(&self, read: &PullRequestRead) -> Subject {
        let pr = &read.pr;
        let tickets = tickets(pr, &self.issues);
        let mut subject = Subject {
            subject: format!("{}#{}", pr.repository, pr.number),
            url: Some(pr.url.clone()),
            title: pr.title.clone(),
            state: None,
            tickets: tickets
                .iter()
                .map(|issue| issue.identifier.clone())
                .collect(),
            facts: BTreeMap::new(),
            missing: BTreeMap::new(),
        };
        let change = &mut subject;
        let checked_at = self.evidence.checked_at;
        change.observe(
            "observed_at",
            FactValue::Time(Some(checked_at)),
            "time of the check",
            checked_at,
        );
        let github =
            |value: FactValue| -> Fact { Ok((value, "GitHub pull request".to_owned(), read.at)) };
        let merged = pr.merged_at.is_some();
        set(change, "has_pull_request", github(FactValue::Boolean(true)));
        set(change, "merged", github(FactValue::Boolean(merged)));
        set(change, "merged_at", github(FactValue::Time(pr.merged_at)));
        set(change, "draft", github(FactValue::Boolean(pr.draft)));
        set(
            change,
            "conflicting",
            if merged {
                github(FactValue::Boolean(false))
            } else {
                pr.conflicting
                    .ok_or_else(|| {
                        "GitHub has not computed whether the pull request merges cleanly".to_owned()
                    })
                    .and_then(|conflicting| github(FactValue::Boolean(conflicting)))
            },
        );
        let last_push = read.last_push.value.clone();
        set(
            change,
            "last_push_at",
            last_push.clone().map(|at| {
                (
                    FactValue::Time(Some(at)),
                    "GitHub activity record".to_owned(),
                    read.last_push.at,
                )
            }),
        );
        let requested = if pr.draft {
            Ok(None)
        } else {
            ready_at(pr).and_then(|ready| last_push.map(|push| Some(ready.max(push))))
        };
        set(
            change,
            "review_requested_at",
            requested.clone().map(|at| {
                (
                    FactValue::Time(at),
                    "later of marked ready and last push, GitHub".to_owned(),
                    read.last_push.at,
                )
            }),
        );
        self.ticket_facts(change, &tickets);
        let reviewed = self.review_facts(change, pr);
        let entered = Self::entered(change, pr, requested, reviewed);
        set(
            change,
            "entered_state_at",
            entered.map(|(at, source)| (FactValue::Time(Some(at)), source.to_owned(), read.at)),
        );
        subject
    }

    #[implements("FR-071-AC-5", "FR-071-AC-7")]
    fn ticket_facts(&self, change: &mut Subject, tickets: &[&Issue]) {
        set(
            change,
            "ticket_ready",
            Err("no source records whether the ticket was ready when it was assigned".to_owned()),
        );
        let fetched_at = match &self.evidence.snapshot {
            Ok(snapshot) if !tickets.is_empty() => snapshot.fetched_at,
            other => {
                let reason = match other {
                    Ok(_) => "no ticket is matched to the pull request".to_owned(),
                    Err(error) => format!("Linear was not read: {error}"),
                };
                for fact in ["closed", "cancelled", "blocked", "assigned", "escalated"] {
                    set(change, fact, Err(reason.clone()));
                }
                return;
            }
        };
        set(
            change,
            "closed",
            Ok((
                FactValue::Boolean(tickets.iter().all(|issue| terminal(issue))),
                "Linear ticket state".to_owned(),
                fetched_at,
            )),
        );
        let cancelled = |issue: &&Issue| {
            matches!(
                issue.state_type,
                WorkflowStateType::Canceled | WorkflowStateType::Duplicate
            )
        };
        set(
            change,
            "cancelled",
            Ok((
                FactValue::Boolean(tickets.iter().all(cancelled)),
                "Linear ticket state".to_owned(),
                fetched_at,
            )),
        );
        let blockers = open_blockers(tickets, &self.by_id);
        set(
            change,
            "blocked",
            Ok((
                FactValue::Boolean(!blockers.is_empty()),
                if blockers.is_empty() {
                    "Linear blocked-by relations".to_owned()
                } else {
                    let names = blockers.into_iter().collect::<Vec<_>>().join(", ");
                    format!("Linear blocked-by relations: {names}")
                },
                fetched_at,
            )),
        );
        let ours = |ticket: &str| {
            tickets
                .iter()
                .any(|issue| issue.identifier.eq_ignore_ascii_case(ticket))
        };
        let lanes = &self.evidence.lanes;
        set(
            change,
            "assigned",
            match &lanes.value {
                Err(error) => Err(format!("lane scopes were not read: {error}")),
                Ok(scopes) => {
                    let holder = scopes
                        .iter()
                        .find(|(_, listed)| listed.iter().any(|ticket| ours(ticket)));
                    match holder {
                        Some((lane, _)) => Ok((
                            FactValue::Boolean(true),
                            format!("relay lane scope of {lane}"),
                            lanes.at,
                        )),
                        None => Err("no lane scope lists the ticket".to_owned()),
                    }
                }
            },
        );
        let escalations = &self.evidence.escalations;
        set(
            change,
            "escalated",
            escalations
                .value
                .as_ref()
                .map(|open| {
                    let ids = open
                        .iter()
                        .filter(|escalation| ours(&escalation.ticket))
                        .map(|escalation| escalation.id.as_str())
                        .collect::<Vec<_>>();
                    (
                        FactValue::Boolean(!ids.is_empty()),
                        if ids.is_empty() {
                            "relay escalations".to_owned()
                        } else {
                            format!("relay escalations: {}", ids.join(", "))
                        },
                        escalations.at,
                    )
                })
                .map_err(|error| format!("relay escalations were not read: {error}")),
        );
    }

    #[implements("FR-071-AC-6")]
    fn review_facts(
        &self,
        change: &mut Subject,
        pr: &ChangePullRequest,
    ) -> Result<Reviewed, String> {
        let reviews = &self.evidence.reviews;
        let outcome = reviews
            .value
            .as_ref()
            .map_err(|error| format!("review records were not read: {error}"))
            .and_then(|records| reviewed(pr, records));
        let fact = |value: &dyn Fn(Reviewed) -> FactValue| -> Fact {
            outcome.clone().map(|reviewed| {
                (
                    value(reviewed),
                    "Linear review records".to_owned(),
                    reviews.at,
                )
            })
        };
        let resolved = |r: Reviewed| r.recorded && !r.open;
        set(
            change,
            "review_recorded",
            fact(&|r| FactValue::Boolean(r.recorded)),
        );
        set(
            change,
            "findings_resolved",
            fact(&|r| FactValue::Boolean(resolved(r))),
        );
        set(
            change,
            "review_passed_at",
            fact(&|r| FactValue::Time(r.latest.filter(|_| resolved(r)))),
        );
        set(
            change,
            "review_rounds",
            fact(&|r| FactValue::Integer(r.heads)),
        );
        outcome
    }

    /// When the change entered the condition it is in now, and what that was read from.
    #[implements("FR-071-AC-5", "FR-071-AC-7")]
    fn entered(
        change: &Subject,
        pr: &ChangePullRequest,
        requested: Result<Option<i64>, String>,
        reviewed: Result<Reviewed, String>,
    ) -> Result<(i64, &'static str), String> {
        if let Some(at) = pr.merged_at {
            return Ok((at, "GitHub merge time"));
        }
        for wait in ["blocked", "escalated"] {
            match change.facts.get(wait).map(|fact| fact.value) {
                Some(FactValue::Boolean(false)) => {}
                Some(_) => return Err(format!("it is {wait}, and the start is not recorded")),
                None => return Err(format!("whether it is {wait} is not known")),
            }
        }
        if pr.draft {
            return draft_since(pr).map(|at| (at, "GitHub draft time"));
        }
        let reviewed = reviewed?;
        if reviewed.recorded {
            return reviewed
                .latest
                .map(|at| (at, "latest Linear review record of the head"))
                .ok_or_else(|| "the review record has no time".to_owned());
        }
        requested?
            .map(|at| (at, "later of marked ready and last push, GitHub"))
            .ok_or_else(|| "no review was requested".to_owned())
    }
}

/// The facts of every change in `evidence`, ordered by repository and number.
#[must_use]
#[implements("FR-071-AC-5", "FR-071-AC-8")]
pub fn observe(evidence: &Evidence) -> Vec<Subject> {
    let issues = evidence
        .snapshot
        .as_ref()
        .map(|snapshot| snapshot.issues.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    let observer = Observer {
        evidence,
        by_id: issues.iter().map(|issue| (&issue.id, *issue)).collect(),
        issues,
    };
    let mut reads = evidence.pull_requests.iter().collect::<Vec<_>>();
    reads.sort_by(|a, b| (&a.pr.repository, a.pr.number).cmp(&(&b.pr.repository, b.pr.number)));
    reads
        .into_iter()
        .map(|read| observer.change(read))
        .collect()
}
