// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read-only reconciliation between Linear issue state and GitHub pull requests.

use crate::program_review::ProgramScope;
use crate::{Error, Issue, Project, ProjectId, WorkflowStateType, WorkspaceSnapshot};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, Stdio};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;
use thiserror::Error as ThisError;

pub const DEFAULT_STALE_DAYS: u32 = 14;
const MAX_GITHUB_COMMAND_OUTPUT_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, ThisError)]
pub enum ReconcileError {
    #[error("GitHub {operation} failed for {repository}: {message}")]
    Github {
        repository: String,
        operation: &'static str,
        message: String,
    },
    #[error("invalid timestamp in reconciliation evidence: {0}")]
    Timestamp(String),
    #[error("{0}")]
    Invalid(String),
    #[error(transparent)]
    Linear(#[from] Error),
}

impl From<ReconcileError> for Error {
    fn from(error: ReconcileError) -> Self {
        Self::ProgramReview {
            message: error.to_string(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReconcilePullRequest {
    pub number: u64,
    pub url: String,
    pub state: String,
    #[serde(rename = "isDraft")]
    pub is_draft: bool,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    #[serde(rename = "mergedAt")]
    pub merged_at: Option<String>,
    #[serde(rename = "headRefName")]
    pub head_ref_name: String,
    pub title: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReconcileTicketFinding {
    pub identifier: String,
    pub title: String,
    pub state: String,
    pub age_days: Option<i64>,
    pub pull_requests: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReconcilePullRequestFinding {
    pub identifier: String,
    pub title: String,
    pub url: String,
    pub state: String,
    pub age_days: i64,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReconcileFindings {
    pub merged_pr_open_ticket: Vec<ReconcileTicketFinding>,
    pub done_without_merged_pr: Vec<ReconcileTicketFinding>,
    pub in_progress_without_pr_or_branch: Vec<ReconcileTicketFinding>,
    pub stale_open_pr: Vec<ReconcilePullRequestFinding>,
    pub draft_pr_closed_ticket: Vec<ReconcilePullRequestFinding>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReconcileReport {
    pub project: String,
    pub project_id: ProjectId,
    pub stale_days: u32,
    pub searched_repositories: Vec<String>,
    pub warnings: Vec<String>,
    pub findings: ReconcileFindings,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReconcileEvidence {
    pub pull_requests: BTreeMap<String, Vec<ReconcilePullRequest>>,
    /// Branches that name a ticket whose ownership was searched, never a whole repository list.
    pub branches: BTreeMap<String, Vec<String>>,
    /// Tickets whose branch ownership is unproven, with the reason.
    #[serde(default)]
    pub unsearched: BTreeMap<String, String>,
}

/// Resolve a project using the shared UUID, slug and exact-name identity rules.
#[implements("FR-021-AC-1", "FR-021-AC-4")]
pub fn resolve_project<'a>(
    snapshot: &'a WorkspaceSnapshot,
    selector: &str,
) -> Result<&'a Project, ReconcileError> {
    let id = crate::scope::resolve_project_id(snapshot, selector)?;
    snapshot
        .projects
        .iter()
        .find(|project| project.id == id)
        .ok_or_else(|| ReconcileError::Invalid(format!("project not found: {selector}")))
}

/// Collect pull requests of every state through the authenticated GitHub CLI, then search the
/// branches for those `issues` whose finding depends on them.
#[implements("FR-021-AC-1", "FR-021-AC-6")]
pub fn collect_github_evidence(
    repositories: impl IntoIterator<Item = String>,
    issues: &[Issue],
) -> Result<ReconcileEvidence, ReconcileError> {
    let repositories = repositories.into_iter().collect::<BTreeSet<_>>();
    let mut evidence = ReconcileEvidence::default();
    for repository in &repositories {
        let mut command = Command::new("gh");
        command.args(github_pull_request_args(
            repository,
            PullRequestSelection::All,
        ));
        let output = github_output(&mut command, repository, "pull request listing")?;
        let pull_requests = decode_paged_pull_requests(&output).map_err(|error| {
            github_error(repository, "pull request decoding", error.to_string())
        })?;
        evidence
            .pull_requests
            .insert(repository.clone(), pull_requests);
    }
    search_unproven_branches(&repositories, issues, &mut evidence, &|arguments| {
        let mut command = Command::new("gh");
        command.args(arguments);
        github_output(&mut command, "branch search", "branch search").map_err(|error| match error {
            // The search names the repository and operation itself.
            ReconcileError::Github { message, .. } => message,
            other => other.to_string(),
        })
    });
    Ok(evidence)
}

/// Searches branches only for started tickets that no pull request accounts for.
#[implements("FR-021-AC-6")]
fn search_unproven_branches(
    repositories: &BTreeSet<String>,
    issues: &[Issue],
    evidence: &mut ReconcileEvidence,
    github: &GithubCommand<'_>,
) {
    let tickets = issues
        .iter()
        .filter(|issue| {
            is_coding_or_in_progress(issue)
                && issue.attachments_complete
                && all_prs_for_issue(issue, evidence).is_empty()
        })
        .map(|issue| issue.identifier.clone())
        .collect::<Vec<_>>();
    let found = search_ticket_branches(repositories, &tickets, github);
    for (repository, reason) in found.failed {
        for ticket in &tickets {
            evidence
                .unsearched
                .insert(ticket.clone(), format!("{repository}: {reason}"));
        }
    }
    for (repository, branches) in found.read {
        for ticket in branches.undetermined {
            let reason = format!("{repository}: too many branches contain the identifier");
            evidence.unsearched.insert(ticket, reason);
        }
        evidence.branches.insert(repository, branches.names);
    }
}

/// Concurrent repository readers of one bounded GitHub source.
const REPOSITORY_READERS: usize = 4;
/// Ticket identifiers searched by one branch query.
const BRANCH_SEARCH_TICKETS: usize = 50;
/// Branch names one ticket search returns; GitHub caps a page at this.
const BRANCH_SEARCH_MATCHES: usize = 100;

/// Runs one `gh` invocation for a bounded source read and returns its standard output.
pub(crate) type GithubCommand<'a> = dyn Fn(&[String]) -> Result<Vec<u8>, String> + Sync + 'a;

/// What one bounded source read produced, kept per repository: a repository that failed is
/// named with its reason and does not discard the others.
#[derive(Debug)]
pub(crate) struct RepositoryReads<T> {
    pub read: BTreeMap<String, T>,
    pub failed: BTreeMap<String, String>,
}

/// The branches of one repository that name a searched ticket.
#[derive(Debug, Default)]
pub(crate) struct TicketBranches {
    pub names: Vec<String>,
    /// Tickets whose search was cut off before any exact match, so absence is not proven.
    pub undetermined: Vec<String>,
}

/// Runs `gh` with `arguments`, killed at `deadline`.
#[implements("FR-054-AC-8")]
pub(crate) fn github_command_until(
    arguments: &[String],
    deadline: Instant,
) -> Result<Vec<u8>, String> {
    let mut command = Command::new("gh");
    command.args(arguments);
    output_until(&mut command, deadline)
}

fn output_until(command: &mut Command, deadline: Instant) -> Result<Vec<u8>, String> {
    let timeout = deadline.saturating_duration_since(Instant::now());
    if timeout.is_zero() {
        return Err("source deadline exceeded".into());
    }
    crate::agents::run_with_output_limit(command, None, timeout, MAX_GITHUB_COMMAND_OUTPUT_BYTES)
        .map(String::into_bytes)
        .map_err(|error| error.to_string())
}

/// Reads repositories with a fixed number of readers. A reader takes the next repository as
/// soon as it is free, so one slow repository holds only its own reader.
#[implements("FR-054-AC-2", "FR-054-AC-8", "FR-054-AC-10")]
fn read_repositories<T: Send>(
    repositories: &BTreeSet<String>,
    read: &(impl Fn(&str) -> Result<T, ReconcileError> + Sync),
) -> RepositoryReads<T> {
    let next = Mutex::new(repositories.iter());
    let done = Mutex::new(RepositoryReads {
        read: BTreeMap::new(),
        failed: BTreeMap::new(),
    });
    std::thread::scope(|scope| {
        for _ in 0..REPOSITORY_READERS.min(repositories.len()) {
            scope.spawn(|| {
                loop {
                    let Some(repository) =
                        next.lock().unwrap_or_else(PoisonError::into_inner).next()
                    else {
                        break;
                    };
                    let result = read(repository);
                    let mut done = done.lock().unwrap_or_else(PoisonError::into_inner);
                    match result {
                        Ok(value) => {
                            done.read.insert(repository.clone(), value);
                        }
                        Err(error) => {
                            done.failed.insert(repository.clone(), error.to_string());
                        }
                    }
                }
            });
        }
    });
    done.into_inner().unwrap_or_else(PoisonError::into_inner)
}

/// The open pull requests of each repository.
#[implements("FR-054-AC-2", "FR-054-AC-4", "FR-054-AC-10")]
pub(crate) fn read_open_pull_requests(
    repositories: &BTreeSet<String>,
    github: &GithubCommand<'_>,
) -> RepositoryReads<Vec<ReconcilePullRequest>> {
    read_repositories(repositories, &|repository| {
        let output = github(&github_pull_request_args(
            repository,
            PullRequestSelection::Open,
        ))
        .map_err(|message| github_error(repository, "pull request listing", message))?;
        decode_paged_pull_requests(&output)
            .map_err(|error| github_error(repository, "pull request decoding", error.to_string()))
    })
}

/// The branches of each repository that name one of `tickets`. GitHub filters the refs, so the
/// cost follows the number of tickets and not the number of branches a repository has.
#[implements("FR-054-AC-4", "FR-054-AC-10", "FR-054-AC-27")]
pub(crate) fn search_ticket_branches(
    repositories: &BTreeSet<String>,
    tickets: &[String],
    github: &GithubCommand<'_>,
) -> RepositoryReads<TicketBranches> {
    if tickets.is_empty() {
        return RepositoryReads {
            read: BTreeMap::new(),
            failed: BTreeMap::new(),
        };
    }
    read_repositories(repositories, &|repository| {
        let failed = |message: String| github_error(repository, "branch search", message);
        let (owner, name) = repository
            .split_once('/')
            .ok_or_else(|| failed("repository is not owner/name".into()))?;
        let mut branches = TicketBranches::default();
        for chunk in tickets.chunks(BRANCH_SEARCH_TICKETS) {
            let arguments = [
                "api".to_owned(),
                "graphql".to_owned(),
                "-f".to_owned(),
                format!("query={}", branch_search_query(chunk).map_err(failed)?),
                "-f".to_owned(),
                format!("owner={owner}"),
                "-f".to_owned(),
                format!("name={name}"),
            ];
            let output = github(&arguments).map_err(failed)?;
            let response: BranchSearchResponse =
                serde_json::from_slice(&output).map_err(|error| failed(error.to_string()))?;
            for (index, ticket) in chunk.iter().enumerate() {
                let found = response
                    .data
                    .repository
                    .get(&format!("t{index}"))
                    .ok_or_else(|| failed(format!("response omits {ticket}")))?;
                let names = found
                    .nodes
                    .iter()
                    .map(|node| node.name.as_str())
                    .filter(|branch| crate::fleet::pr_identity::contains_ticket(branch, ticket))
                    .collect::<Vec<_>>();
                if names.is_empty() && found.page_info.has_next_page {
                    branches.undetermined.push(ticket.clone());
                }
                branches.names.extend(names.into_iter().map(str::to_owned));
            }
        }
        Ok(branches)
    })
}

/// One query with an alias per ticket. Identifiers are written into the query text, so anything
/// but letters, digits and `-` is refused.
#[implements("FR-054-AC-27")]
fn branch_search_query(tickets: &[String]) -> Result<String, String> {
    let mut query =
        String::from("query($owner:String!,$name:String!){repository(owner:$owner,name:$name){");
    for (index, ticket) in tickets.iter().enumerate() {
        if ticket.is_empty()
            || !ticket
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return Err(format!("{ticket:?} is not a ticket identifier"));
        }
        query.push_str(&format!(
            "t{index}:refs(refPrefix:\"refs/heads/\",query:\"{ticket}\",first:{BRANCH_SEARCH_MATCHES}){{nodes{{name}} pageInfo{{hasNextPage}}}} "
        ));
    }
    query.push_str("}}");
    Ok(query)
}

#[derive(Deserialize)]
struct BranchSearchResponse {
    data: BranchSearchData,
}

#[derive(Deserialize)]
struct BranchSearchData {
    repository: BTreeMap<String, BranchSearchRefs>,
}

#[derive(Deserialize)]
struct BranchSearchRefs {
    nodes: Vec<BranchSearchRef>,
    #[serde(rename = "pageInfo")]
    page_info: BranchSearchPage,
}

#[derive(Deserialize)]
struct BranchSearchRef {
    name: String,
}

#[derive(Deserialize)]
struct BranchSearchPage {
    #[serde(rename = "hasNextPage")]
    has_next_page: bool,
}

#[derive(Clone, Copy)]
enum PullRequestSelection {
    All,
    Open,
}

fn github_output(
    command: &mut Command,
    repository: &str,
    operation: &'static str,
) -> Result<Vec<u8>, ReconcileError> {
    let output = command
        .stdin(Stdio::null())
        .output()
        .map_err(|error| github_error(repository, operation, error.to_string()))?;
    if !output.status.success() {
        return Err(github_error(
            repository,
            operation,
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    Ok(output.stdout)
}

#[implements("FR-054-AC-2", "FR-054-AC-4")]
fn github_pull_request_args(repository: &str, selection: PullRequestSelection) -> Vec<String> {
    let state = match selection {
        PullRequestSelection::All => "all",
        PullRequestSelection::Open => "open",
    };
    vec![
        "api".to_owned(),
        "--paginate".to_owned(),
        "--method".to_owned(),
        "GET".to_owned(),
        format!("repos/{repository}/pulls"),
        "-f".to_owned(),
        format!("state={state}"),
        "-F".to_owned(),
        "per_page=100".to_owned(),
    ]
}

#[derive(Deserialize)]
struct GithubRestPullRequest {
    number: u64,
    html_url: String,
    state: String,
    draft: bool,
    updated_at: String,
    merged_at: Option<String>,
    head: GithubRestPullRequestHead,
    title: String,
}

#[derive(Deserialize)]
struct GithubRestPullRequestHead {
    #[serde(rename = "ref")]
    branch: String,
}

/// One value `gh api --paginate` prints. Without `--slurp`, which gh 2.46.0 does not know, each
/// page is its own JSON array and the output is their sequence; the one array of pages that
/// `--slurp` makes is read as well.
#[derive(Deserialize)]
#[serde(untagged)]
enum PullRequestPage {
    Page(Vec<GithubRestPullRequest>),
    Pages(Vec<Vec<GithubRestPullRequest>>),
}

fn decode_paged_pull_requests(
    input: &[u8],
) -> Result<Vec<ReconcilePullRequest>, serde_json::Error> {
    let mut pull_requests = Vec::new();
    for page in serde_json::Deserializer::from_slice(input).into_iter::<PullRequestPage>() {
        match page? {
            PullRequestPage::Page(page) => pull_requests.extend(page),
            PullRequestPage::Pages(pages) => pull_requests.extend(pages.into_iter().flatten()),
        }
    }
    Ok(pull_requests
        .into_iter()
        .map(|pull_request| ReconcilePullRequest {
            number: pull_request.number,
            url: pull_request.html_url,
            state: if pull_request.merged_at.is_some() {
                "MERGED".to_owned()
            } else {
                pull_request.state.to_ascii_uppercase()
            },
            is_draft: pull_request.draft,
            updated_at: pull_request.updated_at,
            merged_at: pull_request.merged_at,
            head_ref_name: pull_request.head.branch,
            title: pull_request.title,
        })
        .collect())
}

fn github_error(repository: &str, operation: &'static str, message: String) -> ReconcileError {
    ReconcileError::Github {
        repository: repository.to_owned(),
        operation,
        message,
    }
}

/// Build grouped findings from complete Linear and GitHub records.
pub fn evaluate_reconcile(
    project: &Project,
    issues: &[Issue],
    evidence: &ReconcileEvidence,
    repositories: Vec<String>,
    stale_days: u32,
    now_epoch: f64,
) -> Result<ReconcileReport, ReconcileError> {
    let project_issues = issues
        .iter()
        .filter(|issue| issue.project_id.as_ref() == Some(&project.id))
        .collect::<Vec<_>>();
    let mut findings = ReconcileFindings::default();
    for issue in &project_issues {
        let ticket_prs = all_prs_for_issue(issue, evidence);
        let merged = ticket_prs
            .iter()
            .filter(|(_, pr)| pr.merged_at.is_some())
            .collect::<Vec<_>>();
        let pull_request_urls = ticket_prs
            .iter()
            .map(|(_, pr)| pr.url.clone())
            .collect::<Vec<_>>();
        let issue_is_done = issue.state_type == WorkflowStateType::Completed;

        if issue.attachments_complete
            && !ticket_prs.is_empty()
            && merged.len() == ticket_prs.len()
            && !is_terminal(issue.state_type)
        {
            findings.merged_pr_open_ticket.push(ReconcileTicketFinding {
                identifier: issue.identifier.clone(),
                title: issue.title.clone(),
                state: issue.state_name.clone(),
                age_days: None,
                pull_requests: merged.iter().map(|(_, pr)| pr.url.clone()).collect(),
            });
        }
        if issue_is_done && merged.is_empty() && issue.attachments_complete {
            findings
                .done_without_merged_pr
                .push(ReconcileTicketFinding {
                    identifier: issue.identifier.clone(),
                    title: issue.title.clone(),
                    state: issue.state_name.clone(),
                    age_days: None,
                    pull_requests: pull_request_urls,
                });
        }

        for (repository, pr) in &ticket_prs {
            let age_days = elapsed_days(&pr.updated_at, now_epoch)?;
            if pr.state.eq_ignore_ascii_case("open") && age_days as f64 >= f64::from(stale_days) {
                findings.stale_open_pr.push(ReconcilePullRequestFinding {
                    identifier: issue.identifier.clone(),
                    title: issue.title.clone(),
                    url: pr.url.clone(),
                    state: format!("OPEN in {repository}"),
                    age_days,
                });
            }
            if is_terminal(issue.state_type) && pr.is_draft && pr.state.eq_ignore_ascii_case("open")
            {
                findings
                    .draft_pr_closed_ticket
                    .push(ReconcilePullRequestFinding {
                        identifier: issue.identifier.clone(),
                        title: issue.title.clone(),
                        url: pr.url.clone(),
                        state: format!("OPEN draft in {repository}"),
                        age_days,
                    });
            }
        }

        if is_coding_or_in_progress(issue)
            && ticket_prs.is_empty()
            && issue.attachments_complete
            && !repositories.is_empty()
            && !has_matching_branch(issue, &repositories, evidence)
            && !evidence.unsearched.contains_key(&issue.identifier)
        {
            let age_days = issue
                .updated_at
                .as_deref()
                .or(issue.created_at.as_deref())
                .map(|timestamp| elapsed_days(timestamp, now_epoch))
                .transpose()?;
            if age_days.is_some_and(|age| age as f64 > f64::from(stale_days)) {
                findings
                    .in_progress_without_pr_or_branch
                    .push(ReconcileTicketFinding {
                        identifier: issue.identifier.clone(),
                        title: issue.title.clone(),
                        state: issue.state_name.clone(),
                        age_days,
                        pull_requests: Vec::new(),
                    });
            }
        }
    }

    for values in [
        &mut findings.merged_pr_open_ticket,
        &mut findings.done_without_merged_pr,
        &mut findings.in_progress_without_pr_or_branch,
    ] {
        values.sort_by(|left, right| left.identifier.cmp(&right.identifier));
    }
    findings.stale_open_pr.sort_by(|left, right| {
        left.url
            .cmp(&right.url)
            .then(left.identifier.cmp(&right.identifier))
    });
    findings.draft_pr_closed_ticket.sort_by(|left, right| {
        left.url
            .cmp(&right.url)
            .then(left.identifier.cmp(&right.identifier))
    });

    Ok(ReconcileReport {
        project: project
            .identifier
            .clone()
            .unwrap_or_else(|| project.name.clone()),
        project_id: project.id.clone(),
        stale_days,
        searched_repositories: repositories.clone(),
        warnings: {
            let mut warnings = Vec::new();
            for (ticket, reason) in &evidence.unsearched {
                warnings.push(format!(
                    "{ticket}: branch search incomplete, so no missing-branch finding: {reason}"
                ));
            }
            if repositories.is_empty() {
                warnings.push("no repositories available for branch search; pass --scope when the project has no linked PRs".to_owned());
            }
            if project_issues
                .iter()
                .any(|issue| !issue.attachments_complete)
            {
                warnings.push("one or more Linear issues have incomplete attachment data; absence-of-PR and all-linked-PRs-merged findings may be omitted".to_owned());
            }
            warnings
        },
        findings,
    })
}

fn all_prs_for_issue<'a>(
    issue: &Issue,
    evidence: &'a ReconcileEvidence,
) -> Vec<(&'a str, &'a ReconcilePullRequest)> {
    let attached = issue
        .attachment_urls
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let mut result = Vec::new();
    for (repository, pull_requests) in &evidence.pull_requests {
        for pull_request in pull_requests {
            let linked = attached.contains(pull_request.url.as_str());
            let ticket_match = contains_identifier(&pull_request.head_ref_name, &issue.identifier)
                || contains_identifier(&pull_request.title, &issue.identifier);
            if linked || ticket_match {
                result.push((repository.as_str(), pull_request));
            }
        }
    }
    result
}

fn has_matching_branch(
    issue: &Issue,
    repositories: &[String],
    evidence: &ReconcileEvidence,
) -> bool {
    repositories.iter().any(|repository| {
        evidence.branches.get(repository).is_some_and(|branches| {
            branches
                .iter()
                .any(|branch| contains_identifier(branch, &issue.identifier))
        })
    })
}

fn contains_identifier(value: &str, identifier: &str) -> bool {
    let value = value.to_ascii_lowercase();
    let identifier = identifier.to_ascii_lowercase();
    value.match_indices(&identifier).any(|(start, _)| {
        let end = start + identifier.len();
        let left_boundary = start == 0
            || !value[..start]
                .chars()
                .next_back()
                .is_some_and(|character| character.is_ascii_alphanumeric());
        let right_boundary = end == value.len()
            || !value[end..]
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_alphanumeric());
        left_boundary && right_boundary
    })
}

fn is_terminal(state_type: WorkflowStateType) -> bool {
    matches!(
        state_type,
        WorkflowStateType::Completed | WorkflowStateType::Canceled | WorkflowStateType::Duplicate
    )
}

fn is_coding_or_in_progress(issue: &Issue) -> bool {
    issue.state_type == WorkflowStateType::Started
        && [issue.state_name.as_str(), issue.state.as_str()]
            .iter()
            .any(|state| {
                state.eq_ignore_ascii_case("coding") || state.eq_ignore_ascii_case("in progress")
            })
}

fn elapsed_days(timestamp: &str, now_epoch: f64) -> Result<i64, ReconcileError> {
    let epoch = crate::drift::timestamp_epoch(timestamp)
        .map_err(|_| ReconcileError::Timestamp(timestamp.to_owned()))?;
    Ok(((now_epoch - epoch) / 86_400.0).floor().max(0.0) as i64)
}

/// Scope repositories are used for branch search in addition to repositories attached to PRs.
pub fn repositories_for_scope(scope: Option<&ProgramScope>, issues: &[Issue]) -> BTreeSet<String> {
    let mut repositories = scope
        .into_iter()
        .flat_map(|scope| scope.repos.iter().map(|repository| repository.name.clone()))
        .collect::<BTreeSet<_>>();
    repositories.extend(
        issues
            .iter()
            .flat_map(|issue| issue.attachment_urls.iter())
            .filter_map(|url| pull_request_repository(url)),
    );
    repositories
}

fn pull_request_repository(value: &str) -> Option<String> {
    let url = reqwest::Url::parse(value).ok()?;
    if url.scheme() != "https" || url.host_str()? != "github.com" {
        return None;
    }
    let parts = url.path_segments()?.collect::<Vec<_>>();
    if parts.len() != 4 || parts[2] != "pull" || parts[3].parse::<u64>().is_err() {
        return None;
    }
    Some(format!("{}/{}", parts[0], parts[1]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProjectId, TeamKey};
    use ix_trace_rs::trace;

    fn project() -> Project {
        Project {
            id: ProjectId("project-reconcile".to_owned()),
            identifier: Some("SWM".to_owned()),
            name: "Program Review".to_owned(),
            description: String::new(),
            content: None,
            updated_at: None,
            status: "Started".to_owned(),
            status_name: None,
            status_category: Default::default(),
            priority: 0,
            sort_order: 0.0,
            target_date: None,
            team_keys: vec![TeamKey("SWM".to_owned())],
            milestones: Vec::new(),
            initiatives: Vec::new(),
        }
    }

    pub(super) fn recorded_evidence() -> (Vec<Issue>, ReconcileEvidence) {
        let issues = serde_json::from_str(include_str!(
            "../tests/fixtures/reconcile/linear-project-issues.json"
        ))
        .expect("recorded Linear project issues");
        let pull_requests = serde_json::from_str(include_str!(
            "../tests/fixtures/reconcile/github-pull-requests.json"
        ))
        .expect("recorded gh pull request output");
        let branches = serde_json::from_str(include_str!(
            "../tests/fixtures/reconcile/github-branches.json"
        ))
        .expect("recorded gh branch output");
        (
            issues,
            ReconcileEvidence {
                pull_requests: BTreeMap::from([(
                    "agent-ix/reconcile-demo".to_owned(),
                    pull_requests,
                )]),
                branches: BTreeMap::from([("agent-ix/reconcile-demo".to_owned(), branches)]),
                unsearched: BTreeMap::new(),
            },
        )
    }

    fn report(evidence: &ReconcileEvidence) -> ReconcileReport {
        let (issues, _) = recorded_evidence();
        let now = crate::drift::timestamp_epoch("2026-10-21T00:00:00Z").unwrap();
        evaluate_reconcile(
            &project(),
            &issues,
            evidence,
            vec!["agent-ix/reconcile-demo".to_owned()],
            DEFAULT_STALE_DAYS,
            now,
        )
        .unwrap()
    }

    /// Trace: FR-021-AC-1
    #[test]
    fn project_resolution_requires_one_exact_identifier_or_name_match() {
        let selected = project();
        let snapshot = WorkspaceSnapshot {
            projects: vec![selected.clone()],
            issues: Vec::new(),
            fetched_at: 0,
        };
        assert_eq!(resolve_project(&snapshot, "SWM").unwrap(), &selected);
        assert_eq!(
            resolve_project(&snapshot, "program review").unwrap(),
            &selected
        );
        assert!(resolve_project(&snapshot, "SWM-PROGRAM").is_err());

        let mut duplicate_name = selected.clone();
        duplicate_name.id = ProjectId("another-project".to_owned());
        duplicate_name.identifier = Some("OTHER".to_owned());
        let ambiguous = WorkspaceSnapshot {
            projects: vec![selected, duplicate_name],
            issues: Vec::new(),
            fetched_at: 0,
        };
        assert!(resolve_project(&ambiguous, "program review").is_err());
    }

    #[test]
    #[trace("FR-021-AC-1", "FR-021-AC-4")]
    fn project_uuid_slug_and_name_produce_identical_reconciliation() {
        let mut selected = project();
        selected.id = ProjectId("abcdef01-2345-4678-9abc-def012345678".to_owned());
        selected.identifier = Some("program-review-a1b2c3d4".to_owned());
        let (mut issues, evidence) = recorded_evidence();
        for issue in &mut issues {
            issue.project_id = Some(selected.id.clone());
        }
        let snapshot = WorkspaceSnapshot {
            projects: vec![selected.clone()],
            issues,
            fetched_at: 0,
        };
        let now = crate::drift::timestamp_epoch("2026-10-21T00:00:00Z").unwrap();
        let mut expected = None;
        for selector in [
            &selected.id.0,
            &selected.id.0.to_uppercase(),
            selected.identifier.as_ref().unwrap(),
            &selected.identifier.as_ref().unwrap().to_uppercase(),
            &selected.name,
            &selected.name.to_lowercase(),
        ] {
            let resolved = resolve_project(&snapshot, selector).unwrap();
            assert_eq!(resolved, &selected);
            let issues = snapshot
                .issues
                .iter()
                .filter(|issue| issue.project_id.as_ref() == Some(&resolved.id))
                .cloned()
                .collect::<Vec<_>>();
            let report = evaluate_reconcile(
                resolved,
                &issues,
                &evidence,
                vec!["agent-ix/reconcile-demo".to_owned()],
                DEFAULT_STALE_DAYS,
                now,
            )
            .unwrap();
            if let Some(expected) = &expected {
                assert_eq!(&report, expected);
            } else {
                expected = Some(report);
            }
            let scope = crate::select_scope(
                &snapshot,
                &crate::ScopeSelection {
                    projects: vec![selector.to_owned()],
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(scope.project_ids, BTreeSet::from([selected.id.clone()]));
        }
    }

    #[test]
    #[trace("FR-021-AC-4")]
    fn project_identity_takes_precedence_over_another_projects_colliding_name() {
        let selected = project();
        for collision in [&selected.id.0, selected.identifier.as_ref().unwrap()] {
            let mut other = selected.clone();
            other.id = ProjectId("other-project".to_owned());
            other.identifier = Some("OTHER".to_owned());
            other.name = collision.clone();
            let snapshot = WorkspaceSnapshot {
                projects: vec![selected.clone(), other],
                ..Default::default()
            };
            assert_eq!(resolve_project(&snapshot, collision).unwrap(), &selected);
        }
    }

    /// Trace: FR-021-AC-1
    #[test]
    fn recorded_linear_and_github_fixtures_cover_every_reconcile_finding() {
        let (issues, evidence) = recorded_evidence();
        assert_eq!(issues.len(), 5);
        let first_report = report(&evidence);
        assert_eq!(first_report, report(&evidence));
        let report = first_report;
        assert_eq!(report.findings.merged_pr_open_ticket.len(), 1);
        assert_eq!(
            report.findings.merged_pr_open_ticket[0].identifier,
            "SWM-101"
        );
        assert_eq!(report.findings.done_without_merged_pr.len(), 2);
        assert_eq!(
            report
                .findings
                .done_without_merged_pr
                .iter()
                .map(|finding| finding.identifier.as_str())
                .collect::<Vec<_>>(),
            ["SWM-102", "SWM-105"]
        );
        assert_eq!(report.findings.in_progress_without_pr_or_branch.len(), 1);
        assert_eq!(
            report.findings.in_progress_without_pr_or_branch[0].identifier,
            "SWM-103"
        );
        assert_eq!(report.findings.stale_open_pr.len(), 1);
        assert_eq!(report.findings.stale_open_pr[0].identifier, "SWM-104");
        assert_eq!(report.findings.draft_pr_closed_ticket.len(), 1);
        assert_eq!(
            report.findings.draft_pr_closed_ticket[0].identifier,
            "SWM-105"
        );
    }

    /// Trace: FR-021-AC-1
    #[test]
    fn matching_branch_suppresses_the_no_pr_or_branch_finding() {
        let (_, mut evidence) = recorded_evidence();
        evidence
            .branches
            .get_mut("agent-ix/reconcile-demo")
            .unwrap()
            .push("feature/SWM-103-work".to_owned());
        let report = report(&evidence);
        assert!(report.findings.in_progress_without_pr_or_branch.is_empty());
    }

    #[test]
    fn started_states_other_than_coding_or_in_progress_are_not_flagged() {
        let (mut issues, evidence) = recorded_evidence();
        let issue = issues
            .iter_mut()
            .find(|issue| issue.identifier == "SWM-103")
            .unwrap();
        issue.state_name = "In Review".to_owned();
        let now = crate::drift::timestamp_epoch("2026-10-21T00:00:00Z").unwrap();
        let report = evaluate_reconcile(
            &project(),
            &issues,
            &evidence,
            vec!["agent-ix/reconcile-demo".to_owned()],
            DEFAULT_STALE_DAYS,
            now,
        )
        .unwrap();
        assert!(report.findings.in_progress_without_pr_or_branch.is_empty());
    }

    #[test]
    fn project_scope_repositories_include_repos_from_linked_pr_attachments() {
        let (issues, _) = recorded_evidence();
        assert_eq!(
            repositories_for_scope(None, &issues),
            BTreeSet::from(["agent-ix/reconcile-demo".to_owned()])
        );
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn github_pull_request_query_uses_api_pagination_without_a_fixed_count() {
        let args = github_pull_request_args("agent-ix/ix-board", PullRequestSelection::All);
        assert!(args.iter().any(|arg| arg == "--paginate"));
        assert!(!args.iter().any(|arg| arg == "--slurp"));
        assert!(args.iter().any(|arg| arg == "per_page=100"));
        assert!(
            args.iter()
                .any(|arg| arg == "repos/agent-ix/ix-board/pulls")
        );
        assert!(!args.iter().any(|arg| arg == "1000"));
        assert!(args.iter().any(|arg| arg == "state=all"));
        assert!(!args.iter().any(|arg| arg == "state=open"));
    }

    #[test]
    #[trace("FR-054-AC-2", "FR-054-AC-4")]
    fn ownership_query_reads_open_pull_requests_with_complete_pagination() {
        let args = github_pull_request_args("agent-ix/ix-board", PullRequestSelection::Open);
        assert!(args.iter().any(|arg| arg == "state=open"));
        assert!(!args.iter().any(|arg| arg == "state=all"));
        assert!(args.iter().any(|arg| arg == "--paginate"));
        assert!(!args.iter().any(|arg| arg == "--slurp"));
        assert!(args.iter().any(|arg| arg == "per_page=100"));
    }

    #[test]
    #[trace("FR-054-AC-2")]
    fn pages_printed_one_array_after_another_decode_like_a_slurped_array() {
        let page = |n: u64| {
            format!(
                r#"[{{"number":{n},"html_url":"u","state":"open","draft":false,"updated_at":"2026-10-20T00:00:00Z","merged_at":null,"head":{{"ref":"b"}},"title":"t"}}]"#
            )
        };
        let printed = format!("{}\n{}\n[]", page(1), page(2));
        let numbers: Vec<u64> = decode_paged_pull_requests(printed.as_bytes())
            .unwrap()
            .iter()
            .map(|pull_request| pull_request.number)
            .collect();
        assert_eq!(numbers, [1, 2]);
    }

    #[test]
    fn paged_rest_pr_records_decode_into_the_reconcile_model() {
        let pages = r#"[
          [
            {"number":1,"html_url":"https://github.com/agent-ix/repo/pull/1","state":"closed","draft":false,"updated_at":"2026-10-19T00:00:00Z","merged_at":"2026-10-18T00:00:00Z","head":{"ref":"feature/SWM-1"},"title":"SWM-1"}
          ],
          [
            {"number":2,"html_url":"https://github.com/agent-ix/repo/pull/2","state":"open","draft":true,"updated_at":"2026-10-20T00:00:00Z","merged_at":null,"head":{"ref":"feature/SWM-2"},"title":"SWM-2"}
          ]
        ]"#;
        let pull_requests = decode_paged_pull_requests(pages.as_bytes()).unwrap();
        assert_eq!(pull_requests.len(), 2);
        assert_eq!(pull_requests[0].state, "MERGED");
        assert!(pull_requests[1].is_draft);
        assert_eq!(pull_requests[0].head_ref_name, "feature/SWM-1");
    }
}

#[cfg(test)]
mod bounded_collection_tests {
    use super::*;
    use ix_trace_rs::trace;
    use std::sync::Barrier;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    #[cfg(unix)]
    #[test]
    #[trace("FR-054-AC-8")]
    fn bounded_github_command_stops_at_the_source_deadline() {
        let mut command = Command::new("sleep");
        command.arg("30");
        let error = output_until(&mut command, Instant::now() + Duration::from_millis(40))
            .expect_err("a stalled GitHub source is bounded");
        assert!(error.contains("did not finish within"));
    }

    #[test]
    #[trace("FR-054-AC-8", "FR-054-AC-10")]
    fn repository_reads_use_four_readers_and_a_failed_repository_keeps_the_others() {
        let repositories = (0..8)
            .map(|index| format!("agent-ix/repo-{index}"))
            .collect::<BTreeSet<_>>();
        let active = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        let barrier = Barrier::new(4);
        let result = read_repositories(&repositories, &|repository| {
            let count = active.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(count, Ordering::SeqCst);
            barrier.wait();
            active.fetch_sub(1, Ordering::SeqCst);
            if repository.ends_with('2') {
                return Err(github_error(
                    repository,
                    "pull request listing",
                    "down".into(),
                ));
            }
            Ok(repository.to_owned())
        });
        assert_eq!(peak.load(Ordering::SeqCst), 4);
        assert_eq!(result.read.len(), 7);
        assert_eq!(
            result.failed.keys().collect::<Vec<_>>(),
            ["agent-ix/repo-2"]
        );
    }

    #[test]
    #[trace("FR-021-AC-6")]
    fn a_failed_branch_search_withholds_only_the_missing_branch_finding() {
        let (issues, recorded) = super::tests::recorded_evidence();
        let project = crate::Project {
            id: issues[0].project_id.clone().expect("fixture project"),
            identifier: Some("SWM".into()),
            name: "Program Review".into(),
            updated_at: None,
            description: String::new(),
            content: None,
            status: "Started".into(),
            status_name: None,
            status_category: Default::default(),
            priority: 0,
            sort_order: 0.0,
            target_date: None,
            team_keys: Vec::new(),
            milestones: Vec::new(),
            initiatives: Vec::new(),
        };
        let started = |identifier: &str| {
            let mut issue = issues[0].clone();
            issue.identifier = identifier.into();
            issue.state_type = WorkflowStateType::Started;
            issue.state_name = "In Progress".into();
            issue.pull_requests.clear();
            issue.attachment_urls.clear();
            issue.attachments_complete = true;
            issue.updated_at = Some("2026-01-01T00:00:00Z".into());
            issue
        };
        let mut with_pull_request = recorded.pull_requests["agent-ix/reconcile-demo"][0].clone();
        with_pull_request.head_ref_name = "me/swm-903".into();
        let started_issues = [started("SWM-901"), started("SWM-902"), started("SWM-903")];
        let repositories = BTreeSet::from(["agent-ix/demo".to_owned()]);
        let mut evidence = ReconcileEvidence {
            pull_requests: BTreeMap::from([("agent-ix/demo".to_owned(), vec![with_pull_request])]),
            ..ReconcileEvidence::default()
        };
        search_unproven_branches(
            &repositories,
            &started_issues,
            &mut evidence,
            &|arguments| {
                let query = arguments.join(" ");
                assert!(!query.contains("SWM-903"), "it has a pull request: {query}");
                Ok(br#"{"data":{"repository":{
                "t0":{"nodes":[],"pageInfo":{"hasNextPage":true}},
                "t1":{"nodes":[],"pageInfo":{"hasNextPage":false}}
            }}}"#
                    .to_vec())
            },
        );
        let report = evaluate_reconcile(
            &project,
            &started_issues,
            &evidence,
            repositories.into_iter().collect(),
            7,
            1_800_000_000.0,
        )
        .expect("report");
        assert_eq!(
            report
                .findings
                .in_progress_without_pr_or_branch
                .iter()
                .map(|finding| finding.identifier.as_str())
                .collect::<Vec<_>>(),
            ["SWM-902"]
        );
        assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
        assert!(report.warnings[0].contains("SWM-901"));
        assert!(report.warnings[0].contains("agent-ix/demo"));
    }

    /// The fixture is GitHub's answer to this query for `SWM-1514` on `agent-ix/ix-board`: the
    /// filter matches inside a branch name and ignores case.
    #[test]
    #[trace("FR-054-AC-27")]
    fn a_recorded_ref_search_finds_a_mid_name_branch_in_another_case() {
        let repositories = BTreeSet::from(["agent-ix/ix-board".to_owned()]);
        let result = search_ticket_branches(&repositories, &["SWM-1514".to_owned()], &|_| {
            Ok(include_bytes!("../tests/fixtures/reconcile/github-branch-search.json").to_vec())
        });
        let branches = &result.read["agent-ix/ix-board"];
        assert_eq!(branches.names, ["peter/swm-1514-bounded-source-check"]);
        assert!(branches.undetermined.is_empty());
    }

    #[test]
    #[trace("FR-054-AC-10", "FR-054-AC-27")]
    fn a_cut_off_branch_search_leaves_only_that_ticket_undetermined() {
        let repositories = BTreeSet::from(["agent-ix/demo".to_owned()]);
        let tickets = ["SWM-1".to_owned(), "SWM-2".to_owned()];
        let github = |_: &[String]| {
            Ok(br#"{"data":{"repository":{
                "t0":{"nodes":[{"name":"swm-10-other"}],"pageInfo":{"hasNextPage":true}},
                "t1":{"nodes":[{"name":"me/swm-2-fix"},{"name":"swm-20"}],"pageInfo":{"hasNextPage":true}}
            }}}"#
            .to_vec())
        };
        let result = search_ticket_branches(&repositories, &tickets, &github);
        let branches = &result.read["agent-ix/demo"];
        assert_eq!(branches.names, ["me/swm-2-fix"]);
        assert_eq!(branches.undetermined, ["SWM-1"]);
        assert!(branch_search_query(&["SWM-1\"){".to_owned()]).is_err());
    }
}
