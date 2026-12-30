// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The live reads of `flow check`: GitHub, the tracker and the relay.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::{Value, json};

use super::fsl::bounded;
use super::observe::{Deferred, Escalation, Evidence, PullRequestRead, Read, cancelled_tickets};
use super::pack::{time_seconds, time_text};
use super::review_evidence::Kept;
use super::{FlowCode, FlowError, Unavailable};
use crate::fleet::github::{ChangePullRequest, PullRequestReads, Push};
use crate::fleet::lane_scope;
use crate::retro::sources::{Page, read_all_pages};
use crate::review::record::{self, Records};
use crate::tracker::GraphQl;
use crate::{
    Clock, LinearGraphQlSource, MarkerComment, ReadService, WorkspaceSnapshot, WorkspaceSource,
};

pub(super) const RELAY_TIMEOUT: Duration = Duration::from_secs(10);

/// Optional tracker transport and cache policy for one observation. Production callers use the
/// process-configured Linear source and default cache path; controller observations set the
/// cache-only policy.
#[derive(Clone, Copy, Default)]
pub(crate) struct TrackerObservation<'a> {
    pub(crate) cached_only: bool,
    pub(crate) linear_source: Option<&'a crate::LinearGraphQlSource>,
    pub(crate) cache_path: Option<&'a std::path::Path>,
}
/// Pull requests named in one comment filter.
pub(super) const PULL_REQUESTS_PER_QUERY: usize = 20;
/// Tickets read by one query.
pub(super) const TICKETS_PER_QUERY: usize = 20;
/// The first words of the comments `review::record::read` reads.
const RECORD_PREFIXES: [&str; 2] = ["<!-- reviewer", "<!-- lead-record"];

/// The review and lead comments of each ticket, by native ticket id.
pub(super) type Comments = BTreeMap<String, Vec<MarkerComment>>;

pub(super) const COMMENT_TICKETS_QUERY: &str = r#"
query FlowReviewTickets($after: String, $filter: CommentFilter!) {
  comments(first: 100, after: $after, filter: $filter) {
    nodes { issue { id } }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const COMMENT_RECORDS_QUERY: &str = r#"
query FlowReviewRecords($after: String, $filter: CommentFilter!) {
  comments(first: 100, after: $after, filter: $filter) {
    nodes { id createdAt body issue { id } }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const CANCEL_TIMES_QUERY: &str = r#"
query FlowCancelTimes($after: String, $filter: IssueFilter!) {
  issues(first: 100, after: $after, filter: $filter, includeArchived: true) {
    nodes { id canceledAt }
    pageInfo { hasNextPage endCursor }
  }
}"#;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IssueData {
    issues: Connection<CancelRecord>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CancelRecord {
    id: String,
    canceled_at: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CommentData<T> {
    comments: Connection<T>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Connection<T> {
    pub(super) nodes: Vec<T>,
    pub(super) page_info: PageInfo,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct PageInfo {
    pub(super) has_next_page: bool,
    pub(super) end_cursor: Option<String>,
}

/// The ticket a comment is on; absent for a comment on something else.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TicketRef {
    pub(super) id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CommentTicket {
    issue: Option<TicketRef>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CommentRecord {
    id: String,
    created_at: String,
    body: String,
    issue: Option<TicketRef>,
}

pub(super) fn comments<T: serde::de::DeserializeOwned>(
    linear: &dyn GraphQl,
    query: &str,
    filter: &Value,
) -> Result<Vec<T>, String> {
    read_all_pages(|after| {
        let data = linear.call(query, json!({ "after": after, "filter": filter }))?;
        let data: CommentData<T> = serde_json::from_value(data)
            .map_err(|error| format!("unexpected tracker response: {error}"))?;
        Ok(Page {
            items: data.comments.nodes,
            has_next: data.comments.page_info.has_next_page,
            cursor: data.comments.page_info.end_cursor,
        })
    })
}

/// The review and lead records of every ticket with a record that names one of `prs`, by native
/// ticket id. Whole tickets are read, because SR id ownership and disposition binding depend on
/// the ticket's other records.
#[implements("FR-071-AC-6")]
pub(crate) fn review_records(
    linear: &dyn GraphQl,
    prs: &[ChangePullRequest],
) -> Result<BTreeMap<String, Records>, String> {
    review_comments(linear, prs).map(|comments| records(&comments))
}

/// The records in the comments of each ticket.
pub(super) fn records(comments: &Comments) -> BTreeMap<String, Records> {
    comments
        .iter()
        .map(|(ticket, comments)| (ticket.clone(), record::read(comments)))
        .collect()
}

/// The filter that a comment is a record [`record::read`] reads.
pub(super) fn is_record() -> Value {
    json!(
        RECORD_PREFIXES
            .iter()
            .map(|prefix| json!({ "body": { "startsWith": prefix } }))
            .collect::<Vec<_>>()
    )
}

/// The filter of the records that name one of `pulls`, the oldest of them created at `since`. No
/// record can name a pull request before it exists, and the time bound makes the text search
/// cheap.
pub(super) fn search_filter(pulls: &[String], since: Option<i64>) -> Value {
    let named = pulls
        .iter()
        .map(|key| json!({ "body": { "contains": key } }))
        .collect::<Vec<_>>();
    json!({
        "and": [{ "or": is_record() }, { "or": named }],
        "createdAt": { "gte": since.map(time_text) },
    })
}

/// The filter of every record on one of `tickets`.
pub(super) fn records_filter(tickets: &[String]) -> Value {
    json!({ "issue": { "id": { "in": tickets } }, "or": is_record() })
}

/// The comments [`review_records`] reads, by native ticket id.
#[implements("FR-071-AC-6", "FR-078-AC-3")]
pub(super) fn review_comments(
    linear: &dyn GraphQl,
    prs: &[ChangePullRequest],
) -> Result<Comments, String> {
    // Ordering by creation keeps one old pull request from widening every search.
    let mut keys = prs
        .iter()
        .filter_map(|pr| {
            let key = record::pr_key(&format!("{}#{}", pr.repository, pr.number))?;
            Some((pr.created_at, key))
        })
        .collect::<Vec<_>>();
    keys.sort();
    let mut tickets = BTreeSet::new();
    for chunk in keys.chunks(PULL_REQUESTS_PER_QUERY) {
        let pulls = chunk.iter().map(|(_, key)| key.clone()).collect::<Vec<_>>();
        let filter = search_filter(&pulls, chunk.first().map(|(created_at, _)| *created_at));
        let found: Vec<CommentTicket> = comments(linear, COMMENT_TICKETS_QUERY, &filter)?;
        tickets.extend(
            found
                .into_iter()
                .filter_map(|comment| comment.issue.map(|issue| issue.id)),
        );
    }
    let tickets = tickets.into_iter().collect::<Vec<_>>();
    let mut bodies = Comments::new();
    for chunk in tickets.chunks(TICKETS_PER_QUERY) {
        let found: Vec<CommentRecord> =
            comments(linear, COMMENT_RECORDS_QUERY, &records_filter(chunk))?;
        for comment in found {
            if let Some(ticket) = comment.issue {
                bodies.entry(ticket.id).or_default().push(MarkerComment {
                    id: Some(comment.id),
                    created_at: Some(comment.created_at),
                    body: comment.body,
                });
            }
        }
    }
    Ok(bodies)
}

/// When each of `tickets` was canceled, in Unix seconds by native ticket id. A ticket without a
/// recorded time is absent.
#[implements("FR-071-AC-5")]
pub(super) fn cancel_times(
    linear: &dyn GraphQl,
    tickets: &BTreeSet<String>,
) -> Result<BTreeMap<String, i64>, String> {
    let tickets = tickets.iter().collect::<Vec<_>>();
    let mut times = BTreeMap::new();
    for chunk in tickets.chunks(TICKETS_PER_QUERY) {
        let filter = json!({ "id": { "in": chunk } });
        let found: Vec<CancelRecord> = read_all_pages(|after| {
            let data = linear.call(
                CANCEL_TIMES_QUERY,
                json!({ "after": after, "filter": filter }),
            )?;
            let data: IssueData = serde_json::from_value(data)
                .map_err(|error| format!("unexpected tracker response: {error}"))?;
            Ok(Page {
                items: data.issues.nodes,
                has_next: data.issues.page_info.has_next_page,
                cursor: data.issues.page_info.end_cursor,
            })
        })?;
        times.extend(found.into_iter().filter_map(|ticket| {
            let at = time_seconds(ticket.canceled_at.as_deref()?)?;
            Some((ticket.id, at))
        }));
    }
    Ok(times)
}

pub(super) fn now() -> i64 {
    crate::work_scope::now_ms().div_euclid(1000)
}

pub(super) fn read<T>(value: Result<T, String>) -> Read<T> {
    Read { at: now(), value }
}

/// The escalations of the relay. An entry that does not decode could name any
/// ticket, so one makes the whole list unreadable.
fn escalations(relay: &mut relay_core::Relay) -> Result<Vec<Escalation>, String> {
    let listed = relay
        .list(None)
        .map_err(|error| format!("relay escalations: {error}"))?;
    if let Some((id, error)) = listed.rejected.first() {
        return Err(format!("escalation {id} does not decode: {error}"));
    }
    Ok(listed
        .escalations
        .into_iter()
        .map(|escalation| Escalation {
            filed_at: escalation.filing.created_at_ms.div_euclid(1000),
            resolved: escalation.status == relay_core::EscalationStatus::Resolved,
            id: escalation.id.to_string(),
            ticket: escalation.filing.ticket.as_str().to_owned(),
        })
        .collect())
}

/// The open pull requests of `repositories` and those merged since, each with the time it was
/// read. A repository that cannot be read is listed in `unavailable`.
#[implements("FR-071-AC-9")]
pub(crate) fn listed(
    github: &PullRequestReads,
    repositories: &[String],
    merged_since: i64,
    unavailable: &mut Vec<Unavailable>,
) -> Result<Vec<(i64, ChangePullRequest)>, FlowError> {
    let scans = bounded(repositories.len(), |index| {
        let scan = github.change_pull_requests(&repositories[index], merged_since);
        (now(), scan)
    });
    let mut found = Vec::new();
    let mut failed = 0;
    for (repository, (at, scan)) in repositories.iter().zip(scans) {
        match scan {
            Ok(prs) => found.extend(prs.into_iter().map(|pr| (at, pr))),
            Err(reason) => {
                failed += 1;
                unavailable.push(Unavailable {
                    source: format!("GitHub pull requests of {repository}"),
                    reason,
                });
            }
        }
    }
    if failed == repositories.len() {
        let reason = unavailable
            .last()
            .map_or("the program names no repository", |last| {
                last.reason.as_str()
            });
        return Err(FlowError::new(
            FlowCode::Source,
            format!("no repository could be read: {reason}"),
        ));
    }
    Ok(found)
}

/// The recorded pushes to the head branch of each pull request, oldest first; never empty.
#[implements("FR-071-AC-5", "FR-078-AC-3")]
pub(super) fn pushes(
    github: &PullRequestReads,
    listed: &[(i64, ChangePullRequest)],
) -> Vec<Read<Vec<Push>>> {
    bounded(listed.len(), |index| {
        let pr = &listed[index].1;
        read(match &pr.head_repository {
            None => Err("the head repository was deleted".to_owned()),
            Some(head) => {
                github
                    .pushes(head, &pr.head_ref)
                    .and_then(|pushes| match pushes.is_empty() {
                        true => Err("the GitHub activity record has no push".into()),
                        false => Ok(pushes),
                    })
            }
        })
    })
}

/// Each pull request with the last of its pushes.
pub(super) fn with_last_push(
    listed: Vec<(i64, ChangePullRequest)>,
    pushes: &[Read<Vec<Push>>],
) -> Vec<PullRequestRead> {
    listed
        .into_iter()
        .zip(pushes)
        .map(|((at, pr), pushes)| PullRequestRead {
            at,
            pr,
            last_push: Read {
                at: pushes.at,
                value: pushes.value.clone().and_then(|pushes| {
                    pushes
                        .last()
                        .map(|push| push.at)
                        .ok_or_else(|| "the GitHub activity record has no push".to_owned())
                }),
            },
        })
        .collect()
}

/// The pull requests of `repositories` with their last push. A repository that cannot be read
/// is listed in `unavailable`.
#[implements("FR-071-AC-9")]
pub(super) fn pull_requests(
    github: &PullRequestReads,
    repositories: &[String],
    merged_since: i64,
    unavailable: &mut Vec<Unavailable>,
) -> Result<Vec<PullRequestRead>, FlowError> {
    let found = listed(github, repositories, merged_since, unavailable)?;
    let pushes = pushes(github, &found);
    Ok(with_last_push(found, &pushes))
}

/// The tracker snapshot, when it is a reading of the tracker. The service answers a failed or
/// refused read with its last copy, however old; that copy is not a reading.
#[implements("FR-071-AC-7", "FR-071-AC-9")]
pub(crate) fn current_snapshot<S: WorkspaceSource, C: Clock>(
    service: &mut ReadService<S, C>,
) -> Result<WorkspaceSnapshot, String> {
    let snapshot = service
        .workspace_snapshot()
        .map_err(|error| error.to_string())?;
    match service.cache_freshness() {
        Some(freshness) if !freshness.stale => Ok(snapshot),
        freshness => Err(format!(
            "{}; the last copy is from {}",
            freshness
                .and_then(|freshness| freshness.failure_reason.as_deref())
                .unwrap_or("the age of the cached copy is not known"),
            time_text(snapshot.fetched_at)
        )),
    }
}

/// The sources of `evidence` that were not read.
#[implements("FR-071-AC-9")]
pub(super) fn unread(evidence: &Evidence) -> Vec<Unavailable> {
    [
        ("Linear tickets", evidence.snapshot.as_ref().err()),
        (
            "Linear cancel times",
            evidence.cancel_times.value.as_ref().err(),
        ),
        (
            "Linear review records",
            evidence.reviews.value.as_ref().err(),
        ),
        ("relay lane scopes", evidence.lanes.value.as_ref().err()),
        (
            "relay escalations",
            evidence.escalations.value.as_ref().err(),
        ),
    ]
    .into_iter()
    .filter_map(|(source, error)| {
        Some(Unavailable {
            source: source.to_owned(),
            reason: error?.clone(),
        })
    })
    .collect()
}

/// Reads every source once. A source that fails is listed in `unavailable`, and its facts are
/// missing.
#[implements("FR-071-AC-9")]
pub(super) fn live(
    github: &PullRequestReads,
    repositories: &[String],
    checked_at: i64,
    merged_within: i64,
    cached_tracker_only: bool,
    linear_source: Option<&crate::LinearGraphQlSource>,
    tracker_cache_path: Option<&std::path::Path>,
    unavailable: &mut Vec<Unavailable>,
) -> Result<Evidence, FlowError> {
    let pull_requests = pull_requests(
        github,
        repositories,
        checked_at.saturating_sub(merged_within),
        unavailable,
    )?;
    let linear = linear_source.cloned().map(Ok).unwrap_or_else(|| {
        crate::LinearGraphQlSource::from_env().map_err(|error| error.to_string())
    });
    let prs = pull_requests
        .iter()
        .map(|read| read.pr.clone())
        .collect::<Vec<_>>();
    let mut deferred = Deferred::default();
    let reviews = read(
        linear
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|linear| kept_reviews(linear, &prs, cached_tracker_only, tracker_cache_path))
            .map(|(records, pulls)| {
                deferred.reviews = pulls;
                records
            }),
    );
    Ok(of_changes(
        pull_requests,
        reviews,
        deferred,
        checked_at,
        cached_tracker_only,
        linear,
        tracker_cache_path,
        unavailable,
    ))
}

/// The review records of `prs`, brought up to date from the tracker, and the pull requests this
/// run has no request left to answer for.
///
/// A controller whose workspace snapshot is not current makes no move that needs the tracker, so
/// it asks the tracker nothing.
#[implements("FR-071-AC-15", "FR-076-AC-29")]
pub(crate) fn kept_reviews(
    linear: &LinearGraphQlSource,
    prs: &[ChangePullRequest],
    cached_tracker_only: bool,
    cache_path: Option<&std::path::Path>,
) -> Result<(BTreeMap<String, Records>, BTreeSet<String>), String> {
    // Opening the service creates the cache database with its permissions.
    let service = tracker_service(linear.clone(), cache_path)?;
    if cached_tracker_only {
        cached_current_snapshot(&service)?;
    }
    drop(service);
    with_kept(linear, cache_path, |kept| kept.review_comments(prs))
        .map(|found| (records(&found.comments), found.deferred))
}

fn tracker_service(
    linear: LinearGraphQlSource,
    cache_path: Option<&std::path::Path>,
) -> Result<ReadService<LinearGraphQlSource>, String> {
    match cache_path {
        Some(path) => ReadService::open(linear, path),
        None => ReadService::open_default(linear),
    }
    .map_err(|error| error.to_string())
}

/// Runs `with` on the evidence kept beside the workspace snapshot at `cache_path`.
fn with_kept<T>(
    linear: &LinearGraphQlSource,
    cache_path: Option<&std::path::Path>,
    with: impl FnOnce(&mut Kept<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let path = cache_path
        .map_or_else(crate::default_cache_path, |path| Ok(path.to_owned()))
        .map_err(|error| error.to_string())?;
    let namespace = linear.cache_namespace();
    let budget = linear.observation_budget();
    let left = || budget.as_ref().map_or(usize::MAX, |budget| budget.left());
    with(&mut Kept::open(linear, &left, &namespace, &path, now())?)
}

/// GitHub with this process's credentials.
pub(crate) fn github() -> PullRequestReads {
    PullRequestReads::live(crate::fleet::github::GITHUB_SOURCE_BUDGET)
}

/// Reads the tracker and the relay for `pull_requests`, whose review records are `reviews`.
#[implements("FR-071-AC-9")]
pub(super) fn of_changes(
    pull_requests: Vec<PullRequestRead>,
    reviews: Read<BTreeMap<String, Records>>,
    mut deferred: Deferred,
    checked_at: i64,
    cached_tracker_only: bool,
    linear: Result<crate::LinearGraphQlSource, String>,
    tracker_cache_path: Option<&std::path::Path>,
    unavailable: &mut Vec<Unavailable>,
) -> Evidence {
    let snapshot = linear.clone().and_then(|linear| {
        let mut service = tracker_service(linear, tracker_cache_path)?;
        if cached_tracker_only {
            cached_current_snapshot(&service)
        } else {
            current_snapshot(&mut service)
        }
    });
    let cancelled = snapshot.as_ref().map_or_else(
        |_| BTreeMap::new(),
        |snapshot| cancelled_tickets(&pull_requests, snapshot),
    );
    let cancel_times = read(if cancelled.is_empty() {
        Ok(BTreeMap::new())
    } else {
        linear.and_then(|linear| {
            let (times, left) = with_kept(&linear, tracker_cache_path, |kept| {
                kept.cancel_times(&cancelled)
            })?;
            deferred.cancel_times = left;
            Ok(times)
        })
    });
    let (lanes, escalations) = match lane_scope::connect(RELAY_TIMEOUT) {
        Ok(mut relay) => (
            read(lane_scope::read_ticket_lists(&mut relay)),
            read(escalations(&mut relay)),
        ),
        Err(error) => (read(Err(error.clone())), read(Err(error))),
    };
    let evidence = Evidence {
        checked_at,
        pull_requests,
        snapshot,
        cancel_times,
        reviews,
        deferred,
        lanes,
        escalations,
    };
    unavailable.extend(unread(&evidence));
    evidence
}

/// A plan controller is an observer: it may use the shared workspace snapshot, but must never
/// start a full Linear refresh as a side effect of evaluating the plan. An absent, stale, or
/// future-dated snapshot leaves tracker facts unavailable for this pass.
pub(crate) fn cached_current_snapshot<S: WorkspaceSource, C: Clock>(
    service: &ReadService<S, C>,
) -> Result<WorkspaceSnapshot, String> {
    let snapshot = service
        .cached_workspace_snapshot()
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "no cached tracker snapshot".to_owned())?;
    let age = now().saturating_sub(snapshot.fetched_at);
    let ttl = crate::cache::ordinary_ttl().map_err(|error| error.to_string())?;
    if !(0..=ttl).contains(&age) {
        return Err(format!(
            "cached tracker snapshot is stale ({} seconds old)",
            age
        ));
    }
    Ok(snapshot)
}
