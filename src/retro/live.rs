// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The real readers behind the traits in [`super::sources`].
//!
//! Each one only reads: Linear queries, `gh api` GET calls, `herdr` reads, `git worktree list`,
//! `ps`, a file read and `redis-cli LRANGE` (which does not dequeue).

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::sources::{
    AgentSource, CheckState, DefectCandidate, GateLine, GateLogSource, GithubSource, LabeledIssue,
    LinearSource, LocalSource, MainCommit, Page, ProcessRow, PullRequest, PullRequestInfo,
    RelaySource, StateChange, WaitActivity, read_all_pages,
};
use crate::agents::{AgentsReport, build_report, system_hosts};
use crate::{LinearGraphQlSource, ReadService, WorkspaceSnapshot};

/// Most state-history reads in flight at once.
const HISTORY_CONCURRENCY: usize = 6;
const GITHUB_COMMAND_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

static GITHUB_CLI_CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static GITHUB_PAGES_OBSERVED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// `gh api` command count and observed response page count for this process.
#[implements("FR-047-AC-9")]
pub(crate) fn github_request_counts() -> (u64, u64) {
    (
        GITHUB_CLI_CALLS.load(Ordering::Relaxed),
        GITHUB_PAGES_OBSERVED.load(Ordering::Relaxed),
    )
}

/// The pages `gh api --paginate` printed: without `--slurp`, which gh 2.46.0 does not know, an
/// endpoint answering with arrays prints one merged array and one answering with objects prints
/// one object per page, so the output is a sequence of one or more JSON values.
fn paged<T: serde::de::DeserializeOwned>(text: &str) -> Result<Vec<T>, String> {
    serde_json::Deserializer::from_str(text)
        .into_iter::<T>()
        .map(|page| page.map_err(|error| error.to_string()))
        .collect()
}

#[implements("FR-047-AC-9")]
/// The HTTP pages behind one `gh api --paginate` answer. gh 2.46.0 prints an endpoint that
/// answers with arrays as one merged array, so its pages are the array's length over the
/// `per_page` asked for; an endpoint that answers with objects prints one object per page.
fn github_pages(args: &[String], stdout: &[u8]) -> u64 {
    if !args.iter().any(|arg| arg == "--paginate") {
        return 1;
    }
    let values: Vec<serde_json::Value> = serde_json::Deserializer::from_slice(stdout)
        .into_iter::<serde_json::Value>()
        .map_while(Result::ok)
        .collect();
    let per_page = args
        .iter()
        .find_map(|arg| arg.strip_prefix("per_page="))
        .and_then(|text| text.parse::<usize>().ok())
        .filter(|per_page| *per_page > 0);
    let pages = match (values.as_slice(), per_page) {
        ([serde_json::Value::Array(items)], Some(per_page)) => items.len().div_ceil(per_page),
        (values, _) => values.len(),
    };
    u64::try_from(pages).unwrap_or(1).max(1)
}

#[implements("FR-047-AC-9")]
fn read_bounded(mut reader: impl Read, limit: usize) -> std::io::Result<(Vec<u8>, bool)> {
    let mut bytes = Vec::new();
    let mut chunk = [0_u8; 8192];
    let mut truncated = false;
    loop {
        let read = reader.read(&mut chunk)?;
        if read == 0 {
            return Ok((bytes, truncated));
        }
        let available = limit.saturating_sub(bytes.len());
        let accepted = available.min(read);
        bytes.extend_from_slice(&chunk[..accepted]);
        truncated |= accepted < read;
    }
}

#[cfg(test)]
mod eval_request_tests {
    use super::{github_pages, paged};
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-047-AC-9")]
    fn github_request_counter_counts_paginated_api_pages() {
        let strings = |args: &[&str]| args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
        // An array endpoint: gh 2.46.0 merges the pages into one array (3 items at 2 a page).
        let commits = strings(&["api", "--paginate", "-F", "per_page=2"]);
        assert_eq!(github_pages(&commits, b"[1,2,3]"), 2);
        assert_eq!(github_pages(&commits, b"[1,2]"), 1);
        assert_eq!(github_pages(&commits, b"[]"), 1);
        // An object endpoint: one object per page.
        assert_eq!(github_pages(&commits, br#"{"a":1}{"a":2}{"a":3}"#), 3);
        // A broken answer and a read that is not paginated count one.
        assert_eq!(github_pages(&commits, b"invalid"), 1);
        assert_eq!(github_pages(&strings(&["api"]), b"[1,2,3]"), 1);
    }

    #[test]
    #[trace("FR-047-AC-9")]
    fn pages_printed_one_after_another_decode_and_a_broken_page_is_an_error() {
        let pages: Vec<Vec<u32>> = paged("[1,2]\n[3]\n[]").unwrap();
        assert_eq!(pages, [vec![1, 2], vec![3], vec![]]);
        assert!(paged::<Vec<u32>>("[1,2]\n[3").is_err());
    }
}

/// Runs `read` over `inputs` with at most [`HISTORY_CONCURRENCY`] reads in flight, keeping the
/// order of `inputs`. A read that never ran is an error, not a missing value.
fn parallel_map<I: Sync, T: Send + Clone>(
    inputs: &[I],
    read: impl Fn(&I) -> Result<T, String> + Sync,
) -> Vec<Result<T, String>> {
    let next = AtomicUsize::new(0);
    let slots = Mutex::new(vec![None; inputs.len()]);
    std::thread::scope(|scope| {
        for _ in 0..HISTORY_CONCURRENCY.min(inputs.len()) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(input) = inputs.get(index) else {
                        break;
                    };
                    let result = read(input);
                    if let Ok(mut slots) = slots.lock() {
                        slots[index] = Some(result);
                    }
                }
            });
        }
    });
    let slots = slots.into_inner().unwrap_or_default();
    (0..inputs.len())
        .map(|index| {
            slots
                .get(index)
                .cloned()
                .flatten()
                .unwrap_or_else(|| Err("read did not complete".to_owned()))
        })
        .collect()
}

/// Returns `cached` when a fresh read of the issues updated at or after `since` shows it is
/// current, and a refetched snapshot otherwise. The cache may be up to five minutes old.
pub fn current_workspace(
    since: f64,
    cached: WorkspaceSnapshot,
    fresh_updates: impl FnOnce(f64) -> Result<Vec<(String, String)>, String>,
    refetch: impl FnOnce() -> Result<WorkspaceSnapshot, String>,
) -> Result<WorkspaceSnapshot, String> {
    let fresh = fresh_updates(since)?;
    if snapshot_is_current(&cached, &fresh) {
        Ok(cached)
    } else {
        refetch()
    }
}

/// True when every recently updated issue of `fresh` (id and update time) appears in `cached`
/// with the same update time, so the cached snapshot still describes all of them.
pub fn snapshot_is_current(cached: &WorkspaceSnapshot, fresh: &[(String, String)]) -> bool {
    let by_id = cached
        .issues
        .iter()
        .map(|issue| (issue.id.0.as_str(), issue.updated_at.as_deref()))
        .collect::<std::collections::BTreeMap<_, _>>();
    fresh
        .iter()
        .all(|(id, updated)| by_id.get(id.as_str()) == Some(&Some(updated.as_str())))
}

/// Linear through the GraphQL client. The workspace snapshot and the project-chunk read share
/// one cached read service (FR-004), so a warm run fetches the workspace from the cache.
pub struct LiveLinear {
    source: LinearGraphQlSource,
    service: Mutex<ReadService<LinearGraphQlSource>>,
}

impl LiveLinear {
    /// Builds the reader from the saved or environment credential.
    pub fn from_env() -> Result<Self, crate::Error> {
        Self::with_source(
            LinearGraphQlSource::from_env()?,
            &crate::default_cache_path()?,
        )
    }

    /// Builds the real Linear reader with a configured source and explicit cache.
    ///
    /// The cached workspace reader and history requests share the source's HTTP
    /// client and resolved credential. Construction does not resolve credentials
    /// again or select a platform cache path.
    pub fn with_source(
        mut source: LinearGraphQlSource,
        cache_path: &Path,
    ) -> Result<Self, crate::Error> {
        crate::WorkspaceSource::configure_cache(&mut source, cache_path)?;
        Ok(Self {
            source: source.clone(),
            service: Mutex::new(ReadService::open(source, cache_path)?),
        })
    }

    fn service(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, ReadService<LinearGraphQlSource>>, String> {
        self.service
            .lock()
            .map_err(|_| "read service lock poisoned".to_owned())
    }
}

impl LinearSource for LiveLinear {
    #[implements("FR-024-AC-28")]
    fn defect_candidates(
        &self,
        teams: &[String],
        since: f64,
        until: f64,
    ) -> Result<Vec<DefectCandidate>, String> {
        super::defects::read_candidates(&self.source, teams, since, until)
    }

    fn cache_freshness(&self) -> Option<crate::CacheFreshness> {
        self.service()
            .ok()
            .and_then(|service| service.cache_freshness().cloned())
    }
    fn department_evidence(
        &self,
        scope: &super::department::Scope,
        since: f64,
    ) -> super::department::Evidence {
        let snapshot = match self.workspace(since) {
            Ok(snapshot) => snapshot,
            Err(reason) => {
                return super::department::Evidence {
                    source: "linear".into(),
                    reasons: [("issue".into(), reason)].into(),
                    ..Default::default()
                };
            }
        };
        let mut evidence = super::department::workspace_evidence(&snapshot, scope);
        let observed = evidence.observed_at.clone().unwrap_or_default();
        let issues: Vec<_> = snapshot
            .issues
            .iter()
            .filter(|i| {
                (scope.teams.is_empty() || scope.teams.iter().any(|s| s.id == i.team_key.0))
                    && (scope.projects.is_empty()
                        || i.project_id
                            .as_ref()
                            .is_some_and(|id| scope.projects.iter().any(|s| s.id == id.0)))
            })
            .collect();
        let histories = parallel_map(&issues, |issue| {
            self.source
                .fetch_department_state_events(&issue.id.0, scope, &observed)
        });
        let mut complete = true;
        for history in histories {
            match history {
                Ok(rows) => evidence.observations.extend(rows),
                Err(reason) => {
                    complete = false;
                    evidence.reasons.insert("state".into(), reason);
                }
            }
        }
        if complete {
            evidence.complete.insert("state".into());
            evidence.reasons.remove("state");
        }
        for row in &mut evidence.observations {
            if matches!(row.fact, super::department::Fact::Issue(_))
                && issues.iter().any(|issue| issue.id.0 == row.entity_id)
            {
                let history = self.source.fetch_state_changes(&row.entity_id);
                super::department::enrich_claim_history(
                    row,
                    history.as_deref().map_err(Clone::clone),
                    Some(&observed),
                );
            }
        }
        evidence
    }
    fn workspace(&self, _since: f64) -> Result<WorkspaceSnapshot, String> {
        self.service()?
            .workspace_snapshot()
            .map_err(|error| error.to_string())
    }

    fn project_open_count(&self, project: &str) -> Result<usize, String> {
        self.service()?
            .project_chunk(project)
            .map(|chunk| chunk.open_tickets.len())
            .map_err(|error| error.to_string())
    }

    fn state_history(&self, issue_id: &str) -> Result<Vec<StateChange>, String> {
        self.source.fetch_state_changes(issue_id)
    }

    fn state_histories(&self, issue_ids: &[String]) -> Vec<Result<Vec<StateChange>, String>> {
        parallel_map(issue_ids, |id| self.source.fetch_state_changes(id))
    }

    fn marker_lines(&self, prefix: &str, needle: &str) -> Result<Vec<String>, String> {
        self.source.fetch_marker_lines(prefix, needle)
    }

    fn marker_lines_batch(&self, queries: &[(String, String)]) -> Vec<Result<Vec<String>, String>> {
        parallel_map(queries, |(prefix, needle)| {
            self.source.fetch_marker_lines(prefix, needle)
        })
    }

    fn open_issues_with_label(&self, label: &str) -> Result<Vec<LabeledIssue>, String> {
        self.source.fetch_open_issues_with_label(label)
    }
}

fn run(program: &str, args: &[String]) -> Result<String, String> {
    if program == "gh" {
        return run_github(args);
    }
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("{program}: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    String::from_utf8(output.stdout).map_err(|error| format!("{program}: {error}"))
}

#[implements("FR-047-AC-9")]
fn run_github(args: &[String]) -> Result<String, String> {
    let mut child = Command::new("gh")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("gh: {error}"))?;
    GITHUB_CLI_CALLS.fetch_add(1, Ordering::Relaxed);
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "gh stdout pipe was not created".to_owned())?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "gh stderr pipe was not created".to_owned())?;
    let stdout_reader = std::thread::spawn(move || read_bounded(stdout, 8 * 1024 * 1024));
    let stderr_reader = std::thread::spawn(move || read_bounded(stderr, 64 * 1024));
    let started = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < GITHUB_COMMAND_TIMEOUT => {
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(format!(
                    "gh request timed out after {}s",
                    GITHUB_COMMAND_TIMEOUT.as_secs()
                ));
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_reader.join();
                let _ = stderr_reader.join();
                return Err(format!("gh process status: {error}"));
            }
        }
    };
    let (stdout, stdout_truncated) = stdout_reader
        .join()
        .map_err(|_| "gh stdout reader panicked".to_owned())?
        .map_err(|error| format!("gh stdout: {error}"))?;
    let (stderr, stderr_truncated) = stderr_reader
        .join()
        .map_err(|_| "gh stderr reader panicked".to_owned())?
        .map_err(|error| format!("gh stderr: {error}"))?;
    if status.success() {
        if stdout_truncated {
            return Err("gh response exceeded the 8 MiB read limit".to_owned());
        }
        GITHUB_PAGES_OBSERVED.fetch_add(github_pages(args, &stdout), Ordering::Relaxed);
    } else {
        let suffix = if stderr_truncated {
            " [stderr truncated]"
        } else {
            ""
        };
        return Err(format!(
            "gh failed: {}{suffix}",
            String::from_utf8_lossy(&stderr).trim(),
        ));
    }
    String::from_utf8(stdout).map_err(|error| format!("gh: {error}"))
}

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}

fn epoch(text: &str) -> Result<f64, String> {
    crate::drift::timestamp_epoch(text).map_err(|error| error.to_string())
}

/// GitHub through the authenticated `gh` CLI, GET and GraphQL queries only.
pub struct LiveGithub;

pub(crate) const PULL_REQUEST_QUERY: &str = "query($owner: String!, $name: String!, $after: String) {
  repository(owner: $owner, name: $name) {
    pullRequests(first: 50, states: __STATES__, after: $after,
                 orderBy: {field: UPDATED_AT, direction: DESC}) {
      nodes {
        number createdAt mergedAt closedAt updatedAt isDraft state additions deletions reviewDecision
        timelineItems(first: 1, itemTypes: [HEAD_REF_FORCE_PUSHED_EVENT]) { totalCount }
        reopenEvents: timelineItems(first: 1, itemTypes: [REOPENED_EVENT]) { totalCount }
      }
      pageInfo { hasNextPage endCursor }
    }
  }
}";

// The GraphQL types below mirror the selection in `PULL_REQUEST_QUERY`, which this module
// controls, so they refuse unknown fields. The REST types further down deliberately do not:
// GitHub's REST objects carry many fields this reader does not select and adds more over time.

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphQlData {
    data: RepositoryData,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RepositoryData {
    repository: Option<PullRequestsData>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PullRequestsData {
    #[serde(rename = "pullRequests")]
    pull_requests: PullRequestConnection,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PullRequestConnection {
    nodes: Vec<RawPullRequest>,
    #[serde(rename = "pageInfo")]
    page_info: RawPageInfo,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPageInfo {
    #[serde(rename = "hasNextPage")]
    has_next_page: bool,
    #[serde(rename = "endCursor", default)]
    end_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPullRequest {
    number: u64,
    #[serde(rename = "createdAt")]
    created_at: String,
    #[serde(rename = "mergedAt")]
    merged_at: Option<String>,
    #[serde(default, rename = "closedAt")]
    closed_at: Option<String>,
    #[serde(default, rename = "reopenEvents")]
    reopen_events: Option<ForcePushes>,
    #[serde(rename = "updatedAt")]
    updated_at: String,
    #[serde(rename = "isDraft")]
    is_draft: bool,
    state: String,
    additions: u64,
    deletions: u64,
    #[serde(rename = "reviewDecision")]
    review_decision: Option<String>,
    #[serde(rename = "timelineItems")]
    timeline: ForcePushes,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ForcePushes {
    #[serde(rename = "totalCount")]
    total_count: u64,
}

/// Decodes one page of the pull-request listing. With a `since` cutoff the listing is ordered
/// newest-updated first, so a page ending before the cutoff is the last page that matters; that
/// is a complete read, not a truncated one.
pub fn pull_request_page(
    body: &str,
    repo: &str,
    since: Option<f64>,
) -> Result<Page<PullRequest>, String> {
    let body: GraphQlData = serde_json::from_str(body).map_err(|error| error.to_string())?;
    let connection = body
        .data
        .repository
        .ok_or_else(|| format!("repository {repo} not found"))?
        .pull_requests;
    let items = connection
        .nodes
        .into_iter()
        .map(|pr| {
            Ok(PullRequest {
                closed_at: pr.closed_at.as_deref().map(epoch).transpose()?,
                reopen_events: pr.reopen_events.map(|events| events.total_count),
                repo: repo.to_owned(),
                number: pr.number,
                open: pr.state == "OPEN",
                draft: pr.is_draft,
                created_at: epoch(&pr.created_at)?,
                merged_at: pr.merged_at.as_deref().map(epoch).transpose()?,
                updated_at: epoch(&pr.updated_at)?,
                additions: pr.additions,
                deletions: pr.deletions,
                review_decision: pr.review_decision,
                force_pushes: Some(pr.timeline.total_count),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    let reached_cutoff = since.is_some_and(|cutoff| {
        items
            .last()
            .is_some_and(|pr: &PullRequest| pr.updated_at < cutoff)
    });
    Ok(Page {
        items,
        has_next: connection.page_info.has_next_page && !reached_cutoff,
        cursor: connection.page_info.end_cursor,
    })
}

impl LiveGithub {
    fn list(
        &self,
        repo: &str,
        states: &str,
        since: Option<f64>,
    ) -> Result<Vec<PullRequest>, String> {
        let (owner, name) = repo
            .split_once('/')
            .ok_or_else(|| format!("repository {repo:?} is not owner/name"))?;
        let query = PULL_REQUEST_QUERY.replace("__STATES__", states);
        read_all_pages(|after| {
            let mut args = strings(&["api", "graphql", "-f"]);
            args.push(format!("query={query}"));
            args.extend(["-f".to_owned(), format!("owner={owner}")]);
            args.extend(["-f".to_owned(), format!("name={name}")]);
            if let Some(cursor) = after {
                args.extend(["-f".to_owned(), format!("after={cursor}")]);
            }
            pull_request_page(&run("gh", &args)?, repo, since)
        })
    }
}

#[derive(Deserialize)]
struct RestPullRequest {
    merged_at: Option<String>,
    updated_at: String,
}

#[derive(Deserialize)]
struct RestCommit {
    sha: String,
    commit: RestCommitBody,
}

#[derive(Deserialize)]
struct RestCommitBody {
    committer: RestCommitter,
}

#[derive(Deserialize)]
struct RestCommitter {
    date: String,
}

#[derive(Deserialize)]
struct CheckRuns {
    check_runs: Vec<CheckRun>,
}

#[derive(Deserialize)]
struct CheckRun {
    status: String,
    conclusion: Option<String>,
}

fn check_state(runs: &[CheckRun]) -> CheckState {
    let failed = runs.iter().any(|run| {
        matches!(
            run.conclusion.as_deref(),
            Some("failure" | "timed_out" | "cancelled" | "action_required" | "startup_failure")
        )
    });
    if failed {
        CheckState::Fail
    } else if runs.is_empty() || runs.iter().any(|run| run.status != "completed") {
        CheckState::Pending
    } else {
        CheckState::Pass
    }
}

impl GithubSource for LiveGithub {
    fn department_evidence(
        &self,
        config: &super::department::Config,
        since: f64,
    ) -> super::department::Evidence {
        let scope = &config.scope;
        let now = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(now) => crate::drift::format_timestamp(now.as_secs_f64()),
            Err(error) => {
                return super::department::Evidence {
                    source: "github".into(),
                    reasons: [("pin".into(), error.to_string())].into(),
                    ..Default::default()
                };
            }
        };
        let mut evidence = super::department::collect_pins(scope, &now, |endpoint, raw| {
            let mut args = strings(&["api", "--method", "GET", endpoint]);
            if raw {
                args.extend(strings(&["-H", "Accept: application/vnd.github.raw+json"]));
            }
            run("gh", &args)
        });
        let mut complete = !scope.repositories.is_empty();
        for repo in &scope.repositories {
            match self.pull_requests(&repo.id, since) {
                Ok(prs) => {
                    for pr in prs {
                        evidence
                            .observations
                            .push(super::department::collect_pull_request(
                                config,
                                &pr,
                                &now,
                                |endpoint, projection| {
                                    let mut args = strings(&["api", "--method", "GET", endpoint]);
                                    if projection == super::department::RAW_CONTENT {
                                        args.extend(strings(&[
                                            "-H",
                                            "Accept: application/vnd.github.raw+json",
                                        ]));
                                    } else {
                                        args.extend(strings(&["--jq", projection]));
                                    }
                                    run("gh", &args)
                                },
                            ));
                    }
                }
                Err(reason) => {
                    complete = false;
                    evidence.reasons.insert("pull_request".into(), reason);
                }
            }
        }
        if complete {
            evidence.complete.insert("pull_request".into());
        }
        evidence
    }
    fn pull_requests(&self, repo: &str, since: f64) -> Result<Vec<PullRequest>, String> {
        let mut all = self.list(repo, "[OPEN]", None)?;
        all.extend(self.list(repo, "[MERGED, CLOSED]", Some(since))?);
        Ok(all)
    }

    fn pull_request(&self, repo: &str, number: u64) -> Result<PullRequestInfo, String> {
        let text = run(
            "gh",
            &strings(&[
                "api",
                "--method",
                "GET",
                &format!("repos/{repo}/pulls/{number}"),
            ]),
        )?;
        let pr: RestPullRequest = serde_json::from_str(&text).map_err(|error| error.to_string())?;
        Ok(PullRequestInfo {
            merged: pr.merged_at.is_some(),
            updated_at: epoch(&pr.updated_at)?,
        })
    }

    fn main_commits(
        &self,
        repo: &str,
        branch: &str,
        since: f64,
    ) -> Result<Vec<MainCommit>, String> {
        let since_text = crate::drift::format_timestamp(since.floor());
        let text = run(
            "gh",
            &strings(&[
                "api",
                "--paginate",
                "--method",
                "GET",
                &format!("repos/{repo}/commits"),
                "-f",
                &format!("sha={branch}"),
                "-f",
                &format!("since={since_text}"),
                "-F",
                "per_page=100",
            ]),
        )?;
        let pages: Vec<Vec<RestCommit>> = paged(&text)?;
        let mut commits = Vec::new();
        for commit in pages.into_iter().flatten() {
            let text = run(
                "gh",
                &strings(&[
                    "api",
                    "--paginate",
                    "--method",
                    "GET",
                    &format!("repos/{repo}/commits/{}/check-runs", commit.sha),
                    "-F",
                    "per_page=100",
                ]),
            )?;
            let pages: Vec<CheckRuns> = paged(&text)?;
            let runs = pages
                .into_iter()
                .flat_map(|page| page.check_runs)
                .collect::<Vec<_>>();
            commits.push(MainCommit {
                committed_at: epoch(&commit.commit.committer.date)?,
                state: check_state(&runs),
            });
        }
        Ok(commits)
    }
}

/// Longest the herdr read may take before the agent metrics are unavailable. It outlasts the
/// detector's per-machine timeout, so a slow machine is reported missing with the healthy
/// machines' rows rather than dropping the whole read.
const AGENTS_DEADLINE: std::time::Duration =
    crate::agents::HOST_TIMEOUT.saturating_add(std::time::Duration::from_secs(5));

type AgentsResult = Result<AgentsReport, String>;

/// The herdr read, started in the background so it overlaps the other sources.
pub struct LiveAgents {
    receiver: Mutex<Option<std::sync::mpsc::Receiver<AgentsResult>>>,
    started: std::time::Instant,
}

impl LiveAgents {
    /// Starts reading the agents of `teams` now; [`AgentSource::report`] collects the result.
    pub fn start(teams: Vec<String>) -> Self {
        Self::start_on_machines(teams, Vec::new())
    }

    /// Restricts remote reads to configured lead machines; the local host is
    /// still verified through its native topology. Empty selects every host.
    pub fn start_on_machines(teams: Vec<String>, machines: Vec<String>) -> Self {
        let (sender, receiver) = std::sync::mpsc::channel();
        if teams.is_empty() {
            return Self {
                receiver: Mutex::new(None),
                started: std::time::Instant::now(),
            };
        }
        std::thread::spawn(move || {
            let report = crate::agents::live_lane_classes(&teams)
                .and_then(|classes| {
                    Ok((classes, system_hosts().map_err(|error| error.to_string())?))
                })
                .map(|(classes, hosts)| {
                    let hosts: Vec<_> = hosts
                        .into_iter()
                        .filter(|host| {
                            machines.is_empty()
                                || host.label() == "local"
                                || machines
                                    .iter()
                                    .any(|machine| machine.eq_ignore_ascii_case(host.label()))
                        })
                        .collect();
                    let mut no_queue = |_: &str| Ok(None);
                    build_report(&hosts, &teams, &classes, &mut no_queue)
                });
            let _ = sender.send(report);
        });
        Self {
            receiver: Mutex::new(Some(receiver)),
            started: std::time::Instant::now(),
        }
    }
}

impl AgentSource for LiveAgents {
    fn report(&self, _teams: &[String]) -> Result<AgentsReport, String> {
        let receiver = self
            .receiver
            .lock()
            .map_err(|_| "agents lock poisoned".to_owned())?
            .take()
            .ok_or_else(|| "the herdr read was already collected".to_owned())?;
        let left = AGENTS_DEADLINE.saturating_sub(self.started.elapsed());
        receiver.recv_timeout(left).map_err(|_| {
            format!(
                "the herdr read did not finish within {}s",
                AGENTS_DEADLINE.as_secs()
            )
        })?
    }

    #[implements("FR-024-AC-25", "FR-034-AC-17", "FR-034-AC-49")]
    fn wait_activity(&self, teams: &[String]) -> Result<Vec<WaitActivity>, String> {
        let config = crate::agents::team_fleet_config(teams)?;
        team_wait_activity(crate::fleet::live_status_report(&config), teams)
    }
}

/// The wait activity of the team's lanes from one fleet report. Refused when the relay could not
/// be read, a defect voids every lane, no team lane has a row, or a team row is not
/// `evidence_complete`; a defect on an unrelated host or lane leaves the team's rows alone.
#[implements("FR-024-AC-25", "FR-034-AC-49")]
fn team_wait_activity(
    report: crate::fleet::FleetReport,
    teams: &[String],
) -> Result<Vec<WaitActivity>, String> {
    if report.relay_unavailable {
        return Err("fleet evidence is incomplete: the relay could not be read".to_owned());
    }
    if let Some(defect) = report
        .defects
        .iter()
        .find(|defect| defect.scope() == crate::fleet::DefectScope::Fleet)
    {
        return Err(format!(
            "fleet evidence is incomplete: {} {}",
            defect.source, defect.reason
        ));
    }
    let team_rows: Vec<_> = report
        .rows
        .into_iter()
        .filter(|row| {
            let workspace = row.lane.split(':').nth(1).unwrap_or_default();
            teams
                .iter()
                .any(|team| team.eq_ignore_ascii_case(workspace))
        })
        .collect();
    // Only the team's own rows count: a defect on an unrelated host leaves them alone.
    if team_rows.is_empty() {
        return Err("fleet evidence is incomplete: no team lane has a fleet row".to_owned());
    }
    let incomplete: Vec<_> = team_rows
        .iter()
        .filter(|row| !row.evidence_complete)
        .map(|row| row.lane.as_str())
        .collect();
    if !incomplete.is_empty() {
        return Err(format!(
            "fleet evidence is incomplete for lanes {}",
            incomplete.join(", ")
        ));
    }
    Ok(team_rows
        .into_iter()
        .map(|row| WaitActivity {
            lane: row.lane,
            age_secs: row.state_age_secs,
            wait_loop: row.class == crate::fleet::ClassKind::Loop
                && row.reason.as_deref() == Some("wait_loop"),
            named_wait: false,
        })
        .collect())
}

/// The team gate script's JSONL log.
pub struct FileGateLog;

fn field_epoch(value: &serde_json::Value, key: &str) -> Result<f64, String> {
    match value.get(key) {
        Some(serde_json::Value::String(text)) => epoch(text),
        Some(serde_json::Value::Number(number)) => number
            .as_f64()
            .ok_or_else(|| format!("{key} is not a number")),
        _ => Err(format!("{key} is missing")),
    }
}

impl GateLogSource for FileGateLog {
    fn lines(&self, path: &Path) -> Result<Vec<GateLine>, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let mut lines = Vec::new();
        for (index, line) in text
            .lines()
            .enumerate()
            .filter(|(_, line)| !line.trim().is_empty())
        {
            let at = |message: String| format!("line {}: {message}", index + 1);
            let value: serde_json::Value =
                serde_json::from_str(line).map_err(|e| at(e.to_string()))?;
            let pr = match value.get("pr") {
                Some(serde_json::Value::String(text)) => text.clone(),
                Some(serde_json::Value::Number(number)) => number.to_string(),
                _ => return Err(at("pr is missing".to_owned())),
            };
            let repin = match value.get("kind").and_then(serde_json::Value::as_str) {
                Some("gate") => false,
                Some("repin") => true,
                other => return Err(at(format!("kind {other:?} is not gate or repin"))),
            };
            let (requested, acquired) = (
                field_epoch(&value, "requested_lock_at").map_err(&at)?,
                field_epoch(&value, "acquired_lock_at").map_err(&at)?,
            );
            if acquired < requested {
                return Err(at("acquired_lock_at precedes requested_lock_at".to_owned()));
            }
            lines.push(GateLine {
                pr,
                repin,
                requested_lock_at: requested,
                acquired_lock_at: acquired,
                started_at: field_epoch(&value, "started_at").map_err(&at)?,
                finished_at: field_epoch(&value, "finished_at").map_err(&at)?,
            });
        }
        Ok(lines)
    }
}

/// The ix-relay inboxes, read through the relay library without dequeuing or writing.
///
/// The bus URL and prefix come from the relay's own configuration. The address's queues are the
/// registrations whose verified place is that `server:workspace:tab` address.
pub struct LiveRelay;

impl RelaySource for LiveRelay {
    #[implements("FR-024-AC-11")]
    fn pending_sent_at_ms(&self, address: &str) -> Result<Vec<i64>, String> {
        let settings = relay_core::config::load_core(relay_core::config::CoreFlags::default())
            .map_err(|error| error.to_string())?;
        let mut relay =
            relay_core::Relay::connect(&settings.url.value, std::time::Duration::from_secs(10))
                .map_err(|error| error.to_string())?
                .with_prefix(settings.prefix.value);
        let agents = relay.agents().map_err(|error| error.to_string())?;
        let names = agents
            .registrations
            .iter()
            .filter(|registration| {
                registration.verified_place().is_some_and(|place| {
                    place
                        .address(&registration.machine)
                        .to_string()
                        .eq_ignore_ascii_case(address)
                })
            })
            .map(|registration| registration.name.clone())
            .collect::<Vec<_>>();
        if names.is_empty() {
            return Err(format!("no registered lead matches {address}"));
        }
        let max = std::num::NonZeroUsize::new(10_000).expect("non-zero");
        let mut sent = Vec::new();
        for name in &names {
            let peek = relay
                .peek_inbox(name, max)
                .map_err(|error| error.to_string())?;
            if !peek.rejected.is_empty() {
                return Err(format!(
                    "{} queue entr(ies) for {address} do not decode",
                    peek.rejected.len()
                ));
            }
            sent.extend(peek.messages.iter().map(|entry| entry.sent_at_ms));
        }
        Ok(sent)
    }
}

/// Local git, disk and process reads.
pub struct SystemLocal;

fn git_roots(dir: &Path) -> Result<Vec<PathBuf>, String> {
    if dir.join(".git").exists() {
        return Ok(vec![dir.to_owned()]);
    }
    let mut roots = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|error| error.to_string())? {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.join(".git").exists() {
            roots.push(path);
        }
    }
    roots.sort();
    Ok(roots)
}

fn directory_bytes(dir: &Path) -> Result<u64, String> {
    let mut total = 0;
    for entry in std::fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))? {
        let entry = entry.map_err(|error| error.to_string())?;
        let kind = entry.file_type().map_err(|error| error.to_string())?;
        if kind.is_dir() {
            total += directory_bytes(&entry.path())?;
        } else if kind.is_file() {
            total += entry.metadata().map_err(|error| error.to_string())?.len();
        }
    }
    Ok(total)
}

/// Parses `ps` elapsed time: `[[dd-]hh:]mm:ss`.
fn parse_elapsed(text: &str) -> Option<u64> {
    let (days, rest) = text
        .split_once('-')
        .map_or((0, text), |(d, r)| (d.parse().unwrap_or(0), r));
    let parts = rest
        .split(':')
        .map(|part| part.parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()?;
    let seconds = match parts.as_slice() {
        [m, s] => m * 60 + s,
        [h, m, s] => h * 3600 + m * 60 + s,
        _ => return None,
    };
    Some(days * 86_400 + seconds)
}

impl LocalSource for SystemLocal {
    #[implements("FR-051-AC-4", "FR-051-AC-5")]
    fn build_stability(&self, now_ms: u64) -> crate::build_stability::StabilityReport {
        crate::build_stability::live(now_ms)
    }
    fn prunable_worktrees(&self, dir: &Path) -> Result<u64, String> {
        let mut prunable = 0;
        for root in git_roots(dir)? {
            let text = run(
                "git",
                &[
                    "-C".to_owned(),
                    root.display().to_string(),
                    "worktree".to_owned(),
                    "list".to_owned(),
                    "--porcelain".to_owned(),
                ],
            )?;
            prunable += text
                .lines()
                .filter(|line| line.starts_with("prunable"))
                .count() as u64;
        }
        Ok(prunable)
    }

    fn disk_bytes(&self, dir: &Path) -> Result<u64, String> {
        directory_bytes(dir)
    }

    fn processes(&self) -> Result<Vec<ProcessRow>, String> {
        let text = run("ps", &strings(&["-axo", "pid=,ppid=,etime=,command="]))?;
        let rows = text
            .lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                let pid: u64 = fields.next()?.parse().ok()?;
                let ppid: u64 = fields.next()?.parse().ok()?;
                let age = parse_elapsed(fields.next()?)?;
                let command = fields.collect::<Vec<_>>().join(" ");
                Some((pid, ppid, age, command))
            })
            .collect::<Vec<_>>();
        let alive = rows
            .iter()
            .map(|row| row.0)
            .collect::<std::collections::BTreeSet<_>>();
        Ok(rows
            .into_iter()
            .map(|(_, ppid, age_secs, command)| ProcessRow {
                command,
                parent_alive: ppid > 1 && alive.contains(&ppid),
                age_secs,
            })
            .collect())
    }
}

/// A Linear source that could not be built; every read reports why.
struct UnreadableLinear(String);

impl LinearSource for UnreadableLinear {
    fn workspace(&self, _since: f64) -> Result<WorkspaceSnapshot, String> {
        Err(self.0.clone())
    }

    fn project_open_count(&self, _project: &str) -> Result<usize, String> {
        Err(self.0.clone())
    }

    fn state_history(&self, _issue_id: &str) -> Result<Vec<StateChange>, String> {
        Err(self.0.clone())
    }

    fn marker_lines(&self, _prefix: &str, _needle: &str) -> Result<Vec<String>, String> {
        Err(self.0.clone())
    }

    fn open_issues_with_label(&self, _label: &str) -> Result<Vec<LabeledIssue>, String> {
        Err(self.0.clone())
    }
}

/// The live Linear reader, or one that reports why it could not be built, so a missing
/// credential makes Linear metrics unavailable instead of stopping the record.
pub fn linear_or_unreadable() -> Box<dyn LinearSource> {
    match LiveLinear::from_env() {
        Ok(linear) => Box::new(linear),
        Err(error) => Box::new(UnreadableLinear(error.to_string())),
    }
}

#[cfg(test)]
mod wait_activity_tests {
    use ix_trace_rs::trace;

    use super::team_wait_activity;
    use crate::fleet::{ClassKind, FleetReport, LaneRow, SCHEMA_VERSION, UnscopedSource};

    fn row(lane: &str) -> LaneRow {
        LaneRow {
            activity: None,
            lane: lane.into(),
            session_id: None,
            state_evidence: None,
            host: lane.split(':').next().unwrap_or_default().into(),
            class: ClassKind::Loop,
            reason: Some("wait_loop".into()),
            contradictions: Vec::new(),
            state_age_secs: Some(120),
            last_event_ms: None,
            evidence: Vec::new(),
            compile_seconds: None,
            observed: None,
            scope: None,
            pause: None,
            thresholds_defaulted: false,
            evidence_complete: true,
            schema_version: SCHEMA_VERSION,
        }
    }

    fn report(rows: Vec<LaneRow>) -> FleetReport {
        FleetReport {
            schema_version: SCHEMA_VERSION,
            evidence_complete: true,
            run_ms: 1_000_000,
            rows,
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            open_prs_observed_ms: None,
            host_busy: std::collections::BTreeMap::new(),
            relay_unavailable: false,
        }
    }

    #[test]
    #[trace("FR-024-AC-25")]
    fn wait_activity_is_unavailable_without_relay_evidence_or_team_rows() {
        let teams = ["team".to_owned()];
        let measured = team_wait_activity(report(vec![row("host-a:team:code")]), &teams).unwrap();
        assert!(measured[0].wait_loop);

        let mut unreadable = report(Vec::new());
        unreadable.relay_unavailable = true;
        assert!(team_wait_activity(unreadable, &teams).is_err());

        let mut fleet_defect = report(vec![row("host-a:team:code")]);
        fleet_defect.add_unreadable_source(UnscopedSource::Relay, "timeout".into());
        assert!(team_wait_activity(fleet_defect, &teams).is_err());

        let other_team = report(vec![row("host-a:other:code")]);
        assert!(
            team_wait_activity(other_team, &teams).is_err(),
            "no team row"
        );

        let mut unrelated = report(vec![row("host-a:team:code"), row("host-b:other:code")]);
        unrelated.add_unreadable_lane_source("probe:turn", "host-b:other:code", "gone".into());
        assert_eq!(team_wait_activity(unrelated, &teams).unwrap().len(), 1);
    }
}
