// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Program records (the relay program document body) and a live initiative/project roadmap.

use crate::scope::classify_leaves;
use crate::work_scope::{Scope, ScopeRefKind};
use crate::{Error, Initiative, Issue, Project, WorkflowStateType, WorkspaceSnapshot};
use ix_trace_rs::implements;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::process::{Command, Stdio};
use std::time::Duration;
use thiserror::Error as ThisError;

/// The only program-document schema version this build reads and writes.
pub const PROGRAM_SCHEMA_VERSION: i64 = 1;
const OLDEST_READABLE_PROGRAM_SCHEMA_VERSION: i64 = 1;
/// Features a reader can preserve when it loads and edits a program document.
pub const PROGRAM_READER_CAPABILITIES: &[&str] = &[
    "batch.planning",
    "delivery.typed-why",
    "delivery.dependency-edges",
    "delivery.ticket-delivery",
    "program.lifecycle",
    "plan.owner-recorded",
    "program.owner-tip",
    "plan.owner-recorded.board",
];

/// How a program's lanes get work (FR-019-AC-10).
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, clap::ValueEnum)]
#[serde(rename_all = "snake_case")]
pub enum AssignmentMode {
    /// The orchestrator assigns Blocks of tickets ([`crate::block`]).
    Blocks,
    /// The orchestrator assigns plan chunks.
    Chunks,
    /// Lanes take the next ready tickets the planner supplies.
    #[default]
    #[value(name = "ready_queue")]
    ReadyQueue,
}

impl AssignmentMode {
    /// Whether this is the default mode, which the program document never writes.
    #[must_use]
    #[implements("FR-019-AC-10")]
    pub const fn is_ready_queue(&self) -> bool {
        matches!(self, Self::ReadyQueue)
    }

    /// The mode's document spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Blocks => "blocks",
            Self::Chunks => "chunks",
            Self::ReadyQueue => "ready_queue",
        }
    }
}

/// Factory write-back is an explicit choice in each program document.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FactoryPolicy {
    /// Permit the plan to follow moves proved by replay.
    #[serde(default)]
    pub advance: bool,
}

impl FactoryPolicy {
    fn disabled(&self) -> bool {
        !self.advance
    }
}

/// One program's definition: scope, lanes, Linear team and roles (FR-019, FR-055).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramScope {
    /// Digest of the last committed Board operation in the program stream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) owner_tip: Option<String>,
    /// Pinned journal keys only. The original records live in the owner stream.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) originals: Option<crate::plan::authority::satisfaction::Index>,
    /// Original program decisions. Legacy documents omit this key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<crate::program_registry::lifecycle::Control>,
    /// Stored schema version. Readers accept the supported range; writes use
    /// [`PROGRAM_SCHEMA_VERSION`].
    pub version: i64,
    pub program: String,
    /// Whether the coordinator guard blocks turns and spends reminders for this program.
    #[serde(default)]
    pub enforce: bool,
    /// How lanes get work: Blocks, plan chunks or ready-queue tickets. Never written when it is
    /// the default, `ready_queue`, so documents without the key stay byte-identical.
    #[serde(default, skip_serializing_if = "AssignmentMode::is_ready_queue")]
    pub assignment: AssignmentMode,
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
    /// Linear project where `problem report` files broken tools, credentials and hosts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feedback_project: Option<String>,
    /// What the program covers, set with `scope set --program`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
    #[serde(default)]
    pub repos: Vec<RepositoryRef>,
    #[serde(default)]
    pub lanes: Vec<LaneRef>,
    /// Planner-approved fixed queues and one-shot project starts.
    #[serde(default, skip_serializing_if = "crate::automation::Policy::is_empty")]
    pub automation: crate::automation::Policy,
    /// Optional factory write-back policy.
    #[serde(default, skip_serializing_if = "FactoryPolicy::disabled")]
    pub factory: FactoryPolicy,
    /// The stored plan (FR-075), changed by `plan` commands only.
    #[serde(default, skip_serializing_if = "crate::plan::document::Plan::is_empty")]
    pub plan: crate::plan::document::Plan,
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
    /// Number of tickets the lane works at once; one when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slots: Option<u32>,
    /// Narrow this lane to a named service or implementation slice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub binding: Option<DutyBinding>,
}

/// A bound lane has no general dispatch authority. The domain is a program repository.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DutyBinding {
    pub role: DutyRole,
    pub domain: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<ServiceRequest>,
}

/// One requested output. Clearing a request preserves the role restriction.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceRequest {
    pub id: String,
    pub ticket: String,
    pub scope_set_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, clap::ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum DutyRole {
    CodeLead,
    Coder,
    Integrator,
    Reviewer,
    Specialist,
}

impl DutyRole {
    #[implements("FR-057-AC-7")]
    pub fn name(self) -> &'static str {
        match self {
            Self::CodeLead => "code-lead",
            Self::Coder => "coder",
            Self::Integrator => "integrator",
            Self::Reviewer => "reviewer",
            Self::Specialist => "specialist",
        }
    }
}

impl DutyBinding {
    #[implements("FR-057-AC-7")]
    fn valid(&self, repos: &[RepositoryRef]) -> bool {
        repos
            .iter()
            .any(|r| r.name.eq_ignore_ascii_case(&self.domain))
            && self.request.as_ref().is_none_or(|r| {
                r.scope_set_at_ms > 0
                    && crate::work_scope::is_ticket_identifier(&r.ticket)
                    && !r.id.is_empty()
                    && r.id.len() <= 64
                    && r.id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
                    && r.pr != Some(0)
                    && (self.role != DutyRole::Reviewer || r.pr.is_some())
            })
    }
}

#[derive(Debug, ThisError)]
pub enum ProgramReviewError {
    #[error("invalid program document: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("invalid program: {0}")]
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
    /// Protected programs cannot use ordinary grants or provider effects.
    #[must_use]
    pub(crate) fn protected(&self) -> bool {
        self.lifecycle.is_some() || self.originals.is_some() || self.owner_tip.is_some()
    }
    /// Reads and validates the body of the relay program document `name`.
    ///
    /// # Errors
    ///
    /// The body has another schema version, does not match the schema, fails validation, or
    /// names another program.
    #[implements("FR-019-AC-1", "FR-055-AC-8")]
    pub fn from_body(name: &str, body: &serde_json::Value) -> Result<Self, ProgramReviewError> {
        let version = body.get("version").and_then(serde_json::Value::as_i64);
        if !version.is_some_and(|version| {
            (OLDEST_READABLE_PROGRAM_SCHEMA_VERSION..=PROGRAM_SCHEMA_VERSION).contains(&version)
        }) {
            let found = version.map_or_else(|| "no version".to_owned(), |v| format!("version {v}"));
            let advice = match version {
                Some(version) if version > PROGRAM_SCHEMA_VERSION => {
                    format!("upgrade ix-board to a reader for program schema version {version}")
                }
                _ => format!(
                    "use a valid program document with schema version {PROGRAM_SCHEMA_VERSION}"
                ),
            };
            return Err(ProgramReviewError::InvalidScope(format!(
                "program document {name} has {found}; this ix-board reads program schema versions \
                 {OLDEST_READABLE_PROGRAM_SCHEMA_VERSION} through {PROGRAM_SCHEMA_VERSION} and supports reader capabilities {}; {advice}. \
                 The stored document was not changed; do not delete or recreate it.",
                PROGRAM_READER_CAPABILITIES.join(", ")
            )));
        }
        let scope: Self = serde_json::from_value(body.clone()).map_err(|error| {
            ProgramReviewError::InvalidScope(format!(
                "program document {name} uses fields this reader cannot preserve: {error}; this reader supports {}; upgrade ix-board to a reader that supports the stored plan fields. The stored document was not changed; do not delete or recreate it.",
                PROGRAM_READER_CAPABILITIES.join(", ")
            ))
        })?;
        scope.validate()?;
        if scope.program != name {
            return Err(ProgramReviewError::InvalidScope(format!(
                "program document {name} names program {:?}",
                scope.program
            )));
        }
        Ok(scope)
    }

    /// The validated document body.
    ///
    /// # Errors
    ///
    /// The program fails validation.
    #[implements("FR-055-AC-19")]
    pub fn to_body(&self) -> Result<serde_json::Value, ProgramReviewError> {
        self.validate()?;
        Ok(serde_json::to_value(self)?)
    }

    #[implements("FR-057-AC-7", "FR-061-AC-1")]
    fn validate(&self) -> Result<(), ProgramReviewError> {
        self.automation
            .validate()
            .map_err(ProgramReviewError::InvalidScope)?;
        if !(OLDEST_READABLE_PROGRAM_SCHEMA_VERSION..=PROGRAM_SCHEMA_VERSION)
            .contains(&self.version)
        {
            return Err(ProgramReviewError::InvalidScope(format!(
                "version must be between {OLDEST_READABLE_PROGRAM_SCHEMA_VERSION} and \
                 {PROGRAM_SCHEMA_VERSION}"
            )));
        }
        if !relay_core::program::is_program_name(&self.program) {
            return Err(ProgramReviewError::InvalidScope(format!(
                "program name {:?} must match ^[A-Za-z][A-Za-z0-9_-]{{0,63}}$",
                self.program
            )));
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
            if !crate::relay_address::is_valid(&lane.address) {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "lane {:?} needs a server:workspace:tab address",
                    lane.address
                )));
            }
            if lane.binding.as_ref().is_some_and(|b| !b.valid(&self.repos)) {
                return Err(ProgramReviewError::InvalidScope(format!(
                    "lane {} requires a registered repository domain and a valid scoped request (review requires PR)",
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

    /// The session that assigns lanes: the orchestrator, or the coordinator when the program
    /// names no orchestrator.
    #[must_use]
    #[implements("FR-035-AC-17")]
    pub fn assigner(&self) -> Option<&str> {
        self.orchestrator.as_deref().or(self.coordinator.as_deref())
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

    /// The program scope, or an empty one when none is set.
    #[must_use]
    pub fn work_scope(&self) -> Scope {
        self.scope.clone().unwrap_or_default()
    }

    /// A new version-1 program with roles and no scope.
    #[must_use]
    #[implements("FR-061-AC-1")]
    pub fn new(program: &str) -> Self {
        Self {
            originals: None,
            owner_tip: None,
            lifecycle: None,
            automation: Default::default(),
            factory: Default::default(),
            plan: Default::default(),
            version: PROGRAM_SCHEMA_VERSION,
            program: program.to_owned(),
            enforce: false,
            assignment: AssignmentMode::ReadyQueue,
            linear_team: None,
            herdr_workspace: None,
            coordinator: None,
            orchestrator: None,
            planner: None,
            feedback_project: None,
            scope: None,
            repos: Vec::new(),
            lanes: Vec::new(),
        }
    }

    /// Hash of the parts the coordinator guard depends on: the program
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

    /// Hash of the program's membership: its Linear team, scope references and repositories. Lane
    /// descriptions, slots, roles and comments do not change it.
    #[implements("FR-054-AC-20")]
    pub fn membership_revision(&self) -> String {
        let projects: BTreeSet<String> = self
            .scope
            .iter()
            .flat_map(|scope| &scope.refs)
            .map(|reference| reference.key().to_lowercase())
            .collect();
        let repos: BTreeSet<String> = self
            .repos
            .iter()
            .map(|repo| repo.name.to_lowercase())
            .collect();
        // Counts separate the two name lists so a name cannot move between them unnoticed.
        hash_parts(
            b"program-membership-v2\0",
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

    /// A cached finding must still have the same role and request authority.
    /// Include bindings only here, preserving membership and guard identities.
    #[implements("FR-054-AC-20", "FR-057-AC-7")]
    pub fn report_revision(&self) -> String {
        let bindings: BTreeSet<_> = self
            .lanes
            .iter()
            .filter_map(|lane| {
                let binding = lane.binding.as_ref()?;
                let mut parts = vec![
                    lane.address.to_lowercase(),
                    binding.role.name().to_owned(),
                    binding.domain.clone(),
                ];
                if let Some(request) = &binding.request {
                    parts.extend([
                        request.id.clone(),
                        request.ticket.clone(),
                        request.scope_set_at_ms.to_string(),
                        request.pr.map(|pr| pr.to_string()).unwrap_or_default(),
                    ]);
                }
                Some(hash_parts(b"program-binding-v1\0", parts))
            })
            .collect();
        hash_parts(
            b"program-report-v1\0",
            [self.guard_revision(), self.membership_revision()]
                .into_iter()
                .chain(bindings),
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

pub(crate) fn valid_repo_path(path: &str) -> bool {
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
}

impl ScopeCheckReport {
    pub fn is_valid(&self) -> bool {
        self.missing_initiatives.is_empty()
            && self.missing_projects.is_empty()
            && self.missing_repositories.is_empty()
    }
}

/// Compare a program with live Linear and GitHub catalogs.
pub fn check_scope(
    scope: &ProgramScope,
    initiatives: &[Initiative],
    workspace: &WorkspaceSnapshot,
) -> Result<ScopeCheckReport, ProgramReviewError> {
    crate::source::operation::Port::RepositoryValidate
        .admit()
        .map_err(ProgramReviewError::InvalidScope)?;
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

/// Deterministic catalog validation, used for both live checks and recorded fixtures: every
/// initiative and project reference of the program scope must name a live record.
#[implements("FR-019-AC-2", "FR-019-AC-6")]
pub fn validate_scope_catalog(
    scope: &ProgramScope,
    initiatives: &[Initiative],
    projects: &[Project],
) -> ScopeCheckReport {
    let refs = scope.scope.iter().flat_map(|s| &s.refs);
    let shown = |r: &crate::work_scope::ScopeRef| r.to_string();
    let mut report = ScopeCheckReport {
        missing_initiatives: refs
            .clone()
            .filter(|r| r.kind == ScopeRefKind::Initiative)
            .filter(|r| {
                !initiatives.iter().any(|known| known.id == r.id)
                    && !projects
                        .iter()
                        .flat_map(|p| &p.initiatives)
                        .any(|known| known.id == r.id)
            })
            .map(shown)
            .collect(),
        missing_projects: refs
            .filter(|r| r.kind == ScopeRefKind::Project)
            .filter(|r| !projects.iter().any(|known| known.id.0 == r.id))
            .map(shown)
            .collect(),
        missing_repositories: Vec::new(),
    };
    report.missing_initiatives.sort();
    report.missing_projects.sort();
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
    pub missing_scope_initiatives: Vec<String>,
    pub missing_scope_projects: Vec<String>,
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

/// The initiatives and projects a program scope selects for the roadmap: its initiative
/// references with their projects, and its project references with their initiatives.
struct ScopedRoadmap {
    initiative_ids: BTreeSet<String>,
    project_ids: BTreeSet<String>,
    missing_initiatives: Vec<String>,
    missing_projects: Vec<String>,
}

impl ScopedRoadmap {
    #[implements("FR-020-AC-2")]
    fn new(file: &ProgramScope, initiatives: &[Initiative], workspace: &WorkspaceSnapshot) -> Self {
        let mut out = Self {
            initiative_ids: BTreeSet::new(),
            project_ids: BTreeSet::new(),
            missing_initiatives: Vec::new(),
            missing_projects: Vec::new(),
        };
        for reference in file.scope.iter().flat_map(|scope| &scope.refs) {
            let label = reference
                .label
                .clone()
                .unwrap_or_else(|| reference.id.clone());
            match reference.kind {
                ScopeRefKind::Initiative => {
                    if !initiatives.iter().any(|i| i.id == reference.id) {
                        out.missing_initiatives.push(label);
                        continue;
                    }
                    out.initiative_ids.insert(reference.id.clone());
                    out.project_ids.extend(
                        workspace
                            .projects
                            .iter()
                            .filter(|p| p.initiatives.iter().any(|i| i.id == reference.id))
                            .map(|p| p.id.0.clone()),
                    );
                }
                ScopeRefKind::Project => {
                    let Some(project) = workspace.projects.iter().find(|p| p.id.0 == reference.id)
                    else {
                        out.missing_projects.push(label);
                        continue;
                    };
                    out.project_ids.insert(project.id.0.clone());
                    out.initiative_ids
                        .extend(project.initiatives.iter().map(|i| i.id.clone()));
                }
                ScopeRefKind::Ticket => {}
            }
        }
        out
    }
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
    let scoped = scope.map(|file| ScopedRoadmap::new(file, initiatives, workspace));
    let selected_initiatives: Vec<&Initiative> = match &scoped {
        Some(scoped) => initiatives
            .iter()
            .filter(|initiative| scoped.initiative_ids.contains(&initiative.id))
            .collect(),
        None => initiatives.iter().collect(),
    };
    let selected_names = selected_initiatives
        .iter()
        .map(|initiative| initiative.name.clone())
        .collect::<BTreeSet<_>>();
    let (mut missing_scope_initiatives, mut missing_scope_projects) = scoped
        .as_ref()
        .map(|s| (s.missing_initiatives.clone(), s.missing_projects.clone()))
        .unwrap_or_default();
    sort_names(&mut missing_scope_initiatives);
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
            let declared = scoped
                .as_ref()
                .is_none_or(|s| s.project_ids.contains(&project.id.0));
            if !declared {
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
            let primary = memberships
                .iter()
                .find(|name| scoped.is_none() || selected_names.contains(*name))
                .map(String::as_str);
            if !primary.is_some_and(|name| same_name(name, &initiative.name)) {
                assigned.remove(&project.id.0);
                continue;
            }
            let mut also_in: Vec<String> = memberships
                .iter()
                .filter(|name| !same_name(name, &initiative.name))
                .cloned()
                .collect();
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
        let included = scoped
            .as_ref()
            .is_none_or(|s| s.project_ids.contains(&project.id.0));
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
    /// Countable leaf tasks (`done` plus `open`), as `scope status` counts them; null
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
    /// with the FR-010 leaf classification `scope status` uses. It reads nothing from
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
        missing_scope_initiatives: grouping.report.missing_scope_initiatives,
        missing_scope_projects: grouping.report.missing_scope_projects,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IssueId, ProjectId, TeamKey};
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-035-AC-17")]
    fn the_assigner_is_the_orchestrator_else_the_coordinator() {
        let mut program = scope();
        assert_eq!(program.assigner(), None);
        program.coordinator = Some("host-c:QSL:arch".into());
        assert_eq!(program.assigner(), Some("host-c:QSL:arch"));
        program.orchestrator = Some("host-c:QSL:orch".into());
        assert_eq!(program.assigner(), Some("host-c:QSL:orch"));
    }

    fn scope() -> ProgramScope {
        serde_json::from_value(serde_json::json!({
            "version": 1,
            "program": "QSL",
            "repos": [{"name": "agent-ix/quire", "purpose": "QSpec tooling"}],
            "lanes": [{"address": "host-c:QSL:program-review"}],
            "scope": {
                "set_by": "host-c:QSL:plan",
                "set_at_ms": 0,
                "refs": [{"kind": "project", "id": "Compiler", "label": "Compiler"}]
            }
        }))
        .unwrap()
    }

    fn with_refs(mut file: ProgramScope, refs: &[(ScopeRefKind, &str, &str)]) -> ProgramScope {
        let scope = file.scope.get_or_insert_with(Default::default);
        scope.refs = refs
            .iter()
            .map(|(kind, id, label)| crate::work_scope::ScopeRef {
                kind: *kind,
                id: (*id).to_owned(),
                label: Some((*label).to_owned()),
            })
            .collect();
        file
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
            serde_json::from_value::<ProgramScope>(
                serde_json::json!({"version": 1, "program": "bad", "count": 17})
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-019-AC-10")]
    fn ready_queue_is_never_written_and_other_modes_are() {
        let text = r#"{"version":1,"program":"QSL","enforce":false,"repos":[],"lanes":[]}"#;
        let body: serde_json::Value = serde_json::from_str(text).unwrap();
        let mut doc = ProgramScope::from_body("QSL", &body).unwrap();
        assert_eq!(doc.assignment, AssignmentMode::ReadyQueue);
        doc.assignment = AssignmentMode::ReadyQueue;
        let written = serde_json::to_string(&doc).unwrap();
        assert_eq!(doc.to_body().unwrap(), body);
        assert_eq!(written, text, "an explicit ready_queue writes no key");
        for (mode, spelled) in [
            (AssignmentMode::Blocks, "blocks"),
            (AssignmentMode::Chunks, "chunks"),
        ] {
            doc.assignment = mode;
            let body = doc.to_body().unwrap();
            assert_eq!(body["assignment"], spelled);
            assert_eq!(
                ProgramScope::from_body("QSL", &body).unwrap().assignment,
                mode
            );
        }
    }

    #[test]
    #[trace("FR-019-AC-1", "FR-055-AC-8")]
    fn a_program_document_body_is_read_against_its_schema_version_and_name() {
        let body = serde_json::json!({
            "version": 1,
            "program": "QSL",
            "enforce": true,
            "repos": [{"name": "agent-ix/quire", "purpose": "Spec tooling"}],
            "lanes": [{"address": "host-c:QSL:program-review"}],
            "scope": {
                "description": "the compiler",
                "set_by": "host-c:QSL:plan",
                "set_at_ms": 1,
                "refs": [{
                    "kind": "project",
                    "id": "0b9b2c1e-0000-4000-8000-000000000001",
                    "label": "Compiler"
                }]
            }
        });
        let loaded = ProgramScope::from_body("QSL", &body).unwrap();
        assert!(loaded.enforce);
        let scope = loaded.scope.as_ref().unwrap();
        assert_eq!(scope.refs[0].kind, ScopeRefKind::Project);
        assert_eq!(scope.refs[0].label.as_deref(), Some("Compiler"));
        assert_eq!(loaded.version, 1);
        assert_eq!(loaded.to_body().unwrap()["version"], 1);
        for (bad, expected) in [
            (serde_json::json!({"program": "QSL"}), "no version"),
            (
                serde_json::json!({"version": 2, "program": "QSL"}),
                "version 2",
            ),
            (
                serde_json::json!({"version": 1, "program": "OTHER"}),
                "names program",
            ),
            (
                serde_json::json!({"version": 1, "program": "QSL", "owns": "x"}),
                "unknown field",
            ),
        ] {
            let refused = ProgramScope::from_body("QSL", &bad)
                .unwrap_err()
                .to_string();
            assert!(refused.contains(expected), "{expected}: {refused}");
        }
    }

    #[test]
    #[trace("FR-055-AC-8", "FR-075-AC-1")]
    fn a_v1_reader_loads_swm_1226_plan_data_and_upgrades_without_losing_it() {
        let body = serde_json::json!({
            "version": 1,
            "program": "QSL",
            "plan": {
                "batches": [{
                    "name": "B1",
                    "repository": "agent-ix/ix-board",
                    "members": ["SWM-1226"],
                    "status": {"lifecycle": "batch", "state": "Asked", "since_ms": 1},
                    "planning": {
                        "requested_lanes": 2,
                        "analyses": {
                            "staffing": [{
                                "by": "host-a:QSL:plan",
                                "at_ms": 100,
                                "inputs": "plan-revision-5",
                                "evidence": "note:staffing",
                                "finding": "two lanes requested",
                                "owner": "planner",
                                "next": "reconcile",
                                "reason": "SWM-1226 analysis",
                                "partial": false,
                                    "valid_until": null,
                                "basis": "basis-5"
                            }]
                        }
                    }
                }]
            }
        });
        let loaded = ProgramScope::from_body("QSL", &body).unwrap();
        let written = loaded.to_body().unwrap();
        assert_eq!(written["version"], 1);
        assert_eq!(
            written["plan"]["batches"][0]["planning"],
            body["plan"]["batches"][0]["planning"]
        );
    }

    #[test]
    #[trace("FR-055-AC-8")]
    fn a_future_program_schema_refuses_without_destructive_recovery_advice() {
        let body = serde_json::json!({"version": 2, "program": "QSL"});
        let error = ProgramScope::from_body("QSL", &body)
            .unwrap_err()
            .to_string();
        assert!(error.contains("upgrade ix-board"), "{error}");
        assert!(error.contains("document was not changed"), "{error}");
        assert!(error.contains("do not delete or recreate"), "{error}");
        assert!(!error.contains("program delete"), "{error}");
    }

    #[test]
    #[trace("FR-055-AC-8")]
    fn an_unrecognized_plan_field_refuses_with_upgrade_advice_and_preserves_the_document() {
        let body = serde_json::json!({
            "version": 1,
            "program": "QSL",
            "plan": {"batches": [{"name": "B1", "new_plan_field": {"x": 1}}]}
        });
        let error = ProgramScope::from_body("QSL", &body)
            .unwrap_err()
            .to_string();
        assert!(error.contains("upgrade ix-board"), "{error}");
        assert!(error.contains("document was not changed"), "{error}");
        assert!(error.contains("do not delete or recreate"), "{error}");
    }

    #[test]
    /// Trace: FR-019-AC-2
    fn catalog_check_reports_missing_initiative_and_project_refs() {
        let scope = with_refs(
            scope(),
            &[
                (ScopeRefKind::Project, "Compiler", "Compiler"),
                (ScopeRefKind::Initiative, "9", "Gone"),
                (ScopeRefKind::Initiative, "2", "QSL Core"),
            ],
        );
        let initiatives = vec![initiative("QSL Core", "2")];
        let projects = vec![project("Runtime", vec![initiative("QSL Core", "2")])];
        let report = validate_scope_catalog(&scope, &initiatives, &projects);
        assert_eq!(report.missing_projects, ["project:Compiler (Compiler)"]);
        assert_eq!(report.missing_initiatives, ["initiative:9 (Gone)"]);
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
                labels: Vec::new(),
                labels_complete: true,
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
                labels: Vec::new(),
                labels_complete: true,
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
        let file = with_refs(
            scope(),
            &[
                (ScopeRefKind::Project, "Zulu", "Zulu"),
                (ScopeRefKind::Project, "Alpha", "Alpha"),
                (ScopeRefKind::Initiative, "8", "QSL Empty"),
            ],
        );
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
        assert_eq!(report.unplaced_projects[0].name, "Alpha");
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
    fn scoped_roadmap_reports_projects_of_scoped_initiatives_outside_scope() {
        let ecosystem = initiative("QSL Ecosystem", "4");
        let compiler = project("Compiler", vec![ecosystem.clone()]);
        let runtime = project("Runtime", vec![ecosystem.clone()]);
        let workspace = WorkspaceSnapshot {
            projects: vec![compiler, runtime],
            issues: Vec::new(),
            fetched_at: 0,
        };

        let report = build_roadmap(&[ecosystem], &workspace, Some(&scope()));

        assert_eq!(report.projects_missing_from_scope, ["Runtime"]);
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
        let scope = with_refs(
            scope(),
            &[
                (ScopeRefKind::Project, "Compiler", "Compiler"),
                (ScopeRefKind::Initiative, "missing-i", "Missing Initiative"),
                (ScopeRefKind::Project, "missing-p", "Missing Project"),
            ],
        );

        let report = build_roadmap(&[core], &workspace, Some(&scope));

        assert_eq!(report.missing_scope_initiatives, ["Missing Initiative"]);
        assert_eq!(report.missing_scope_projects, ["Missing Project"]);
    }

    #[test]
    /// Trace: FR-020-AC-4, FR-020-AC-6
    fn scoped_roadmap_diagnostic_names_sort_case_insensitively_with_stable_ties() {
        let core = initiative("QSL Core", "2");
        let file = with_refs(
            scope(),
            &[
                (ScopeRefKind::Initiative, "z", "zeta Initiative"),
                (ScopeRefKind::Initiative, "a", "alpha Initiative"),
                (ScopeRefKind::Project, "Alpha Compiler", "Alpha Compiler"),
                (ScopeRefKind::Project, "zp", "zeta Project"),
                (ScopeRefKind::Project, "ap", "alpha Project"),
                (ScopeRefKind::Project, "Ap", "Alpha Project"),
            ],
        );
        let workspace = WorkspaceSnapshot {
            projects: vec![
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
            ["alpha Initiative", "zeta Initiative"]
        );
        assert_eq!(
            report.missing_scope_projects,
            ["Alpha Project", "alpha Project", "zeta Project"]
        );
        assert_eq!(
            report.projects_missing_from_scope,
            ["Alpha Runtime", "alpha Runtime", "zeta Runtime"]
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
        let file = with_refs(scope(), &[(ScopeRefKind::Project, "Scoped", "Scoped")]);
        let scoped_workspace = WorkspaceSnapshot {
            projects: vec![project("Scoped", memberships.clone())],
            issues: Vec::new(),
            fetched_at: 0,
        };
        let scoped = build_roadmap(&initiatives, &scoped_workspace, Some(&file));
        let scoped_project = scoped
            .initiatives
            .iter()
            .find(|row| row.name == "qsl alpha")
            .unwrap()
            .projects
            .first()
            .unwrap();
        assert_eq!(scoped_project.also_in, ["QSL beta", "QSL Core", "QSL zeta"]);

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
