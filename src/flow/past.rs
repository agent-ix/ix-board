// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The pull-request fact source at a past moment. The records `flow check` reads are set back to
//! that moment and given to [`observe`], so a past fact is derived as a present one is. A fact no
//! record places in time is missing with the reason.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::{Value, json};

use super::evaluate::{Subject, name_state};
use super::observe::{self, Evidence, PullRequestRead, Read, observe};
use super::pack::{Pack, time_seconds, time_text};
use super::sources::{Comments, Connection, PageInfo, TICKETS_PER_QUERY, TicketRef};
use crate::fleet::github::{ChangePullRequest, DraftChanges, Push};
use crate::review::ready::{self, Required};
use crate::review::record;
use crate::tracker::GraphQl;
use crate::{Issue, IssueId, WorkflowStateType, WorkspaceSnapshot};

/// The facts read from review records.
const REVIEW_FACTS: [&str; 6] = [
    "review_recorded",
    "findings_resolved",
    "review_passed_at",
    "review_rounds",
    "findings_recorded_at",
    "findings_resolved_at",
];

/// The history and relations of up to [`TICKETS_PER_QUERY`] tickets. Pages are small because
/// Linear bounds the size of an answer.
const TICKETS_QUERY: &str = r#"
query FlowTicketPast($filter: IssueFilter!, $first: Int!) {
  issues(first: $first, filter: $filter, includeArchived: true) {
    nodes {
      id createdAt
      history(first: 50) {
        nodes { createdAt fromState { type } toState { type } }
        pageInfo { hasNextPage endCursor }
      }
      inverseRelations(first: 50) {
        nodes { createdAt type issue { id } }
        pageInfo { hasNextPage endCursor }
      }
    }
  }
}"#;

const TICKET_QUERY: &str = r#"
query FlowTicketPastPage($id: String!, $history: String, $relations: String) {
  issue(id: $id) {
    id createdAt
    history(first: 50, after: $history) {
      nodes { createdAt fromState { type } toState { type } }
      pageInfo { hasNextPage endCursor }
    }
    inverseRelations(first: 50, after: $relations) {
      nodes { createdAt type issue { id } }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;
/// Pages read of one ticket.
const MAX_TICKET_PAGES: usize = 100;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TicketsData {
    issues: Nodes,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Nodes {
    nodes: Vec<TicketRecord>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TicketData {
    issue: Option<TicketRecord>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TicketRecord {
    id: String,
    created_at: String,
    history: Connection<Event>,
    inverse_relations: Connection<Relation>,
}

/// One entry of a ticket's history; the states are null for a change of something else.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Event {
    created_at: String,
    from_state: Option<StateRef>,
    to_state: Option<StateRef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StateRef {
    #[serde(rename = "type")]
    kind: WorkflowStateType,
}

/// A relation another ticket has to this one.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Relation {
    created_at: String,
    #[serde(rename = "type")]
    kind: String,
    issue: TicketRef,
}

/// What Linear recorded of a ticket over time.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(super) struct TicketPast {
    /// Unix seconds of its creation.
    pub created_at: i64,
    /// Its changes of state type, oldest first: when, from and to.
    pub states: Vec<(i64, WorkflowStateType, WorkflowStateType)>,
    /// The tickets that block it, by native id, and since when.
    pub blocked_by: BTreeMap<String, i64>,
}

impl TicketPast {
    /// The state type at `at` and when it was entered, for a ticket that is in `now`. A state it
    /// was created in has no entry time.
    #[implements("FR-078-AC-4")]
    fn state(&self, now: WorkflowStateType, at: i64) -> (WorkflowStateType, Option<i64>) {
        match self.states.iter().rev().find(|(change, ..)| *change <= at) {
            Some((change, _, to)) => (*to, Some(*change)),
            None => (self.states.first().map_or(now, |(_, from, _)| *from), None),
        }
    }
}

fn seconds(text: &str) -> Result<i64, String> {
    time_seconds(text).ok_or_else(|| format!("{text} is not a time"))
}

impl TicketRecord {
    /// Adds the remaining pages of the history and the relations.
    #[implements("FR-078-AC-4")]
    fn complete(mut self, linear: &dyn GraphQl) -> Result<Self, String> {
        let cursor = |page: &PageInfo| page.end_cursor.clone();
        for _ in 0..MAX_TICKET_PAGES {
            if !self.history.page_info.has_next_page
                && !self.inverse_relations.page_info.has_next_page
            {
                return Ok(self);
            }
            let data = linear.call(
                TICKET_QUERY,
                json!({
                    "id": self.id,
                    "history": cursor(&self.history.page_info),
                    "relations": cursor(&self.inverse_relations.page_info),
                }),
            )?;
            let data: TicketData = decoded(data)?;
            let mut page = data.issue.ok_or("Linear no longer has the ticket")?;
            // A list that was complete has nothing after its last cursor. Without a cursor it was
            // empty, and is read again from its start.
            self.history.nodes.append(&mut page.history.nodes);
            self.inverse_relations
                .nodes
                .append(&mut page.inverse_relations.nodes);
            for (page_info, next) in [
                (&mut self.history.page_info, page.history.page_info),
                (
                    &mut self.inverse_relations.page_info,
                    page.inverse_relations.page_info,
                ),
            ] {
                page_info.has_next_page = next.has_next_page;
                if next.end_cursor.is_some() {
                    page_info.end_cursor = next.end_cursor;
                }
            }
        }
        Err(format!(
            "the history of ticket {} has more than {MAX_TICKET_PAGES} pages",
            self.id
        ))
    }

    fn past(self) -> Result<TicketPast, String> {
        let mut states = Vec::new();
        for event in self.history.nodes {
            if let (Some(from), Some(to)) = (event.from_state, event.to_state)
                && from.kind != to.kind
            {
                states.push((seconds(&event.created_at)?, from.kind, to.kind));
            }
        }
        states.sort_by_key(|(at, ..)| *at);
        let mut blocked_by = BTreeMap::new();
        for relation in self.inverse_relations.nodes {
            if relation.kind == "blocks" {
                blocked_by.insert(relation.issue.id, seconds(&relation.created_at)?);
            }
        }
        Ok(TicketPast {
            created_at: seconds(&self.created_at)?,
            states,
            blocked_by,
        })
    }
}

fn decoded<T: serde::de::DeserializeOwned>(data: Value) -> Result<T, String> {
    serde_json::from_value(data).map_err(|error| format!("unexpected tracker response: {error}"))
}

/// The past of each of `tickets`, by native id. A ticket Linear does not have is absent.
#[implements("FR-078-AC-4")]
pub(super) fn ticket_pasts(
    linear: &dyn GraphQl,
    tickets: &BTreeSet<String>,
) -> Result<BTreeMap<String, TicketPast>, String> {
    let tickets = tickets.iter().collect::<Vec<_>>();
    let mut pasts = BTreeMap::new();
    for chunk in tickets.chunks(TICKETS_PER_QUERY) {
        let data = linear.call(
            TICKETS_QUERY,
            json!({ "filter": { "id": { "in": chunk } }, "first": TICKETS_PER_QUERY }),
        )?;
        let data: TicketsData = decoded(data)?;
        for ticket in data.issues.nodes {
            let id = ticket.id.clone();
            pasts.insert(id, ticket.complete(linear)?.past()?);
        }
    }
    Ok(pasts)
}

/// Everything read to rebuild the past of a program's changes.
pub(super) struct Records {
    /// What `flow check` reads.
    pub evidence: Evidence,
    /// The pushes to the head branch of each of its pull requests, in the same order.
    pub pushes: Vec<Read<Vec<Push>>>,
    /// Their draft changes, in the same order.
    pub drafts: Vec<DraftChanges>,
    /// The comments the review records are read from, by native ticket id.
    pub comments: Read<Comments>,
    /// The past of [`involved_tickets`], by native id.
    pub tickets: Read<BTreeMap<String, TicketPast>>,
}

/// The tickets of the pull requests and those that block them, by native id.
pub(super) fn involved_tickets(
    pull_requests: &[PullRequestRead],
    snapshot: &WorkspaceSnapshot,
) -> BTreeSet<String> {
    let issues = snapshot.issues.iter().collect::<Vec<_>>();
    pull_requests
        .iter()
        .flat_map(|read| observe::tickets(&read.pr, &issues))
        .flat_map(|issue| std::iter::once(&issue.id).chain(&issue.blocked_by))
        .map(|id| id.0.clone())
        .collect()
}

/// One change as it was at `at`.
#[derive(Clone, Debug)]
pub(super) struct PastReading {
    /// Unix seconds of the moment.
    pub at: i64,
    /// Its facts and state then.
    pub subject: Subject,
}

/// The records of one change.
struct Change<'a> {
    records: &'a Records,
    /// The review methods the pack requires.
    required: &'a [Required],
    read: &'a PullRequestRead,
    pushes: &'a Read<Vec<Push>>,
    drafts: &'a DraftChanges,
    /// Its tickets, or why they are not known.
    tickets: Result<Vec<&'a Issue>, String>,
    /// Its tickets and those that block them.
    issues: Vec<&'a Issue>,
    /// The comments of each ticket with a record that names it.
    comments: Vec<(&'a String, &'a Vec<crate::MarkerComment>)>,
}

/// The readings of every change of `records` from `since` to the time they were read, each at a
/// moment its facts changed, ordered by change and then time.
#[implements("FR-078-AC-1")]
pub(super) fn readings(pack: &Pack, records: &Records, since: i64) -> Vec<Vec<PastReading>> {
    let issues = records
        .evidence
        .snapshot
        .as_ref()
        .map(|snapshot| snapshot.issues.iter().collect::<Vec<_>>())
        .unwrap_or_default();
    let by_id = issues
        .iter()
        .map(|issue| (&issue.id, *issue))
        .collect::<BTreeMap<_, _>>();
    let required = ready::declared(pack);
    let mut changes = records
        .evidence
        .pull_requests
        .iter()
        .zip(&records.pushes)
        .zip(&records.drafts)
        .map(|((read, pushes), drafts)| {
            Change::new(records, &required, read, pushes, drafts, &issues, &by_id)
        })
        .collect::<Vec<_>>();
    changes.sort_by_key(|change| (&change.read.pr.repository, change.read.pr.number));
    changes
        .iter()
        .map(|change| change.readings(pack, since))
        .collect()
}

impl<'a> Change<'a> {
    fn new(
        records: &'a Records,
        required: &'a [Required],
        read: &'a PullRequestRead,
        pushes: &'a Read<Vec<Push>>,
        drafts: &'a DraftChanges,
        issues: &[&'a Issue],
        by_id: &BTreeMap<&IssueId, &'a Issue>,
    ) -> Self {
        let own = observe::tickets(&read.pr, issues);
        let blocking = own
            .iter()
            .flat_map(|issue| &issue.blocked_by)
            .filter_map(|id| by_id.get(id).copied());
        let mut involved = own.iter().copied().chain(blocking).collect::<Vec<_>>();
        involved.sort_by_key(|issue| &issue.id);
        involved.dedup_by_key(|issue| &issue.id);
        let key = record::pr_key(&format!("{}#{}", read.pr.repository, read.pr.number));
        let comments = records.comments.value.iter().flatten();
        Self {
            records,
            required,
            read,
            pushes,
            drafts,
            tickets: match &records.evidence.snapshot {
                Ok(_) => Ok(own),
                Err(error) => Err(error.clone()),
            },
            issues: involved,
            comments: comments
                .filter(|(_, comments)| {
                    key.as_ref().is_some_and(|key| {
                        comments.iter().any(|comment| comment.body.contains(key))
                    })
                })
                .collect(),
        }
    }

    fn past(&self, id: &IssueId) -> Option<&TicketPast> {
        self.records.tickets.value.as_ref().ok()?.get(&id.0)
    }

    /// The moments from `since` on at which a record of the change begins.
    #[implements("FR-078-AC-1")]
    fn moments(&self, since: i64) -> BTreeSet<i64> {
        let pr = &self.read.pr;
        let mut moments = BTreeSet::from([since, pr.created_at]);
        moments.extend(pr.merged_at);
        moments.extend(self.drafts.changes.iter().map(|(_, at)| *at));
        moments.extend(self.pushes.value.iter().flatten().map(|push| push.at));
        for past in self.issues.iter().filter_map(|issue| self.past(&issue.id)) {
            moments.insert(past.created_at);
            moments.extend(past.states.iter().map(|(at, ..)| *at));
            moments.extend(past.blocked_by.values());
        }
        moments.extend(
            self.comments
                .iter()
                .flat_map(|(_, comments)| *comments)
                .filter_map(posted_at),
        );
        moments.extend(self.escalations().map(|escalation| escalation.filed_at));
        let from = since.max(pr.created_at);
        let until = self.records.evidence.checked_at;
        moments.retain(|at| (from..=until).contains(at));
        moments
    }

    /// The escalations of its tickets.
    fn escalations(&self) -> impl Iterator<Item = &observe::Escalation> {
        let listed = self.records.evidence.escalations.value.iter().flatten();
        listed.filter(|escalation| {
            self.tickets
                .iter()
                .flatten()
                .any(|issue| issue.identifier.eq_ignore_ascii_case(&escalation.ticket))
        })
    }

    #[implements("FR-078-AC-1", "FR-078-AC-6")]
    fn readings(&self, pack: &Pack, since: i64) -> Vec<PastReading> {
        let known = |subject: &Subject| {
            subject
                .facts
                .iter()
                .filter(|(name, _)| *name != "observed_at")
                .map(|(name, fact)| (name.clone(), fact.value))
                .collect::<Vec<_>>()
        };
        let mut readings = Vec::<PastReading>::new();
        for at in self.moments(since) {
            let mut subject = self.at(at);
            name_state(pack, &mut subject);
            let same = readings.last().is_some_and(|last| {
                last.subject.state == subject.state && known(&last.subject) == known(&subject)
            });
            if !same {
                readings.push(PastReading { at, subject });
            }
        }
        readings
    }

    /// The facts at `at`.
    #[implements("FR-078-AC-1", "FR-078-AC-2")]
    fn at(&self, at: i64) -> Subject {
        let mut unknown = Unknown::default();
        let evidence = Evidence {
            checked_at: at,
            pull_requests: vec![self.pull_request(at, &mut unknown)],
            snapshot: self.snapshot(at),
            cancel_times: self.cancel_times(at),
            reviews: Read {
                at: self.records.comments.at,
                value: match &self.records.comments.value {
                    Err(error) => Err(error.clone()),
                    Ok(_) => Ok(self.reviews(at)),
                },
            },
            lanes: Read {
                at: self.records.evidence.lanes.at,
                value: Err("earlier scopes are not kept".to_owned()),
            },
            escalations: self.escalations_at(at, &mut unknown),
        };
        let mut subject = observe(&evidence, self.required).pop().unwrap_or_default();
        for (fact, reason) in unknown.0 {
            subject.facts.remove(fact);
            subject.leave_out(fact, reason);
        }
        subject
    }

    #[implements("FR-078-AC-2", "FR-078-AC-3")]
    fn pull_request(&self, at: i64, unknown: &mut Unknown) -> PullRequestRead {
        let now = &self.read.pr;
        let merged_at = now.merged_at.filter(|merged| *merged <= at);
        if merged_at.is_none() {
            unknown.add(
                ["conflicting"],
                "GitHub keeps no record of earlier conflicts",
            );
        }
        let draft = self.drafts.draft_at(now.draft, at);
        if draft.is_none() {
            unknown.add(
                ["draft", "draft_at", "review_requested_at"],
                "the draft state before the earliest event read is not known",
            );
        }
        let last_push = self.pushes.value.as_ref().map_err(Clone::clone);
        let last_push = last_push.and_then(|pushes| {
            pushes
                .iter()
                .rev()
                .find(|push| push.at <= at)
                .ok_or_else(|| {
                    "the GitHub activity record read does not reach back to that time".to_owned()
                })
        });
        // The pull request's head is the last push's; one after the merge does not move it.
        let latest = self.pushes.value.iter().flatten().next_back();
        let head = match (&last_push, latest) {
            _ if merged_at.is_some() => now.head.clone(),
            (Ok(last), Some(latest)) if *last != latest => last.head.clone(),
            (Ok(_), _) => now.head.clone(),
            (Err(reason), _) => {
                unknown.add(
                    REVIEW_FACTS,
                    &format!("the head at that time is not known: {reason}"),
                );
                now.head.clone()
            }
        };
        PullRequestRead {
            at: self.read.at,
            pr: ChangePullRequest {
                head,
                draft: draft.unwrap_or(now.draft),
                conflicting: None,
                merged_at,
                draft_change: self.drafts.last(at),
                ..now.clone()
            },
            last_push: Read {
                at: self.pushes.at,
                value: last_push.map(|push| push.at),
            },
        }
    }

    /// The tickets of the change and those that block them, as they were at `at`.
    #[implements("FR-078-AC-4")]
    fn snapshot(&self, at: i64) -> Result<WorkspaceSnapshot, String> {
        let own = self.tickets.as_ref().map_err(Clone::clone)?;
        if let Err(error) = &self.records.tickets.value {
            return Err(format!("the ticket history was not read: {error}"));
        }
        let mut issues = Vec::new();
        for issue in &self.issues {
            let Some(past) = self.past(&issue.id) else {
                if own.iter().any(|own| own.id == issue.id) {
                    return Err(format!("Linear gave no history of {}", issue.identifier));
                }
                // A blocking ticket without one counts as not listed.
                continue;
            };
            if past.created_at > at {
                continue;
            }
            let (state_type, entered) = past.state(issue.state_type, at);
            let mut issue = (*issue).clone();
            issue.state_type = state_type;
            if let Some(entered) = entered {
                issue.completed_at = Some(time_text(entered));
            }
            issue.blocked_by = past
                .blocked_by
                .iter()
                .filter(|(_, since)| **since <= at)
                .map(|(id, _)| IssueId(id.clone()))
                .collect();
            issues.push(issue);
        }
        Ok(WorkspaceSnapshot {
            projects: Vec::new(),
            issues,
            fetched_at: self.records.tickets.at,
        })
    }

    /// When each involved ticket that was canceled at `at` had been.
    #[implements("FR-078-AC-4")]
    fn cancel_times(&self, at: i64) -> Read<BTreeMap<String, i64>> {
        let now = &self.records.evidence.cancel_times;
        let mut times = BTreeMap::new();
        for issue in &self.issues {
            let Some(past) = self.past(&issue.id) else {
                continue;
            };
            let created_so = || now.value.as_ref().ok()?.get(&issue.id.0).copied();
            let (_, entered) = past.state(issue.state_type, at);
            if let Some(entered) = entered.or_else(created_so) {
                times.insert(issue.id.0.clone(), entered);
            }
        }
        Read {
            at: self.records.tickets.at,
            value: Ok(times),
        }
    }

    /// The review records posted by `at`.
    #[implements("FR-078-AC-3")]
    fn reviews(&self, at: i64) -> BTreeMap<String, record::Records> {
        self.comments
            .iter()
            .map(|(ticket, comments)| {
                let posted = comments
                    .iter()
                    // A comment without a time cannot be placed, so it stays and is refused.
                    .filter(|comment| posted_at(comment).is_none_or(|posted| posted <= at))
                    .cloned()
                    .collect::<Vec<_>>();
                ((*ticket).clone(), record::read(&posted))
            })
            .collect()
    }

    /// The escalations filed by `at`. One that is resolved now was open when it was filed, and
    /// the relay does not record until when.
    #[implements("FR-078-AC-2")]
    fn escalations_at(&self, at: i64, unknown: &mut Unknown) -> Read<Vec<observe::Escalation>> {
        let now = &self.records.evidence.escalations;
        let value = now.value.as_ref().map_err(Clone::clone).map(|_| {
            self.escalations()
                .filter(|escalation| escalation.filed_at <= at)
                .cloned()
                .map(|mut escalation| {
                    if escalation.resolved && escalation.filed_at == at {
                        escalation.resolved = false;
                    } else if escalation.resolved {
                        unknown.add(
                            ["escalated"],
                            &format!(
                                "the relay does not record when escalation {} was resolved",
                                escalation.id
                            ),
                        );
                    }
                    escalation
                })
                .collect::<Vec<_>>()
        });
        // One that was open for certain decides it, whatever became of another.
        if value
            .iter()
            .flatten()
            .any(|escalation| !escalation.resolved)
        {
            unknown.0.remove("escalated");
        }
        Read { at: now.at, value }
    }
}

/// The facts no record gives for a moment, with the reason.
#[derive(Default)]
struct Unknown(BTreeMap<&'static str, String>);

impl Unknown {
    fn add<const N: usize>(&mut self, facts: [&'static str; N], reason: &str) {
        for fact in facts {
            self.0.insert(fact, reason.to_owned());
        }
    }
}

fn posted_at(comment: &crate::MarkerComment) -> Option<i64> {
    comment.created_at.as_deref().and_then(time_seconds)
}
