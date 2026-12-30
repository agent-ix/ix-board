// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The pull-request fact source: turns what GitHub, the tracker and the relay returned into the
//! facts of each change, by name, for whatever pack asks for them. Nothing here knows a rule or
//! judges a change: a fact is a value with its source, or it is missing with the reason.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::evaluate::Subject;
use super::pack::{FactValue, time_seconds};
use crate::fleet::github::ChangePullRequest;
use crate::fleet::pr_identity::{self, BlockIdentity};
use crate::review::ready::{self, ReadyRequest, Reason, Required, Requirements};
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

/// An escalation in the relay.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Escalation {
    /// Its id.
    pub id: String,
    /// The ticket it is filed on.
    pub ticket: String,
    /// Unix seconds it was filed.
    pub filed_at: i64,
    /// Whether it was decided. The relay does not record when.
    pub resolved: bool,
}

/// Evidence a run left for a later one because it had no tracker request left. It is not known, so
/// no fact is given from it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Deferred {
    /// The pull requests whose review records are not all read, as the records name them.
    pub reviews: BTreeSet<String>,
    /// The canceled tickets whose cancel time was not read, by native id.
    pub cancel_times: BTreeSet<String>,
}

/// Why a deferred fact is missing.
const DEFERRED: &str = "deferred, this run has used its tracker requests and the next run goes on";

impl Deferred {
    /// What was left, or nothing.
    #[must_use]
    pub fn text(&self) -> Option<String> {
        let parts = [
            ("review records of", self.reviews.len(), "pull request(s)"),
            ("cancel times of", self.cancel_times.len(), "ticket(s)"),
        ]
        .into_iter()
        .filter(|(_, count, _)| *count > 0)
        .map(|(what, count, of)| format!("{what} {count} {of}"))
        .collect::<Vec<_>>();
        (!parts.is_empty()).then(|| parts.join(", "))
    }
}

/// Everything read for one check.
pub struct Evidence {
    /// Unix seconds the check started.
    pub checked_at: i64,
    /// The pull requests observed.
    pub pull_requests: Vec<PullRequestRead>,
    /// The tracker snapshot.
    pub snapshot: Result<WorkspaceSnapshot, String>,
    /// When each of [`cancelled_tickets`] was canceled, by native ticket id.
    pub cancel_times: Read<BTreeMap<String, i64>>,
    /// The review and lead records of every ticket whose records name an observed pull request,
    /// by native ticket id.
    pub reviews: Read<BTreeMap<String, Records>>,
    /// What this run did not read of those two.
    pub deferred: Deferred,
    /// The tickets each lane scope lists, by lane.
    pub lanes: Read<BTreeMap<String, Vec<String>>>,
    /// Every escalation, resolved ones included.
    pub escalations: Read<Vec<Escalation>>,
}

/// A fact on its way into a change: the value, the source and the Unix seconds of the read.
type Fact = Result<(FactValue, String, i64), String>;

fn set(change: &mut Subject, name: &str, fact: Fact) {
    match fact {
        Ok((value, source, at)) => change.observe(name, value, source, at),
        Err(reason) => change.leave_out(name, reason),
    }
}

fn cancelled(issue: &Issue) -> bool {
    matches!(
        issue.state_type,
        WorkflowStateType::Canceled | WorkflowStateType::Duplicate
    )
}

/// When a completed ticket was completed.
fn completed_at(issue: &Issue) -> Option<i64> {
    (issue.state_type == WorkflowStateType::Completed)
        .then_some(issue.completed_at.as_deref())
        .flatten()
        .and_then(time_seconds)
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
pub(super) fn tickets<'a>(pr: &ChangePullRequest, issues: &[&'a Issue]) -> Vec<&'a Issue> {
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

/// The blocking tickets of `tickets` that are outside the change: the record, or the native id of
/// one Linear did not list. An archived ticket is not listed.
fn blockers<'a>(
    tickets: impl IntoIterator<Item = &'a &'a Issue>,
    own: &[&Issue],
    by_id: &BTreeMap<&IssueId, &'a Issue>,
) -> Vec<Result<&'a Issue, String>> {
    tickets
        .into_iter()
        .flat_map(|issue| &issue.blocked_by)
        .filter(|id| own.iter().all(|issue| issue.id != **id))
        .map(|id| by_id.get(id).copied().ok_or_else(|| id.0.clone()))
        .collect()
}

fn unlisted(id: &str) -> String {
    format!("the state of blocking ticket {id} was not read: Linear does not list it")
}

/// The canceled tickets whose cancel time a fact needs, with the update time of each, by native
/// id: those of the changes and those that blocked them.
#[implements("FR-071-AC-5")]
pub(super) fn cancelled_tickets(
    pull_requests: &[PullRequestRead],
    snapshot: &WorkspaceSnapshot,
) -> BTreeMap<String, Option<String>> {
    let issues = snapshot.issues.iter().collect::<Vec<_>>();
    let by_id = issues.iter().map(|issue| (&issue.id, *issue)).collect();
    let mut found = BTreeMap::new();
    for read in pull_requests {
        let own = tickets(&read.pr, &issues);
        let blocking = blockers(&own, &own, &by_id).into_iter().flatten();
        found.extend(
            own.iter()
                .copied()
                .chain(blocking)
                .filter(|issue| cancelled(issue))
                .map(|issue| (issue.id.0.clone(), issue.updated_at.clone())),
        );
    }
    found
}

/// What the review records say about one head.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Reviewed {
    /// A review covers the head, and so does one by every required method.
    recorded: bool,
    /// The required methods without a record for the head.
    unreviewed: Vec<String>,
    /// A finding of a review covering the head is open.
    open: bool,
    /// Distinct heads the records name.
    heads: i64,
    /// Unix seconds of the latest record of the reviews covering the head.
    latest: Option<i64>,
    /// Unix seconds of the latest record of those of them that have an open finding.
    found: Option<i64>,
    /// Unix seconds of the latest disposition round of those of them that had a finding.
    resolved: Option<i64>,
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
#[implements("FR-071-AC-6", "FR-071-AC-14")]
fn reviewed(
    pr: &ChangePullRequest,
    required: &[Required],
    records: &BTreeMap<String, Records>,
) -> Result<Reviewed, String> {
    let key = format!("{}#{}", pr.repository, pr.number);
    let short = record::pr_key(&key).ok_or("the pull request has no record key")?;
    let mut heads = BTreeSet::new();
    let mut result = Reviewed::default();
    let mut judged = Vec::new();
    for (ticket, records) in records {
        let diff = Unmeasured::default();
        let request = ReadyRequest {
            ticket: ticket.clone(),
            pr: key.clone(),
            head: pr.head.clone(),
            requirements: Requirements {
                methods: required.to_vec(),
                ..Requirements::default()
            },
        };
        let readiness =
            ready::evaluate(&request, ticket, records, &diff).map_err(|error| error.to_string())?;
        let mut none = false;
        let mut covered = true;
        // A required method has a record, but not one that is known to reach this head.
        let mut unreviewed = false;
        let mut open = BTreeSet::new();
        for reason in &readiness.reasons {
            match reason {
                Reason::NoReviewRecord => none = true,
                Reason::HeadNotCovered { .. } => covered = false,
                Reason::FindingOpen { sr, .. } | Reason::ArtifactWithoutDispositions { sr } => {
                    open.insert(sr.as_str());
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
                Reason::MethodNotReviewed { reviewed_head, .. } => {
                    unreviewed |= reviewed_head.is_some();
                }
            }
        }
        judged.push(readiness.reasons.clone());
        if none {
            continue;
        }
        if (!covered || unreviewed) && diff.0.get() {
            return Err("coverage depends on a final fix whose diff was not measured".to_owned());
        }
        let mut latest = None;
        let mut found = None;
        let mut resolved = None;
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
                if open.contains(record::sr_id(review.sr).as_str()) {
                    found = found.max(Some(stamp.at_ms));
                }
            }
            if !record::latest_outcomes(review, &rounds, None).is_empty() {
                resolved = resolved.max(rounds.iter().map(|round| round.stamp.at_ms).max());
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
            result.open |= !open.is_empty();
            let seconds = |at: Option<i64>| at.map(|at| at.div_euclid(1000));
            result.latest = result.latest.max(seconds(latest));
            result.found = result.found.max(seconds(found));
            result.resolved = result.resolved.max(seconds(resolved));
        }
    }
    result.heads = i64::try_from(heads.len()).unwrap_or(i64::MAX);
    result.unreviewed = ready::unreviewed(required, &judged)
        .into_iter()
        .map(|(method, _)| method)
        .collect();
    result.recorded &= result.unreviewed.is_empty();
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
    required: &'a [Required],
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
            requested.map(|at| {
                (
                    FactValue::Time(at),
                    "later of marked ready and last push, GitHub".to_owned(),
                    read.last_push.at,
                )
            }),
        );
        set(
            change,
            "draft_at",
            if pr.draft {
                draft_since(pr).map(Some)
            } else {
                Ok(None)
            }
            .and_then(|at| github(FactValue::Time(at))),
        );
        self.ticket_facts(change, pr, &tickets);
        self.review_facts(change, pr);
        subject
    }

    #[implements("FR-071-AC-5", "FR-071-AC-7")]
    fn ticket_facts(&self, change: &mut Subject, pr: &ChangePullRequest, tickets: &[&Issue]) {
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
                for fact in [
                    "closed",
                    "closed_at",
                    "cancelled",
                    "cancelled_at",
                    "blocked",
                    "wait_ended_at",
                    "assigned",
                    "escalated",
                ] {
                    set(change, fact, Err(reason.clone()));
                }
                return;
            }
        };
        let state = |value: FactValue| -> Fact {
            Ok((value, "Linear ticket state".to_owned(), fetched_at))
        };
        let kept = tickets
            .iter()
            .filter(|issue| !cancelled(issue))
            .collect::<Vec<_>>();
        let closed = !kept.is_empty() && kept.iter().all(|issue| terminal(issue));
        set(change, "closed", state(FactValue::Boolean(closed)));
        set(
            change,
            "cancelled",
            state(FactValue::Boolean(kept.is_empty())),
        );
        let cancelled_at = if kept.is_empty() {
            tickets
                .iter()
                .map(|issue| self.cancelled_at(issue))
                .collect::<Result<Vec<_>, _>>()
                .map(|times| times.into_iter().max())
        } else {
            Ok(None)
        };
        set(
            change,
            "cancelled_at",
            cancelled_at.map(|at| {
                (
                    FactValue::Time(at),
                    "Linear cancel time".to_owned(),
                    self.evidence.cancel_times.at,
                )
            }),
        );
        let closed_at = if closed {
            kept.iter()
                .map(|issue| completed_at(issue))
                .collect::<Option<Vec<_>>>()
                .map(|times| times.into_iter().max())
                .ok_or_else(|| "Linear does not say when the ticket was completed".to_owned())
        } else {
            Ok(None)
        };
        set(
            change,
            "closed_at",
            closed_at.and_then(|at| state(FactValue::Time(at))),
        );
        set(change, "blocked", self.blocked(tickets, fetched_at));
        set(
            change,
            "wait_ended_at",
            self.wait_ended(pr, tickets).map(|at| {
                (
                    FactValue::Time(at),
                    "Linear blocked-by relations and relay escalations".to_owned(),
                    fetched_at,
                )
            }),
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
                        .filter(|escalation| !escalation.resolved && ours(&escalation.ticket))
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

    /// When a canceled ticket was canceled.
    #[implements("FR-076-AC-30")]
    fn cancelled_at(&self, issue: &Issue) -> Result<i64, String> {
        if self.evidence.deferred.cancel_times.contains(&issue.id.0) {
            return Err(format!("cancel time of {}: {DEFERRED}", issue.identifier));
        }
        self.evidence
            .cancel_times
            .value
            .as_ref()
            .map_err(|error| format!("Linear cancel times were not read: {error}"))?
            .get(&issue.id.0)
            .copied()
            .ok_or_else(|| format!("Linear does not say when {} was canceled", issue.identifier))
    }

    /// Whether an open ticket of the change waits on a ticket outside it.
    #[implements("FR-071-AC-5", "FR-071-AC-7")]
    fn blocked(&self, tickets: &[&Issue], fetched_at: i64) -> Fact {
        let open = tickets.iter().filter(|issue| !terminal(issue));
        let mut waits = BTreeSet::new();
        let mut unread = None;
        for blocker in blockers(open, tickets, &self.by_id) {
            match blocker {
                Ok(blocker) if terminal(blocker) => {}
                Ok(blocker) => {
                    waits.insert(blocker.identifier.as_str());
                }
                Err(id) => unread = Some(id),
            }
        }
        if waits.is_empty() {
            if let Some(id) = unread {
                return Err(unlisted(&id));
            }
            return Ok((
                FactValue::Boolean(false),
                "Linear blocked-by relations".to_owned(),
                fetched_at,
            ));
        }
        let names = waits.into_iter().collect::<Vec<_>>().join(", ");
        Ok((
            FactValue::Boolean(true),
            format!("Linear blocked-by relations: {names}"),
            fetched_at,
        ))
    }

    /// The latest end of a wait of the change since its pull request was opened, `None` when none
    /// ended. An end that is not recorded is an error.
    #[implements("FR-071-AC-5", "FR-071-AC-7")]
    fn wait_ended(
        &self,
        pr: &ChangePullRequest,
        tickets: &[&Issue],
    ) -> Result<Option<i64>, String> {
        let escalations = self
            .evidence
            .escalations
            .value
            .as_ref()
            .map_err(|error| format!("relay escalations were not read: {error}"))?;
        if let Some(resolved) = escalations.iter().find(|escalation| {
            escalation.resolved
                && tickets
                    .iter()
                    .any(|issue| issue.identifier.eq_ignore_ascii_case(&escalation.ticket))
        }) {
            return Err(format!(
                "the relay does not record when escalation {} was resolved",
                resolved.id
            ));
        }
        let mut latest = None;
        for blocker in blockers(tickets, tickets, &self.by_id) {
            let blocker = blocker.map_err(|id| unlisted(&id))?;
            if !terminal(blocker) {
                continue;
            }
            let at = if cancelled(blocker) {
                self.cancelled_at(blocker)?
            } else {
                completed_at(blocker).ok_or_else(|| {
                    format!(
                        "Linear does not say when {} was completed",
                        blocker.identifier
                    )
                })?
            };
            if at >= pr.created_at {
                latest = latest.max(Some(at));
            }
        }
        Ok(latest)
    }

    #[implements("FR-071-AC-6", "FR-071-AC-14", "FR-076-AC-30")]
    fn review_facts(&self, change: &mut Subject, pr: &ChangePullRequest) {
        let reviews = &self.evidence.reviews;
        let deferred = record::pr_key(&format!("{}#{}", pr.repository, pr.number))
            .is_some_and(|key| self.evidence.deferred.reviews.contains(&key));
        let outcome = reviews
            .value
            .as_ref()
            .map_err(|error| format!("review records were not read: {error}"))
            .and_then(|records| match deferred {
                true => Err(format!("review records: {DEFERRED}")),
                false => reviewed(pr, self.required, records),
            });
        let fact = |value: &dyn Fn(&Reviewed) -> FactValue| -> Fact {
            outcome.as_ref().map_err(Clone::clone).map(|reviewed| {
                (
                    value(reviewed),
                    "Linear review records".to_owned(),
                    reviews.at,
                )
            })
        };
        let resolved = |r: &Reviewed| r.recorded && !r.open;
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
        set(
            change,
            "findings_recorded_at",
            fact(&|r| FactValue::Time(r.found)),
        );
        set(
            change,
            "findings_resolved_at",
            fact(&|r| FactValue::Time(r.resolved.filter(|_| resolved(r)))),
        );
        if let Ok(reviewed) = &outcome
            && !reviewed.unreviewed.is_empty()
        {
            change.explain(
                "review_recorded",
                format!(
                    "no review record for the current head by {}",
                    reviewed.unreviewed.join(", ")
                ),
            );
        }
    }
}

/// The facts of every change in `evidence`, ordered by repository and number. `required` are the
/// review methods the pack requires of each.
#[must_use]
#[implements("FR-071-AC-5", "FR-071-AC-8")]
pub fn observe(evidence: &Evidence, required: &[Required]) -> Vec<Subject> {
    let issues = evidence
        .snapshot
        .as_ref()
        .map(|snapshot| snapshot.issues.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    let observer = Observer {
        evidence,
        required,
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

/// Whether `body` says the pull request closes `ticket`: the identifier follows a closing word
/// (`close`, `fix`, `resolve` in any form), alone or in a list of identifiers. `Refs TICKET` and a
/// bare mention do not close it.
#[implements("FR-076-AC-17")]
pub(crate) fn closes(body: &str, ticket: &str) -> bool {
    const WORDS: [&str; 9] = [
        "close", "closes", "closed", "fix", "fixes", "fixed", "resolve", "resolves", "resolved",
    ];
    const NEGATIONS: [&str; 9] = [
        "not", "never", "no", "cannot", "doesn't", "don't", "didn't", "won't", "without",
    ];
    // A list of identifiers ends at a line break, a semicolon or a full stop that ends a word.
    body.split(['\n', ';'])
        .flat_map(|line| line.split(". "))
        .any(|clause| {
            let mut closing = false;
            let mut negated = false;
            for token in clause
                .split(|c: char| c.is_whitespace() || c == ',' || c == ':' || c == '(' || c == ')')
                .filter(|token| !token.is_empty())
            {
                let word =
                    token.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'');
                let lower = word.to_ascii_lowercase();
                if NEGATIONS.contains(&lower.as_str()) {
                    negated = true;
                    closing = false;
                } else if WORDS.contains(&lower.as_str()) {
                    closing = !negated;
                } else if closing && word.eq_ignore_ascii_case(ticket) {
                    return true;
                } else if !(lower == "and" || is_identifier(word)) {
                    closing = false;
                }
            }
            false
        })
}

/// Whether `word` looks like a ticket identifier: letters, a hyphen and digits.
fn is_identifier(word: &str) -> bool {
    word.split_once('-').is_some_and(|(team, number)| {
        !team.is_empty()
            && team.chars().all(|c| c.is_ascii_alphabetic())
            && !number.is_empty()
            && number.chars().all(|c| c.is_ascii_digit())
    })
}

#[cfg(test)]
mod closes_tests {
    use super::closes;

    #[test]
    #[ix_trace_rs::trace("FR-076-AC-17")]
    fn only_a_closing_word_before_the_identifier_closes_the_ticket() {
        assert!(closes("Closes SWM-1024", "SWM-1024"));
        assert!(closes("fixes: swm-1024.", "SWM-1024"));
        assert!(closes("Closes SWM-1022, SWM-1024 and SWM-1025", "SWM-1025"));
        assert!(!closes("Refs SWM-1024", "SWM-1024"));
        assert!(!closes("Part of SWM-1024. Closes SWM-9.", "SWM-1024"));
        assert!(!closes("Closes SWM-1022\n\nRefs SWM-1024", "SWM-1024"));
        assert!(!closes("Closes SWM-10240", "SWM-1024"));
        assert!(!closes("Closes SWM-9. SWM-1024 stays open.", "SWM-1024"));
        assert!(!closes(
            "Closes SWM-9\n\nSWM-1024 is only related.",
            "SWM-1024"
        ));
        assert!(!closes(
            "Refs SWM-1024; it does not close SWM-1024.",
            "SWM-1024"
        ));
        assert!(!closes("This does not close SWM-1024", "SWM-1024"));
        assert!(closes("Closes SWM-9.\nCloses SWM-1024.", "SWM-1024"));
        assert!(!closes("", "SWM-1024"));
    }
}
