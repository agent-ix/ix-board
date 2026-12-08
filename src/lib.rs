// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Deterministic Linear project controls and cached reads for ready work, context, and search.

pub mod agents;
pub mod build_input;
pub mod build_stability;
mod cache;
pub mod cache_status;
pub mod cadence;
pub mod chain;
pub mod coordinator;
mod drift;
pub mod failure_clusters;
pub mod fleet;
mod focus_activity;
pub mod host_check;
pub mod host_hygiene;
pub mod http_text;
mod hygiene;
mod linear;
pub mod linear_summary;
mod model;
mod named_focus;
mod named_selection;
pub mod orphans;
pub mod program_registry;
pub mod program_review;
pub mod quota;
mod quota_decision;
mod read_bound;
pub mod reconcile;
mod reference_warnings;
mod relay_address;
mod relay_identity;
pub mod retro;
mod scope;
mod settings;
mod state_path;
mod summary_cache;
pub mod team_metrics;
pub mod work_scope;

/// The parsed ix-board configuration file, if one exists.
///
/// # Errors
///
/// The file exists but cannot be read or parsed.
pub fn settings_value() -> Result<Option<toml::Value>, Error> {
    settings::load()
}
pub use named_focus::{
    BatchState, CatalogEvidence, CountAvailability, InitiativeLink, InitiativeRow, LeafCounts,
    ListKind, MemberOutcome, MemberReport, NamedBatch, NamedFocusRequest, PartialReason,
    ProjectRow, SelectionState, SelectionSummary, TeamSummary, TicketRow, UnionCause, UnknownFact,
    evaluate_named_batch,
};
pub use named_selection::{
    NAMED_SELECTION_SCHEMA_VERSION, NamedMember, NamedMemberInput, NamedSelection,
    NamedSelectionInput, ResolvedNamedInput, ResolvedNamedSelection, canonicalize_named_selection,
    decode_named_selection,
};
use read_bound::Budget;
pub use read_bound::{Deadline, ReadPolicy};
pub use reference_warnings::ReferenceWarning;
pub use scope::{ScopeSelection, ScopeSummary, select_scope};
pub use summary_cache::SummaryRead;

use cache::SnapshotCache;
pub use cache::{CACHE_TTL_SECONDS, Clock, SystemClock};
pub use drift::{
    AlertKind, Availability, BusyWithoutPrSignal, CrowdingOutProject,
    DRIFT_EVIDENCE_SCHEMA_VERSION, DriftAlert, DriftCommit, DriftConfig, DriftError, DriftEvidence,
    DriftEvidenceFile, DriftLead, DriftPullRequest, DriftReport, DriftTicket, HistoricalProject,
    HistoricalTicket, IssueTransition, LeadDriftReport, LeadSignals, LeadStatus, MissingEvidence,
    PrScopeSignal, PriorityGoalConfig, PriorityGoalReport, PriorityGoalStatus, QueueEvidence,
    RunningProject, ScopeClassification, ScopedPullRequest, SignalAvailability, StallSignal,
    StalledTicket, TicketChurnSignal, UnassignedPullRequest, UnassignedReason, VeeringReason,
    VeeringSignal, VeeringTicket, evaluate_drift, evaluate_drift_file, render_drift_text,
};
pub use hygiene::{
    DuplicateTitleFinding, FocusBaseline, FocusBaselineIssue, FocusChange, FocusHygieneReport,
    FocusMembershipChange, GroupStatus, HygieneError, HygieneGroup, IssueReference,
    MissingScopeFinding, OverdueMilestoneFinding, PullRequestFinding, PullRequestMismatchKind,
    StaleIssueFinding, TITLE_PAIR_LIMIT,
};
pub use linear::{LinearGraphQlSource, MarkerComment};
pub use model::{
    ChunkIssue, FocusActivity, FocusActivityKind, FocusActivityPr, FocusBlocker, FocusExpansion,
    FocusIssue, FocusIssueClassification, FocusMember, FocusMilestone, FocusMilestoneStatus,
    FocusPlanChunk, FocusPlanIssue, FocusProgress, FocusProject, FocusProjectMembership,
    FocusProjectStatus, FocusRecord, FocusSelection, FocusStateCount, FocusStatus,
    FocusUnmilestonedStatus, Initiative, Issue, IssueBatch, IssueId, Milestone, NextStep, Project,
    ProjectChunk, ProjectCompletion, ProjectId, ProjectPriority, ProjectRunStatus,
    ProjectStatusCategory, PullRequestFact, PullRequestStatus, ReadyItem, SearchKind, SearchResult,
    TeamKey, WorkflowStateType, WorkspaceSnapshot,
};

pub use focus_activity::DEFAULT_CLOSED_SINCE_SECONDS;
use focus_activity::{
    ActivityWindow, finish_activity, focus_issue_with_state, project_events, recently_closed,
};
use ix_trace_rs::implements;
use model::{compare_f64, issue_is_open};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use thiserror::Error as ThisError;

/// Current ix-board focus record JSON contract.
pub const FOCUS_RECORD_SCHEMA_VERSION: u32 = 2;

/// Errors returned by the library's read and cache boundaries.
#[derive(Debug, ThisError)]
pub enum Error {
    /// Program scope or roadmap operation failed.
    #[error("program review failed: {message}")]
    ProgramReview { message: String },
    /// A scope reference is unknown, ambiguous or malformed.
    #[error("scope: {message}")]
    ScopeRef { message: String },
    /// Cadence configuration, ledger or job operation failed.
    #[error("cadence failed: {0}")]
    Cadence(String),
    /// A referenced ancestor was absent from the complete snapshot. Reads no longer
    /// return this: they report [`ReferenceWarning::UnavailableParent`].
    #[error("ticket {identifier} has an unavailable parent {parent:?}")]
    MissingParent {
        /// Descendant whose ancestry was incomplete.
        identifier: String,
        /// Missing parent identity.
        parent: IssueId,
    },
    /// A scope selector did not resolve to one authoritative record.
    #[error("scope {kind} {identifier:?} resolved to {matches} records")]
    ScopeSelection {
        /// Selected record kind.
        kind: &'static str,
        /// User supplied identifier.
        identifier: String,
        /// Number of distinct matches.
        matches: usize,
    },
    /// A milestone name matched more than one project milestone.
    #[error("milestone {selector:?} is ambiguous; use <project>/<milestone>: {candidates}")]
    AmbiguousMilestone {
        selector: String,
        candidates: String,
    },
    /// The parent graph contains a cycle and cannot define leaf tasks.
    #[error("issue parent graph contains a cycle at {identifier}")]
    ParentCycle {
        /// Ticket where the cycle was detected.
        identifier: String,
    },
    /// A Linear HTTP request failed.
    #[error("Linear request failed: {0}")]
    Http(#[from] reqwest::Error),
    /// Linear exhausted a request or complexity quota.
    #[error("Linear rate limited; retry in {}s", retry_after.as_secs().saturating_add(u64::from(retry_after.subsec_nanos() > 0)))]
    LinearRateLimited {
        /// Minimum cooldown before attempting another source request.
        retry_after: std::time::Duration,
    },
    /// The ordinary refresh could not acquire its shared lock within five seconds.
    #[error("Linear refresh lock timed out; refresh in progress, retry after it completes")]
    RefreshLockTimeout,
    /// The refresh lock wait expired, with diagnostic owner metadata.
    #[error(
        "Linear refresh lock timed out after 5s at {path}; recorded holder {holder}; refresh in progress, retry after that process completes or check its status; do not delete a held lock file"
    )]
    RefreshLockHeld {
        /// Adjacent operating-system lock file.
        path: PathBuf,
        /// Recorded PID, or unknown for legacy writers.
        holder: String,
    },
    /// An explicit cache lifetime was malformed or nonpositive.
    #[error("cache TTL must be a positive integer number of seconds")]
    InvalidCacheTtl,
    /// The selected settings file is unreadable or malformed.
    #[error("ix-board configuration is unreadable or malformed")]
    InvalidConfiguration,
    /// The shared local allocation is exhausted before transport send.
    #[error("Linear local budget exhausted; retry in {}s", retry_after.as_secs().saturating_add(u64::from(retry_after.subsec_nanos() > 0)))]
    LinearLocalBudgetExhausted { retry_after: std::time::Duration },
    /// Admission refused with the exact atomic typed decision.
    #[error("{decision}")]
    QuotaAdmissionRefused {
        /// Captured before rendering; subsequent status reads cannot overwrite it.
        decision: Box<quota::QuotaDecision>,
    },
    /// A quota setting is invalid.
    #[error("invalid Linear quota configuration: {reason}")]
    InvalidQuotaConfig { reason: &'static str },
    /// A completion token does not identify one pending reservation in this cache.
    #[error("invalid Linear quota reservation: {reason}")]
    InvalidQuotaReservation { reason: &'static str },
    /// A single request exceeds Linear's fixed complexity ceiling.
    #[error("Linear query complexity {cost} exceeds limit {limit}")]
    LinearQueryComplexityExceeded { cost: u64, limit: u64 },
    /// This retro evaluation has used its shared Linear request allowance.
    #[error("retro-evaluation Linear request budget exhausted at {limit} requests")]
    RetroEvaluationRequestBudgetExceeded { limit: u64 },
    /// Neither an environment override nor a saved Linear credential exists.
    #[error("Linear API key is missing; run `ix-board auth login` or set LINEAR_API_KEY")]
    MissingApiKey,
    /// The installed Linear CLI could not provide a credential.
    #[error("Linear CLI credential probe failed")]
    LinearCliUnavailable,
    /// A requested work milestone did not match a milestone in the selected projects.
    #[error("work milestone {selector:?} not found in the selected focus projects")]
    WorkMilestoneNotFound { selector: String },
    /// The shared credential store could not resolve the Linear key.
    #[error("Linear credential error: {0}")]
    Credential(#[from] ix_cli_kit::secrets::SecretError),
    /// Interactive or stdin credential input failed.
    #[error("could not read Linear API key: {0}")]
    CredentialInput(#[source] std::io::Error),
    /// The entered credential contains no non-whitespace characters.
    #[error("Linear API key must not be empty")]
    EmptyCredentialInput,
    /// The platform did not provide an application cache directory.
    #[error("could not determine the ix-board cache directory")]
    CacheDirectoryUnavailable,
    /// The cache directory could not be created.
    #[error("could not create cache directory: {0}")]
    CacheDirectory(#[source] std::io::Error),
    /// Linear returned GraphQL errors.
    #[error("Linear GraphQL error: {messages}")]
    GraphQl { messages: String },
    /// A successful HTTP response violated the typed Linear wire contract.
    #[error("invalid Linear response: {0}")]
    LinearDecode(#[source] serde_json::Error),
    /// Linear returned a response without workspace data.
    #[error("the Linear source returned no workspace data")]
    MissingWorkspaceData,
    /// The server exceeded the bounded pagination budget.
    #[error("Linear pagination exceeded the {pages}-page safety limit")]
    PaginationLimit { pages: usize },
    /// A nested GraphQL connection exceeded the supported single page.
    #[error("Linear connection exceeded the supported page size: {resource}")]
    NestedPaginationLimit { resource: String },
    /// A required pagination cursor was absent.
    #[error("Linear indicated another page but returned no cursor")]
    MissingCursor,
    /// A pagination cursor was empty or repeated before completion.
    #[error("Linear returned an empty or repeated pagination cursor for {resource}")]
    InvalidCursor { resource: String },
    /// The server returned more than one relation page for an issue.
    #[error("issue {issue} has more relations than the supported page size")]
    RelationsLimit { issue: String },
    /// SQLite could not read or write the cache.
    #[error("SQLite cache error: {0}")]
    Cache(#[source] rusqlite::Error),
    /// The cache database permissions could not be restricted.
    #[error("could not restrict cache database permissions: {0}")]
    CachePermissions(#[source] std::io::Error),
    /// A selected cache could not be used; includes the path and recovery action.
    #[error(
        "cache at {path} is unavailable: {source}; fix its ownership/permissions (including its directory and adjacent .refresh.lock), or set IX_BOARD_CACHE_PATH to a writable local database path"
    )]
    CachePathUnavailable {
        /// Database location that failed validation.
        path: PathBuf,
        /// Original filesystem or SQLite error.
        #[source]
        source: Box<Error>,
    },
    /// A cached timestamp could not be represented safely.
    #[error("cached timestamp overflow")]
    CacheTimestamp,
    /// Cached snapshot bytes could not be decoded.
    #[error("cached snapshot is invalid: {0}")]
    CacheDecode(#[source] serde_json::Error),
    /// A snapshot could not be encoded for cache storage.
    #[error("snapshot could not be encoded: {0}")]
    CacheEncode(#[source] serde_json::Error),
    /// The requested team value was empty.
    #[error("team identifier must not be empty")]
    InvalidTeam,
    /// The requested search query was empty.
    #[error("search query must not be empty")]
    InvalidQuery,
    /// Drift config/evidence input failed to read.
    #[error("could not read drift input {path}: {source}")]
    DriftInputRead {
        /// Input path.
        path: String,
        /// Underlying filesystem failure.
        #[source]
        source: std::io::Error,
    },
    /// Drift config/evidence input failed its strict JSON contract.
    #[error("invalid drift JSON in {path}: {source}")]
    DriftInputDecode {
        /// Input path.
        path: String,
        /// Underlying JSON failure.
        #[source]
        source: serde_json::Error,
    },
    /// Drift configuration or evaluation failed.
    #[error(transparent)]
    Drift(#[from] drift::DriftError),
    /// A retro command failed.
    #[error(transparent)]
    Retro(#[from] retro::RetroError),
    /// Reading herdr or an agent machine failed.
    #[error(transparent)]
    Agents(#[from] agents::AgentsError),
    /// Fleet status configuration was refused.
    #[error(transparent)]
    Fleet(#[from] fleet::FleetError),
    /// `fleet assign` was refused or failed.
    #[error(transparent)]
    Assign(#[from] fleet::assign::AssignError),
    /// The requested project was not present in the source snapshot.
    #[error("project not found: {identifier}")]
    ProjectNotFound { identifier: String },
    /// A project status token was not one of the supported values.
    #[error("invalid project status '{value}'; expected Started or Paused")]
    InvalidProjectStatus { value: String },
    /// A project priority token was not one of the exact Linear priority values.
    #[error("invalid project priority '{value}'; expected one of 0, 1, 2, 3, or 4")]
    InvalidProjectPriority { value: String },
    /// A manual project order value must be finite.
    #[error("project sort order must be finite")]
    InvalidProjectSortOrder,
    /// No supported status is configured in the current Linear workspace.
    #[error("Linear project status '{status}' is unavailable in this workspace")]
    ProjectStatusUnavailable { status: String },
    /// Multiple supported statuses match the requested status and scope.
    #[error("Linear project status '{status}' is ambiguous in this workspace")]
    ProjectStatusAmbiguous { status: String },
    /// Linear rejected a project update or returned no updated project.
    #[error("Linear rejected the project update for {identifier}")]
    ProjectUpdateRejected { identifier: String },
    /// A referenced issue was absent from the complete snapshot.
    #[error("dependency issue {issue} is missing from the Linear snapshot")]
    MissingDependency { issue: String },
    /// The blocker graph contains a cycle that cannot be layered.
    #[error("dependency graph contains a cycle involving: {issues}")]
    DependencyCycle { issues: String },
    /// No inline initiative, project, or issue selector was supplied.
    #[error("focus requires at least one --initiative, --project, or --issue selector")]
    EmptyFocus,
    /// An issue's required structured focus data was unavailable.
    #[error("focus plan data is incomplete for {issue}: missing {field}")]
    FocusPlanIncomplete {
        /// Issue whose source record was incomplete.
        issue: String,
        /// Missing structured field or related record.
        field: &'static str,
    },
    /// A focus hygiene report exceeded a deterministic resource bound.
    #[error("focus hygiene title candidates exceeded resource limit {limit}")]
    FocusHygieneResourceLimit { limit: usize },
    /// A required source record for the hygiene report was incomplete.
    #[error("focus hygiene record is unavailable: {issue}")]
    FocusHygieneIncomplete { issue: String },
    /// The report timestamp or stale threshold is invalid.
    #[error("focus hygiene requires an RFC 3339 report timestamp and positive stale threshold")]
    InvalidFocusHygieneTime,
    /// An issue references a milestone absent from its selected project's records. Reads
    /// no longer return this: they report [`ReferenceWarning::UnavailableMilestone`].
    #[error("issue {issue} references unavailable milestone {milestone} in project {project}")]
    MissingProjectMilestone {
        /// Human-readable issue identifier.
        issue: String,
        /// Missing milestone UUID.
        milestone: String,
        /// Project UUID.
        project: String,
    },
    /// A bounded read used up its operation-wide deadline.
    #[error("bounded read exceeded its {deadline:?} deadline")]
    ReadTimeout {
        /// The deadline the caller requested.
        deadline: std::time::Duration,
    },
    /// The source cannot honor a bounded read, so none was attempted.
    #[error("this source cannot honor a bounded read")]
    BoundUnsupported,
    /// A read policy asked for something a bounded read cannot provide.
    #[error("invalid read policy: {reason}")]
    InvalidReadPolicy {
        /// Which rule the policy broke.
        reason: &'static str,
    },
    /// A named selection document has a version this library does not read.
    #[error("unsupported named selection schema version {found}; supported version is {supported}")]
    UnsupportedSchemaVersion {
        /// Version found in the document.
        found: i64,
        /// The only version the named-selection decoder reads.
        supported: u32,
    },
    /// A version 3 named selection document could not be decoded or is not canonical.
    #[error("invalid named selection: {message}")]
    InvalidNamedSelection {
        /// What was wrong with the document.
        message: String,
    },
    /// Two selections in one batch carry the same caller key.
    #[error("named selection key {key:?} is used more than once")]
    DuplicateSelectionKey {
        /// The repeated key.
        key: String,
    },
    /// A named member cannot belong to the selection's team or project.
    #[error("{kind} {identifier:?} cannot be a member of this selection: {outcome:?}")]
    NamedMemberRejected {
        /// Member kind.
        kind: &'static str,
        /// Identifier the caller supplied.
        identifier: String,
        /// Why the member was refused.
        outcome: MemberOutcome,
    },
}

/// Injectable source of complete structured workspace snapshots.
pub trait WorkspaceSource: Send + Sync {
    /// Binds transport quota accounting to the same shared cache as the coordinator.
    fn configure_cache(&mut self, _path: &Path) -> Result<(), Error> {
        Ok(())
    }
    /// Fetches all projects and issues needed for cross-team dependency resolution.
    fn fetch_workspace(&self) -> Result<WorkspaceSnapshot, Error>;

    /// Refreshes a compatible baseline. Sources without deltas retain complete reads.
    fn refresh_workspace(
        &self,
        _baseline: Option<&WorkspaceSnapshot>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<WorkspaceSnapshot, Error> {
        match deadline {
            Some(deadline) => self.fetch_workspace_bounded(deadline),
            None => self.fetch_workspace(),
        }
    }

    /// Refreshes through the same source path while retaining atomic quota evidence.
    /// Existing sources may keep implementing only `refresh_workspace`.
    fn refresh_workspace_evaluated(
        &self,
        baseline: Option<&WorkspaceSnapshot>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<WorkspaceSnapshot, Error> {
        self.refresh_workspace(baseline, deadline)
    }

    /// Identifies the source data for cache isolation. Fixture sources share a stable default.
    fn cache_namespace(&self) -> String {
        "fixture-default".to_owned()
    }

    /// Whether [`WorkspaceSource::fetch_workspace_bounded`] honors a deadline.
    /// A source that returns `true` must override that method too.
    fn supports_bounded_read(&self) -> bool {
        false
    }

    /// Fetches the workspace within `deadline`: no request may start after it expires
    /// and each request's timeout is `deadline.request_timeout(..)`. It must return
    /// [`Error::ReadTimeout`] on expiry, and must not retry, sleep, or leave work
    /// running after it returns.
    fn fetch_workspace_bounded(
        &self,
        _deadline: &Deadline<'_>,
    ) -> Result<WorkspaceSnapshot, Error> {
        Err(Error::BoundUnsupported)
    }

    /// What this source's snapshots enumerate authoritatively. The default claims
    /// nothing, so an absent record is reported `Unavailable`, never `Missing`.
    fn catalog_evidence(&self) -> CatalogEvidence {
        CatalogEvidence::default()
    }
}

/// Source capable of updating the Linear project fields ix-board owns.
pub trait ProjectMutationSource: WorkspaceSource {
    /// Sets one project's status to Started or Paused.
    fn set_project_status(
        &self,
        project_id: &ProjectId,
        status: ProjectRunStatus,
    ) -> Result<(), Error>;

    /// Sets one project's priority to a supported Linear priority.
    fn set_project_priority(
        &self,
        project_id: &ProjectId,
        priority: ProjectPriority,
    ) -> Result<(), Error>;

    /// Sets one project's manual order within its priority group.
    fn set_project_sort_order(&self, project_id: &ProjectId, sort_order: f64) -> Result<(), Error>;
}

/// Typed outcome of a particular cached-read attempt, independent of message wording.
/// Absent legacy metadata is Unknown; it must never be reconstructed from failure text.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RefreshOutcome {
    /// No typed attempt metadata exists, including legacy serialized snapshots.
    #[default]
    Unknown,
    /// A compatible cached snapshot satisfied this attempt without refreshing.
    CacheReused,
    /// A complete source refresh was published.
    Refreshed,
    /// Admission refused before send; contains the captured atomic decision.
    QuotaRefused {
        /// Quota explanation captured at the failed admission.
        decision: quota::QuotaDecision,
    },
    /// The refresh source or transport failed for a nonquota reason.
    SourceFailed,
    /// Shared refresh lock could not be acquired.
    RefreshLockRefused,
}

impl RefreshOutcome {
    #[implements("FR-004-AC-23")]
    pub(crate) fn from_error(error: &Error) -> Self {
        match error {
            Error::QuotaAdmissionRefused { decision } => Self::QuotaRefused {
                decision: (**decision).clone(),
            },
            Error::RefreshLockTimeout | Error::RefreshLockHeld { .. } => Self::RefreshLockRefused,
            Error::LinearRateLimited { .. }
            | Error::LinearLocalBudgetExhausted { .. }
            | Error::LinearQueryComplexityExceeded { .. }
            | Error::RetroEvaluationRequestBudgetExceeded { .. }
            | Error::InvalidQuotaConfig { .. } => Self::Unknown,
            _ => Self::SourceFailed,
        }
    }
}

/// Additive result envelope preserving the wrapped type's public construction contract.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RefreshRead<T> {
    /// Existing read result with unchanged fields.
    pub read: T,
    /// Attempt provenance, Unknown when absent in legacy output.
    #[serde(default)]
    pub outcome: RefreshOutcome,
}

impl Error {
    pub(crate) fn legacy_rate_limit(self) -> Self {
        if let Self::QuotaAdmissionRefused { decision } = self {
            if decision.state == quota::QuotaState::ServerBackoff {
                let until = decision
                    .blockers
                    .iter()
                    .find(|blocker| blocker.state == quota::QuotaState::ServerBackoff)
                    .and_then(|blocker| blocker.deadline)
                    .unwrap_or(decision.evaluated_at);
                let seconds = until
                    .saturating_sub(decision.evaluated_at)
                    .max(0)
                    .unsigned_abs()
                    .div_ceil(1000);
                return Self::LinearRateLimited {
                    retry_after: std::time::Duration::from_secs(seconds),
                };
            }
            Self::QuotaAdmissionRefused { decision }
        } else {
            self
        }
    }

    /// The quota decision captured at refusal, without parsing rendered text.
    pub fn quota_decision(&self) -> Option<&quota::QuotaDecision> {
        match self {
            Self::QuotaAdmissionRefused { decision } => Some(decision),
            _ => None,
        }
    }
}

/// Cached read service shared by the CLI and library consumers.
pub struct ReadService<S, C = SystemClock> {
    source: S,
    cache: SnapshotCache,
    clock: C,
    freshness: Option<CacheFreshness>,
    outcome: RefreshOutcome,
}

/// Provenance of the latest ordinary read, including an unsuccessful refresh.
#[derive(Clone, Debug, serde::Serialize)]
pub struct CacheFreshness {
    /// Actual successful source-fetch start, unknown for legacy snapshots.
    pub last_successful_sync: Option<i64>,
    /// Last authoritative accessible-catalog reconciliation.
    pub last_full_reconciliation: Option<i64>,
    /// Whether a failed refresh forced reuse of the last complete snapshot.
    pub stale: bool,
    /// Seconds since the successful source read began.
    pub age_seconds: Option<i64>,
    /// End of the observed server cooldown, in Unix seconds.
    pub rate_limit_until: Option<i64>,
    /// Why the current snapshot could not be refreshed.
    pub failure_reason: Option<String>,
}

impl<S: WorkspaceSource> ReadService<S, SystemClock> {
    /// Opens a service using ix-board's platform cache location, honoring
    /// `IX_BOARD_CACHE_PATH` when it is set.
    pub fn open_default(source: S) -> Result<Self, Error> {
        Self::open(source, &default_cache_path()?)
    }

    /// Opens a service with the system clock and a SQLite cache at cache_path.
    pub fn open(source: S, cache_path: &Path) -> Result<Self, Error> {
        Self::with_clock(source, cache_path, SystemClock)
    }
}

/// Returns a writable SQLite cache path, creating its parent and validating writes.
///
/// `IX_BOARD_CACHE_PATH` overrides the platform location. Without that override,
/// Linux uses `$XDG_CACHE_HOME/ix-board` or `$HOME/.cache/ix-board`, macOS uses
/// `$HOME/Library/Caches/com.agent-ix.ix-board`, and Windows uses
/// `%LOCALAPPDATA%/agent-ix/ix-board/cache` (falling back to the conventional
/// path under `%USERPROFILE%`). On Unix, an absolute `XDG_CACHE_HOME` is enough
/// even when `HOME` is unset; otherwise `HOME` must be available. This function
/// returns [`Error::CacheDirectoryUnavailable`] rather than guessing a home path
/// when neither standard environment variable is available. The standard library
/// has no portable API for resolving the operating system account database, so
/// callers in stripped environments can provide `XDG_CACHE_HOME` explicitly.
/// An inaccessible default falls back to a private per-user temporary directory.
/// Explicit overrides, corrupt databases and contention return a path-bearing error.
#[implements("FR-004-AC-5", "FR-004-AC-6", "FR-004-AC-22")]
pub fn default_cache_path() -> Result<PathBuf, Error> {
    let explicit = std::env::var_os("IX_BOARD_CACHE_PATH").map(PathBuf::from);
    if let Some(path) = explicit {
        return cache::select_cache_path(Some(&path), &path, &path);
    }
    let preferred = platform_cache_dir()?.join("linear.sqlite3");
    #[cfg(unix)]
    let user = rustix::process::geteuid().as_raw().to_string();
    #[cfg(not(unix))]
    let user = {
        use sha2::{Digest, Sha256};
        format!(
            "{:x}",
            Sha256::digest(
                home_dir()
                    .unwrap_or_default()
                    .as_os_str()
                    .as_encoded_bytes()
            )
        )
    };
    let fallback = std::env::temp_dir()
        .join(format!("ix-board-{user}"))
        .join("linear.sqlite3");
    cache::select_cache_path(None, &preferred, &fallback)
}

#[cfg(target_os = "windows")]
fn platform_cache_dir() -> Result<PathBuf, Error> {
    let local_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| home_dir().map(|home| home.join("AppData").join("Local")))
        .ok_or(Error::CacheDirectoryUnavailable)?;
    Ok(local_data.join("agent-ix").join("ix-board").join("cache"))
}

#[cfg(target_os = "macos")]
fn platform_cache_dir() -> Result<PathBuf, Error> {
    Ok(home_dir()
        .ok_or(Error::CacheDirectoryUnavailable)?
        .join("Library")
        .join("Caches")
        .join("com.agent-ix.ix-board"))
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn platform_cache_dir() -> Result<PathBuf, Error> {
    let xdg_cache_home = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
    unix_cache_dir(home_dir().as_deref(), xdg_cache_home.as_deref())
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn unix_cache_dir(home: Option<&Path>, xdg_cache_home: Option<&Path>) -> Result<PathBuf, Error> {
    if let Some(cache_home) = xdg_cache_home.filter(|path| path.is_absolute()) {
        return Ok(cache_home.join("ix-board"));
    }
    home.map(|path| path.join(".cache").join("ix-board"))
        .ok_or(Error::CacheDirectoryUnavailable)
}

#[cfg(all(test, not(any(target_os = "windows", target_os = "macos"))))]
mod cache_path_tests {
    use super::unix_cache_dir;
    use std::path::Path;

    /// Tracing: TC-004-05
    /// ACs: FR-004-AC-5
    #[test]
    fn tc_004_05_absolute_xdg_cache_home_does_not_require_home() {
        assert_eq!(
            unix_cache_dir(None, Some(Path::new("/tmp/cache"))).expect("absolute XDG path"),
            Path::new("/tmp/cache/ix-board")
        );
    }

    /// Tracing: TC-004-06
    /// ACs: FR-004-AC-6
    #[test]
    fn tc_004_06_invalid_xdg_uses_home_and_missing_home_is_unavailable() {
        assert_eq!(
            unix_cache_dir(Some(Path::new("/home/agent")), Some(Path::new("relative")))
                .expect("home fallback"),
            Path::new("/home/agent/.cache/ix-board")
        );
        assert!(matches!(
            unix_cache_dir(None, None),
            Err(super::Error::CacheDirectoryUnavailable)
        ));
    }
}

impl<S: WorkspaceSource, C: Clock> ReadService<S, C> {
    /// Opens a service with an injected clock, primarily useful for deterministic cache tests.
    pub fn with_clock(mut source: S, cache_path: &Path, clock: C) -> Result<Self, Error> {
        source.configure_cache(cache_path)?;
        let cache_namespace = source.cache_namespace();
        Ok(Self {
            source,
            cache: SnapshotCache::open(cache_path, &cache_namespace)?,
            clock,
            freshness: None,
            outcome: RefreshOutcome::Unknown,
        })
    }

    /// Reads an ordered queue of eligible, not-yet-active tickets for team.
    pub fn next(&mut self, team: &str) -> Result<Vec<ReadyItem>, Error> {
        self.next_with_warnings(team).map(|(queue, _)| queue)
    }

    /// [`ReadService::next`] with the unavailable references that kept a candidate out
    /// of the queue (FR-046).
    pub fn next_with_warnings(
        &mut self,
        team: &str,
    ) -> Result<(Vec<ReadyItem>, Vec<ReferenceWarning>), Error> {
        if team.trim().is_empty() {
            return Err(Error::InvalidTeam);
        }
        let snapshot = self.snapshot()?;
        let warnings = reference_warnings::candidate_warnings(&snapshot, |issue| {
            issue.team_key.0.eq_ignore_ascii_case(team)
                && issue_is_open(issue)
                && spec_step(&issue.state).is_some()
        })?;
        Ok((ready_queue(&snapshot, team)?, warnings))
    }

    /// Returns one project's goal, milestones, open tickets, and dependency layers.
    pub fn project_chunk(&mut self, identifier: &str) -> Result<ProjectChunk, Error> {
        if identifier.trim().is_empty() {
            return Err(Error::ProjectNotFound {
                identifier: identifier.to_owned(),
            });
        }
        let snapshot = self.snapshot()?;
        make_project_chunk(&snapshot, identifier)
    }

    /// Returns exact issues for requested UUIDs or identifiers, in request order.
    pub fn issues(&mut self, identifiers: &[String]) -> Result<IssueBatch, Error> {
        if identifiers.is_empty() || identifiers.iter().any(|value| value.trim().is_empty()) {
            return Err(Error::ScopeSelection {
                kind: "issue",
                identifier: String::new(),
                matches: 0,
            });
        }
        let snapshot = self.snapshot()?;
        let mut result = Vec::new();
        let mut seen = BTreeSet::new();
        let mut missing = Vec::new();
        let mut missing_seen = BTreeSet::new();
        for identifier in identifiers {
            let matches = snapshot
                .issues
                .iter()
                .filter(|issue| {
                    issue.id.0.eq_ignore_ascii_case(identifier)
                        || issue.identifier.eq_ignore_ascii_case(identifier)
                })
                .collect::<Vec<_>>();
            let issue = match matches.as_slice() {
                [issue] => *issue,
                [] => {
                    if missing_seen.insert(identifier.to_ascii_lowercase()) {
                        missing.push(identifier.clone());
                    }
                    continue;
                }
                _ => {
                    return Err(Error::ScopeSelection {
                        kind: "issue",
                        identifier: identifier.clone(),
                        matches: matches.len(),
                    });
                }
            };
            if seen.insert(issue.id.clone()) {
                result.push(issue.clone());
            }
        }
        Ok(IssueBatch {
            issues: result,
            complete: missing.is_empty(),
            missing,
        })
    }

    /// Resolves inline initiative, project, milestone, and issue selectors into a focus expansion.
    pub fn focus_expand(&mut self, selection: &FocusSelection) -> Result<FocusExpansion, Error> {
        if selection.initiatives.is_empty()
            && selection.projects.is_empty()
            && selection.milestones.is_empty()
            && selection.issues.is_empty()
        {
            return Err(Error::EmptyFocus);
        }
        let snapshot = self.snapshot()?;
        make_focus_expansion(&snapshot, selection)
    }

    /// Returns focus status, complete blocker attribution, and eligible ready work.
    pub fn focus_status(&mut self, selection: &FocusSelection) -> Result<FocusStatus, Error> {
        self.focus_status_for_milestones(selection, &[])
    }

    /// Returns full project progress, limiting blocker roots and ready work to named milestones.
    pub fn focus_status_for_milestones(
        &mut self,
        selection: &FocusSelection,
        work_milestones: &[String],
    ) -> Result<FocusStatus, Error> {
        self.focus_status_windowed(selection, work_milestones, DEFAULT_CLOSED_SINCE_SECONDS)
    }

    /// Like [`Self::focus_status_for_milestones`], reporting closures and PR events from the last `closed_since_seconds`.
    pub fn focus_status_windowed(
        &mut self,
        selection: &FocusSelection,
        work_milestones: &[String],
        closed_since_seconds: u64,
    ) -> Result<FocusStatus, Error> {
        if selection.initiatives.is_empty()
            && selection.projects.is_empty()
            && selection.milestones.is_empty()
            && selection.issues.is_empty()
        {
            return Err(Error::EmptyFocus);
        }
        let snapshot = self.snapshot()?;
        make_focus_status(
            &snapshot,
            selection,
            work_milestones,
            ActivityWindow {
                now: self.clock.now_epoch_seconds(),
                closed_since_seconds,
            },
        )
    }

    /// Produces one versioned record with canonical selectors and focus status.
    pub fn focus_record(&mut self, selection: &FocusSelection) -> Result<FocusRecord, Error> {
        self.focus_record_windowed(selection, DEFAULT_CLOSED_SINCE_SECONDS)
    }

    /// Like [`Self::focus_record`], reporting closures and PR events from the last `closed_since_seconds`.
    pub fn focus_record_windowed(
        &mut self,
        selection: &FocusSelection,
        closed_since_seconds: u64,
    ) -> Result<FocusRecord, Error> {
        if selection.initiatives.is_empty()
            && selection.projects.is_empty()
            && selection.milestones.is_empty()
            && selection.issues.is_empty()
        {
            return Err(Error::EmptyFocus);
        }
        let snapshot = self.snapshot()?;
        Ok(FocusRecord {
            schema_version: FOCUS_RECORD_SCHEMA_VERSION,
            selection: canonical_selectors(&snapshot, selection)?,
            reported_at: self.clock.now_epoch_seconds(),
            status: make_focus_status(
                &snapshot,
                selection,
                &[],
                ActivityWindow {
                    now: self.clock.now_epoch_seconds(),
                    closed_since_seconds,
                },
            )?,
        })
    }

    /// Returns a dependency-ordered handoff of open focus issues, optionally bounded by size.
    pub fn focus_plan_chunk(
        &mut self,
        selection: &FocusSelection,
        size: Option<std::num::NonZeroUsize>,
    ) -> Result<FocusPlanChunk, Error> {
        self.focus_plan_chunk_for_milestones(selection, size, &[])
    }

    /// Returns a handoff for selected milestones and any focus-member prerequisites.
    pub fn focus_plan_chunk_for_milestones(
        &mut self,
        selection: &FocusSelection,
        size: Option<std::num::NonZeroUsize>,
        work_milestones: &[String],
    ) -> Result<FocusPlanChunk, Error> {
        if selection.initiatives.is_empty()
            && selection.projects.is_empty()
            && selection.milestones.is_empty()
            && selection.issues.is_empty()
        {
            return Err(Error::EmptyFocus);
        }
        let snapshot = self.snapshot()?;
        make_focus_plan_chunk(&snapshot, selection, size, work_milestones)
    }

    /// Returns a deterministic focus hygiene report from the current snapshot.
    pub fn focus_hygiene(
        &mut self,
        selection: &FocusSelection,
        report_time: &str,
        stale_days: u32,
    ) -> Result<FocusHygieneReport, Error> {
        if selection.initiatives.is_empty()
            && selection.projects.is_empty()
            && selection.milestones.is_empty()
            && selection.issues.is_empty()
        {
            return Err(Error::EmptyFocus);
        }
        let snapshot = self.snapshot()?;
        let scope = select_scope(
            &snapshot,
            &ScopeSelection {
                team: None,
                initiatives: selection.initiatives.clone(),
                projects: selection.projects.clone(),
                milestones: selection.milestones.clone(),
                tickets: selection.issues.clone(),
            },
        )?;
        if scope.issue_ids.is_empty() && scope.project_ids.is_empty() {
            return Err(Error::EmptyFocus);
        }
        let canonical_focus = canonical_selectors(&snapshot, selection)?
            .into_iter()
            .map(|member| match member {
                FocusMember::Initiative(id) => format!("initiative:{id}"),
                FocusMember::Project(id) => format!("project:{id}"),
                FocusMember::Milestone(id) => format!("milestone:{id}"),
                FocusMember::Issue(id) => format!("issue:{id}"),
            })
            .collect::<Vec<_>>();
        let focus_key = serde_json::to_string(&canonical_focus).map_err(Error::CacheEncode)?;
        let (prior, prior_unavailable) = match self.cache.hygiene_baseline(&focus_key) {
            Ok(prior) => (prior, None),
            Err(Error::CacheDecode(_)) => (None, Some("prior baseline is unreadable".to_owned())),
            Err(error) => return Err(error),
        };
        let mut report = hygiene::build_report(
            &snapshot,
            &scope.issue_ids,
            canonical_focus,
            report_time,
            stale_days,
            prior
                .as_ref()
                .map(|baseline| (baseline.report_time.as_str(), baseline.issues.as_slice())),
            prior_unavailable,
        )
        .map_err(|error| match error {
            hygiene::HygieneError::ResourceLimit { limit } => {
                Error::FocusHygieneResourceLimit { limit }
            }
            hygiene::HygieneError::IncompleteSnapshot { issue } => {
                Error::FocusHygieneIncomplete { issue }
            }
            hygiene::HygieneError::InvalidTime => Error::InvalidFocusHygieneTime,
        })?;
        report.warnings =
            reference_warnings::focus_warnings(&snapshot, &scope.issue_ids, Budget::unbounded())?;
        let baseline = FocusBaseline {
            report_time: report.report_time.clone(),
            issues: std::mem::take(&mut report.baseline),
        };
        if report.baseline_advance {
            self.cache.replace_hygiene_baseline(&focus_key, &baseline)?;
        }
        report.baseline = baseline.issues;
        Ok(report)
    }

    /// Searches structured project and issue IDs, names, titles, and descriptions.
    pub fn search(&mut self, query: &str) -> Result<Vec<SearchResult>, Error> {
        if query.trim().is_empty() {
            return Err(Error::InvalidQuery);
        }
        let snapshot = self.snapshot()?;
        Ok(search_snapshot(&snapshot, query))
    }

    /// Returns the cached workspace snapshot, fetching it when the cache has expired.
    pub fn workspace_snapshot(&mut self) -> Result<WorkspaceSnapshot, Error> {
        self.snapshot()
    }

    /// Returns the last complete cached snapshot, however old, without any source
    /// request. `None` when nothing is cached.
    pub fn cached_workspace_snapshot(&self) -> Result<Option<WorkspaceSnapshot>, Error> {
        self.cache.last_complete()
    }

    /// Fetches a new workspace snapshot even when the cache is still fresh.
    /// Quota and locking still apply, and a failed fetch preserves last-good storage.
    pub fn force_refresh_workspace(&mut self) -> Result<WorkspaceSnapshot, Error> {
        self.refresh(true)
    }

    /// Removes this source's cached snapshot before a write or uncertain source state.
    pub fn invalidate_cache(&mut self) -> Result<(), Error> {
        self.cache.invalidate()
    }

    /// Opt-in bounded read of the workspace snapshot.
    ///
    /// The deadline starts when this call begins, on a source whose credentials are
    /// already resolved; this call never resolves or retries credentials. It covers the
    /// cache lookup and lock wait, every page and nested read, and the cache write.
    /// A cached entry is returned only when its source read began no more than
    /// `policy.max_age` ago; otherwise the snapshot is refreshed under the same deadline.
    /// The returned `fetched_at` is when the source read began. A timeout or failure
    /// returns no snapshot, stores nothing as fresh and never returns a stale entry.
    /// Existing read methods are unaffected.
    pub fn workspace_snapshot_bounded(
        &mut self,
        policy: &ReadPolicy,
    ) -> Result<WorkspaceSnapshot, Error> {
        self.admit_bounded(policy)?;
        let clock: &dyn Clock = &self.clock;
        let deadline = Deadline::start(clock, policy.deadline);
        read_within(
            &self.source,
            &mut self.cache,
            clock,
            policy,
            &deadline,
            &mut self.outcome,
        )
    }

    /// Bounded read followed by [`evaluate_named_batch`] over that one snapshot, using
    /// the source's own catalog evidence.
    ///
    /// One deadline, started after the source's credentials are ready and before the
    /// cache lookup, covers the cache lookup and decode, the source read, the catalog
    /// evidence, the selection validation and the whole evaluation, including its
    /// ancestry, closure, readiness and per-selection traversals. Each of those checks
    /// the same deadline as it goes and again before this returns, so a batch is never
    /// returned after it has expired: the caller receives [`Error::ReadTimeout`] and has
    /// nothing to publish. The caller persists or publishes the result after this returns.
    pub fn named_batch_bounded(
        &mut self,
        policy: &ReadPolicy,
        requests: &[NamedFocusRequest],
    ) -> Result<NamedBatch, Error> {
        self.admit_bounded(policy)?;
        let clock: &dyn Clock = &self.clock;
        let deadline = Deadline::start(clock, policy.deadline);
        let snapshot = read_within(
            &self.source,
            &mut self.cache,
            clock,
            policy,
            &deadline,
            &mut self.outcome,
        )?;
        let evidence = self.source.catalog_evidence();
        deadline.remaining()?;
        let batch =
            named_focus::evaluate_batch(&snapshot, &evidence, requests, Budget::within(&deadline))?;
        deadline.remaining()?;
        Ok(batch)
    }

    /// Bounded read followed by [`canonicalize_named_selection`] over that one snapshot:
    /// the way to turn a person's names and identifiers into a canonical
    /// [`NamedSelection`] before storing or publishing it.
    ///
    /// One deadline, started after the source's credentials are ready and before the
    /// cache lookup, covers the cache lookup and decode, the source read, and the whole
    /// resolution: every name, identifier, team, project, initiative, milestone and
    /// ticket scan, and the ordering of each member list. Each of those checks the same
    /// deadline as it goes, and it is checked again before this returns, so a document is
    /// never returned after the deadline has expired. The snapshot is at most
    /// `policy.max_age` old, as for [`ReadService::workspace_snapshot_bounded`].
    ///
    /// The result is exactly what [`canonicalize_named_selection`] returns for the same
    /// snapshot and input. A timeout, or a member that is missing, ambiguous, of another
    /// team or owned by another project, returns the error and no document. Nothing is
    /// stored or published here: the caller does that after this returns, outside the
    /// deadline.
    pub fn canonicalize_named_selection_bounded(
        &mut self,
        policy: &ReadPolicy,
        input: &NamedSelectionInput,
    ) -> Result<NamedSelection, Error> {
        self.admit_bounded(policy)?;
        let clock: &dyn Clock = &self.clock;
        let deadline = Deadline::start(clock, policy.deadline);
        let snapshot = read_within(
            &self.source,
            &mut self.cache,
            clock,
            policy,
            &deadline,
            &mut self.outcome,
        )?;
        deadline.remaining()?;
        let selection =
            named_selection::canonicalize_within(&snapshot, input, Budget::within(&deadline))?;
        deadline.remaining()?;
        Ok(selection)
    }

    /// [`ReadService::canonicalize_named_selection_bounded`] that also returns what every
    /// input occurrence resolved to, so a caller can attach its own labels or original
    /// reference text without resolving a second time.
    ///
    /// It is the same call: one deadline started before the cache lookup, one snapshot,
    /// one resolution pass, and the same canonical ordering. Capturing the associations
    /// and the final success check run under that same deadline, so nothing is returned
    /// after it has expired. `selection` equals what
    /// [`ReadService::canonicalize_named_selection_bounded`] returns. `associations`
    /// holds each occurrence of `include`, then of `exclude`, exactly once and in input
    /// order, identified by [`ListKind`] and index; see [`ResolvedNamedSelection`]. A
    /// timeout or any bad member returns the error with neither a selection nor
    /// associations.
    pub fn resolve_named_selection_bounded(
        &mut self,
        policy: &ReadPolicy,
        input: &NamedSelectionInput,
    ) -> Result<ResolvedNamedSelection, Error> {
        self.admit_bounded(policy)?;
        let clock: &dyn Clock = &self.clock;
        let deadline = Deadline::start(clock, policy.deadline);
        let snapshot = read_within(
            &self.source,
            &mut self.cache,
            clock,
            policy,
            &deadline,
            &mut self.outcome,
        )?;
        deadline.remaining()?;
        let resolved =
            named_selection::resolve_within(&snapshot, input, Budget::within(&deadline))?;
        deadline.remaining()?;
        Ok(resolved)
    }

    /// Refuses an invalid policy or a source that cannot honor a bound, before any read.
    fn admit_bounded(&mut self, policy: &ReadPolicy) -> Result<(), Error> {
        self.outcome = RefreshOutcome::Unknown;
        policy.validate()?;
        if !self.source.supports_bounded_read() {
            return Err(Error::BoundUnsupported);
        }
        Ok(())
    }

    fn snapshot(&mut self) -> Result<WorkspaceSnapshot, Error> {
        self.refresh(false)
    }

    /// Provenance of the latest ordinary read. Bounded reads never fall back.
    pub fn cache_freshness(&self) -> Option<&CacheFreshness> {
        self.freshness.as_ref()
    }

    /// Typed outcome of the latest cached read attempt, including bounded refusal.
    pub fn refresh_outcome(&self) -> &RefreshOutcome {
        &self.outcome
    }

    fn refresh(&mut self, force: bool) -> Result<WorkspaceSnapshot, Error> {
        let now = self.clock.now_epoch_seconds();
        let before = self.cache.revision()?;
        self.outcome = RefreshOutcome::CacheReused;
        let result = (|| {
            if !force && let Some(snapshot) = self.cache.fresh(now)? {
                return Ok(snapshot);
            }
            let _lock = self.cache.refresh_lock(None)?;
            let now = self.clock.now_epoch_seconds();
            if let Some(snapshot) = self.cache.fresh(now)?
                && (!force || self.cache.revision()? != before)
            {
                return Ok(snapshot);
            }
            let started = self.clock.now_epoch_seconds();
            let full = self
                .cache
                .last_full_reconciliation()?
                .is_none_or(|last| started.saturating_sub(last) >= 86_400);
            let baseline = if full {
                None
            } else {
                self.cache.last_complete()?
            };
            let mut snapshot = self
                .source
                .refresh_workspace_evaluated(baseline.as_ref(), None)?;
            snapshot.fetched_at = started;
            self.cache.replace_refresh(started, &snapshot, full)?;
            self.outcome = RefreshOutcome::Refreshed;
            Ok(snapshot)
        })();
        match result {
            Ok(snapshot) => {
                let age = self
                    .cache
                    .source_started_at()?
                    .and_then(|started| self.clock.now_epoch_seconds().checked_sub(started))
                    .filter(|age| *age >= 0);
                self.freshness = Some(CacheFreshness {
                    last_successful_sync: self.cache.source_started_at()?,
                    last_full_reconciliation: self.cache.last_full_reconciliation()?,
                    stale: age.is_none(),
                    age_seconds: age,
                    rate_limit_until: None,
                    failure_reason: age
                        .is_none()
                        .then(|| "source fetch provenance unavailable".to_owned()),
                });
                Ok(snapshot)
            }
            Err(error) => {
                self.outcome = RefreshOutcome::from_error(&error);
                let Some(snapshot) = self.cache.last_complete()? else {
                    return Err(error.legacy_rate_limit());
                };
                let until = match &error {
                    Error::QuotaAdmissionRefused { decision } => decision
                        .blockers
                        .iter()
                        .find(|blocker| blocker.state == quota::QuotaState::ServerBackoff)
                        .and_then(|blocker| blocker.deadline)
                        .map(|until| {
                            until.div_euclid(1000) + i64::from(until.rem_euclid(1000) > 0)
                        }),
                    Error::LinearRateLimited { retry_after } => {
                        self.clock.now_epoch_seconds().checked_add(
                            i64::try_from(
                                retry_after.as_secs() + u64::from(retry_after.subsec_nanos() > 0),
                            )
                            .unwrap_or(i64::MAX),
                        )
                    }
                    _ => None,
                };
                self.freshness = Some(CacheFreshness {
                    last_successful_sync: self.cache.source_started_at()?,
                    last_full_reconciliation: self.cache.last_full_reconciliation()?,
                    stale: true,
                    age_seconds: self
                        .cache
                        .source_started_at()?
                        .and_then(|started| self.clock.now_epoch_seconds().checked_sub(started))
                        .filter(|age| *age >= 0),
                    rate_limit_until: until,
                    failure_reason: Some(error.to_string()),
                });
                Ok(snapshot)
            }
        }
    }
}

impl<S: ProjectMutationSource, C: Clock> ReadService<S, C> {
    /// Sets a project's status and refreshes the cached queue snapshot.
    pub fn set_project_status(
        &mut self,
        identifier: &str,
        status: ProjectRunStatus,
    ) -> Result<(), Error> {
        let mut snapshot = self.snapshot()?;
        let project_id = project_id(&snapshot, identifier)?;
        self.source.set_project_status(&project_id, status)?;
        let project = snapshot
            .projects
            .iter_mut()
            .find(|project| project.id == project_id)
            .ok_or_else(|| Error::ProjectNotFound {
                identifier: identifier.to_owned(),
            })?;
        project.status = status.as_str().to_owned();
        self.cache
            .replace(self.clock.now_epoch_seconds(), &snapshot)
    }

    /// Sets a project's priority and refreshes the cached queue snapshot.
    pub fn set_project_priority(
        &mut self,
        identifier: &str,
        priority: ProjectPriority,
    ) -> Result<(), Error> {
        let mut snapshot = self.snapshot()?;
        let project_id = project_id(&snapshot, identifier)?;
        self.source.set_project_priority(&project_id, priority)?;
        let project = snapshot
            .projects
            .iter_mut()
            .find(|project| project.id == project_id)
            .ok_or_else(|| Error::ProjectNotFound {
                identifier: identifier.to_owned(),
            })?;
        project.priority = priority.linear_value();
        self.cache
            .replace(self.clock.now_epoch_seconds(), &snapshot)
    }
}

/// The bounded read under one already-started deadline: a cache hit within the policy's
/// age, otherwise a refresh. Success is returned only while the deadline has not expired,
/// whichever path produced it.
fn read_within<S: WorkspaceSource>(
    source: &S,
    cache: &mut SnapshotCache,
    clock: &dyn Clock,
    policy: &ReadPolicy,
    deadline: &Deadline<'_>,
    outcome: &mut RefreshOutcome,
) -> Result<WorkspaceSnapshot, Error> {
    *outcome = RefreshOutcome::CacheReused;
    let result = (|| {
        let max_age = i64::try_from(policy.max_age.as_secs()).unwrap_or(i64::MAX);
        if let Some(snapshot) = cache.fresh_within(clock.now_epoch_seconds(), max_age, deadline)? {
            deadline.remaining()?;
            return Ok(snapshot);
        }
        deadline.remaining()?;
        let _lock = cache.refresh_lock(Some(deadline))?;
        if let Some(snapshot) = cache.fresh_within(clock.now_epoch_seconds(), max_age, deadline)? {
            return Ok(snapshot);
        }
        let read_started_at = clock.now_epoch_seconds();
        let (baseline, full) = cache.baseline_within(read_started_at, deadline)?;
        deadline.remaining()?;
        let mut snapshot = source.refresh_workspace_evaluated(baseline.as_ref(), Some(deadline))?;
        snapshot.fetched_at = read_started_at;
        cache.replace_bounded(&snapshot, read_started_at, deadline, full)?;
        deadline.remaining()?;
        *outcome = RefreshOutcome::Refreshed;
        Ok(snapshot)
    })();
    if let Err(error) = &result {
        *outcome = RefreshOutcome::from_error(error);
    }
    result.map_err(Error::legacy_rate_limit)
}

fn project_id(snapshot: &WorkspaceSnapshot, identifier: &str) -> Result<ProjectId, Error> {
    snapshot
        .projects
        .iter()
        .find(|project| {
            project.id.0.eq_ignore_ascii_case(identifier)
                || project
                    .identifier
                    .as_deref()
                    .is_some_and(|id| id.eq_ignore_ascii_case(identifier))
        })
        .map(|project| project.id.clone())
        .ok_or_else(|| Error::ProjectNotFound {
            identifier: identifier.to_owned(),
        })
}

fn ready_queue(snapshot: &WorkspaceSnapshot, team: &str) -> Result<Vec<ReadyItem>, Error> {
    ready_queue_for(snapshot, |issue| {
        issue.team_key.0.eq_ignore_ascii_case(team)
    })
}

fn ready_queue_for(
    snapshot: &WorkspaceSnapshot,
    is_member: impl Fn(&Issue) -> bool,
) -> Result<Vec<ReadyItem>, Error> {
    ready_queue_within(snapshot, is_member, Budget::unbounded())
}

/// [`ready_queue_for`] that stops with [`Error::ReadTimeout`] once `budget` has expired.
fn ready_queue_within(
    snapshot: &WorkspaceSnapshot,
    is_member: impl Fn(&Issue) -> bool,
    budget: Budget<'_>,
) -> Result<Vec<ReadyItem>, Error> {
    let projects: HashMap<_, _> = snapshot
        .projects
        .iter()
        .map(|project| (&project.id, project))
        .collect();
    let issues: HashMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    let mut candidates = Vec::new();
    for issue in &snapshot.issues {
        budget.check()?;
        if !is_member(issue) || !issue_is_open(issue) {
            continue;
        }
        let Some(step) = spec_step(&issue.state) else {
            continue;
        };
        let Some(project_id) = &issue.project_id else {
            continue;
        };
        let Some(project) = projects.get(project_id).copied() else {
            continue;
        };
        if project.status != "Started"
            || !unresolved_blockers_within(issue, &issues, budget)?.is_empty()
        {
            continue;
        }
        candidates.push((project, issue, step));
    }
    candidates.sort_by(|(project_a, issue_a, _), (project_b, issue_b, _)| {
        compare_project_priority(project_a.priority, project_b.priority)
            .then_with(|| compare_f64(project_a.sort_order, project_b.sort_order))
            .then_with(|| compare_issue_priority(issue_a.priority, issue_b.priority))
            .then_with(|| compare_f64(issue_a.sort_order, issue_b.sort_order))
            .then_with(|| {
                project_a
                    .identifier
                    .as_deref()
                    .unwrap_or(&project_a.id.0)
                    .cmp(project_b.identifier.as_deref().unwrap_or(&project_b.id.0))
            })
            .then_with(|| issue_a.identifier.cmp(&issue_b.identifier))
            .then_with(|| issue_a.id.cmp(&issue_b.id))
    });
    Ok(candidates
        .into_iter()
        .map(|(project, issue, step)| ReadyItem {
            project: project.identifier.clone().unwrap_or_else(|| project.name.clone()),
            identifier: issue.identifier.clone(),
            title: issue.title.clone(),
            next_step: step,
            reason: format!(
                "project {} is Started; all recursive blockers are Completed; state {} maps to {}; ordered by project priority {}, project order {}, ticket priority {}, ticket order {}",
                project.identifier.as_deref().unwrap_or(&project.name),
                issue.state,
                match step {
                    NextStep::Specify => "Specify",
                    NextStep::Coding => "Coding",
                },
                project.priority,
                project.sort_order,
                issue.priority,
                issue.sort_order
            ),
        })
        .collect())
}

fn compare_project_priority(left: i32, right: i32) -> Ordering {
    (left == 0)
        .cmp(&(right == 0))
        .then_with(|| left.cmp(&right))
}

fn compare_issue_priority(left: f64, right: f64) -> Ordering {
    (left == 0.0)
        .cmp(&(right == 0.0))
        .then_with(|| compare_f64(left, right))
}

fn spec_step(spec_state: &str) -> Option<NextStep> {
    match spec_state {
        "Specced" => Some(NextStep::Coding),
        "Specify" | "Backlog" => Some(NextStep::Specify),
        _ => None,
    }
}

fn unresolved_blockers(
    issue: &Issue,
    issues: &HashMap<&IssueId, &Issue>,
) -> Result<BTreeSet<String>, Error> {
    unresolved_blockers_within(issue, issues, Budget::unbounded())
}

/// [`unresolved_blockers`] that stops with [`Error::ReadTimeout`] once `budget` has expired.
fn unresolved_blockers_within(
    issue: &Issue,
    issues: &HashMap<&IssueId, &Issue>,
    budget: Budget<'_>,
) -> Result<BTreeSet<String>, Error> {
    let mut pending = issue.blocked_by.to_vec();
    let mut visited = BTreeSet::new();
    let mut unresolved = BTreeSet::new();
    while let Some(blocker_id) = pending.pop() {
        budget.check()?;
        if !visited.insert(blocker_id.clone()) {
            continue;
        }
        let Some(blocker) = issues.get(&blocker_id) else {
            // A prerequisite with no record is not proven Completed (FR-046).
            unresolved.insert(unavailable_label(&blocker_id.0));
            continue;
        };
        if blocker.state_type != WorkflowStateType::Completed {
            unresolved.insert(blocker.identifier.clone());
        }
        pending.extend(blocker.blocked_by.iter().cloned());
    }
    Ok(unresolved)
}

/// Project name of an activity event whose issue has no project.
const NO_PROJECT_LABEL: &str = "no project";

/// How a prerequisite or project without a record is named in place of an identifier.
fn unavailable_label(id: &str) -> String {
    format!("{id} (unavailable)")
}

fn canonical_selectors(
    snapshot: &WorkspaceSnapshot,
    selection: &FocusSelection,
) -> Result<Vec<FocusMember>, Error> {
    let mut selectors = BTreeSet::new();
    for value in &selection.initiatives {
        let id = scope::resolve_initiative_id(snapshot, value)?;
        selectors.insert(FocusMember::Initiative(id));
    }
    for value in &selection.projects {
        selectors.insert(FocusMember::Project(
            scope::resolve_project_id(snapshot, value)?.0,
        ));
    }
    for value in &selection.milestones {
        selectors.insert(FocusMember::Milestone(scope::resolve_milestone_id(
            snapshot, value,
        )?));
    }
    for value in &selection.issues {
        selectors.insert(FocusMember::Issue(
            scope::resolve_ticket_id(snapshot, value)?.0,
        ));
    }
    Ok(selectors.into_iter().collect())
}

fn make_project_chunk(
    snapshot: &WorkspaceSnapshot,
    identifier: &str,
) -> Result<ProjectChunk, Error> {
    let exact = snapshot
        .projects
        .iter()
        .filter(|project| {
            project.id.0.eq_ignore_ascii_case(identifier)
                || project
                    .identifier
                    .as_deref()
                    .is_some_and(|id| id.eq_ignore_ascii_case(identifier))
        })
        .collect::<Vec<_>>();
    let matches = if exact.is_empty() {
        snapshot
            .projects
            .iter()
            .filter(|project| project.name.eq_ignore_ascii_case(identifier))
            .collect::<Vec<_>>()
    } else {
        exact
    };
    let project = match matches.as_slice() {
        [project] => *project,
        [] => {
            return Err(Error::ProjectNotFound {
                identifier: identifier.to_owned(),
            });
        }
        _ => {
            return Err(Error::ScopeSelection {
                kind: "project",
                identifier: identifier.to_owned(),
                matches: matches.len(),
            });
        }
    };
    let issues: HashMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    let mut project_issues = snapshot
        .issues
        .iter()
        .filter(|issue| issue.project_id.as_ref() == Some(&project.id))
        .collect::<Vec<_>>();
    project_issues.sort_by(|left, right| left.identifier.cmp(&right.identifier));
    let open_tickets = project_issues
        .iter()
        .filter(|issue| issue_is_open(issue))
        .map(|issue| ChunkIssue {
            identifier: issue.identifier.clone(),
            title: issue.title.clone(),
            description: issue.description.clone(),
            state: issue.state.clone(),
            blocked_by: issue
                .blocked_by
                .iter()
                .map(|id| match issues.get(id) {
                    Some(dependency) => dependency.identifier.clone(),
                    None => unavailable_label(&id.0),
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    let open_project_issues = project_issues
        .iter()
        .copied()
        .filter(|issue| issue_is_open(issue))
        .collect::<Vec<_>>();
    let layers = dependency_layers(snapshot, &open_project_issues)?;
    let warnings = reference_warnings::focus_warnings(
        snapshot,
        &open_project_issues
            .iter()
            .map(|issue| issue.id.clone())
            .collect(),
        Budget::unbounded(),
    )?;
    let mut milestones = project.milestones.clone();
    milestones.sort_by(|left, right| {
        compare_f64(left.sort_order, right.sort_order).then_with(|| left.id.cmp(&right.id))
    });
    Ok(ProjectChunk {
        identifier: project
            .identifier
            .clone()
            .unwrap_or_else(|| project.id.0.clone()),
        name: project.name.clone(),
        goal: project.description.clone(),
        milestones,
        open_tickets,
        blocker_layers: layers,
        warnings,
    })
}

fn make_focus_expansion(
    snapshot: &WorkspaceSnapshot,
    selection: &FocusSelection,
) -> Result<FocusExpansion, Error> {
    if selection.initiatives.is_empty()
        && selection.projects.is_empty()
        && selection.milestones.is_empty()
        && selection.issues.is_empty()
    {
        return Err(Error::EmptyFocus);
    }

    let scope_selection = ScopeSelection {
        team: None,
        initiatives: selection.initiatives.clone(),
        projects: selection.projects.clone(),
        milestones: selection.milestones.clone(),
        tickets: selection.issues.clone(),
    };
    let scope = select_scope(snapshot, &scope_selection)?;
    let issue_selector_scope = if selection.issues.is_empty() {
        ScopeSummary::default()
    } else {
        select_scope(
            snapshot,
            &ScopeSelection {
                team: None,
                initiatives: Vec::new(),
                projects: Vec::new(),
                milestones: Vec::new(),
                tickets: selection.issues.clone(),
            },
        )?
    };
    let issues_by_id: BTreeMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (issue.id.clone(), issue))
        .collect();
    let focus_issues = summarize_issues(&scope.issue_ids, &issues_by_id)?;
    let issue_selector_issues = summarize_issues(&issue_selector_scope.issue_ids, &issues_by_id)?;
    let focus_roots = scope
        .issue_ids
        .iter()
        .filter_map(|id| issues_by_id.get(id).copied())
        .collect::<Vec<_>>();
    let blocker_layers = dependency_layers(snapshot, &focus_roots)?;

    let mut projects = Vec::new();
    for project in snapshot
        .projects
        .iter()
        .filter(|project| scope.project_ids.contains(&project.id))
    {
        let mut milestone_records = project.milestones.iter().collect::<Vec<_>>();
        milestone_records.sort_by(|left, right| {
            compare_f64(left.sort_order, right.sort_order).then_with(|| left.id.cmp(&right.id))
        });
        let mut milestones = milestone_records
            .into_iter()
            .map(|milestone| FocusMilestone {
                id: milestone.id.clone(),
                name: milestone.name.clone(),
                description: milestone.description.clone(),
                issues: Vec::new(),
            })
            .collect::<Vec<_>>();
        let mut project_level_issues = Vec::new();
        for issue in snapshot.issues.iter().filter(|issue| {
            scope.issue_ids.contains(&issue.id) && issue.project_id.as_ref() == Some(&project.id)
        }) {
            let summary = focus_issue(issue);
            // An issue whose milestone this project does not hold stays at project
            // level (FR-046).
            match milestones
                .iter_mut()
                .find(|m| issue.project_milestone_id.as_ref() == Some(&m.id))
            {
                Some(milestone) => milestone.issues.push(summary),
                None => project_level_issues.push(summary),
            }
        }
        for milestone in &mut milestones {
            milestone
                .issues
                .sort_by(|left, right| left.identifier.cmp(&right.identifier));
        }
        project_level_issues.sort_by(|left, right| left.identifier.cmp(&right.identifier));
        projects.push(FocusProject {
            id: project.id.clone(),
            identifier: project
                .identifier
                .clone()
                .unwrap_or_else(|| project.id.0.clone()),
            name: project.name.clone(),
            milestones,
            project_level_issues,
        });
    }
    projects.sort_by(|left, right| {
        left.identifier
            .cmp(&right.identifier)
            .then_with(|| left.id.cmp(&right.id))
    });
    let warnings =
        reference_warnings::focus_warnings(snapshot, &scope.issue_ids, Budget::unbounded())?;
    Ok(FocusExpansion {
        fetched_at: snapshot.fetched_at,
        projects,
        focus_issues,
        issue_selector_issues,
        blocker_layers,
        warnings,
    })
}

fn make_focus_status(
    snapshot: &WorkspaceSnapshot,
    selection: &FocusSelection,
    work_milestones: &[String],
    window: ActivityWindow,
) -> Result<FocusStatus, Error> {
    let expansion = make_focus_expansion(snapshot, selection)?;
    let scope = select_scope(
        snapshot,
        &ScopeSelection {
            team: None,
            initiatives: selection.initiatives.clone(),
            projects: selection.projects.clone(),
            milestones: selection.milestones.clone(),
            tickets: selection.issues.clone(),
        },
    )?;
    if expansion.focus_issues.is_empty() && scope.project_ids.is_empty() {
        return Err(Error::EmptyFocus);
    }
    let issues_by_id: BTreeMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (issue.id.clone(), issue))
        .collect();
    let work_milestone_ids =
        resolve_work_milestones(snapshot, &scope.project_ids, work_milestones)?;
    let leaf_ids = scope.leaf_ids;
    let full_project_ids = if selection.initiatives.is_empty() && selection.projects.is_empty() {
        BTreeSet::new()
    } else {
        select_scope(
            snapshot,
            &ScopeSelection {
                team: None,
                initiatives: selection.initiatives.clone(),
                projects: selection.projects.clone(),
                milestones: Vec::new(),
                tickets: Vec::new(),
            },
        )?
        .project_ids
    };
    let selected_milestone_ids = selection
        .milestones
        .iter()
        .map(|value| scope::resolve_milestone_id(snapshot, value))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let mut events = Vec::new();
    let mut projects = snapshot
        .projects
        .iter()
        .filter(|project| scope.project_ids.contains(&project.id))
        .map(|project| {
            let membership = if full_project_ids.contains(&project.id) {
                FocusProjectMembership::FullProject
            } else {
                FocusProjectMembership::PartialFocus
            };
            let member_issues = snapshot
                .issues
                .iter()
                .filter(|issue| {
                    scope.issue_ids.contains(&issue.id)
                        && issue.project_id.as_ref() == Some(&project.id)
                })
                .collect::<Vec<_>>();
            events.extend(project_events(&project.name, &member_issues, window));
            let mut milestones = project.milestones.iter().collect::<Vec<_>>();
            milestones.sort_by(|left, right| {
                compare_f64(left.sort_order, right.sort_order).then_with(|| left.id.cmp(&right.id))
            });
            let milestone_status = milestones
                .into_iter()
                .filter(|milestone| {
                    membership == FocusProjectMembership::FullProject
                        || selected_milestone_ids.contains(&milestone.id)
                        || member_issues.iter().any(|issue| {
                            issue.project_milestone_id.as_deref() == Some(milestone.id.as_str())
                        })
                })
                .map(|milestone| {
                    let assigned = member_issues
                        .iter()
                        .copied()
                        .filter(|issue| {
                            issue.project_milestone_id.as_deref() == Some(&milestone.id)
                        })
                        .collect::<Vec<_>>();
                    FocusMilestoneStatus {
                        id: milestone.id.clone(),
                        name: milestone.name.clone(),
                        target_date: milestone.target_date.clone(),
                        open_by_state: open_state_counts(&assigned),
                        in_progress: started_issues(&assigned),
                        recently_closed: recently_closed(&assigned, window),
                        progress: leaf_progress(&assigned, &leaf_ids),
                    }
                })
                .collect();
            // No milestone, or one this project does not hold (FR-046).
            let without_milestone = member_issues
                .iter()
                .copied()
                .filter(|issue| {
                    !project
                        .milestones
                        .iter()
                        .any(|m| issue.project_milestone_id.as_ref() == Some(&m.id))
                })
                .collect::<Vec<_>>();
            FocusProjectStatus {
                id: project.id.clone(),
                identifier: project
                    .identifier
                    .clone()
                    .unwrap_or_else(|| project.id.0.clone()),
                name: project.name.clone(),
                membership,
                target_date: project.target_date.clone(),
                open_by_state: open_state_counts(&member_issues),
                in_progress: started_issues(&member_issues),
                recently_closed: recently_closed(&member_issues, window),
                progress: leaf_progress(&member_issues, &leaf_ids),
                milestones: milestone_status,
                unmilestoned: unmilestoned_status(&without_milestone, &leaf_ids, window),
            }
        })
        .collect::<Vec<_>>();
    projects.sort_by(|left, right| {
        left.identifier
            .cmp(&right.identifier)
            .then_with(|| left.id.cmp(&right.id))
    });
    // Members no project row holds, so row totals plus this group equal `select_scope`.
    let row_ids = projects.iter().map(|p| &p.id).collect::<BTreeSet<_>>();
    let outside = snapshot
        .issues
        .iter()
        .filter(|issue| {
            scope.issue_ids.contains(&issue.id)
                && !issue
                    .project_id
                    .as_ref()
                    .is_some_and(|id| row_ids.contains(id))
        })
        .collect::<Vec<_>>();
    // They belong to no project row, but their events are still focus activity (FR-045).
    for issue in &outside {
        let project = match &issue.project_id {
            Some(id) => unavailable_label(&id.0),
            None => NO_PROJECT_LABEL.to_owned(),
        };
        events.extend(project_events(
            &project,
            std::slice::from_ref(issue),
            window,
        ));
    }
    let outside_projects =
        (!outside.is_empty()).then(|| unmilestoned_status(&outside, &leaf_ids, window));

    let work_ids = scope
        .issue_ids
        .iter()
        .filter(|id| {
            work_milestones.is_empty()
                || issues_by_id
                    .get(*id)
                    .and_then(|issue| issue.project_milestone_id.as_ref())
                    .is_some_and(|milestone| work_milestone_ids.contains(milestone))
        })
        .cloned()
        .collect::<BTreeSet<_>>();
    let focus_roots = work_ids
        .iter()
        .map(|id| {
            issues_by_id
                .get(id)
                .copied()
                .ok_or_else(|| Error::MissingDependency {
                    issue: id.0.clone(),
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let blocker_layers = focus_blocker_layers(snapshot, &focus_roots)?;
    let ready_queue = ready_queue_for(snapshot, |issue| work_ids.contains(&issue.id))?;
    let excluded_ready_count = if work_milestones.is_empty() {
        0
    } else {
        ready_queue_for(snapshot, |issue| scope.issue_ids.contains(&issue.id))?
            .len()
            .saturating_sub(ready_queue.len())
    };
    let mut work_milestones = work_milestones.to_vec();
    work_milestones.sort();
    work_milestones.dedup();
    Ok(FocusStatus {
        fetched_at: snapshot.fetched_at,
        work_milestones,
        excluded_ready_count,
        projects,
        blocker_layers,
        ready_queue,
        outside_projects,
        warnings: expansion.warnings,
        activity: finish_activity(events),
    })
}

fn unmilestoned_status(
    issues: &[&Issue],
    leaf_ids: &BTreeSet<IssueId>,
    window: ActivityWindow,
) -> FocusUnmilestonedStatus {
    FocusUnmilestonedStatus {
        open_by_state: open_state_counts(issues),
        in_progress: started_issues(issues),
        recently_closed: recently_closed(issues, window),
        progress: leaf_progress(issues, leaf_ids),
    }
}

fn resolve_work_milestones(
    snapshot: &WorkspaceSnapshot,
    project_ids: &BTreeSet<ProjectId>,
    selectors: &[String],
) -> Result<BTreeSet<String>, Error> {
    let mut ids = BTreeSet::new();
    for selector in selectors {
        let id =
            match scope::resolve_milestone_id_in_projects(snapshot, selector, Some(project_ids)) {
                Ok(id) => id,
                Err(Error::ScopeSelection { matches: 0, .. }) => {
                    return Err(Error::WorkMilestoneNotFound {
                        selector: selector.clone(),
                    });
                }
                Err(error) => return Err(error),
            };
        ids.insert(id);
    }
    Ok(ids)
}

fn make_focus_plan_chunk(
    snapshot: &WorkspaceSnapshot,
    selection: &FocusSelection,
    size: Option<std::num::NonZeroUsize>,
    work_milestones: &[String],
) -> Result<FocusPlanChunk, Error> {
    let scope = select_scope(
        snapshot,
        &ScopeSelection {
            team: None,
            initiatives: selection.initiatives.clone(),
            projects: selection.projects.clone(),
            milestones: selection.milestones.clone(),
            tickets: selection.issues.clone(),
        },
    )?;
    if scope.issue_ids.is_empty() && scope.project_ids.is_empty() {
        return Err(Error::EmptyFocus);
    }

    let issues: HashMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    let milestone_ids = resolve_work_milestones(snapshot, &scope.project_ids, work_milestones)?;
    let roots = scope
        .issue_ids
        .iter()
        .filter(|id| {
            work_milestones.is_empty()
                || issues
                    .get(*id)
                    .and_then(|issue| issue.project_milestone_id.as_ref())
                    .is_some_and(|milestone| milestone_ids.contains(milestone))
        })
        .map(|id| {
            issues
                .get(id)
                .copied()
                .ok_or_else(|| Error::MissingDependency {
                    issue: id.0.clone(),
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let layers = dependency_layer_ids(snapshot, &roots)?;
    let layer_by_id: BTreeMap<_, _> = layers
        .iter()
        .enumerate()
        .flat_map(|(layer, ids)| ids.iter().map(move |id| (id.clone(), layer)))
        .collect();
    let projects: HashMap<_, _> = snapshot
        .projects
        .iter()
        .map(|project| (&project.id, project))
        .collect();
    let mut candidates = scope
        .issue_ids
        .iter()
        .filter(|id| work_milestones.is_empty() || layer_by_id.contains_key(*id))
        .filter_map(|id| issues.get(id).copied())
        .filter(|issue| {
            !matches!(
                issue.state_type,
                WorkflowStateType::Completed | WorkflowStateType::Canceled
            )
        })
        .collect::<Vec<_>>();

    candidates.sort_by(|left, right| {
        let left_layer = layer_by_id.get(&left.id).copied().unwrap_or(usize::MAX);
        let right_layer = layer_by_id.get(&right.id).copied().unwrap_or(usize::MAX);
        left_layer
            .cmp(&right_layer)
            .then_with(|| compare_plan_project_order(left, right, &projects))
            .then_with(|| compare_plan_milestone_order(left, right, &projects))
            .then_with(|| left.identifier.cmp(&right.identifier))
            .then_with(|| left.id.cmp(&right.id))
    });
    let unblocks_by_id = focus_unblocks(&candidates, &issues);

    let rows =
        candidates
            .iter()
            .map(|issue| {
                let layer = layer_by_id.get(&issue.id).copied().ok_or_else(|| {
                    Error::FocusPlanIncomplete {
                        issue: issue.identifier.clone(),
                        field: "dependency layer",
                    }
                })?;
                let milestone = plan_milestone(issue, &projects);
                let (ready, reasons) = plan_readiness(issue, &projects, &issues)?;
                Ok(FocusPlanIssue {
                    identifier: issue.identifier.clone(),
                    title: issue.title.clone(),
                    milestone,
                    dependency_layer: layer,
                    ready,
                    reasons,
                    unblocks: unblocks_by_id
                        .get(&issue.id)
                        .map(|values| values.iter().cloned().collect())
                        .unwrap_or_default(),
                    acceptance_criteria: acceptance_criteria_excerpt(issue.description.as_deref()),
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
    let issues = match size {
        Some(size) => rows.into_iter().take(size.get()).collect(),
        None => rows,
    };
    let warnings =
        reference_warnings::focus_warnings(snapshot, &scope.issue_ids, Budget::unbounded())?;
    Ok(FocusPlanChunk {
        fetched_at: snapshot.fetched_at,
        warnings,
        work_milestones: {
            let mut selectors = work_milestones.to_vec();
            selectors.sort();
            selectors.dedup();
            selectors
        },
        issues,
    })
}

fn compare_plan_project_order(
    left: &Issue,
    right: &Issue,
    projects: &HashMap<&ProjectId, &Project>,
) -> Ordering {
    let left_project = left
        .project_id
        .as_ref()
        .and_then(|id| projects.get(id).copied());
    let right_project = right
        .project_id
        .as_ref()
        .and_then(|id| projects.get(id).copied());
    match (left_project, right_project) {
        (Some(left_project), Some(right_project)) => {
            compare_project_priority(left_project.priority, right_project.priority)
                .then_with(|| compare_f64(left_project.sort_order, right_project.sort_order))
                .then_with(|| {
                    left_project
                        .identifier
                        .as_deref()
                        .unwrap_or(&left_project.id.0)
                        .cmp(
                            right_project
                                .identifier
                                .as_deref()
                                .unwrap_or(&right_project.id.0),
                        )
                })
                .then_with(|| left_project.id.cmp(&right_project.id))
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

fn compare_plan_milestone_order(
    left: &Issue,
    right: &Issue,
    projects: &HashMap<&ProjectId, &Project>,
) -> Ordering {
    let milestone = |issue: &Issue| {
        issue
            .project_id
            .as_ref()
            .and_then(|project_id| projects.get(project_id).copied())
            .and_then(|project| {
                issue.project_milestone_id.as_deref().and_then(|id| {
                    project
                        .milestones
                        .iter()
                        .find(|milestone| milestone.id == id)
                })
            })
    };
    match (milestone(left), milestone(right)) {
        (Some(left), Some(right)) => {
            compare_f64(left.sort_order, right.sort_order).then_with(|| left.id.cmp(&right.id))
        }
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

/// The name of the issue's milestone, or `None` when it has none or its project does
/// not hold the referenced one (FR-046).
fn plan_milestone(issue: &Issue, projects: &HashMap<&ProjectId, &Project>) -> Option<String> {
    let milestone_id = issue.project_milestone_id.as_ref()?;
    projects
        .get(issue.project_id.as_ref()?)?
        .milestones
        .iter()
        .find(|m| m.id == *milestone_id)
        .map(|m| m.name.clone())
}

fn plan_readiness(
    issue: &Issue,
    projects: &HashMap<&ProjectId, &Project>,
    issues: &HashMap<&IssueId, &Issue>,
) -> Result<(bool, Vec<String>), Error> {
    let mut reasons = Vec::new();
    let state_is_ready = issue_is_open(issue);
    reasons.push(if state_is_ready {
        format!("workflow state {} is open", issue.state_name)
    } else {
        format!("workflow state {} is terminal", issue.state_name)
    });
    let project_running = match &issue.project_id {
        Some(project_id) => match projects.get(project_id).copied() {
            Some(project) => {
                reasons.push(format!(
                    "owning project {} is {}",
                    project.identifier.as_deref().unwrap_or(&project.name),
                    project.status
                ));
                project.status == "Started"
            }
            None => {
                reasons.push(format!("owning project {} is unavailable", project_id.0));
                false
            }
        },
        None => {
            reasons.push("issue has no owning project".to_owned());
            false
        }
    };
    let step = spec_step(&issue.state);
    reasons.push(match step {
        Some(step) => format!("spec state {} maps to {:?}", issue.state, step),
        None => format!(
            "workflow state {} is outside this queue's new-work states (Backlog, Specify, Specced); no Specify or Coding step is offered",
            issue.state
        ),
    });
    let unresolved = unresolved_blockers(issue, issues)?;
    let blockers_ready = unresolved.is_empty();
    reasons.push(if blockers_ready {
        "all recursive blockers are Completed".to_owned()
    } else {
        format!(
            "recursive blockers are not Completed: {}",
            unresolved.into_iter().collect::<Vec<_>>().join(", ")
        )
    });
    let ready = state_is_ready && project_running && step.is_some() && blockers_ready;
    Ok((ready, reasons))
}

fn focus_unblocks(
    candidates: &[&Issue],
    issues: &HashMap<&IssueId, &Issue>,
) -> BTreeMap<IssueId, BTreeSet<String>> {
    let focus_ids = candidates
        .iter()
        .map(|issue| issue.id.clone())
        .collect::<BTreeSet<_>>();
    let mut unblocks = BTreeMap::<IssueId, BTreeSet<String>>::new();
    for dependent in candidates {
        let mut pending = dependent.blocked_by.clone();
        let mut visited = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if !visited.insert(id.clone()) {
                continue;
            }
            let Some(blocker) = issues.get(&id).copied() else {
                continue;
            };
            if focus_ids.contains(&id) && id != dependent.id {
                unblocks
                    .entry(id.clone())
                    .or_default()
                    .insert(dependent.identifier.clone());
            }
            pending.extend(blocker.blocked_by.iter().cloned());
        }
    }
    unblocks
}

fn acceptance_criteria_excerpt(description: Option<&str>) -> Option<String> {
    let lines = description?.lines().collect::<Vec<_>>();
    let headings = markdown_headings(&lines);
    for (heading_index, (_, body_start, title)) in headings.iter().enumerate() {
        if !title.trim().eq_ignore_ascii_case("Acceptance Criteria") {
            continue;
        }
        let body_end = headings
            .get(heading_index + 1)
            .map_or(lines.len(), |(next_heading_line, _, _)| *next_heading_line);
        let body = lines[*body_start..body_end].to_vec().join("\n");
        let body = body.trim();
        if body.is_empty() {
            return None;
        }
        let mut chars = body.chars();
        let excerpt = chars.by_ref().take(280).collect::<String>();
        return Some(if chars.next().is_some() {
            format!("{excerpt}…")
        } else {
            excerpt
        });
    }
    None
}

fn markdown_headings(lines: &[&str]) -> Vec<(usize, usize, String)> {
    let mut headings = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if let Some((marker, minimum)) = fence {
            if closing_fence(line, marker, minimum) {
                fence = None;
            }
            index += 1;
            continue;
        }
        if let Some(opening) = opening_fence(line) {
            fence = Some(opening);
            index += 1;
            continue;
        }
        if let Some(title) = atx_heading_title(line) {
            headings.push((index, index + 1, title.to_owned()));
            index += 1;
            continue;
        }
        if index > 0 && is_setext_underline(line) {
            let title_line = lines[index - 1];
            if !title_line.trim().is_empty()
                && headings
                    .last()
                    .is_none_or(|(last_heading_line, _, _)| *last_heading_line != index - 1)
            {
                headings.push((index - 1, index + 1, title_line.trim().to_owned()));
            }
        }
        index += 1;
    }
    headings.sort_by_key(|(heading_line, _, _)| *heading_line);
    headings
}

fn opening_fence(line: &str) -> Option<(u8, usize)> {
    let indentation = line.len() - line.trim_start_matches(' ').len();
    if indentation > 3 {
        return None;
    }
    let content = &line[indentation..];
    let marker = *content.as_bytes().first()?;
    if marker != b'`' && marker != b'~' {
        return None;
    }
    let length = content.bytes().take_while(|byte| *byte == marker).count();
    (length >= 3).then_some((marker, length))
}

fn closing_fence(line: &str, marker: u8, minimum: usize) -> bool {
    let indentation = line.len() - line.trim_start_matches(' ').len();
    if indentation > 3 {
        return false;
    }
    let content = &line[indentation..];
    let length = content.bytes().take_while(|byte| *byte == marker).count();
    length >= minimum && content[length..].trim().is_empty()
}

fn is_setext_underline(line: &str) -> bool {
    let indentation = line.len() - line.trim_start_matches(' ').len();
    if indentation > 3 {
        return false;
    }
    let underline = line.trim();
    (underline.bytes().all(|byte| byte == b'=') || underline.bytes().all(|byte| byte == b'-'))
        && !underline.is_empty()
}

fn atx_heading_title(line: &str) -> Option<&str> {
    let indentation = line.len() - line.trim_start_matches(' ').len();
    if indentation > 3 {
        return None;
    }
    let line = &line[indentation..];
    let hashes = line.bytes().take_while(|byte| *byte == b'#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let remainder = &line[hashes..];
    if remainder
        .as_bytes()
        .first()
        .is_some_and(|byte| !byte.is_ascii_whitespace())
    {
        return None;
    }
    let title = remainder.trim();
    let closing_hashes = title.bytes().rev().take_while(|byte| *byte == b'#').count();
    if closing_hashes > 0 {
        let closing_start = title.len() - closing_hashes;
        if closing_start == 0 || title.as_bytes()[closing_start - 1].is_ascii_whitespace() {
            return Some(title[..closing_start].trim_end());
        }
    }
    Some(title)
}

fn open_state_counts(issues: &[&Issue]) -> Vec<FocusStateCount> {
    let mut counts = BTreeMap::<&str, usize>::new();
    for issue in issues.iter().copied().filter(|issue| {
        !matches!(
            issue.state_type,
            WorkflowStateType::Completed | WorkflowStateType::Canceled
        )
    }) {
        *counts.entry(&issue.state_name).or_default() += 1;
    }
    counts
        .into_iter()
        .map(|(state, count)| FocusStateCount {
            state: state.to_owned(),
            count,
        })
        .collect()
}

fn started_issues(issues: &[&Issue]) -> Vec<FocusIssue> {
    let mut rows = issues
        .iter()
        .copied()
        .filter(|issue| issue.state_type == WorkflowStateType::Started)
        .map(|issue| focus_issue_with_state(issue, issue.state_name.clone()))
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| {
        left.identifier
            .cmp(&right.identifier)
            .then_with(|| left.id.cmp(&right.id))
    });
    rows
}

fn leaf_progress(issues: &[&Issue], leaf_ids: &BTreeSet<IssueId>) -> FocusProgress {
    let leaves = issues
        .iter()
        .copied()
        .filter(|issue| leaf_ids.contains(&issue.id))
        .collect::<Vec<_>>();
    let done = leaves
        .iter()
        .filter(|issue| issue.state_type == WorkflowStateType::Completed)
        .count();
    let total = leaves.len();
    FocusProgress {
        done,
        total,
        completed_percent: (total != 0).then(|| (done as f64 / total as f64) * 100.0),
    }
}

fn focus_blocker_layers(
    snapshot: &WorkspaceSnapshot,
    focus_roots: &[&Issue],
) -> Result<Vec<Vec<FocusBlocker>>, Error> {
    focus_blocker_layers_within(snapshot, focus_roots, Budget::unbounded())
}

/// [`focus_blocker_layers`] that stops with [`Error::ReadTimeout`] once `budget` has expired.
fn focus_blocker_layers_within(
    snapshot: &WorkspaceSnapshot,
    focus_roots: &[&Issue],
    budget: Budget<'_>,
) -> Result<Vec<Vec<FocusBlocker>>, Error> {
    let layers = dependency_layers_within(snapshot, focus_roots, budget)?;
    let issues: HashMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    let mut roots_by_blocker = BTreeMap::<IssueId, BTreeSet<String>>::new();
    for root in focus_roots {
        let mut pending = root.blocked_by.clone();
        let mut visited = BTreeSet::new();
        while let Some(id) = pending.pop() {
            budget.check()?;
            if !visited.insert(id.clone()) {
                continue;
            }
            // An unavailable prerequisite has no row (FR-046).
            let Some(blocker) = issues.get(&id).copied() else {
                continue;
            };
            roots_by_blocker
                .entry(id)
                .or_default()
                .insert(root.identifier.clone());
            pending.extend(blocker.blocked_by.iter().cloned());
        }
    }
    layers
        .into_iter()
        .map(|layer| {
            layer
                .into_iter()
                // A prerequisite without a record has no row; its layer stays, so its
                // dependents keep their depth (FR-046).
                .filter_map(|id| issues.get(&id).copied().map(|issue| (id, issue)))
                .map(|(id, issue)| {
                    budget.check()?;
                    let classification = match issue.state_type {
                        WorkflowStateType::Completed => FocusIssueClassification::Completed,
                        WorkflowStateType::Canceled => FocusIssueClassification::Canceled,
                        WorkflowStateType::Triage
                        | WorkflowStateType::Backlog
                        | WorkflowStateType::Unstarted
                        | WorkflowStateType::Started
                        | WorkflowStateType::Duplicate => FocusIssueClassification::Open,
                    };
                    Ok(FocusBlocker {
                        identifier: issue.identifier.clone(),
                        title: issue.title.clone(),
                        state: issue.state_name.clone(),
                        classification,
                        focus_root_ids: roots_by_blocker
                            .get(&id)
                            .into_iter()
                            .flat_map(|roots| roots.iter().cloned())
                            .collect(),
                    })
                })
                .collect::<Result<Vec<_>, Error>>()
        })
        .collect()
}

fn summarize_issues(
    ids: &BTreeSet<IssueId>,
    issues: &BTreeMap<IssueId, &Issue>,
) -> Result<Vec<FocusIssue>, Error> {
    let mut summaries = ids
        .iter()
        .map(|id| {
            issues
                .get(id)
                .copied()
                .map(focus_issue)
                .ok_or_else(|| Error::MissingDependency {
                    issue: id.0.clone(),
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    summaries.sort_by(|left, right| {
        left.identifier
            .cmp(&right.identifier)
            .then_with(|| left.id.cmp(&right.id))
    });
    Ok(summaries)
}

fn focus_issue(issue: &Issue) -> FocusIssue {
    focus_issue_with_state(issue, issue.state.clone())
}

fn dependency_layers(
    snapshot: &WorkspaceSnapshot,
    project_issues: &[&Issue],
) -> Result<Vec<Vec<String>>, Error> {
    let layers = dependency_layer_ids(snapshot, project_issues)?;
    let issues: HashMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    Ok(layers
        .into_iter()
        .map(|layer| {
            layer
                .into_iter()
                .map(|id| match issues.get(&id) {
                    Some(issue) => issue.identifier.clone(),
                    None => unavailable_label(&id.0),
                })
                .collect()
        })
        .collect())
}

fn dependency_layer_ids(
    snapshot: &WorkspaceSnapshot,
    project_issues: &[&Issue],
) -> Result<Vec<Vec<IssueId>>, Error> {
    dependency_layers_within(snapshot, project_issues, Budget::unbounded())
}

/// [`dependency_layer_ids`] that stops with [`Error::ReadTimeout`] once `budget` has expired.
fn dependency_layers_within(
    snapshot: &WorkspaceSnapshot,
    project_issues: &[&Issue],
    budget: Budget<'_>,
) -> Result<Vec<Vec<IssueId>>, Error> {
    let issues: HashMap<_, _> = snapshot
        .issues
        .iter()
        .map(|issue| (&issue.id, issue))
        .collect();
    let mut closure = BTreeSet::new();
    let mut pending = project_issues
        .iter()
        .map(|issue| issue.id.clone())
        .collect::<Vec<_>>();
    while let Some(id) = pending.pop() {
        budget.check()?;
        if !closure.insert(id.clone()) {
            continue;
        }
        // A prerequisite without a record stays in the closure with no prerequisites
        // of its own, so its dependents never fall into layer zero (FR-046).
        if let Some(issue) = issues.get(&id) {
            pending.extend(issue.blocked_by.iter().cloned());
        }
    }
    let mut indegree: BTreeMap<IssueId, usize> =
        closure.iter().cloned().map(|id| (id, 0)).collect();
    let mut dependents: BTreeMap<IssueId, Vec<IssueId>> = BTreeMap::new();
    for issue_id in &closure {
        budget.check()?;
        let Some(issue) = issues.get(issue_id) else {
            continue;
        };
        for blocker in &issue.blocked_by {
            if closure.contains(blocker) {
                *indegree.entry(issue_id.clone()).or_default() += 1;
                dependents
                    .entry(blocker.clone())
                    .or_default()
                    .push(issue_id.clone());
            }
        }
    }
    let mut ready = indegree
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>();
    let mut layers = Vec::new();
    let mut emitted = 0usize;
    while !ready.is_empty() {
        let current = std::mem::take(&mut ready);
        let mut ordered_layer = Vec::with_capacity(current.len());
        for id in &current {
            budget.check()?;
            ordered_layer.push(id.clone());
            emitted += 1;
            if let Some(children) = dependents.get(id) {
                for child in children {
                    if let Some(count) = indegree.get_mut(child) {
                        *count -= 1;
                        if *count == 0 {
                            ready.insert(child.clone());
                        }
                    }
                }
            }
        }
        ordered_layer.sort_by(|left, right| {
            let left_identifier = issues.get(left).map(|issue| issue.identifier.as_str());
            let right_identifier = issues.get(right).map(|issue| issue.identifier.as_str());
            left_identifier
                .cmp(&right_identifier)
                .then_with(|| left.cmp(right))
        });
        layers.push(ordered_layer);
    }
    if emitted != closure.len() {
        let cycle = indegree
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(id, _)| id.0.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(Error::DependencyCycle { issues: cycle });
    }
    Ok(layers)
}

fn search_snapshot(snapshot: &WorkspaceSnapshot, query: &str) -> Vec<SearchResult> {
    let needle = query.to_lowercase();
    let mut results = snapshot
        .projects
        .iter()
        .filter(|project| {
            [
                Some(project.id.0.as_str()),
                project.identifier.as_deref(),
                Some(project.name.as_str()),
                Some(project.description.as_str()),
            ]
            .into_iter()
            .flatten()
            .any(|field| field.to_lowercase().contains(&needle))
        })
        .map(|project| SearchResult {
            kind: model::SearchKind::Project,
            identifier: project
                .identifier
                .clone()
                .unwrap_or_else(|| project.id.0.clone()),
            name: project.name.clone(),
        })
        .chain(
            snapshot
                .issues
                .iter()
                .filter(|issue| {
                    [
                        issue.id.0.as_str(),
                        issue.identifier.as_str(),
                        issue.title.as_str(),
                        issue.description.as_deref().unwrap_or_default(),
                    ]
                    .into_iter()
                    .any(|field| field.to_lowercase().contains(&needle))
                })
                .map(|issue| SearchResult {
                    kind: model::SearchKind::Issue,
                    identifier: issue.identifier.clone(),
                    name: issue.title.clone(),
                }),
        )
        .collect::<Vec<_>>();
    results.sort_by(|left, right| {
        left.kind
            .cmp(&right.kind)
            .then_with(|| left.identifier.cmp(&right.identifier))
    });
    results
}

/// Computes the ordered queue from exactly the supplied complete snapshot.
pub fn ready_from_snapshot(
    snapshot: &WorkspaceSnapshot,
    team: &str,
) -> Result<Vec<ReadyItem>, Error> {
    ready_queue(snapshot, team)
}

#[cfg(test)]
mod plan_chunk_tests {
    use super::acceptance_criteria_excerpt;

    /// Trace: FR-014-AC-5
    #[test]
    fn acceptance_excerpt_uses_markdown_heading_boundaries() {
        let description = "````md\n# Acceptance Criteria\ncode sample\n````\nOther heading\n===\nwrong section\n## acceptance criteria ###\nfirst body\n### Next\nignored";
        assert_eq!(
            acceptance_criteria_excerpt(Some(description)).as_deref(),
            Some("first body")
        );
        assert_eq!(
            acceptance_criteria_excerpt(Some("# Acceptance Criteria\n  \n## Next")),
            None
        );
        assert_eq!(
            acceptance_criteria_excerpt(Some("## Acceptance Criteria-ish\nbody")),
            None
        );
    }
}
