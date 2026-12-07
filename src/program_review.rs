// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Program-level scope files and a live initiative/project roadmap.

use crate::scope::classify_leaves;
use crate::{Error, Initiative, Issue, Project, WorkflowStateType, WorkspaceSnapshot};
use ix_trace_rs::implements;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;
use thiserror::Error as ThisError;

/// One program's definition: membership, lanes, Linear team and roles (FR-019).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramScope {
    pub program: String,
    /// Linear team key of the program's tickets, such as `QSL`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub linear_team: Option<String>,
    /// Herdr workspace of the program's sessions; the program name when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub herdr_workspace: Option<String>,
    /// Relay address of the coordinator (the minder), in `server:workspace:tab` form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordinator: Option<String>,
    /// Relay address of the fleet orchestrator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orchestrator: Option<String>,
    /// Relay address of the planner that supplies the program's projects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planner: Option<String>,
    /// Location of the program's plan document.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
    #[serde(default)]
    pub initiatives: Vec<NamedRef>,
    #[serde(default)]
    pub projects: Vec<ProjectPlacement>,
    #[serde(default)]
    pub repos: Vec<RepositoryRef>,
    #[serde(default)]
    pub lanes: Vec<LaneRef>,
    #[serde(default)]
    pub out_of_scope: Vec<String>,
}

const GITHUB_REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

fn github_client(timeout: Duration) -> Result<Client, reqwest::Error> {
    Client::builder()
        .user_agent("ix-board")
        .timeout(timeout)
        .build()
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NamedRef {
    pub name: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectPlacement {
    pub name: String,
    pub primary_initiative: String,
    #[serde(default)]
    pub also_in: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RepositoryRef {
    /// GitHub owner/repository path, such as `agent-ix/quire`.
    pub name: String,
    /// A one-line explanation of the repository's role in this program.
    pub purpose: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LaneRef {
    /// Relay address in `server:workspace:tab` form.
    pub address: String,
    /// What this lane owns in the program.
    pub owns: String,
    /// Number of tickets the lane works at once; one when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots: Option<u32>,
}

#[derive(Debug, ThisError)]
pub enum ProgramReviewError {
    #[error("could not read program scope: {0}")]
    Read(#[from] std::io::Error),
    #[error("invalid program scope TOML: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("invalid program scope: {0}")]
    InvalidScope(String),
    #[error("GitHub repository check failed for {repository}: {source}")]
    Github {
        repository: String,
        source: reqwest::Error,
    },
    #[error(
        "cannot verify GitHub repository {repository}: unauthenticated GitHub returned 404 (private or missing repository)"
    )]
    UnverifiableRepository { repository: String },
    #[error(transparent)]
    Linear(#[from] Error),
}

impl From<ProgramReviewError> for Error {
    fn from(error: ProgramReviewError) -> Self {
        Self::ProgramReview {
            message: error.to_string(),
        }
    }
}

impl ProgramScope {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ProgramReviewError> {
        let scope: Self = toml::from_str(&std::fs::read_to_string(path)?)?;
        scope.validate()?;
        Ok(scope)
    }

    fn validate(&self) -> Result<(), ProgramReviewError> {
        if self.program.trim().is_empty() {
            return Err(ProgramReviewError::InvalidScope(
                "program name must not be empty".to_owned(),
            ));
        }
        let mut seen_projects = BTreeSet::new();
        for project in &self.projects {
            if project.name.trim().is_empty() || project.primary_initiative.trim().is_empty() {
                return Err(ProgramReviewError::InvalidScope(
                    "each project needs a name and primary_initiative".to_owned(),
                ));
            }
            if !seen_projects.insert(project.name.to_lowercase()) {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "project {} is placed more than once",
                    project.name
                )));
            }
        }
        for repo in &self.repos {
            if !valid_repo_path(&repo.name) || repo.purpose.trim().is_empty() {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "repository {:?} needs a valid owner/repository path and one-line purpose",
                    repo.name
                )));
            }
        }
        let mut seen_lanes = BTreeSet::new();
        for lane in &self.lanes {
            if !crate::relay_address::is_valid(&lane.address) || lane.owns.trim().is_empty() {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "lane {:?} needs server:workspace:tab and an ownership description",
                    lane.address
                )));
            }
            if lane.slots == Some(0) {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "lane {:?} slots must be a positive whole number",
                    lane.address
                )));
            }
            if !seen_lanes.insert(lane.address.to_lowercase()) {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "lane {:?} is listed more than once",
                    lane.address
                )));
            }
        }
        for (field, value) in [
            ("linear_team", &self.linear_team),
            ("herdr_workspace", &self.herdr_workspace),
            ("plan", &self.plan),
        ] {
            if value.as_ref().is_some_and(|value| value.trim().is_empty()) {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "{field} must not be empty"
                )));
            }
        }
        for (field, value) in self.roles() {
            if !crate::relay_address::is_valid(value) {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "{field} {value:?} must be a server:workspace:tab address"
                )));
            }
            if seen_lanes.contains(&value.to_lowercase()) {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "{field} {value:?} is also listed as a worker lane"
                )));
            }
        }
        Ok(())
    }

    /// The configured role addresses as `(field, address)` pairs, in a fixed order.
    #[implements("FR-019-AC-6")]
    pub fn roles(&self) -> impl Iterator<Item = (&'static str, &str)> {
        [
            ("coordinator", &self.coordinator),
            ("orchestrator", &self.orchestrator),
            ("planner", &self.planner),
        ]
        .into_iter()
        .filter_map(|(field, value)| value.as_deref().map(|value| (field, value)))
    }

    /// The Herdr workspace that holds the program's sessions.
    #[implements("FR-019-AC-6")]
    pub fn workspace(&self) -> &str {
        self.herdr_workspace.as_deref().unwrap_or(&self.program)
    }

    /// Hash of the parts the coordinator guard and its adoption baseline depend on: the program
    /// name, the coordinator and the worker lane addresses. Projects, repositories, lane
    /// descriptions, slots and comments do not change it.
    #[implements("FR-054-AC-18")]
    pub fn guard_revision(&self) -> String {
        let lanes: BTreeSet<String> = self
            .lanes
            .iter()
            .map(|lane| lane.address.to_lowercase())
            .collect();
        hash_parts(
            b"program-guard-v1\0",
            [
                self.program.to_lowercase(),
                self.coordinator
                    .as_deref()
                    .map(str::to_lowercase)
                    .unwrap_or_default(),
            ]
            .into_iter()
            .chain(lanes),
        )
    }

    /// Hash of the program's membership: its Linear team, project names and repositories. Lane
    /// descriptions, slots, roles and comments do not change it.
    #[implements("FR-054-AC-20")]
    pub fn membership_revision(&self) -> String {
        let projects: BTreeSet<String> = self
            .projects
            .iter()
            .map(|project| project.name.to_lowercase())
            .collect();
        let repos: BTreeSet<String> = self
            .repos
            .iter()
            .map(|repo| repo.name.to_lowercase())
            .collect();
        // Counts separate the two name lists so a name cannot move between them unnoticed.
        hash_parts(
            b"program-membership-v1\0",
            [
                self.linear_team
                    .as_deref()
                    .map(str::to_lowercase)
                    .unwrap_or_default(),
                projects.len().to_string(),
            ]
            .into_iter()
            .chain(projects)
            .chain(std::iter::once(repos.len().to_string()))
            .chain(repos),
        )
    }

    /// The revision a cached coordinator report and its idle runs are valid for: the guard
    /// revision and the membership revision together, so either change resets them.
    #[implements("FR-054-AC-20")]
    pub fn report_revision(&self) -> String {
        hash_parts(
            b"program-report-v1\0",
            [self.guard_revision(), self.membership_revision()],
        )
    }
}

/// SHA-256 of a domain tag and length-prefixed parts, so distinct part lists never hash alike.
fn hash_parts(tag: &[u8], parts: impl IntoIterator<Item = String>) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(tag);
    for part in parts {
        hasher.update(part.len().to_le_bytes());
        hasher.update(part.as_bytes());
    }
    format!("{:x}", hasher.finalize())
}

fn valid_repo_path(path: &str) -> bool {
    let mut parts = path.split('/');
    let Some(owner) = parts.next() else {
        return false;
    };
    let Some(repo) = parts.next() else {
        return false;
    };
    parts.next().is_none()
        && [owner, repo].iter().all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        })
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeCheckReport {
    pub missing_initiatives: Vec<String>,
    pub missing_projects: Vec<String>,
    pub missing_repositories: Vec<String>,
    pub unplaced_projects: Vec<String>,
    /// The scope file's `plan`, shown for reference; it does not affect validity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
}

impl ScopeCheckReport {
    pub fn is_valid(&self) -> bool {
        self.missing_initiatives.is_empty()
            && self.missing_projects.is_empty()
            && self.missing_repositories.is_empty()
            && self.unplaced_projects.is_empty()
    }
}

/// Compare a scope file with live Linear and GitHub catalogs.
pub fn check_scope(
    scope: &ProgramScope,
    initiatives: &[Initiative],
    workspace: &WorkspaceSnapshot,
) -> Result<ScopeCheckReport, ProgramReviewError> {
    let mut report = validate_scope_catalog(scope, initiatives, &workspace.projects);
    let client =
        github_client(GITHUB_REQUEST_TIMEOUT).map_err(|source| ProgramReviewError::Github {
            repository: "<client initialization>".to_owned(),
            source,
        })?;
    let token = selected_github_token(
        std::env::var("GITHUB_TOKEN").ok(),
        std::env::var("GH_TOKEN").ok(),
        github_cli_token,
    );
    for repo in &scope.repos {
        let response = request_github_repository(
            &client,
            &format!("https://api.github.com/repos/{}", repo.name),
            &repo.name,
            token.as_deref(),
        )?;
        if repository_is_missing(response.status().as_u16(), token.is_some(), &repo.name)? {
            report.missing_repositories.push(repo.name.clone());
        }
    }
    report.missing_repositories.sort();
    Ok(report)
}

fn github_repository_request(
    client: &Client,
    url: &str,
    token: Option<&str>,
) -> Result<reqwest::blocking::Response, reqwest::Error> {
    let request = client.get(url);
    let request = match token {
        Some(token) => request.bearer_auth(token),
        None => request,
    };
    request.send()
}

fn request_github_repository(
    client: &Client,
    url: &str,
    repository: &str,
    token: Option<&str>,
) -> Result<reqwest::blocking::Response, ProgramReviewError> {
    github_repository_request(client, url, token).map_err(|source| ProgramReviewError::Github {
        repository: repository.to_owned(),
        source,
    })
}

fn selected_github_token(
    github_token: Option<String>,
    gh_token: Option<String>,
    gh_cli_token: impl FnOnce() -> Option<String>,
) -> Option<String> {
    github_token
        .filter(|token| !token.trim().is_empty())
        .or_else(|| gh_token.filter(|token| !token.trim().is_empty()))
        .or_else(gh_cli_token)
        .filter(|token| !token.trim().is_empty())
}

fn repository_is_missing(
    status: u16,
    authenticated: bool,
    repository: &str,
) -> Result<bool, ProgramReviewError> {
    match status {
        200..=299 => Ok(false),
        404 if authenticated => Ok(true),
        404 => Err(ProgramReviewError::UnverifiableRepository {
            repository: repository.to_owned(),
        }),
        _ => Err(ProgramReviewError::InvalidScope(format!(
            "GitHub returned HTTP {status} while checking repository {repository}"
        ))),
    }
}

fn github_cli_token() -> Option<String> {
    let output = Command::new("gh")
        .args(["auth", "token"])
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let token = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (!token.is_empty()).then_some(token)
}

/// Deterministic catalog validation, used for both live checks and recorded fixtures.
#[implements("FR-019-AC-2", "FR-019-AC-6")]
pub fn validate_scope_catalog(
    scope: &ProgramScope,
    initiatives: &[Initiative],
    projects: &[Project],
) -> ScopeCheckReport {
    let mut required_initiatives: Vec<String> =
        scope.initiatives.iter().map(|i| i.name.clone()).collect();
    required_initiatives.extend(scope.projects.iter().flat_map(|project| {
        std::iter::once(project.primary_initiative.clone()).chain(project.also_in.iter().cloned())
    }));
    required_initiatives.sort_by_key(|name| name.to_lowercase());
    required_initiatives.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    let scoped_initiatives = required_initiatives.clone();

    let missing_initiatives = required_initiatives
        .into_iter()
        .filter(|wanted| {
            !initiatives
                .iter()
                .any(|known| same_name(&known.name, wanted))
        })
        .collect();
    let missing_projects = scope
        .projects
        .iter()
        .filter(|wanted| {
            !projects
                .iter()
                .any(|known| same_name(&known.name, &wanted.name))
        })
        .map(|item| item.name.clone())
        .collect();

    let placed: BTreeSet<String> = scope
        .projects
        .iter()
        .map(|project| project.name.to_lowercase())
        .collect();
    let unplaced_projects = projects
        .iter()
        .filter(|project| {
            project.initiatives.iter().any(|initiative| {
                scoped_initiatives
                    .iter()
                    .any(|listed| same_name(listed, &initiative.name))
            })
        })
        .filter(|project| !placed.contains(&project.name.to_lowercase()))
        .map(|project| project.name.clone())
        .collect();
    let mut report = ScopeCheckReport {
        missing_initiatives,
        missing_projects,
        missing_repositories: Vec::new(),
        unplaced_projects,
        plan: scope.plan.clone(),
    };
    report.unplaced_projects.sort();
    report
}

fn same_name(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}

fn compare_names(left: &str, right: &str) -> std::cmp::Ordering {
    left.to_lowercase()
        .cmp(&right.to_lowercase())
        .then_with(|| left.cmp(right))
}

fn sort_names(names: &mut [String]) {
    names.sort_by(|left, right| compare_names(left, right));
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramRoadmap {
    pub initiatives: Vec<RoadmapInitiative>,
    pub unplaced_projects: Vec<RoadmapUnplacedProject>,
    pub initiatives_without_projects: Vec<String>,
    pub projects_in_multiple_initiatives: Vec<String>,
    pub projects_missing_from_scope: Vec<String>,
    pub project_membership_mismatches: Vec<ProjectInitiativeMismatch>,
    pub missing_scope_initiatives: Vec<String>,
    pub missing_scope_projects: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectInitiativeMismatch {
    pub project: String,
    pub missing_from_linear: Vec<String>,
    pub missing_from_scope: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoadmapInitiative {
    pub name: String,
    pub projects: Vec<RoadmapProject>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoadmapProject {
    pub name: String,
    pub status: String,
    pub progress_percent: u8,
    pub open: usize,
    pub done: usize,
    pub canceled: usize,
    pub last_activity: Option<String>,
    pub also_in: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoadmapUnplacedProject {
    pub name: String,
    pub status: String,
    pub progress_percent: u8,
    pub open: usize,
    pub done: usize,
    pub canceled: usize,
    pub last_activity: Option<String>,
}

struct SourceRow<T> {
    source_id: String,
    value: T,
}

struct GroupedInitiative {
    source_id: String,
    name: String,
    projects: Vec<SourceRow<RoadmapProject>>,
}

struct GroupedRoadmap {
    report: ProgramRoadmap,
    initiatives: Vec<GroupedInitiative>,
    unplaced_projects: Vec<SourceRow<RoadmapUnplacedProject>>,
}

/// Build one row per project from a live workspace snapshot. Scope placement
/// names the primary initiative; remaining memberships are rendered as `also_in`.
pub fn build_roadmap(
    initiatives: &[Initiative],
    workspace: &WorkspaceSnapshot,
    scope: Option<&ProgramScope>,
) -> ProgramRoadmap {
    let grouped = group_roadmap(initiatives, workspace, scope);
    let mut report = grouped.report;
    report.initiatives = grouped
        .initiatives
        .into_iter()
        .map(|initiative| RoadmapInitiative {
            name: initiative.name,
            projects: initiative
                .projects
                .into_iter()
                .map(|project| project.value)
                .collect(),
        })
        .collect();
    report.unplaced_projects = grouped
        .unplaced_projects
        .into_iter()
        .map(|project| project.value)
        .collect();
    report
}

/// Build one row per project from a live workspace snapshot. Scope placement
/// names the primary initiative; remaining memberships are rendered as `also_in`.
fn group_roadmap(
    initiatives: &[Initiative],
    workspace: &WorkspaceSnapshot,
    scope: Option<&ProgramScope>,
) -> GroupedRoadmap {
    let mut initiative_by_id: BTreeMap<String, String> = initiatives
        .iter()
        .map(|item| (item.id.clone(), item.name.clone()))
        .collect();
    for project in &workspace.projects {
        for member in &project.initiatives {
            initiative_by_id
                .entry(member.id.clone())
                .or_insert_with(|| member.name.clone());
        }
    }
    let selected_initiatives: Vec<&Initiative> = match scope {
        Some(scope) => {
            let mut names: Vec<String> = scope
                .initiatives
                .iter()
                .map(|item| item.name.clone())
                .collect();
            names.extend(scope.projects.iter().flat_map(|project| {
                std::iter::once(project.primary_initiative.clone())
                    .chain(project.also_in.iter().cloned())
            }));
            initiatives
                .iter()
                .filter(|initiative| names.iter().any(|name| same_name(name, &initiative.name)))
                .collect()
        }
        None => initiatives.iter().collect(),
    };
    let selected_names = selected_initiatives
        .iter()
        .map(|initiative| initiative.name.clone())
        .collect::<BTreeSet<_>>();
    let mut missing_scope_initiatives = scope
        .into_iter()
        .flat_map(|scope| {
            scope
                .initiatives
                .iter()
                .map(|item| item.name.clone())
                .chain(scope.projects.iter().flat_map(|placement| {
                    std::iter::once(placement.primary_initiative.clone())
                        .chain(placement.also_in.iter().cloned())
                }))
        })
        .filter(|name| {
            !initiatives
                .iter()
                .any(|initiative| same_name(&initiative.name, name))
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    sort_names(&mut missing_scope_initiatives);
    let mut missing_scope_projects = scope
        .into_iter()
        .flat_map(|scope| {
            scope
                .projects
                .iter()
                .map(|placement| placement.name.clone())
        })
        .filter(|name| {
            !workspace
                .projects
                .iter()
                .any(|project| same_name(&project.name, name))
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    sort_names(&mut missing_scope_projects);

    let mut result = GroupedRoadmap {
        initiatives: Vec::new(),
        unplaced_projects: Vec::new(),
        report: ProgramRoadmap {
            initiatives: Vec::new(),
            unplaced_projects: Vec::new(),
            initiatives_without_projects: Vec::new(),
            projects_in_multiple_initiatives: Vec::new(),
            projects_missing_from_scope: Vec::new(),
            project_membership_mismatches: Vec::new(),
            missing_scope_initiatives,
            missing_scope_projects,
        },
    };
    let mut assigned = BTreeSet::<String>::new();
    for initiative in selected_initiatives {
        let mut rows = Vec::new();
        for project in &workspace.projects {
            if !assigned.insert(project.id.0.clone()) {
                continue;
            }
            let declared = scope.and_then(|file| {
                file.projects
                    .iter()
                    .find(|item| same_name(&item.name, &project.name))
            });
            if scope.is_some() && declared.is_none() {
                assigned.remove(&project.id.0);
                continue;
            }
            let mut memberships: Vec<String> = project
                .initiatives
                .iter()
                .filter_map(|item| initiative_by_id.get(&item.id).cloned())
                .collect();
            memberships.sort_by(|left, right| compare_names(left, right));
            memberships.dedup_by(|a, b| same_name(a, b));
            let primary = declared
                .map(|item| item.primary_initiative.as_str())
                .or_else(|| memberships.first().map(String::as_str));
            if !primary.is_some_and(|name| same_name(name, &initiative.name)) {
                assigned.remove(&project.id.0);
                continue;
            }
            let mut also_in = declared
                .map(|item| item.also_in.clone())
                .unwrap_or_else(|| {
                    memberships
                        .iter()
                        .filter(|name| !same_name(name, &initiative.name))
                        .cloned()
                        .collect()
                });
            sort_names(&mut also_in);
            if memberships.len() > 1 {
                result
                    .report
                    .projects_in_multiple_initiatives
                    .push(project.name.clone());
            }
            rows.push(SourceRow {
                source_id: project.id.0.clone(),
                value: roadmap_project(project, &workspace.issues, also_in),
            });
        }
        rows.sort_by(|left, right| {
            compare_names(&left.value.name, &right.value.name)
                .then_with(|| left.source_id.cmp(&right.source_id))
        });
        if rows.is_empty() {
            result
                .report
                .initiatives_without_projects
                .push(initiative.name.clone());
        }
        result.initiatives.push(GroupedInitiative {
            source_id: initiative.id.clone(),
            name: initiative.name.clone(),
            projects: rows,
        });
    }
    for project in &workspace.projects {
        if assigned.contains(&project.id.0) {
            continue;
        }
        let included = scope.is_none_or(|file| {
            file.projects
                .iter()
                .any(|item| same_name(&item.name, &project.name))
        });
        if project.initiatives.is_empty() && included {
            result.unplaced_projects.push(SourceRow {
                source_id: project.id.0.clone(),
                value: roadmap_unplaced(project, &workspace.issues),
            });
        } else if scope.is_some()
            && !included
            && project.initiatives.iter().any(|membership| {
                selected_names
                    .iter()
                    .any(|name| same_name(name, &membership.name))
            })
        {
            result
                .report
                .projects_missing_from_scope
                .push(project.name.clone());
        }
    }
    if let Some(scope) = scope {
        for placement in &scope.projects {
            let Some(project) = workspace
                .projects
                .iter()
                .find(|project| same_name(&project.name, &placement.name))
            else {
                continue;
            };
            let expected = std::iter::once(placement.primary_initiative.as_str())
                .chain(placement.also_in.iter().map(String::as_str))
                .collect::<BTreeSet<_>>();
            let actual = project
                .initiatives
                .iter()
                .map(|initiative| initiative.name.as_str())
                .collect::<BTreeSet<_>>();
            let mut missing_from_linear = expected
                .iter()
                .filter(|name| !actual.iter().any(|actual| same_name(name, actual)))
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>();
            let mut missing_from_scope = actual
                .iter()
                .filter(|name| !expected.iter().any(|expected| same_name(name, expected)))
                .map(|name| (*name).to_owned())
                .collect::<Vec<_>>();
            sort_names(&mut missing_from_linear);
            sort_names(&mut missing_from_scope);
            if !missing_from_linear.is_empty() || !missing_from_scope.is_empty() {
                result
                    .report
                    .project_membership_mismatches
                    .push(ProjectInitiativeMismatch {
                        project: project.name.clone(),
                        missing_from_linear,
                        missing_from_scope,
                    });
            }
        }
    }
    result.initiatives.sort_by(|left, right| {
        compare_names(&left.name, &right.name).then_with(|| left.source_id.cmp(&right.source_id))
    });
    result.unplaced_projects.sort_by(|left, right| {
        compare_names(&left.value.name, &right.value.name)
            .then_with(|| left.source_id.cmp(&right.source_id))
    });
    sort_names(&mut result.report.initiatives_without_projects);
    sort_names(&mut result.report.projects_in_multiple_initiatives);
    result.report.projects_in_multiple_initiatives.dedup();
    sort_names(&mut result.report.projects_missing_from_scope);
    result
        .report
        .project_membership_mismatches
        .sort_by(|left, right| compare_names(&left.project, &right.project));
    result
}

fn issue_counts(project: &Project, issues: &[Issue]) -> (usize, usize, usize, Option<String>) {
    let mut open = 0;
    let mut done = 0;
    let mut canceled = 0;
    let mut last_activity = project.updated_at.clone();
    for issue in issues
        .iter()
        .filter(|issue| issue.project_id.as_ref() == Some(&project.id))
    {
        match issue.state_type {
            WorkflowStateType::Completed => done += 1,
            WorkflowStateType::Canceled | WorkflowStateType::Duplicate => canceled += 1,
            _ => open += 1,
        }
        if issue.updated_at.as_ref().is_some_and(|updated| {
            last_activity
                .as_ref()
                .is_none_or(|current| updated > current)
        }) {
            last_activity.clone_from(&issue.updated_at);
        }
    }
    (open, done, canceled, last_activity)
}

fn progress(open: usize, done: usize) -> u8 {
    let total = open + done;
    let value = done
        .saturating_mul(100)
        .checked_div(total)
        .unwrap_or_default()
        .min(100);
    u8::try_from(value).unwrap_or(u8::MAX)
}

fn roadmap_project(project: &Project, issues: &[Issue], also_in: Vec<String>) -> RoadmapProject {
    let (open, done, canceled, last_activity) = issue_counts(project, issues);
    RoadmapProject {
        name: project.name.clone(),
        status: project.status.clone(),
        progress_percent: progress(open, done),
        open,
        done,
        canceled,
        last_activity,
        also_in,
    }
}

fn roadmap_unplaced(project: &Project, issues: &[Issue]) -> RoadmapUnplacedProject {
    let (open, done, canceled, last_activity) = issue_counts(project, issues);
    RoadmapUnplacedProject {
        name: project.name.clone(),
        status: project.status.clone(),
        progress_percent: progress(open, done),
        open,
        done,
        canceled,
        last_activity,
    }
}

/// Native summary roadmap; counts remain nullable when Linear exposes no current aggregate.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryRoadmap {
    /// Deterministically grouped initiatives and their native status.
    pub initiatives: Vec<SummaryRoadmapInitiative>,
    /// Projects without an initiative.
    pub unplaced_projects: Vec<SummaryRoadmapProject>,
    /// Initiatives without a visible project.
    pub initiatives_without_projects: Vec<String>,
    /// Projects with multiple initiative memberships.
    pub projects_in_multiple_initiatives: Vec<String>,
    /// Live projects omitted from the selected scope.
    pub projects_missing_from_scope: Vec<String>,
    /// Declared and live membership differences.
    pub project_membership_mismatches: Vec<ProjectInitiativeMismatch>,
    /// Scope-declared initiatives absent from Linear.
    pub missing_scope_initiatives: Vec<String>,
    /// Scope-declared projects absent from Linear.
    pub missing_scope_projects: Vec<String>,
}

/// Native initiative status with project summaries; no invented progress aggregate.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryRoadmapInitiative {
    /// Linear initiative UUID.
    pub id: String,
    /// Linear initiative URL slug; null when the source supplied none.
    pub identifier: Option<String>,
    /// Initiative display name.
    pub name: String,
    /// Native lifecycle status when available.
    pub status: Option<String>,
    /// Native reported health when available.
    pub health: Option<String>,
    /// Projects assigned to this primary initiative.
    pub projects: Vec<SummaryRoadmapProject>,
    /// UUIDs of every listed project that belongs to this initiative, sorted, including
    /// those listed under another primary initiative.
    pub member_project_ids: Vec<String>,
}

/// Project facts from native Linear summaries, without enumerating tickets.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryRoadmapProject {
    /// Linear project UUID.
    pub id: String,
    /// Linear project URL slug; null when the source supplied none.
    pub identifier: Option<String>,
    /// Project display name.
    pub name: String,
    /// Native lifecycle status.
    pub status: String,
    /// Native estimate-weighted progress, expressed as a percentage.
    pub progress_percent: Option<f64>,
    /// Source of progress; native progress is not completed-ticket percentage.
    pub progress_source: String,
    /// Time the source fetch began, retained from the summary dataset.
    pub observed_at: String,
    /// Open leaf tasks in the cached issue snapshot; null when counts are unavailable.
    pub open: Option<usize>,
    /// Completed leaf tasks; null when counts are unavailable.
    pub done: Option<usize>,
    /// Canceled and duplicate leaf tasks, not part of `total`; null when unavailable.
    pub canceled: Option<usize>,
    /// Countable leaf tasks (`done` plus `open`), as `focus status` counts them; null
    /// when counts are unavailable.
    pub total: Option<usize>,
    /// Where the counts came from; null when counts are unavailable.
    pub counts_source: Option<String>,
    /// Fetch time of the cached issue snapshot that was counted; null when unavailable.
    pub counts_observed_at: Option<String>,
    /// Reason counts are unavailable; empty when they are present.
    pub counts_unavailable_reason: String,
    /// Issue last activity; null because summaries do not expose this aggregate.
    pub last_activity: Option<String>,
    /// Reason issue last activity is unavailable.
    pub activity_unavailable_reason: String,
    /// Native project updatedAt; distinct from issue activity.
    pub project_updated_at: Option<String>,
    /// Other initiative memberships.
    pub also_in: Vec<String>,
}

/// `counts_source` of rows counted from the cached issue snapshot.
const CACHED_COUNTS_SOURCE: &str = "ix_board_cached_issue_leaf_tasks";

impl SummaryRoadmap {
    /// Fills each project row's leaf-task counts from an already-held issue snapshot,
    /// with the FR-010 leaf classification `focus status` uses. It reads nothing from
    /// Linear. `observed_at` is when that snapshot's source read began.
    pub fn count_from_issues(&mut self, detail: &WorkspaceSnapshot, observed_at: &str) {
        let members = detail
            .issues
            .iter()
            .filter(|issue| issue.project_id.is_some())
            .map(|issue| issue.id.clone())
            .collect::<BTreeSet<_>>();
        let leaves = match classify_leaves(detail, &members) {
            Ok(leaves) => leaves,
            Err(error) => {
                self.counts_unavailable(&error.to_string());
                return;
            }
        };
        let parents = detail
            .issues
            .iter()
            .filter_map(|issue| issue.parent_id.as_ref())
            .collect::<BTreeSet<_>>();
        let mut counts = detail
            .projects
            .iter()
            .map(|project| (project.id.0.as_str(), LeafTally::default()))
            .collect::<BTreeMap<_, _>>();
        for issue in &detail.issues {
            let Some(tally) = issue
                .project_id
                .as_ref()
                .and_then(|id| counts.get_mut(id.0.as_str()))
            else {
                continue;
            };
            if leaves.leaf_ids.contains(&issue.id) {
                if issue.state_type == WorkflowStateType::Completed {
                    tally.done += 1;
                } else {
                    tally.open += 1;
                }
            } else if !parents.contains(&issue.id) {
                // A leaf that FR-010 does not count is canceled or a duplicate.
                tally.canceled += 1;
            }
        }
        for row in self.project_rows_mut() {
            match counts.get(row.id.as_str()) {
                Some(tally) => {
                    row.open = Some(tally.open);
                    row.done = Some(tally.done);
                    row.canceled = Some(tally.canceled);
                    row.total = Some(tally.done + tally.open);
                    row.counts_source = Some(CACHED_COUNTS_SOURCE.to_owned());
                    row.counts_observed_at = Some(observed_at.to_owned());
                    row.counts_unavailable_reason = String::new();
                }
                None => {
                    row.clear_counts("project is not in the cached issue snapshot");
                }
            }
        }
    }

    /// Marks every project row's counts unavailable for `reason`.
    pub fn counts_unavailable(&mut self, reason: &str) {
        for row in self.project_rows_mut() {
            row.clear_counts(reason);
        }
    }

    fn project_rows_mut(&mut self) -> impl Iterator<Item = &mut SummaryRoadmapProject> {
        self.initiatives
            .iter_mut()
            .flat_map(|initiative| &mut initiative.projects)
            .chain(&mut self.unplaced_projects)
    }
}

impl SummaryRoadmapProject {
    fn clear_counts(&mut self, reason: &str) {
        self.open = None;
        self.done = None;
        self.canceled = None;
        self.total = None;
        self.counts_source = None;
        self.counts_observed_at = None;
        self.counts_unavailable_reason = reason.to_owned();
    }
}

#[derive(Default)]
struct LeafTally {
    open: usize,
    done: usize,
    canceled: usize,
}

/// Checks scope using only shared native summary catalogs and GitHub probes.
pub fn check_summary_scope(
    scope: &ProgramScope,
    summary: &crate::linear_summary::SummarySnapshot,
) -> Result<ScopeCheckReport, ProgramReviewError> {
    let initiatives = summary
        .initiatives
        .iter()
        .map(|i| i.initiative.clone())
        .collect::<Vec<_>>();
    let workspace = WorkspaceSnapshot {
        projects: summary.projects.iter().map(|p| p.project.clone()).collect(),
        ..WorkspaceSnapshot::default()
    };
    check_scope(scope, &initiatives, &workspace)
}

/// Builds a deterministic native summary roadmap without accessing issues or histories.
pub fn build_summary_roadmap(
    summary: &crate::linear_summary::SummarySnapshot,
    scope: Option<&ProgramScope>,
    observed_at: &str,
) -> SummaryRoadmap {
    let initiatives = summary
        .initiatives
        .iter()
        .map(|i| i.initiative.clone())
        .collect::<Vec<_>>();
    let workspace = WorkspaceSnapshot {
        projects: summary.projects.iter().map(|p| p.project.clone()).collect(),
        ..WorkspaceSnapshot::default()
    };
    // The legacy builder owns ordering, scope diagnostics and single placement.
    // Its ticket-derived values are discarded; this workspace contains no tickets.
    let grouping = group_roadmap(&initiatives, &workspace, scope);
    let native_row = |id: String, name: String, status: String, also_in: Vec<String>| {
        let project = summary.projects.iter().find(|p| p.project.id.0 == id);
        SummaryRoadmapProject {
            identifier: project.and_then(|p| p.project.identifier.clone()),
            id, name, status,
            progress_percent: project.and_then(|p| p.progress).map(|fraction| fraction * 100.0),
            progress_source: "linear_native".to_owned(),
            observed_at: observed_at.to_owned(),
            open: None, done: None, canceled: None,
            total: None, counts_source: None, counts_observed_at: None,
            counts_unavailable_reason: "Linear summary connections expose no current issue totalCount; estimate scope and history arrays are not current issue counts".to_owned(),
            last_activity: None,
            activity_unavailable_reason: "Linear project summaries expose no issue last-activity aggregate".to_owned(),
            project_updated_at: project.map(|p| p.updated_at.clone()),
            also_in,
        }
    };
    let listed = grouping
        .initiatives
        .iter()
        .flat_map(|group| group.projects.iter().map(|p| p.source_id.as_str()))
        .chain(
            grouping
                .unplaced_projects
                .iter()
                .map(|p| p.source_id.as_str()),
        )
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    let member_project_ids = |initiative: &str| {
        summary
            .projects
            .iter()
            .filter(|p| listed.contains(&p.project.id.0))
            .filter(|p| p.project.initiatives.iter().any(|i| i.id == initiative))
            .map(|p| p.project.id.0.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    };
    SummaryRoadmap {
        initiatives: grouping
            .initiatives
            .into_iter()
            .map(|group| {
                let initiative = summary
                    .initiatives
                    .iter()
                    .find(|i| i.initiative.id == group.source_id);
                SummaryRoadmapInitiative {
                    member_project_ids: member_project_ids(&group.source_id),
                    identifier: initiative
                        .map(|i| i.initiative.identifier.clone())
                        .filter(|identifier| !identifier.is_empty()),
                    id: group.source_id,
                    name: group.name,
                    status: initiative.map(|i| i.status.clone()),
                    health: initiative.and_then(|i| i.health.clone()),
                    projects: group
                        .projects
                        .into_iter()
                        .map(|p| {
                            native_row(p.source_id, p.value.name, p.value.status, p.value.also_in)
                        })
                        .collect(),
                }
            })
            .collect(),
        unplaced_projects: grouping
            .unplaced_projects
            .into_iter()
            .map(|p| native_row(p.source_id, p.value.name, p.value.status, Vec::new()))
            .collect(),
        initiatives_without_projects: grouping.report.initiatives_without_projects,
        projects_in_multiple_initiatives: grouping.report.projects_in_multiple_initiatives,
        projects_missing_from_scope: grouping.report.projects_missing_from_scope,
        project_membership_mismatches: grouping.report.project_membership_mismatches,
        missing_scope_initiatives: grouping.report.missing_scope_initiatives,
        missing_scope_projects: grouping.report.missing_scope_projects,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IssueId, ProjectId, TeamKey};

    fn scope() -> ProgramScope {
        toml::from_str(
            r#"
program = "QSL"
out_of_scope = ["Sapho"]

[[initiatives]]
name = "QSL Core"

[[projects]]
name = "Compiler"
primary_initiative = "QSL Core"
also_in = []

[[repos]]
name = "agent-ix/quire"
purpose = "QSpec tooling"

[[lanes]]
address = "host-c:QSL:program-review"
owns = "program review"
"#,
        )
        .unwrap()
    }

    #[test]
    fn empty_environment_token_falls_back_to_the_next_authenticated_source() {
        assert_eq!(
            selected_github_token(Some("  ".to_owned()), Some("gh-token".to_owned()), || {
                panic!("GH_TOKEN should win before gh auth token")
            })
            .as_deref(),
            Some("gh-token")
        );
        assert_eq!(
            selected_github_token(Some(String::new()), Some(" ".to_owned()), || {
                Some("gh-cli-token".to_owned())
            })
            .as_deref(),
            Some("gh-cli-token")
        );
    }

    #[test]
    /// Trace: FR-019-AC-2
    fn unauthenticated_not_found_is_unverifiable_and_names_the_repository() {
        let error = repository_is_missing(404, false, "agent-ix/private-repo").unwrap_err();
        let diagnostic = error.to_string();
        assert!(diagnostic.contains("agent-ix/private-repo"));
        assert!(diagnostic.contains("private or missing"));
        assert!(repository_is_missing(404, true, "agent-ix/private-repo").unwrap());
        assert!(!repository_is_missing(200, false, "agent-ix/public-repo").unwrap());
    }

    fn initiative(name: &str, id: &str) -> Initiative {
        Initiative {
            id: id.into(),
            identifier: format!("I-{id}"),
            name: name.into(),
        }
    }

    fn project(name: &str, memberships: Vec<Initiative>) -> Project {
        Project {
            id: ProjectId(name.into()),
            identifier: None,
            name: name.into(),
            description: String::new(),
            content: None,
            updated_at: Some("2026-10-20T00:00:00Z".into()),
            status: "Started".into(),
            status_name: None,
            status_category: Default::default(),
            priority: 0,
            sort_order: 0.0,
            target_date: None,
            team_keys: vec![TeamKey("QSL".into())],
            milestones: Vec::new(),
            initiatives: memberships,
        }
    }

    #[test]
    /// Trace: FR-019-AC-1
    fn parses_scope_and_rejects_stored_tallies() {
        let parsed = scope();
        parsed.validate().unwrap();
        assert_eq!(parsed.repos[0].purpose, "QSpec tooling");
        assert!(
            toml::from_str::<ProgramScope>(
                r#"program="bad"
count=17"#
            )
            .is_err()
        );
    }

    #[test]
    /// Trace: FR-019-AC-1
    fn scope_loader_reads_the_documented_toml_format() {
        let input = r#"program = "QSL"
[[initiatives]]
name = "QSL Core"
[[projects]]
name = "Compiler"
primary_initiative = "QSL Core"
[[repos]]
name = "agent-ix/quire"
purpose = "Spec tooling"
[[lanes]]
address = "host-c:QSL:program-review"
owns = "program review"
"#;
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), input).unwrap();
        let loaded = ProgramScope::load(file.path()).unwrap();
        assert_eq!(loaded.program, "QSL");
        assert_eq!(loaded.projects[0].primary_initiative, "QSL Core");
    }

    #[test]
    /// Trace: FR-019-AC-2
    fn catalog_check_reports_missing_projects_and_unplaced_projects() {
        let scope = scope();
        let initiatives = vec![initiative("QSL Core", "2")];
        let projects = vec![project("Runtime", vec![initiative("QSL Core", "2")])];
        let report = validate_scope_catalog(&scope, &initiatives, &projects);
        assert_eq!(report.missing_projects, ["Compiler"]);
        assert_eq!(report.unplaced_projects, ["Runtime"]);
        assert!(!report.is_valid());
    }

    #[test]
    /// Trace: FR-020-AC-1, FR-020-AC-2
    fn roadmap_places_shared_project_once_and_uses_live_issue_counts() {
        let core = initiative("QSL Core", "2");
        let ecosystem = initiative("QSL Ecosystem", "4");
        let project = project("Compiler", vec![core.clone(), ecosystem.clone()]);
        let issues = vec![
            Issue {
                id: IssueId("1".into()),
                identifier: "QSL-1".into(),
                title: "done".into(),
                description: None,
                state: "Done".into(),
                state_name: "Done".into(),
                state_type: WorkflowStateType::Completed,
                parent_id: None,
                team_key: TeamKey("QSL".into()),
                assignee_id: None,
                assignee_name: None,
                project_id: Some(project.id.clone()),
                project_milestone_id: None,
                priority: 0.0,
                sort_order: 0.0,
                blocked_by: Vec::new(),
                created_at: None,
                updated_at: Some("2026-10-21T00:00:00Z".into()),
                attachment_urls: Vec::new(),
                attachments_complete: true,
                started_at: None,
                completed_at: None,
                pull_requests: Vec::new(),
            },
            Issue {
                id: IssueId("2".into()),
                identifier: "QSL-2".into(),
                title: "open".into(),
                description: None,
                state: "Started".into(),
                state_name: "Started".into(),
                state_type: WorkflowStateType::Started,
                parent_id: None,
                team_key: TeamKey("QSL".into()),
                assignee_id: None,
                assignee_name: None,
                project_id: Some(project.id.clone()),
                project_milestone_id: None,
                priority: 0.0,
                sort_order: 0.0,
                blocked_by: Vec::new(),
                created_at: None,
                updated_at: None,
                attachment_urls: Vec::new(),
                attachments_complete: true,
                started_at: None,
                completed_at: None,
                pull_requests: Vec::new(),
            },
        ];
        let workspace = WorkspaceSnapshot {
            projects: vec![project],
            issues,
            fetched_at: 0,
        };
        let report = build_roadmap(&[ecosystem, core], &workspace, None);
        let listed = report
            .initiatives
            .iter()
            .flat_map(|initiative| &initiative.projects)
            .collect::<Vec<_>>();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].progress_percent, 50);
        assert_eq!(listed[0].open, 1);
        assert_eq!(listed[0].done, 1);
        assert_eq!(listed[0].also_in, ["QSL Ecosystem"]);
        assert_eq!(
            listed[0].last_activity.as_deref(),
            Some("2026-10-21T00:00:00Z")
        );
    }

    #[test]
    /// Trace: FR-020-AC-3, FR-020-AC-4
    fn scoped_roadmap_reports_empty_and_unplaced_members_in_stable_order() {
        let core = initiative("QSL Core", "2");
        let ecosystem = initiative("QSL Ecosystem", "4");
        let zulu = project("Zulu", vec![core.clone(), ecosystem.clone()]);
        let alpha = project("Alpha", Vec::new());
        let mut file = scope();
        file.projects.push(ProjectPlacement {
            name: "Zulu".into(),
            primary_initiative: "QSL Core".into(),
            also_in: vec!["QSL Ecosystem".into()],
        });
        file.projects.push(ProjectPlacement {
            name: "Alpha".into(),
            primary_initiative: "QSL Core".into(),
            also_in: Vec::new(),
        });
        file.initiatives.push(NamedRef {
            name: "QSL Empty".into(),
        });
        let initiatives = [initiative("QSL Empty", "8"), ecosystem, core];
        let workspace = WorkspaceSnapshot {
            projects: vec![zulu, alpha],
            issues: Vec::new(),
            fetched_at: 0,
        };
        let report = build_roadmap(&initiatives, &workspace, Some(&file));
        assert_eq!(
            report
                .initiatives
                .iter()
                .map(|row| row.name.as_str())
                .collect::<Vec<_>>(),
            ["QSL Core", "QSL Ecosystem", "QSL Empty"]
        );
        assert_eq!(
            report.initiatives_without_projects,
            ["QSL Ecosystem", "QSL Empty"]
        );
        assert!(report.unplaced_projects.is_empty());
        assert_eq!(report.projects_in_multiple_initiatives, ["Zulu"]);
        let unscoped = build_roadmap(&initiatives, &workspace, None);
        assert_eq!(unscoped.unplaced_projects[0].name, "Alpha");
    }

    #[test]
    /// Trace: FR-019-AC-3
    fn scope_repository_probe_times_out() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::sync::mpsc;
        use std::thread;

        assert!(!GITHUB_REQUEST_TIMEOUT.is_zero());
        assert!(GITHUB_REQUEST_TIMEOUT <= Duration::from_secs(30));
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (request_ready_tx, request_ready_rx) = mpsc::channel();
        let (respond_tx, respond_rx) = mpsc::channel();
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut request = [0; 512];
            let _ = stream.read(&mut request);
            request_ready_tx.send(()).unwrap();
            respond_rx.recv().unwrap();
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n");
        });
        let client = github_client(Duration::from_millis(30)).unwrap();
        let (result_tx, result_rx) = mpsc::channel();
        let request_url = format!("http://{address}/repos/agent-ix/quire");
        let client_thread = thread::spawn(move || {
            let result = request_github_repository(&client, &request_url, "agent-ix/quire", None);
            let result = match result {
                Err(error) => (
                    error.to_string(),
                    matches!(error, ProgramReviewError::Github { source, .. } if source.is_timeout()),
                ),
                Ok(_) => ("request unexpectedly succeeded".to_owned(), false),
            };
            result_tx.send(result).unwrap();
        });
        request_ready_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("server accepted the repository request");
        let (diagnostic, timed_out) = result_rx
            .recv_timeout(Duration::from_secs(2))
            .expect("client completed the bounded request");
        respond_tx.send(()).unwrap();
        client_thread.join().unwrap();
        server.join().unwrap();
        assert!(diagnostic.contains("agent-ix/quire"));
        assert!(timed_out, "expected request timeout, got: {diagnostic}");
    }

    #[test]
    /// Trace: FR-020-AC-6
    fn scoped_roadmap_reports_projects_outside_scope_and_membership_mismatches() {
        let core = initiative("QSL Core", "2");
        let ecosystem = initiative("QSL Ecosystem", "4");
        let compiler = project("Compiler", vec![ecosystem.clone()]);
        let runtime = project("Runtime", vec![core.clone()]);
        let workspace = WorkspaceSnapshot {
            projects: vec![compiler, runtime],
            issues: Vec::new(),
            fetched_at: 0,
        };

        let report = build_roadmap(&[core], &workspace, Some(&scope()));

        assert_eq!(report.projects_missing_from_scope, ["Runtime"]);
        assert_eq!(report.project_membership_mismatches.len(), 1);
        assert_eq!(
            report.project_membership_mismatches[0],
            ProjectInitiativeMismatch {
                project: "Compiler".to_owned(),
                missing_from_linear: vec!["QSL Core".to_owned()],
                missing_from_scope: vec!["QSL Ecosystem".to_owned()],
            }
        );
    }

    #[test]
    /// Trace: FR-020-AC-6
    fn scoped_roadmap_reports_missing_scope_catalog_entries() {
        let core = initiative("QSL Core", "2");
        let workspace = WorkspaceSnapshot {
            projects: vec![project("Compiler", vec![core.clone()])],
            issues: Vec::new(),
            fetched_at: 0,
        };
        let mut scope = scope();
        scope.initiatives.push(NamedRef {
            name: "Missing Initiative".to_owned(),
        });
        scope.projects.push(ProjectPlacement {
            name: "Missing Project".to_owned(),
            primary_initiative: "Missing Initiative".to_owned(),
            also_in: Vec::new(),
        });

        let report = build_roadmap(&[core], &workspace, Some(&scope));

        assert_eq!(report.missing_scope_initiatives, ["Missing Initiative"]);
        assert_eq!(report.missing_scope_projects, ["Missing Project"]);
    }

    #[test]
    /// Trace: FR-020-AC-4, FR-020-AC-6
    fn scoped_roadmap_diagnostic_names_sort_case_insensitively_with_stable_ties() {
        let core = initiative("QSL Core", "2");
        let gamma = initiative("QSL Gamma", "3");
        let epsilon = initiative("QSL epsilon", "4");
        let mut file = scope();
        file.initiatives.extend([
            NamedRef {
                name: "zeta Initiative".into(),
            },
            NamedRef {
                name: "alpha Initiative".into(),
            },
        ]);
        file.projects[0] = ProjectPlacement {
            name: "zeta Compiler".into(),
            primary_initiative: "QSL Omega".into(),
            also_in: vec!["QSL beta".into(), "QSL Delta".into()],
        };
        file.projects.push(ProjectPlacement {
            name: "Alpha Compiler".into(),
            primary_initiative: "qsl alpha".into(),
            also_in: Vec::new(),
        });
        for name in ["zeta Project", "alpha Project", "Alpha Project"] {
            file.projects.push(ProjectPlacement {
                name: name.into(),
                primary_initiative: "QSL Core".into(),
                also_in: Vec::new(),
            });
        }
        let workspace = WorkspaceSnapshot {
            projects: vec![
                project("zeta Compiler", vec![gamma, epsilon]),
                project("Alpha Compiler", vec![core.clone()]),
                project("zeta Runtime", vec![core.clone()]),
                project("alpha Runtime", vec![core.clone()]),
                project("Alpha Runtime", vec![core.clone()]),
            ],
            issues: Vec::new(),
            fetched_at: 0,
        };

        let report = build_roadmap(&[core], &workspace, Some(&file));

        assert_eq!(
            report.missing_scope_initiatives,
            [
                "alpha Initiative",
                "qsl alpha",
                "QSL beta",
                "QSL Delta",
                "QSL Omega",
                "zeta Initiative"
            ]
        );
        assert_eq!(
            report.missing_scope_projects,
            ["Alpha Project", "alpha Project", "zeta Project"]
        );
        assert_eq!(
            report.projects_missing_from_scope,
            ["Alpha Runtime", "alpha Runtime", "zeta Runtime"]
        );
        assert_eq!(
            report
                .project_membership_mismatches
                .iter()
                .map(|mismatch| mismatch.project.as_str())
                .collect::<Vec<_>>(),
            ["Alpha Compiler", "zeta Compiler"]
        );
        assert_eq!(
            report.project_membership_mismatches[0].missing_from_linear,
            ["qsl alpha"]
        );
        assert_eq!(
            report.project_membership_mismatches[1].missing_from_linear,
            ["QSL beta", "QSL Delta", "QSL Omega"]
        );
        assert_eq!(
            report.project_membership_mismatches[1].missing_from_scope,
            ["QSL epsilon", "QSL Gamma"]
        );
    }

    #[test]
    /// Trace: FR-020-AC-1, FR-020-AC-4
    fn roadmap_also_in_names_sort_case_insensitively_in_scoped_and_unscoped_modes() {
        let core = initiative("QSL Core", "2");
        let upper_alpha = initiative("QSL Alpha", "3");
        let lower_alpha = initiative("qsl alpha", "4");
        let beta = initiative("QSL beta", "5");
        let zeta = initiative("QSL zeta", "6");
        let initiatives = [
            core.clone(),
            zeta.clone(),
            beta.clone(),
            lower_alpha.clone(),
            upper_alpha.clone(),
        ];
        let memberships = vec![
            core.clone(),
            zeta.clone(),
            beta.clone(),
            lower_alpha.clone(),
            upper_alpha.clone(),
        ];
        let mut file = scope();
        file.projects[0] = ProjectPlacement {
            name: "Scoped".into(),
            primary_initiative: "QSL Core".into(),
            also_in: vec![
                "QSL zeta".into(),
                "QSL beta".into(),
                "qsl alpha".into(),
                "QSL Alpha".into(),
            ],
        };
        let scoped_workspace = WorkspaceSnapshot {
            projects: vec![project("Scoped", memberships.clone())],
            issues: Vec::new(),
            fetched_at: 0,
        };
        let scoped = build_roadmap(&initiatives, &scoped_workspace, Some(&file));
        let scoped_project = scoped
            .initiatives
            .iter()
            .find(|row| row.name == "QSL Core")
            .unwrap()
            .projects
            .first()
            .unwrap();
        assert_eq!(
            scoped_project.also_in,
            ["QSL Alpha", "qsl alpha", "QSL beta", "QSL zeta"]
        );

        let unscoped_workspace = WorkspaceSnapshot {
            projects: vec![project(
                "Unscoped",
                vec![
                    core.clone(),
                    zeta.clone(),
                    beta.clone(),
                    lower_alpha.clone(),
                ],
            )],
            issues: Vec::new(),
            fetched_at: 0,
        };
        let unscoped_initiatives = [core, zeta, beta, lower_alpha];
        let unscoped = build_roadmap(&unscoped_initiatives, &unscoped_workspace, None);
        let unscoped_project = unscoped
            .initiatives
            .iter()
            .find(|row| row.name == "qsl alpha")
            .unwrap()
            .projects
            .first()
            .unwrap();
        assert_eq!(unscoped_project.name, "Unscoped");
        assert_eq!(
            unscoped_project.also_in,
            ["QSL beta", "QSL Core", "QSL zeta"]
        );
    }
}
