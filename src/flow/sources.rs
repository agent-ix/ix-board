// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The live reads of `flow check`: GitHub, the tracker and the relay.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use ix_trace_rs::implements;
use rusqlite::OptionalExtension;
use serde::Deserialize;
use serde_json::{Value, json};

use super::fsl::bounded;
use super::observe::{Escalation, Evidence, PullRequestRead, Read, cancelled_tickets};
use super::pack::{time_seconds, time_text};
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
const PULL_REQUESTS_PER_QUERY: usize = 20;
/// Tickets read by one query.
pub(super) const TICKETS_PER_QUERY: usize = 20;
/// Controller timers fire every five minutes; retain review evidence for an hour so each run
/// does not repeat the same 680-PR lookup. A changed PR head gets a distinct cache key.
const CONTROLLER_REVIEW_TTL_SECONDS: i64 = 3_600;
/// The first words of the comments `review::record::read` reads.
const RECORD_PREFIXES: [&str; 2] = ["<!-- reviewer", "<!-- lead-record"];

/// The review and lead comments of each ticket, by native ticket id.
pub(super) type Comments = BTreeMap<String, Vec<MarkerComment>>;

const COMMENT_TICKETS_QUERY: &str = r#"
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

fn comments<T: serde::de::DeserializeOwned>(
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

/// The comments [`review_records`] reads, by native ticket id.
#[implements("FR-071-AC-6", "FR-078-AC-3")]
pub(super) fn review_comments(
    linear: &dyn GraphQl,
    prs: &[ChangePullRequest],
) -> Result<Comments, String> {
    let is_record = json!(
        RECORD_PREFIXES
            .iter()
            .map(|prefix| json!({ "body": { "startsWith": prefix } }))
            .collect::<Vec<_>>()
    );
    let mut tickets = BTreeSet::new();
    // No record can name a pull request before it exists. The time bound makes the text search
    // cheap, and ordering by creation keeps one old pull request from widening every search.
    let mut keys = prs
        .iter()
        .filter_map(|pr| {
            let key = record::pr_key(&format!("{}#{}", pr.repository, pr.number))?;
            Some((pr.created_at, key))
        })
        .collect::<Vec<_>>();
    keys.sort();
    for chunk in keys.chunks(PULL_REQUESTS_PER_QUERY) {
        let named = chunk
            .iter()
            .map(|(_, key)| json!({ "body": { "contains": key } }))
            .collect::<Vec<_>>();
        let since = chunk.first().map(|(created_at, _)| time_text(*created_at));
        let filter = json!({
            "and": [{ "or": is_record }, { "or": named }],
            "createdAt": { "gte": since },
        });
        let found: Vec<CommentTicket> = comments(linear, COMMENT_TICKETS_QUERY, &filter)?;
        tickets.extend(
            found
                .into_iter()
                .filter_map(|comment| comment.issue.map(|issue| issue.id)),
        );
    }
    let mut bodies = BTreeMap::<String, Vec<MarkerComment>>::new();
    let tickets = tickets.into_iter().collect::<Vec<_>>();
    for chunk in tickets.chunks(TICKETS_PER_QUERY) {
        let filter = json!({ "issue": { "id": { "in": chunk } }, "or": is_record });
        let found: Vec<CommentRecord> = comments(linear, COMMENT_RECORDS_QUERY, &filter)?;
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
    // The workspace snapshot is cache-only for controllers, but review records are not part
    // of that snapshot. Read their bounded, chunked queries so review-gated moves keep the
    // same evidence they have in an interactive plan run.
    let reviews = match linear.as_ref().map_err(Clone::clone) {
        Err(error) => read(Err(error.clone())),
        Ok(linear) if cached_tracker_only => {
            match cached_review_records(linear, &prs, tracker_cache_path) {
                Ok((value, at)) => Read {
                    at,
                    value: Ok(value),
                },
                Err(error) => read(Err(error)),
            }
        }
        Ok(linear) => read(review_records(linear, &prs)),
    };
    Ok(of_changes(
        pull_requests,
        reviews,
        checked_at,
        cached_tracker_only,
        linear,
        tracker_cache_path,
        unavailable,
    ))
}

/// Review records share the workspace SQLite database and have a one-hour controller lifetime.
/// The cache key includes the Linear source namespace, every observed PR identity/head, and the
/// matched ticket update times. A new PR head or ticket update invalidates the cached evidence.
pub(crate) fn cached_review_records(
    linear: &crate::LinearGraphQlSource,
    prs: &[ChangePullRequest],
    cache_path: Option<&std::path::Path>,
) -> Result<(BTreeMap<String, Records>, i64), String> {
    use sha2::{Digest, Sha256};
    let path = cache_path
        .map(std::path::Path::to_owned)
        .map(Ok)
        .unwrap_or_else(crate::default_cache_path)
        .map_err(|error| error.to_string())?;
    let _lock = ControllerReviewCacheLock::acquire(Some(&path))?;
    let service =
        crate::ReadService::open(linear.clone(), &path).map_err(|error| error.to_string())?;
    let snapshot = cached_current_snapshot(&service)?;
    let mut identity = linear.cache_namespace();
    let issues = snapshot.issues.iter().collect::<Vec<_>>();
    for pr in prs {
        identity.push_str(&format!(
            "\n{}#{}:{}:{}",
            pr.repository, pr.number, pr.head, pr.created_at
        ));
        for issue in super::observe::tickets(pr, &issues) {
            identity.push_str(&format!(
                "\n{}:{}",
                issue.id.0,
                issue.updated_at.as_deref().unwrap_or("")
            ));
        }
    }
    let review_key = format!("{:x}", Sha256::digest(identity.as_bytes()));
    let connection = rusqlite::Connection::open(path).map_err(|error| error.to_string())?;
    connection
        .busy_timeout(Duration::from_secs(5))
        .map_err(|error| error.to_string())?;
    connection
        .execute_batch("CREATE TABLE IF NOT EXISTS workspace_review_records (cache_key TEXT NOT NULL, review_key TEXT NOT NULL, fetched_at INTEGER NOT NULL, payload BLOB NOT NULL, PRIMARY KEY(cache_key, review_key));")
        .map_err(|error| error.to_string())?;
    let now = now();
    connection
        .execute(
            "DELETE FROM workspace_review_records WHERE fetched_at < ?1",
            rusqlite::params![now.saturating_sub(CONTROLLER_REVIEW_TTL_SECONDS)],
        )
        .map_err(|error| error.to_string())?;
    let cached = connection
        .query_row(
            "SELECT fetched_at, payload FROM workspace_review_records WHERE cache_key = ?1 AND review_key = ?2",
            rusqlite::params![linear.cache_namespace(), review_key],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, Vec<u8>>(1)?)),
        )
        .optional()
        .map_err(|error| error.to_string())?;
    if let Some((fetched_at, payload)) = cached
        && now.saturating_sub(fetched_at) >= 0
        && now.saturating_sub(fetched_at) < CONTROLLER_REVIEW_TTL_SECONDS
    {
        let comments: Comments =
            serde_json::from_slice(&payload).map_err(|error| error.to_string())?;
        return Ok((records(&comments), fetched_at));
    }
    let comments = review_comments(linear, prs)?;
    let payload = serde_json::to_vec(&comments).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT INTO workspace_review_records(cache_key, review_key, fetched_at, payload) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(cache_key, review_key) DO UPDATE SET fetched_at=excluded.fetched_at, payload=excluded.payload",
            rusqlite::params![linear.cache_namespace(), review_key, now, payload],
        )
        .map_err(|error| error.to_string())?;
    Ok((records(&comments), now))
}

/// Invalidates controller review evidence after a structured review or disposition is posted.
/// This revision is independent of workspace issue enumeration, including tickets absent from
/// the cached workspace snapshot.
pub(crate) fn invalidate_controller_review_cache(
    path: Option<&std::path::Path>,
) -> Result<(), String> {
    ControllerReviewCacheLock::acquire(path)?.invalidate()
}

/// Serializes controller review cache reads, fetches and invalidation with review writes.
/// Writers invalidate while holding this lock before their tracker comment can be committed.
pub(crate) struct ControllerReviewCacheLock {
    path: std::path::PathBuf,
    _lock: crate::cache::RefreshLock,
}

impl ControllerReviewCacheLock {
    pub(crate) fn acquire(path: Option<&std::path::Path>) -> Result<Self, String> {
        let path = path
            .map(std::path::Path::to_owned)
            .map(Ok)
            .unwrap_or_else(crate::default_cache_path)
            .map_err(|error| error.to_string())?;
        let _lock =
            crate::cache::RefreshLock::acquire(&path, None).map_err(|error| error.to_string())?;
        Ok(Self { path, _lock })
    }

    pub(crate) fn invalidate(&self) -> Result<(), String> {
        if !self.path.exists() {
            return Ok(());
        }
        let connection =
            rusqlite::Connection::open(&self.path).map_err(|error| error.to_string())?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(|error| error.to_string())?;
        let exists: bool = connection
            .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='workspace_review_records')",
            [],
            |row| row.get(0),
        )
        .map_err(|error| error.to_string())?;
        if exists {
            connection
                .execute("DELETE FROM workspace_review_records", [])
                .map_err(|error| error.to_string())?;
        }
        Ok(())
    }
}

/// GitHub with this process's credentials.
pub(crate) fn github() -> PullRequestReads {
    PullRequestReads::live(crate::fleet::github::GITHUB_SOURCE_BUDGET)
}

/// What `from` reads of `pull_requests` in the tracker: [`review_records`] or
/// [`review_comments`].
pub(super) fn of_tickets<T>(
    pull_requests: &[PullRequestRead],
    from: fn(&dyn GraphQl, &[ChangePullRequest]) -> Result<T, String>,
) -> Read<T> {
    let prs = pull_requests
        .iter()
        .map(|read| read.pr.clone())
        .collect::<Vec<_>>();
    read(
        LinearGraphQlSource::from_env()
            .map_err(|error| error.to_string())
            .and_then(|linear| from(&linear, &prs)),
    )
}

/// Reads the tracker and the relay for `pull_requests`, whose review records are `reviews`.
#[implements("FR-071-AC-9")]
pub(super) fn of_changes(
    pull_requests: Vec<PullRequestRead>,
    reviews: Read<BTreeMap<String, Records>>,
    checked_at: i64,
    cached_tracker_only: bool,
    linear: Result<crate::LinearGraphQlSource, String>,
    tracker_cache_path: Option<&std::path::Path>,
    unavailable: &mut Vec<Unavailable>,
) -> Evidence {
    let snapshot = linear.clone().and_then(|linear| {
        let service = match tracker_cache_path {
            Some(path) => ReadService::open(linear, path),
            None => ReadService::open_default(linear),
        };
        service
            .map_err(|error| error.to_string())
            .and_then(|service| {
                if cached_tracker_only {
                    cached_current_snapshot(&service)
                } else {
                    let mut service = service;
                    current_snapshot(&mut service)
                }
            })
    });
    let cancelled = snapshot.as_ref().map_or_else(
        |_| BTreeSet::new(),
        |snapshot| cancelled_tickets(&pull_requests, snapshot),
    );
    let cancel_times = read(if cancelled.is_empty() {
        Ok(BTreeMap::new())
    } else {
        linear.and_then(|linear| cancel_times(&linear, &cancelled))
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
