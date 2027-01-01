// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Batched GitHub GraphQL reads of pull-request facts for one fleet tick.
//!
//! The tick's stale-PR reader and its host-output reader both need per-PR facts. Each PR is read
//! once per tick through [`PullRequestReads`], fifty PRs to a query, and the open-PR title and
//! branch scan reads every configured repository in one query per page.

mod changes;
mod drafts;
mod files;
pub(crate) mod history;
pub(crate) mod selected;

pub use changes::{ChangePullRequest, Push};
pub use drafts::DraftChanges;
pub use files::MarkdownFile;

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::{Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// GitHub's GraphQL endpoint.
pub const GITHUB_GRAPHQL_URL: &str = "https://api.github.com/graphql";

/// Pull requests answered by one GraphQL query.
const PULL_REQUESTS_PER_QUERY: usize = 50;
/// Commits read per pull request, newest last.
const COMMITS_PER_PULL_REQUEST: usize = 100;
/// Latest reviews read per pull request.
const REVIEWS_PER_PULL_REQUEST: usize = 20;
/// Latest comments read per review.
const COMMENTS_PER_REVIEW: usize = 20;
/// Bound on open-PR scan pages per repository.
const MAX_SCAN_PAGES: usize = 100;
/// Total budget for the GitHub reads used by one guarded plan reconciliation.
pub const GITHUB_SOURCE_BUDGET: Duration = Duration::from_secs(15);

const USER_AGENT: &str = "ix-board (https://github.com/agent-ix/ix-board)";

/// One GitHub pull request named by a `https://github.com/<owner>/<name>/pull/<n>` URL.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PullRequestKey {
    pub(crate) owner: String,
    pub(crate) name: String,
    pub(crate) number: u64,
}

#[implements("FR-041-AC-25")]
pub(crate) fn parse_pull_request_url(url: &str) -> Result<PullRequestKey, String> {
    let rest = url
        .strip_prefix("https://github.com/")
        .ok_or_else(|| "unsupported pull request URL".to_owned())?;
    let parts = rest.split('/').collect::<Vec<_>>();
    let [owner, name, "pull", number] = parts.as_slice() else {
        return Err("malformed pull request URL".to_owned());
    };
    let number = number
        .parse::<u64>()
        .map_err(|_| "malformed pull request URL".to_owned())?;
    if !valid_repository_part(owner) || !valid_repository_part(name) {
        return Err("malformed pull request URL".to_owned());
    }
    Ok(PullRequestKey {
        owner: (*owner).to_owned(),
        name: (*name).to_owned(),
        number,
    })
}

fn valid_repository_part(part: &str) -> bool {
    !part.is_empty()
        && part
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

/// The facts the fleet tick reads from one pull request.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PullRequestSnapshot {
    head_ref_oid: String,
    state: String,
    merged_at: Option<String>,
    commits: CommitConnection,
    reviews: ReviewConnection,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CommitConnection {
    total_count: u64,
    nodes: Vec<CommitNode>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct CommitNode {
    commit: Commit,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Commit {
    oid: String,
    authored_date: String,
    committed_date: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReviewConnection {
    total_count: u64,
    nodes: Vec<Review>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Review {
    submitted_at: Option<String>,
    comments: ReviewCommentConnection,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReviewCommentConnection {
    total_count: u64,
    nodes: Vec<ReviewComment>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReviewComment {
    created_at: String,
    updated_at: String,
}

#[implements("FR-041-AC-25")]
fn parse_time_ms(value: &str) -> Result<i64, String> {
    chrono::DateTime::parse_from_rfc3339(value)
        .map(|time| time.timestamp_millis())
        .map_err(|error| format!("GitHub timestamp: {error}"))
}

impl PullRequestSnapshot {
    /// The latest of the head commit's committer time and the review and review-comment times.
    /// When the read holds only part of the reviews or of one review's comments, the activity is
    /// unavailable: an unread review could be the latest activity.
    #[implements("FR-041-AC-25")]
    pub fn last_activity_ms(&self) -> Result<i64, String> {
        let head = self
            .commits
            .nodes
            .iter()
            .find(|node| node.commit.oid == self.head_ref_oid)
            .ok_or_else(|| "GitHub pull request response omitted the head commit".to_owned())?;
        let truncated = |total: u64, read: usize| total > read as u64;
        if truncated(self.reviews.total_count, self.reviews.nodes.len())
            || self
                .reviews
                .nodes
                .iter()
                .any(|review| truncated(review.comments.total_count, review.comments.nodes.len()))
        {
            return Err("reviews_truncated".to_owned());
        }
        let mut latest = parse_time_ms(&head.commit.committed_date)?;
        for review in &self.reviews.nodes {
            let times = review.submitted_at.iter().chain(
                review
                    .comments
                    .nodes
                    .iter()
                    .flat_map(|comment| [&comment.created_at, &comment.updated_at].into_iter()),
            );
            for time in times.filter_map(|time| parse_time_ms(time).ok()) {
                latest = latest.max(time);
            }
        }
        Ok(latest)
    }

    /// Whether the pull request is open: neither merged nor closed.
    #[implements("FR-041-AC-25")]
    pub fn is_open(&self) -> bool {
        self.state == "OPEN"
    }

    /// Merge time in Unix seconds, `None` while unmerged.
    #[implements("FR-041-AC-10")]
    pub fn merged_at_secs(&self) -> Result<Option<i64>, String> {
        self.merged_at
            .as_deref()
            .map(|time| parse_time_ms(time).map(|ms| ms.div_euclid(1000)))
            .transpose()
    }

    /// Commits authored in `start..=end` (Unix seconds). Author dates are not ordered, so when the
    /// read holds only part of the commit list the count is unavailable rather than short.
    #[implements("FR-041-AC-10")]
    pub fn commits_between(&self, start: i64, end: i64) -> Result<u64, String> {
        if self.commits.total_count > self.commits.nodes.len() as u64 {
            return Err("GitHub commit list exceeded the batched read bound".to_owned());
        }
        let mut count = 0_u64;
        for node in &self.commits.nodes {
            let authored = parse_time_ms(&node.commit.authored_date)?.div_euclid(1000);
            if (start..=end).contains(&authored) {
                count = count.saturating_add(1);
            }
        }
        Ok(count)
    }
}

/// One open pull request from the repository title and branch scan.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OpenPullRequest {
    /// Web URL of the pull request.
    pub url: String,
    /// Pull request title.
    pub title: String,
    /// Head branch name.
    pub head_ref_name: String,
}

/// Top-level GraphQL response. GitHub adds fields to error objects, so they are read loosely.
#[derive(Deserialize)]
struct GraphQlResponse {
    #[serde(default)]
    data: Option<serde_json::Map<String, Value>>,
    #[serde(default)]
    errors: Vec<GraphQlError>,
    #[serde(skip)]
    rate_limit_reset_at: Option<i64>,
}

impl GraphQlResponse {
    fn error_message(&self, message: &str) -> String {
        let error = format!("GitHub GraphQL error: {message}");
        if message.to_ascii_lowercase().contains("rate limit") {
            if let Some(reset_at) = self.rate_limit_reset_at {
                return format!("{error}; GitHub quota resets at {}", utc_time(reset_at));
            }
            return format!("{error}; GitHub did not provide a quota reset time");
        }
        error
    }
}

#[derive(Deserialize)]
struct GraphQlError {
    message: String,
    #[serde(default)]
    path: Vec<Value>,
}

/// GitHub GraphQL transport with a bearer token.
struct GraphQl {
    client: reqwest::blocking::Client,
    endpoint: String,
    token: String,
    deadline: Instant,
}

impl GraphQl {
    pub(super) fn remaining(&self) -> Result<Duration, String> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            Err("GitHub read exceeded its shared source budget".to_owned())
        } else {
            Ok(remaining)
        }
    }

    #[implements("FR-041-AC-25", "FR-076-AC-28")]
    fn post(&self, query: &str) -> Result<GraphQlResponse, String> {
        let remaining = crate::source::operation::github_timeout(self.remaining()?)?;
        let response = self
            .client
            .post(&self.endpoint)
            .timeout(remaining)
            .bearer_auth(&self.token)
            .header(reqwest::header::USER_AGENT, USER_AGENT)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .json(&serde_json::json!({ "query": query }))
            .send()
            .map_err(|error| format!("GitHub GraphQL read: {error}"))?;
        let status = response.status();
        let reset_at = rate_limit_reset_at(response.headers(), crate::work_scope::now_ms() / 1000);
        if !status.is_success() {
            return Err(http_error("GraphQL read", status, response.headers()));
        }
        let mut body: GraphQlResponse = response
            .json()
            .map_err(|error| format!("GitHub GraphQL response: {error}"))?;
        body.rate_limit_reset_at = reset_at;
        Ok(body)
    }
}

fn rate_limit_reset_at(headers: &reqwest::header::HeaderMap, now: i64) -> Option<i64> {
    headers
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<i64>().ok())
        .and_then(|seconds| now.checked_add(seconds))
        .or_else(|| {
            headers
                .get("x-ratelimit-reset")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.parse::<i64>().ok())
        })
}

pub(super) fn http_error(
    what: &str,
    status: reqwest::StatusCode,
    headers: &reqwest::header::HeaderMap,
) -> String {
    let error = format!("GitHub {what}: HTTP {status}");
    let retry_after = headers.get(reqwest::header::RETRY_AFTER).is_some();
    let exhausted = headers
        .get("x-ratelimit-remaining")
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value == "0");
    if (status == reqwest::StatusCode::TOO_MANY_REQUESTS || retry_after || exhausted)
        && let Some(reset_at) = rate_limit_reset_at(headers, crate::work_scope::now_ms() / 1000)
    {
        return format!("{error}; GitHub quota resets at {}", utc_time(reset_at));
    }
    error
}

fn utc_time(seconds: i64) -> String {
    chrono::DateTime::<chrono::Utc>::from_timestamp(seconds, 0)
        .map_or_else(|| format!("unix:{seconds}"), |time| time.to_rfc3339())
}

fn string_literal(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

#[implements("FR-041-AC-25")]
fn pull_request_query(keys: &[PullRequestKey]) -> (String, BTreeMap<(usize, usize), usize>) {
    let mut repositories = BTreeMap::<(&str, &str), Vec<(usize, u64)>>::new();
    for (index, key) in keys.iter().enumerate() {
        repositories
            .entry((key.owner.as_str(), key.name.as_str()))
            .or_default()
            .push((index, key.number));
    }
    let mut query = String::from("query {");
    let mut aliases = BTreeMap::new();
    for (repository, ((owner, name), pulls)) in repositories.into_iter().enumerate() {
        query.push_str(&format!(
            " r{repository}: repository(owner: {}, name: {}) {{",
            string_literal(owner),
            string_literal(name)
        ));
        for (pull, (index, number)) in pulls.into_iter().enumerate() {
            aliases.insert((repository, pull), index);
            query.push_str(&format!(
                " p{pull}: pullRequest(number: {number}) {{ ...Facts }}"
            ));
        }
        query.push_str(" }");
    }
    query.push_str(&format!(
        " }} fragment Facts on PullRequest {{ headRefOid state mergedAt \
         commits(last: {COMMITS_PER_PULL_REQUEST}) {{ totalCount nodes {{ commit {{ oid authoredDate committedDate }} }} }} \
         reviews(last: {REVIEWS_PER_PULL_REQUEST}) {{ totalCount nodes {{ submittedAt \
         comments(last: {COMMENTS_PER_REVIEW}) {{ totalCount nodes {{ createdAt updatedAt }} }} }} }} }}"
    ));
    (query, aliases)
}

/// Decodes one batched answer: a PR is available only when its node decodes and no GraphQL
/// error names it, its repository or the whole query.
#[implements("FR-041-AC-25")]
fn decode_pull_requests(
    response: GraphQlResponse,
    aliases: &BTreeMap<(usize, usize), usize>,
    count: usize,
) -> Vec<Result<PullRequestSnapshot, String>> {
    let alias_index = |value: Option<&Value>, prefix: char| {
        value
            .and_then(Value::as_str)
            .and_then(|alias| alias.strip_prefix(prefix))
            .and_then(|index| index.parse::<usize>().ok())
    };
    let mut query_error = None;
    let mut repository_errors = BTreeMap::<usize, String>::new();
    let mut pull_errors = BTreeMap::<(usize, usize), String>::new();
    for error in &response.errors {
        let message = response.error_message(&error.message);
        match (
            alias_index(error.path.first(), 'r'),
            alias_index(error.path.get(1), 'p'),
        ) {
            (Some(repository), Some(pull)) => {
                pull_errors.entry((repository, pull)).or_insert(message);
            }
            (Some(repository), None) => {
                repository_errors.entry(repository).or_insert(message);
            }
            _ => {
                query_error.get_or_insert(message);
            }
        }
    }
    let mut results = (0..count)
        .map(|_| Err("GitHub GraphQL response omitted the pull request".to_owned()))
        .collect::<Vec<_>>();
    for (&(repository, pull), &index) in aliases {
        let Some(slot) = results.get_mut(index) else {
            continue;
        };
        if let Some(error) = query_error
            .as_ref()
            .or_else(|| repository_errors.get(&repository))
            .or_else(|| pull_errors.get(&(repository, pull)))
        {
            *slot = Err(error.clone());
            continue;
        }
        let node = response
            .data
            .as_ref()
            .and_then(|data| data.get(&format!("r{repository}")))
            .and_then(|repository| repository.get(format!("p{pull}")))
            .filter(|node| !node.is_null());
        if let Some(node) = node {
            *slot = PullRequestSnapshot::deserialize(node)
                .map_err(|error| format!("GitHub pull request response: {error}"));
        }
    }
    results
}

enum Slot {
    Pending,
    Done(Result<PullRequestSnapshot, String>),
}

/// Pull-request facts read at most once per tick, shared by every reader in the tick.
pub struct PullRequestReads {
    graphql: Result<GraphQl, String>,
    slots: Mutex<BTreeMap<String, Slot>>,
    done: Condvar,
    /// End of the source budget; a reader waiting on another reader's read stops here.
    deadline: Instant,
    /// Activity records already read, kept between runs by [`Self::live`].
    push_cache: changes::PushCache,
}

/// The slots one reader claimed. Dropping it, after an answer, an error or a panic, marks every
/// claimed slot still pending as unavailable and wakes the waiters.
struct Claim<'a> {
    reads: &'a PullRequestReads,
    urls: Vec<String>,
}

impl Drop for Claim<'_> {
    fn drop(&mut self) {
        let mut slots = self
            .reads
            .slots
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for url in &self.urls {
            if let Some(slot @ Slot::Pending) = slots.get_mut(url) {
                *slot = Slot::Done(Err(
                    "GitHub pull request reader stopped before answering".to_owned()
                ));
            }
        }
        self.reads.done.notify_all();
    }
}

impl Drop for PullRequestReads {
    /// The activity records read in this run are written once, when the run is done.
    fn drop(&mut self) {
        self.push_cache.flush();
    }
}

impl PullRequestReads {
    #[cfg(target_os = "linux")]
    #[implements("FR-066-AC-12")]
    pub(crate) fn protected_review_head(&self, url: &str) -> Result<String, String> {
        crate::source::operation::Port::ProtectedReviewHead.admit()?;
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase", deny_unknown_fields)]
        struct Pull {
            url: String,
            head_ref_oid: String,
            state: String,
        }

        let key = parse_pull_request_url(url)?;
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let repository = graphql.repository(
            (&key.owner, &key.name),
            &format!(
                "pullRequest(number: {}) {{ url headRefOid state }}",
                key.number
            ),
        )?;
        let pull = repository
            .get("pullRequest")
            .ok_or("GitHub pull request unavailable")?;
        let pull = Pull::deserialize(pull).map_err(|_| "GitHub pull request malformed")?;
        if pull.url != url || pull.state != "OPEN" {
            return Err("protected GitHub pull request is unavailable or changed".into());
        }
        Ok(pull.head_ref_oid)
    }

    /// A reader for `endpoint` whose source budget is `timeout` from now; without a token every
    /// read is unavailable.
    pub fn new(endpoint: &str, token: Option<String>, timeout: Duration) -> Self {
        let deadline = Instant::now() + timeout;
        let graphql = token
            .ok_or_else(|| "github_token_unconfigured".to_owned())
            .and_then(|token| {
                reqwest::blocking::Client::builder()
                    .timeout(timeout)
                    .redirect(reqwest::redirect::Policy::none())
                    .build()
                    .map(|client| GraphQl {
                        client,
                        endpoint: endpoint.to_owned(),
                        token,
                        deadline,
                    })
                    .map_err(|error| format!("GitHub client unavailable: {error}"))
            });
        Self {
            graphql,
            slots: Mutex::new(BTreeMap::new()),
            done: Condvar::new(),
            deadline,
            push_cache: changes::PushCache::default(),
        }
    }

    /// Absolute deadline shared by command and HTTP reads.
    #[implements("FR-088-AC-28")]
    pub(crate) fn deadline(&self) -> Instant {
        self.deadline
    }

    /// A reader for github.com with the configured GitHub token. It keeps the activity records it
    /// reads in a file, so a later run asks GitHub only about what may have changed.
    pub fn live(timeout: Duration) -> Self {
        let mut reads = Self::new(
            GITHUB_GRAPHQL_URL,
            crate::fleet::capacity::github_token(),
            timeout,
        );
        // Kept beside the tracker cache, so `IX_BOARD_CACHE_PATH` moves both; loaded when first used.
        reads.push_cache = changes::PushCache::in_default_place();
        reads
    }

    /// Facts for each URL. A URL already read or being read in this tick is not read again.
    #[implements("FR-041-AC-25")]
    #[implements("FR-041-AC-10")]
    pub fn read(&self, urls: &[&str]) -> BTreeMap<String, Result<PullRequestSnapshot, String>> {
        self.read_with(urls, |claimed| self.fetch(claimed))
    }

    /// [`Self::read`] with the fetch of this reader's claimed URLs supplied by the caller.
    #[implements("FR-041-AC-25")]
    fn read_with(
        &self,
        urls: &[&str],
        fetch: impl FnOnce(&[&str]) -> Vec<Result<PullRequestSnapshot, String>>,
    ) -> BTreeMap<String, Result<PullRequestSnapshot, String>> {
        let mut claimed = Vec::new();
        {
            let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
            for url in urls {
                slots.entry((*url).to_owned()).or_insert_with(|| {
                    claimed.push(*url);
                    Slot::Pending
                });
            }
        }
        let claim = Claim {
            reads: self,
            urls: claimed.iter().map(|url| (*url).to_owned()).collect(),
        };
        let fetched = if claimed.is_empty() {
            Vec::new()
        } else {
            fetch(&claimed)
        };
        {
            let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
            for (url, result) in claimed.iter().zip(fetched) {
                slots.insert((*url).to_owned(), Slot::Done(result));
            }
        }
        drop(claim);
        let mut slots = self.slots.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let pending = urls
                .iter()
                .any(|url| matches!(slots.get(*url), Some(Slot::Pending) | None));
            let remaining = self.deadline.saturating_duration_since(Instant::now());
            if !pending || remaining.is_zero() {
                break;
            }
            slots = self
                .done
                .wait_timeout(slots, remaining)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        urls.iter()
            .map(|url| {
                let result = match slots.get(*url) {
                    Some(Slot::Done(result)) => result.clone(),
                    _ => Err(
                        "GitHub pull request read did not finish within the source budget"
                            .to_owned(),
                    ),
                };
                ((*url).to_owned(), result)
            })
            .collect()
    }

    #[implements("FR-041-AC-25")]
    fn fetch(&self, urls: &[&str]) -> Vec<Result<PullRequestSnapshot, String>> {
        if let Err(reason) = crate::source::operation::Port::PullRequestDetail.admit() {
            return vec![Err(reason); urls.len()];
        }
        let mut results = Vec::with_capacity(urls.len());
        let parsed = urls
            .iter()
            .map(|url| parse_pull_request_url(url))
            .collect::<Vec<_>>();
        let mut pending = Vec::new();
        for (index, key) in parsed.into_iter().enumerate() {
            match key {
                Ok(key) => {
                    results.push(Err(String::new()));
                    pending.push((index, key));
                }
                Err(error) => results.push(Err(error)),
            }
        }
        for chunk in pending.chunks(PULL_REQUESTS_PER_QUERY) {
            let keys = chunk.iter().map(|(_, key)| key.clone()).collect::<Vec<_>>();
            let answers = match &self.graphql {
                Ok(graphql) => {
                    let (query, aliases) = pull_request_query(&keys);
                    match graphql.post(&query) {
                        Ok(response) => decode_pull_requests(response, &aliases, keys.len()),
                        Err(error) => vec![Err(error); keys.len()],
                    }
                }
                Err(error) => vec![Err(error.clone()); keys.len()],
            };
            for ((index, _), answer) in chunk.iter().zip(answers) {
                if let Some(slot) = results.get_mut(*index) {
                    *slot = answer;
                }
            }
        }
        results
    }

    /// The commit the default branch of `repository` (`owner/name`) points at now.
    ///
    /// # Errors
    ///
    /// The repository is malformed or not readable, or GitHub could not be asked.
    pub fn main_head(&self, repository: &str) -> Result<String, String> {
        crate::source::operation::Port::MainHead.admit()?;
        self.main_target(repository, "oid")?
            .get("oid")
            .and_then(serde_json::Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                format!("GitHub did not give the head of the main branch of {repository}")
            })
    }

    /// The state of the checks on the head of the default branch of `repository`
    /// (`owner/name`), in one request: GitHub's rollup (`SUCCESS`, `FAILURE`, `ERROR`,
    /// `PENDING` or `EXPECTED`), or `NONE` when the head has no checks.
    ///
    /// # Errors
    ///
    /// The repository is malformed or not readable, or GitHub could not be asked.
    #[implements("FR-085-AC-8")]
    pub fn main_check_state(&self, repository: &str) -> Result<String, String> {
        crate::source::operation::Port::MainCheckState.admit()?;
        let target =
            self.main_target(repository, "... on Commit { statusCheckRollup { state } }")?;
        Ok(target
            .get("statusCheckRollup")
            .and_then(|rollup| rollup.get("state"))
            .and_then(serde_json::Value::as_str)
            .map_or_else(|| "NONE".to_owned(), str::to_owned))
    }

    /// The target commit of the default branch of `repository`, with the fields `selection`
    /// asks for.
    fn main_target(&self, repository: &str, selection: &str) -> Result<Value, String> {
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let (owner, name) = repository
            .split_once('/')
            .filter(|(owner, name)| valid_repository_part(owner) && valid_repository_part(name))
            .ok_or_else(|| format!("{repository} is not owner/name"))?;
        let query = format!(
            "query {{ repository(owner: {}, name: {}) {{ defaultBranchRef {{ target {{ {selection} }} }} }} }}",
            string_literal(owner),
            string_literal(name)
        );
        let response = graphql.post(&query)?;
        if let Some(error) = response.errors.first() {
            return Err(response.error_message(&error.message));
        }
        response
            .data
            .as_ref()
            .and_then(|data| data.get("repository"))
            .and_then(|repository| repository.get("defaultBranchRef"))
            .and_then(|branch| branch.get("target"))
            .cloned()
            .ok_or_else(|| format!("GitHub did not give the main branch of {repository}"))
    }

    /// Every open pull request in `repositories` (`owner/name`), one query per page across all
    /// repositories.
    #[implements("FR-041-AC-25")]
    pub fn open_pull_requests(
        &self,
        repositories: &[String],
    ) -> Result<Vec<OpenPullRequest>, String> {
        crate::source::operation::Port::OpenPullRequests.admit()?;
        let graphql = self.graphql.as_ref().map_err(Clone::clone)?;
        let mut cursors = Vec::new();
        for repository in repositories {
            let (owner, name) = repository
                .split_once('/')
                .filter(|(owner, name)| valid_repository_part(owner) && valid_repository_part(name))
                .ok_or_else(|| "invalid github_repositories entry".to_owned())?;
            cursors.push((repository.as_str(), owner, name, None::<String>));
        }
        let mut open = Vec::new();
        for _ in 0..MAX_SCAN_PAGES {
            if cursors.is_empty() {
                return Ok(open);
            }
            let mut query = String::from("query {");
            for (index, (_, owner, name, cursor)) in cursors.iter().enumerate() {
                let after = cursor
                    .as_deref()
                    .map(|cursor| format!(", after: {}", string_literal(cursor)))
                    .unwrap_or_default();
                query.push_str(&format!(
                    " r{index}: repository(owner: {}, name: {}) {{ pullRequests(states: OPEN, first: 100{after}) {{ pageInfo {{ hasNextPage endCursor }} nodes {{ url title headRefName }} }} }}",
                    string_literal(owner),
                    string_literal(name)
                ));
            }
            query.push_str(" }");
            let response = graphql.post(&query)?;
            if let Some(error) = response.errors.first() {
                return Err(response.error_message(&error.message));
            }
            let data = response
                .data
                .ok_or_else(|| "GitHub GraphQL response omitted data".to_owned())?;
            let mut next = Vec::new();
            for (index, (repository, owner, name, _)) in cursors.into_iter().enumerate() {
                let page = data
                    .get(&format!("r{index}"))
                    .filter(|value| !value.is_null())
                    .ok_or_else(|| format!("GitHub repository not readable: {repository}"))?
                    .get("pullRequests")
                    .ok_or_else(|| format!("GitHub open pull requests omitted for {repository}"))?;
                let page = ScanPage::deserialize(page)
                    .map_err(|error| format!("GitHub open pull request response: {error}"))?;
                open.extend(page.nodes);
                if page.page_info.has_next_page {
                    let cursor = page.page_info.end_cursor.ok_or_else(|| {
                        format!("GitHub open pull requests for {repository} omitted the cursor")
                    })?;
                    next.push((repository, owner, name, Some(cursor)));
                }
            }
            cursors = next;
        }
        if cursors.is_empty() {
            Ok(open)
        } else {
            Err(format!(
                "open pull request scan exceeded bound for {}",
                cursors.first().map_or("", |cursor| cursor.0)
            ))
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ScanPage {
    page_info: PageInfo,
    nodes: Vec<OpenPullRequest>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

/// A local HTTP server for GraphQL fixtures.
#[cfg(test)]
pub(crate) mod fixture {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener};
    use std::thread::{self, JoinHandle};

    type ResponseHeaders = Vec<(String, String)>;
    type Response = (u16, ResponseHeaders, String);

    /// Serves one canned body per connection, in order, and returns each raw request.
    pub(crate) fn serve(bodies: Vec<String>) -> (SocketAddr, JoinHandle<Vec<String>>) {
        serve_with_status(bodies.into_iter().map(|body| (200, body)).collect())
    }

    /// `serve` with the HTTP status of each answer.
    pub(crate) fn serve_with_status(
        answers: Vec<(u16, String)>,
    ) -> (SocketAddr, JoinHandle<Vec<String>>) {
        serve_with_headers(
            answers
                .into_iter()
                .map(|(status, body)| (status, Vec::new(), body))
                .collect(),
        )
    }

    /// `serve_with_status` with an `ETag` header on the answers that name one.
    pub(crate) fn serve_tagged(
        answers: Vec<(u16, Option<&str>, String)>,
    ) -> (SocketAddr, JoinHandle<Vec<String>>) {
        serve_with_headers(
            answers
                .into_iter()
                .map(|(status, tag, body)| {
                    let headers = tag
                        .map(|tag| vec![("ETag".to_owned(), tag.to_owned())])
                        .unwrap_or_default();
                    (status, headers, body)
                })
                .collect(),
        )
    }

    /// `serve` with arbitrary response headers.
    pub(crate) fn serve_with_headers(
        answers: Vec<Response>,
    ) -> (SocketAddr, JoinHandle<Vec<String>>) {
        let answers: Vec<Response> = answers.into_iter().collect();
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind fixture");
        let address = listener.local_addr().expect("fixture address");
        let server = thread::spawn(move || {
            let mut requests = Vec::new();
            for (status, headers, body) in answers {
                let headers = headers
                    .iter()
                    .map(|(name, value)| format!("{name}: {value}\r\n"))
                    .collect::<String>();
                let (mut stream, _) = listener.accept().expect("accept fixture request");
                let mut request = Vec::new();
                let mut chunk = [0_u8; 4096];
                loop {
                    let size = stream.read(&mut chunk).expect("read fixture request");
                    if size == 0 {
                        break;
                    }
                    request.extend_from_slice(&chunk[..size]);
                    let text = String::from_utf8_lossy(&request);
                    if let Some(end) = text.find("\r\n\r\n") {
                        let length = text[..end]
                            .lines()
                            .find_map(|line| {
                                let (name, value) = line.split_once(':')?;
                                name.eq_ignore_ascii_case("content-length")
                                    .then(|| value.trim().parse::<usize>().ok())
                                    .flatten()
                            })
                            .unwrap_or(0);
                        if request.len() >= end + 4 + length {
                            break;
                        }
                    }
                }
                write!(
                    stream,
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\n{headers}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                )
                // A client may hang up on an answer it refuses (a file over its limit).
                .ok();
                requests.push(String::from_utf8(request).expect("UTF-8 request"));
            }
            requests
        });
        (address, server)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    fn node(head: &str, committed: &str, review: &str, comment: &str) -> Value {
        serde_json::json!({
            "headRefOid": head,
            "state": "OPEN",
            "mergedAt": null,
            "commits": {"totalCount": 1, "nodes": [{"commit": {
                "oid": head, "authoredDate": committed, "committedDate": committed
            }}]},
            "reviews": {"totalCount": 1, "nodes": [{"submittedAt": review, "comments": {"totalCount": 1, "nodes": [
                {"createdAt": review, "updatedAt": comment}
            ]}}]}
        })
    }

    fn ms(time: &str) -> i64 {
        chrono::DateTime::parse_from_rfc3339(time)
            .unwrap()
            .timestamp_millis()
    }

    fn reads(address: std::net::SocketAddr) -> PullRequestReads {
        PullRequestReads::new(
            &format!("http://{address}/graphql"),
            Some("test-token".to_owned()),
            Duration::from_secs(5),
        )
    }

    fn rollup(state: Option<&str>) -> String {
        serde_json::json!({"data": {"repository": {"defaultBranchRef": {"target": {
            "statusCheckRollup": state.map(|state| serde_json::json!({"state": state}))
        }}}}})
        .to_string()
    }

    #[trace("FR-085-AC-8")]
    #[test]
    fn the_check_state_of_main_is_one_request_and_no_checks_is_none() {
        let bodies = vec![
            rollup(Some("FAILURE")),
            rollup(Some("ERROR")),
            rollup(Some("SUCCESS")),
            rollup(None),
            serde_json::json!({"errors": [{"message": "rate limited"}]}).to_string(),
        ];
        let (address, server) = fixture::serve(bodies);
        let reads = reads(address);
        let state = |reads: &PullRequestReads| reads.main_check_state("agent-ix/ix-board");
        assert_eq!(state(&reads).unwrap(), "FAILURE");
        assert_eq!(state(&reads).unwrap(), "ERROR");
        assert_eq!(state(&reads).unwrap(), "SUCCESS");
        assert_eq!(state(&reads).unwrap(), "NONE");
        assert!(state(&reads).unwrap_err().contains("rate limited"));
        assert!(reads.main_check_state("not-a-repository").is_err());
        assert_eq!(server.join().unwrap().len(), 5);
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn one_batched_query_answers_several_pull_requests_once_per_tick() {
        let body = serde_json::json!({"data": {
            "r0": {
                "p0": node("aaa", "2026-11-25T10:00:00Z", "2026-11-25T11:00:00Z", "2026-11-25T12:00:00Z"),
                "p1": node("bbb", "2026-11-25T13:00:00Z", "2026-11-25T09:00:00Z", "2026-11-25T09:00:00Z")
            },
            "r1": {"p0": node("ccc", "2026-11-25T08:00:00Z", "2026-11-25T08:30:00Z", "2026-11-25T08:45:00Z")}
        }})
        .to_string();
        let (address, server) = fixture::serve(vec![body]);
        let reads = reads(address);
        let urls = [
            "https://github.com/agent-ix/ix-board/pull/102",
            "https://github.com/agent-ix/ix-board/pull/103",
            "https://github.com/agent-ix/quire/pull/7",
        ];
        let read = reads.read(&urls);
        let activity = |url: &str| read[url].as_ref().unwrap().last_activity_ms().unwrap();
        assert_eq!(activity(urls[0]), ms("2026-11-25T12:00:00Z"));
        assert_eq!(activity(urls[1]), ms("2026-11-25T13:00:00Z"));
        assert_eq!(activity(urls[2]), ms("2026-11-25T08:45:00Z"));
        // A second reader in the same tick gets the stored answer without another request.
        let again = reads.read(&urls[1..2]);
        assert!(again[urls[1]].is_ok());
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 1);
        let request = &requests[0];
        assert!(request.starts_with("POST /graphql"));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("user-agent: ix-board (https://github.com/agent-ix/ix-board)")
        );
        assert!(request.contains("authorization: Bearer test-token"));
        assert!(request.contains("pullRequest(number: 102)"));
        assert!(request.contains("pullRequest(number: 103)"));
        assert!(request.contains("pullRequest(number: 7)"));
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn pull_request_missing_from_the_response_is_unavailable() {
        let body = serde_json::json!({"data": {"r0": {
            "p0": node("aaa", "2026-11-25T10:00:00Z", "2026-11-25T10:00:00Z", "2026-11-25T10:00:00Z"),
            "p1": null
        }}})
        .to_string();
        let (address, server) = fixture::serve(vec![body]);
        let read = reads(address).read(&[
            "https://github.com/agent-ix/ix-board/pull/1",
            "https://github.com/agent-ix/ix-board/pull/2",
        ]);
        server.join().unwrap();
        assert!(read["https://github.com/agent-ix/ix-board/pull/1"].is_ok());
        assert_eq!(
            read["https://github.com/agent-ix/ix-board/pull/2"],
            Err("GitHub GraphQL response omitted the pull request".to_owned())
        );
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn graphql_errors_make_the_named_reads_unavailable() {
        let partial = serde_json::json!({
            "data": {"r0": {
                "p0": null,
                "p1": node("bbb", "2026-11-25T10:00:00Z", "2026-11-25T10:00:00Z", "2026-11-25T10:00:00Z")
            }},
            "errors": [{"type": "NOT_FOUND", "path": ["r0", "p0"], "message": "Could not resolve"}]
        })
        .to_string();
        let whole = serde_json::json!({
            "data": null,
            "errors": [{"message": "API rate limit exceeded"}]
        })
        .to_string();
        let (address, server) = fixture::serve(vec![partial, whole]);
        let reads = reads(address);
        let first = reads.read(&[
            "https://github.com/agent-ix/ix-board/pull/1",
            "https://github.com/agent-ix/ix-board/pull/2",
        ]);
        assert_eq!(
            first["https://github.com/agent-ix/ix-board/pull/1"],
            Err("GitHub GraphQL error: Could not resolve".to_owned())
        );
        assert!(first["https://github.com/agent-ix/ix-board/pull/2"].is_ok());
        let second = reads.read(&[
            "https://github.com/agent-ix/quire/pull/3",
            "https://github.com/agent-ix/quire/pull/4",
        ]);
        server.join().unwrap();
        for url in [
            "https://github.com/agent-ix/quire/pull/3",
            "https://github.com/agent-ix/quire/pull/4",
        ] {
            assert_eq!(
                second[url],
                Err("GitHub GraphQL error: API rate limit exceeded; GitHub did not provide a quota reset time".to_owned())
            );
        }
    }

    #[trace("FR-041-AC-25", "FR-076-AC-28")]
    #[test]
    fn a_github_rate_limit_reports_the_server_reset_time() {
        let mut headers = reqwest::header::HeaderMap::new();
        headers.insert("x-ratelimit-reset", "1800000000".parse().unwrap());
        let reset_at = rate_limit_reset_at(&headers, 1_700_000_000).unwrap();
        let response: GraphQlResponse = serde_json::from_value(serde_json::json!({
            "errors": [{"message": "API rate limit exceeded"}]
        }))
        .unwrap();
        let response = GraphQlResponse {
            rate_limit_reset_at: Some(reset_at),
            ..response
        };
        let message = response.error_message("API rate limit exceeded");
        assert!(message.contains(&utc_time(1_800_000_000)), "{message}");

        headers.insert(reqwest::header::RETRY_AFTER, "120".parse().unwrap());
        assert_eq!(
            rate_limit_reset_at(&headers, 1_700_000_000),
            Some(1_700_000_120)
        );
    }

    #[trace("FR-076-AC-28")]
    #[test]
    fn a_graphql_200_rate_limit_keeps_the_reset_header() {
        let body = serde_json::json!({
            "data": null,
            "errors": [{"message": "API rate limit exceeded"}]
        })
        .to_string();
        let (address, server) = fixture::serve_with_headers(vec![(
            200,
            vec![("x-ratelimit-reset".to_owned(), "1800000000".to_owned())],
            body,
        )]);
        let reads = reads(address);
        let result = reads.read(&["https://github.com/agent-ix/ix-board/pull/1"]);
        server.join().unwrap();
        let error = result["https://github.com/agent-ix/ix-board/pull/1"]
            .as_ref()
            .unwrap_err();
        assert!(error.contains(&utc_time(1_800_000_000)), "{error}");
    }

    #[trace("FR-076-AC-28")]
    #[test]
    fn a_pull_request_read_stops_at_its_shared_source_deadline() {
        let reads = PullRequestReads::new(
            "http://127.0.0.1:9/graphql",
            Some("test-token".to_owned()),
            Duration::from_millis(1),
        );
        std::thread::sleep(Duration::from_millis(5));
        let result = reads.read(&["https://github.com/agent-ix/ix-board/pull/1"]);
        assert_eq!(
            result["https://github.com/agent-ix/ix-board/pull/1"],
            Err("GitHub read exceeded its shared source budget".to_owned())
        );
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn reads_without_a_token_are_unavailable_and_send_nothing() {
        let read =
            PullRequestReads::new("http://127.0.0.1:9/graphql", None, Duration::from_secs(1))
                .read(&["https://github.com/agent-ix/ix-board/pull/1"]);
        assert_eq!(
            read["https://github.com/agent-ix/ix-board/pull/1"],
            Err("github_token_unconfigured".to_owned())
        );
    }

    #[trace("FR-041-AC-10")]
    #[test]
    fn window_commits_and_merge_time_come_from_the_batched_facts() {
        let snapshot: PullRequestSnapshot = serde_json::from_value(serde_json::json!({
            "headRefOid": "c3",
            "state": "MERGED",
            "mergedAt": "2026-11-25T12:00:00Z",
            "commits": {"totalCount": 3, "nodes": [
                {"commit": {"oid": "c1", "authoredDate": "2026-11-25T09:00:00Z", "committedDate": "2026-11-25T09:00:00Z"}},
                {"commit": {"oid": "c2", "authoredDate": "2026-11-25T10:30:00Z", "committedDate": "2026-11-25T10:30:00Z"}},
                {"commit": {"oid": "c3", "authoredDate": "2026-11-25T11:30:00Z", "committedDate": "2026-11-25T11:30:00Z"}}
            ]},
            "reviews": {"totalCount": 0, "nodes": []}
        }))
        .unwrap();
        let start = ms("2026-11-25T10:00:00Z") / 1000;
        let end = ms("2026-11-25T12:00:00Z") / 1000;
        assert_eq!(snapshot.commits_between(start, end), Ok(2));
        assert_eq!(
            snapshot.merged_at_secs(),
            Ok(Some(ms("2026-11-25T12:00:00Z") / 1000))
        );
        assert!(!snapshot.is_open());
        let mut truncated = snapshot.clone();
        truncated.commits.total_count = 200;
        assert_eq!(
            truncated.commits_between(start - 7200, end),
            Err("GitHub commit list exceeded the batched read bound".to_owned())
        );
        // Author dates are not ordered: an unread older commit may still fall in the window.
        assert_eq!(
            truncated.commits_between(start, end),
            Err("GitHub commit list exceeded the batched read bound".to_owned())
        );
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn truncated_reviews_or_review_comments_make_activity_unavailable() {
        let complete: PullRequestSnapshot = serde_json::from_value(node(
            "aaa",
            "2026-11-25T10:00:00Z",
            "2026-11-25T11:00:00Z",
            "2026-11-25T12:00:00Z",
        ))
        .unwrap();
        assert_eq!(complete.last_activity_ms(), Ok(ms("2026-11-25T12:00:00Z")));
        let mut reviews = complete.clone();
        reviews.reviews.total_count = 21;
        assert_eq!(
            reviews.last_activity_ms(),
            Err("reviews_truncated".to_owned())
        );
        let mut comments = complete;
        comments.reviews.nodes[0].comments.total_count = 21;
        assert_eq!(
            comments.last_activity_ms(),
            Err("reviews_truncated".to_owned())
        );
    }

    fn snapshot() -> PullRequestSnapshot {
        serde_json::from_value(node(
            "aaa",
            "2026-11-25T10:00:00Z",
            "2026-11-25T10:00:00Z",
            "2026-11-25T10:00:00Z",
        ))
        .unwrap()
    }

    const URL: &str = "https://github.com/agent-ix/ix-board/pull/1";

    type Answers = BTreeMap<String, Result<PullRequestSnapshot, String>>;

    /// Starts a reader that claims [`URL`] and holds its fetch until the returned sender says
    /// whether to answer (`true`) or panic (`false`).
    fn claim_in_flight(
        reads: &std::sync::Arc<PullRequestReads>,
    ) -> (
        std::sync::mpsc::Sender<bool>,
        std::thread::JoinHandle<Answers>,
    ) {
        let (claimed_tx, claimed_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel::<bool>();
        let fetcher = std::sync::Arc::clone(reads);
        let handle = std::thread::spawn(move || {
            fetcher.read_with(&[URL], |claimed| {
                claimed_tx.send(claimed.len()).unwrap();
                if release_rx.recv().unwrap() {
                    vec![Ok(snapshot())]
                } else {
                    panic!("fetch failed");
                }
            })
        });
        assert_eq!(claimed_rx.recv().unwrap(), 1);
        (release_tx, handle)
    }

    fn never_fetch(_: &[&str]) -> Vec<Result<PullRequestSnapshot, String>> {
        panic!("a waiter must not read a pull request already in flight")
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn a_reader_waiting_on_a_read_in_flight_gets_its_answer() {
        let reads = std::sync::Arc::new(PullRequestReads::new(
            "http://127.0.0.1:9/graphql",
            None,
            Duration::from_secs(30),
        ));
        let (release, fetcher) = claim_in_flight(&reads);
        let waiter_reads = std::sync::Arc::clone(&reads);
        let waiter = std::thread::spawn(move || waiter_reads.read_with(&[URL], never_fetch));
        std::thread::sleep(Duration::from_millis(50));
        release.send(true).unwrap();
        assert_eq!(waiter.join().unwrap()[URL], Ok(snapshot()));
        assert_eq!(fetcher.join().unwrap()[URL], Ok(snapshot()));
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn a_failed_fetch_leaves_its_waiters_with_an_unavailable_read() {
        let reads = std::sync::Arc::new(PullRequestReads::new(
            "http://127.0.0.1:9/graphql",
            None,
            Duration::from_secs(30),
        ));
        let (release, fetcher) = claim_in_flight(&reads);
        let waiter_reads = std::sync::Arc::clone(&reads);
        let waiter = std::thread::spawn(move || waiter_reads.read_with(&[URL], never_fetch));
        std::thread::sleep(Duration::from_millis(50));
        release.send(false).unwrap();
        assert!(fetcher.join().is_err(), "the fetcher panicked");
        assert_eq!(
            waiter.join().unwrap()[URL],
            Err("GitHub pull request reader stopped before answering".to_owned())
        );
    }

    #[trace("FR-041-AC-25")]
    #[test]
    fn a_waiter_stops_at_the_source_budget() {
        let reads = std::sync::Arc::new(PullRequestReads::new(
            "http://127.0.0.1:9/graphql",
            None,
            Duration::from_millis(200),
        ));
        let (release, fetcher) = claim_in_flight(&reads);
        let read = reads.read_with(&[URL], never_fetch);
        assert_eq!(
            read[URL],
            Err("GitHub pull request read did not finish within the source budget".to_owned())
        );
        release.send(true).unwrap();
        fetcher.join().unwrap();
    }
}
