// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Linear GraphQL transport for selected reads and project status/priority writes.

use std::{
    collections::{BTreeMap, BTreeSet, HashMap, HashSet},
    ffi::OsString,
    fmt::Write as _,
    process::Command as ProcessCommand,
};

use ix_cli_kit::secrets::{AppScope, CredentialBackend, SecretKey, SecretStore, SecretValue};
use ix_trace_rs::implements;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use sha2::{Digest, Sha256};

use crate::{
    Clock, Deadline, DriftConfig, DriftEvidence, DriftTicket, Error, HistoricalProject, Initiative,
    Issue, IssueId, IssueTransition, Milestone, Project, ProjectId, ProjectMutationSource,
    ProjectPriority, ProjectRunStatus, ProjectStatusCategory, PullRequestFact, PullRequestStatus,
    SystemClock, TeamKey, WorkflowStateType, WorkspaceSnapshot, WorkspaceSource, issue_is_open,
    request_runs::{BudgetScope, ObservationBudget, RequestLabel},
};

// Keep the project query below Linear's complexity limit while retaining nested page coverage.
const PROJECT_PAGE_SIZE: i32 = 20;
// Keep both relation directions small in the issue query; overflow is read separately.
const ISSUE_PAGE_SIZE: i32 = 50;
const PROJECT_NESTED_PAGE_SIZE: i32 = 50;
const INITIATIVE_PAGE_SIZE: i32 = 50;
const RELATION_PAGE_SIZE: i32 = 50;
const INITIAL_RELATION_PAGE_SIZE: i32 = 10;
const PAGE_LIMIT: usize = 1_000;
/// Attachments per follow-up page of one issue (Linear allows at most 250).
const ATTACHMENT_PAGE_SIZE: i32 = 250;
/// Follow-up attachment pages read per issue; an issue with more stays incomplete.
const ATTACHMENT_PAGE_LIMIT: usize = 4;
pub(crate) const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
// Full catalog partitions exclude snapshots produced by the old null lower-bound query.
const CACHE_MODEL_VERSION: &str = "v17";
const ENDPOINT: &str = "https://api.linear.app/graphql";

/// Canonical incremental workspace lower bound for one prior cached snapshot.
pub fn workspace_updated_at_lower_bound(fetched_at: i64) -> Option<String> {
    chrono::DateTime::from_timestamp(fetched_at.saturating_sub(crate::source::LINEAR_OVERLAP), 0)
        .map(|time| time.to_rfc3339())
}

const PROJECT_QUERY: &str = r#"
query WorkspaceProjects($first: Int!, $nestedFirst: Int!, $after: String, $filter: ProjectFilter, $includeArchived: Boolean!) {
  projects(first: $first, after: $after, includeArchived: $includeArchived, filter: $filter) {
    nodes {
      id name description content priority sortOrder targetDate updatedAt archivedAt trashed
      status { name type }
      initiatives(first: 10) { nodes { id name } pageInfo { hasNextPage } }
      teams(first: $nestedFirst) { nodes { key } pageInfo { hasNextPage } }
      projectMilestones(first: $nestedFirst) {
        nodes { id name description sortOrder targetDate }
        pageInfo { hasNextPage }
      }
    }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const INITIATIVES_QUERY: &str = r#"
query WorkspaceInitiatives($first: Int!, $after: String) {
  initiatives(first: $first, after: $after) {
    nodes { id name }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const ISSUE_QUERY: &str = r#"
query WorkspaceIssues($first: Int!, $relationFirst: Int!, $after: String, $filter: IssueFilter, $includeArchived: Boolean!) {
  issues(first: $first, after: $after, includeArchived: $includeArchived, filter: $filter) {
    nodes {
      id identifier title description priority sortOrder createdAt updatedAt archivedAt trashed startedAt completedAt
      state { name type }
      team { key }
      assignee { id name }
      project { id }
      projectMilestone { id name sortOrder targetDate project { id } }
      parent { id }
      relations(first: $relationFirst) {
        nodes { type issue { id } relatedIssue { id } }
        pageInfo { hasNextPage endCursor }
      }
      inverseRelations(first: $relationFirst) {
        nodes { type issue { id } relatedIssue { id } }
        pageInfo { hasNextPage endCursor }
      }
      labels(first: 50) {
        nodes { name }
        pageInfo { hasNextPage endCursor }
      }
      attachments(first: 50) {
        nodes { url sourceType metadata }
        pageInfo { hasNextPage endCursor }
      }
    }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const ISSUE_ATTACHMENTS_QUERY: &str = r#"
query IssueAttachments($id: String!, $first: Int!, $after: String) {
  issue(id: $id) {
    attachments(first: $first, after: $after) {
      nodes { url sourceType metadata }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;

const OUTGOING_RELATIONS_QUERY: &str = r#"
query IssueRelations($id: String!, $first: Int!, $after: String) {
  issue(id: $id) {
    relations(first: $first, after: $after) {
      nodes { type issue { id } relatedIssue { id } }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;

const INCOMING_RELATIONS_QUERY: &str = r#"
query IssueInverseRelations($id: String!, $first: Int!, $after: String) {
  issue(id: $id) {
    relations: inverseRelations(first: $first, after: $after) {
      nodes { type issue { id } relatedIssue { id } }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;

const ISSUE_HISTORY_QUERY: &str = r#"
query IssueHistory($id: String!, $first: Int!, $after: String) {
  issue(id: $id) {
    id
    history(first: $first, after: $after) {
      nodes {
        id createdAt fromState { name type } toState { name type }
        relationChanges { identifier type }
      }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;

const MARKER_COMMENTS_QUERY: &str = r#"
query MarkerComments($first: Int!, $after: String, $prefix: String!, $needle: String!) {
  comments(
    first: $first
    after: $after
    filter: { and: [{ body: { startsWith: $prefix } }, { body: { contains: $needle } }] }
  ) {
    nodes { id createdAt body }
    pageInfo { hasNextPage endCursor }
  }
}"#;

/// The marker comment query, with a creation-time lower bound when `since` is set.
fn marker_comments_query(since: bool) -> String {
    if since {
        MARKER_COMMENTS_QUERY
            .replace(
                "$needle: String!)",
                "$needle: String!, $since: DateTimeOrDuration!)",
            )
            .replace(
                "{ body: { contains: $needle } }]",
                "{ body: { contains: $needle } }, {createdAt: {gte: $since}}]",
            )
    } else {
        MARKER_COMMENTS_QUERY.to_owned()
    }
}

const ISSUE_UPDATES_QUERY: &str = r#"
query IssueUpdates($first: Int!, $after: String, $since: DateTimeOrDuration!) {
  issues(first: $first, after: $after, filter: { updatedAt: { gte: $since } }) {
    nodes { id updatedAt }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const LABELED_ISSUES_QUERY: &str = r#"
query LabeledIssues($first: Int!, $after: String, $label: String!) {
  issues(
    first: $first
    after: $after
    filter: { labels: { name: { eq: $label } }, state: { type: { nin: ["completed", "canceled"] } } }
  ) {
    nodes { identifier createdAt }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const OPEN_DECISIONS_QUERY: &str = r#"
query OpenDecisionIssues($first: Int!, $after: String, $label: String!) {
  issues(first: $first, after: $after, filter: {
    labels: { name: { eq: $label } },
    state: { type: { nin: ["completed", "canceled"] } }
  }) {
    nodes { identifier assignee { id } }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const TICKET_IDENTITY_QUERY: &str = r#"
query TicketIdentity($identifier: String!) {
  issues(first: 2, filter: { identifier: { eq: $identifier } }) {
    nodes { id createdAt state { type } }
    pageInfo { hasNextPage }
  }
}"#;

const HISTORY_PAGE_SIZE: i32 = 100;
// Linear's 10,000-point request cap counts nested objects and multiplies each
// history selection by its page size. Keep at most 800 history nodes per send.
const FACTORY_HISTORY_BATCH_SIZE: usize = 8;

const PROJECT_STATUSES_QUERY: &str = r#"
query ProjectStatuses($first: Int!, $after: String) {
  projectStatuses(first: $first, after: $after) {
    nodes { id name type team { id } }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const PROJECT_STATUS_SCOPE_QUERY: &str = r#"
query ProjectStatusScope($id: String!) {
  project(id: $id) { id updatedAt status { name type team { id } } }
}"#;

const PROJECT_UPDATE_MUTATION: &str = r#"
mutation ProjectUpdate($id: String!, $input: ProjectUpdateInput!) {
  projectUpdate(id: $id, input: $input) {
    success
    project { id }
  }
}"#;

struct LinearReply {
    quota: crate::quota::QuotaGate,
    reservation: crate::quota::Reservation,
    response: reqwest::blocking::Response,
    deadline_bound: Option<std::time::Duration>,
}

/// Linear GraphQL client for structured project/issue reads and scoped project updates.
#[derive(Clone)]
pub struct LinearGraphQlSource {
    client: Client,
    api_key: SecretValue,
    endpoint: String,
    cache_namespace: String,
    quota_path: std::path::PathBuf,
    request_caller: Option<crate::quota::RequestCaller>,
    metrics: std::sync::Arc<TransportMetrics>,
    retro_eval_budget: Option<std::sync::Arc<LinearRequestBudget>>,
    observation_budget: Option<std::sync::Arc<ObservationBudget>>,
    acting: bool,
    fake_provider: bool,
}

#[derive(Default)]
struct TransportMetrics {
    requests: std::sync::atomic::AtomicU64,
    complexity: std::sync::atomic::AtomicU64,
    reported_complexity: std::sync::atomic::AtomicU64,
    reported_requests: std::sync::atomic::AtomicU64,
}

static EVAL_REQUESTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static RETRO_EVAL_BUDGET_CLOCK: crate::SystemClock = crate::SystemClock;
/// Maximum Linear GraphQL sends allowed in one `retro eval` invocation.
pub(crate) const RETRO_EVAL_LINEAR_REQUEST_LIMIT: u64 = 200;

thread_local! {
    static ACTIVE_RETRO_EVAL_BUDGET: std::cell::RefCell<Option<std::sync::Arc<LinearRequestBudget>>> = const { std::cell::RefCell::new(None) };
}

/// Scoped propagation of the current retro-evaluation request budget to new Linear sources.
///
/// `LinearGraphQlSource::from_env` attaches the active budget automatically. The scope is local to
/// the invoking thread; sources created there retain the shared budget in their clones.
pub(crate) struct LinearRequestScope {
    previous: Option<std::sync::Arc<LinearRequestBudget>>,
    _not_send: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl LinearRequestScope {
    /// Installs the invocation-wide budget until this guard is dropped.
    #[implements("FR-047-AC-9")]
    pub(crate) fn enter(budget: std::sync::Arc<LinearRequestBudget>) -> Self {
        let previous = ACTIVE_RETRO_EVAL_BUDGET.with(|active| active.replace(Some(budget)));
        Self {
            previous,
            _not_send: std::marker::PhantomData,
        }
    }

    fn current() -> Option<std::sync::Arc<LinearRequestBudget>> {
        ACTIVE_RETRO_EVAL_BUDGET.with(|active| active.borrow().clone())
    }
}

impl Drop for LinearRequestScope {
    fn drop(&mut self) {
        let previous = self.previous.take();
        ACTIVE_RETRO_EVAL_BUDGET.with(|active| {
            active.replace(previous);
        });
    }
}

/// One invocation-wide limit shared by every Linear source clone used by retro evaluation.
///
/// The deadline is copied from the operation's existing [`Deadline`] at setup so adapter-created
/// source instances can enforce the same wall-clock bound without carrying a borrowed lifetime.
pub(crate) struct LinearRequestBudget {
    limit: u64,
    used: std::sync::atomic::AtomicU64,
    deadline_at: std::time::Instant,
    deadline_limit: std::time::Duration,
    deadline: Deadline<'static>,
}

impl LinearRequestBudget {
    /// Starts an invocation budget using the remaining time on its shared operation deadline.
    #[implements("FR-047-AC-9")]
    pub(crate) fn within(
        deadline: &Deadline<'_>,
        request_limit: u64,
    ) -> Result<std::sync::Arc<Self>, Error> {
        let remaining = deadline.remaining()?;
        let deadline_at =
            std::time::Instant::now()
                .checked_add(remaining)
                .ok_or(Error::ReadTimeout {
                    deadline: deadline.limit(),
                })?;
        Ok(std::sync::Arc::new(Self {
            limit: request_limit,
            used: std::sync::atomic::AtomicU64::new(0),
            deadline_at,
            deadline_limit: deadline.limit(),
            deadline: Deadline::start(&RETRO_EVAL_BUDGET_CLOCK, remaining),
        }))
    }

    /// Starts a budget with an explicit expiry instant for deterministic internal tests.
    #[cfg(test)]
    fn with_deadline_at(
        request_limit: u64,
        deadline_at: std::time::Instant,
        deadline_limit: std::time::Duration,
    ) -> Self {
        let remaining = deadline_at
            .checked_duration_since(std::time::Instant::now())
            .unwrap_or(std::time::Duration::ZERO);
        Self {
            limit: request_limit,
            used: std::sync::atomic::AtomicU64::new(0),
            deadline_at,
            deadline_limit,
            deadline: Deadline::start(&RETRO_EVAL_BUDGET_CLOCK, remaining),
        }
    }

    #[implements("FR-047-AC-9")]
    fn admit_request(&self) -> Result<(), Error> {
        self.remaining()?;
        let admitted = self.used.try_update(
            std::sync::atomic::Ordering::Relaxed,
            std::sync::atomic::Ordering::Relaxed,
            |used| (used < self.limit).then_some(used.saturating_add(1)),
        );
        admitted.map_err(|_| Error::RetroEvaluationRequestBudgetExceeded { limit: self.limit })?;
        Ok(())
    }

    fn remaining(&self) -> Result<std::time::Duration, Error> {
        self.deadline_at
            .checked_duration_since(std::time::Instant::now())
            .filter(|remaining| !remaining.is_zero())
            .ok_or(Error::ReadTimeout {
                deadline: self.deadline_limit,
            })
    }

    /// Remaining Linear requests in this invocation-wide cap.
    #[implements("FR-047-AC-9")]
    pub(crate) fn remaining_requests(&self) -> u64 {
        self.limit
            .saturating_sub(self.used.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// Human-readable deadline reason for an unavailable partial evaluator result.
    #[implements("FR-047-AC-9")]
    pub(crate) fn deadline_reason(&self) -> Option<String> {
        self.remaining().err().map(|_| {
            format!(
                "retro evaluation exceeded its {:?} wall-clock deadline",
                self.deadline_limit
            )
        })
    }

    /// Human-readable request-cap reason for an unavailable partial evaluator result.
    #[implements("FR-047-AC-9")]
    pub(crate) fn request_budget_reason(&self) -> Option<String> {
        (self.remaining_requests() == 0).then(|| {
            format!(
                "retro evaluation exhausted its Linear request budget of {}",
                self.limit
            )
        })
    }
}

/// Number of Linear GraphQL requests attempted by this process.
#[implements("FR-047-AC-9")]
pub(crate) fn request_count() -> u64 {
    EVAL_REQUESTS.load(std::sync::atomic::Ordering::Relaxed)
}

impl LinearGraphQlSource {
    pub(crate) fn metrics_start(&self) -> (u64, u64, u64, u64, std::time::Instant) {
        use std::sync::atomic::Ordering;
        (
            self.metrics.requests.load(Ordering::Relaxed),
            self.metrics.complexity.load(Ordering::Relaxed),
            self.metrics.reported_complexity.load(Ordering::Relaxed),
            self.metrics.reported_requests.load(Ordering::Relaxed),
            std::time::Instant::now(),
        )
    }

    pub(crate) fn record_metrics(
        &self,
        start: (u64, u64, u64, u64, std::time::Instant),
        mode: &str,
        success: bool,
    ) -> Result<(), Error> {
        self.record_metrics_within(start, mode, success, None)
    }

    fn record_metrics_within(
        &self,
        start: (u64, u64, u64, u64, std::time::Instant),
        mode: &str,
        success: bool,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<(), Error> {
        use std::sync::atomic::Ordering;
        crate::cache_status::record_refresh_within(
            &self.quota_path,
            &crate::cache_status::RefreshCounters {
                mode: mode.to_owned(),
                success,
                requests_attempted: self
                    .metrics
                    .requests
                    .load(Ordering::Relaxed)
                    .saturating_sub(start.0),
                complexity: self
                    .metrics
                    .complexity
                    .load(Ordering::Relaxed)
                    .saturating_sub(start.1),
                returned_complexity: (self.metrics.reported_requests.load(Ordering::Relaxed)
                    > start.3)
                    .then(|| {
                        self.metrics
                            .reported_complexity
                            .load(Ordering::Relaxed)
                            .saturating_sub(start.2)
                    }),
                estimated_complexity: self
                    .metrics
                    .complexity
                    .load(Ordering::Relaxed)
                    .saturating_sub(start.1)
                    .saturating_sub(
                        self.metrics
                            .reported_complexity
                            .load(Ordering::Relaxed)
                            .saturating_sub(start.2),
                    ),
                duration_millis: u64::try_from(start.4.elapsed().as_millis()).unwrap_or(u64::MAX),
            },
            deadline,
        )
    }
    pub(crate) fn cache_path(&self) -> &std::path::Path {
        &self.quota_path
    }
    /// Creates a source using the supplied Linear API key.
    pub fn new(api_key: impl Into<String>) -> Result<Self, Error> {
        Self::with_endpoint(api_key, ENDPOINT)
    }

    pub(crate) fn with_endpoint(
        api_key: impl Into<String>,
        endpoint: impl Into<String>,
    ) -> Result<Self, Error> {
        Self::with_secret(SecretValue::new(api_key), endpoint.into())
    }

    fn with_secret(api_key: SecretValue, endpoint: String) -> Result<Self, Error> {
        Self::with_secret_and_cache(api_key, endpoint, None)
    }

    fn with_secret_and_cache(
        api_key: SecretValue,
        endpoint: String,
        cache: Option<&std::path::Path>,
    ) -> Result<Self, Error> {
        if api_key.expose_secret().trim().is_empty() {
            return Err(Error::MissingApiKey);
        }
        let cache_namespace = format!(
            "linear:{CACHE_MODEL_VERSION}:detail:sha256:{:x}",
            Sha256::digest(format!("{endpoint}:{}", api_key.expose_secret()).as_bytes())
        );
        let quota_path = if let Some(cache) = cache {
            cache.to_owned()
        } else if endpoint == ENDPOINT {
            crate::default_cache_path()?
        } else {
            std::env::temp_dir().join(format!(
                "ix-board-fixture-{:x}.sqlite3",
                Sha256::digest(endpoint.as_bytes())
            ))
        };
        Ok(Self {
            client: Self::client_builder().build()?,
            api_key,
            endpoint,
            cache_namespace,
            quota_path,
            request_caller: None,
            metrics: std::sync::Arc::default(),
            retro_eval_budget: LinearRequestScope::current(),
            observation_budget: BudgetScope::current(),
            acting: false,
            fake_provider: false,
        })
    }

    fn client_builder() -> reqwest::blocking::ClientBuilder {
        Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
    }

    #[implements("FR-057-AC-38")]
    fn fake_provider(cache: Option<&std::path::Path>) -> Result<Option<Self>, Error> {
        let Some(address) = std::env::var_os("IX_BOARD_EVAL_FAKE_PROVIDERS") else {
            return Ok(None);
        };
        crate::fixture_network::verify().map_err(|_| Error::InvalidConfiguration)?;
        let address =
            crate::fixture_network::address(address.to_str().ok_or(Error::InvalidConfiguration)?)
                .map_err(|_| Error::InvalidConfiguration)?;
        let private_cache = crate::default_cache_path()?;
        let mut source = Self::with_secret_and_cache(
            SecretValue::new("fake-linear-key"),
            format!("http://{address}/linear/graphql"),
            Some(cache.unwrap_or(&private_cache)),
        )?;
        source.client = Self::client_builder().no_proxy().build()?;
        source.fake_provider = true;
        Ok(Some(source))
    }

    /// A client for an action the run decided on: its reads are the action's checks and proofs,
    /// not observation, and the run's observation limit does not hold them back.
    #[implements("FR-076-AC-30")]
    pub(crate) fn for_action(mut self) -> Self {
        self.acting = true;
        self
    }

    /// The observation limit this client's requests count against, if its run has one.
    pub(crate) fn observation_budget(&self) -> Option<std::sync::Arc<ObservationBudget>> {
        if self.acting {
            return None;
        }
        BudgetScope::current().or_else(|| self.observation_budget.clone())
    }

    #[implements("FR-066-AC-13")]
    pub(crate) fn with_request_caller(mut self, caller: crate::quota::RequestCaller) -> Self {
        self.request_caller = Some(caller);
        self
    }

    /// Resolves LINEAR_API_KEY, the saved OS credential, then the configured Linear CLI.
    pub fn from_env() -> Result<Self, Error> {
        if let Some(source) = Self::fake_provider(None)? {
            return Ok(source);
        }
        Self::from_credential_store(
            &SecretStore::system(),
            std::env::var_os("LINEAR_API_KEY"),
            linear_cli_token,
            ENDPOINT,
        )
    }

    /// Resolve the usual credential while using only the caller's explicit cache path.
    pub fn from_env_in_cache(cache: &std::path::Path) -> Result<Self, Error> {
        if let Some(source) = Self::fake_provider(Some(cache))? {
            return Ok(source);
        }
        let (value, _) = resolve_credentials(
            &SecretStore::system(),
            std::env::var_os("LINEAR_API_KEY"),
            linear_cli_token,
        )?
        .ok_or(Error::MissingApiKey)?;
        Self::with_secret_and_cache(value, ENDPOINT.to_owned(), Some(cache))
    }

    /// Sends a minimal authenticated request and returns only the HTTP status.
    ///
    /// # Errors
    /// Returns a transport error without including the credential or response body.
    #[implements("FR-050-AC-2")]
    pub fn auth_status(&self) -> Result<u16, Error> {
        let reply = self.send_graphql(None, "query HostCheck { viewer { id } }", ())?;
        let status = reply.response.status().as_u16();
        reply
            .quota
            .observe(reply.reservation, status, reply.response.headers(), None)?;
        Ok(status)
    }

    /// Builds a source with a controlled credential provider and HTTP endpoint.
    ///
    /// `environment_override` is a snapshot of `LINEAR_API_KEY`; `None` means
    /// no override and never reads the process environment. Resolution uses
    /// ix-cli-kit's environment-then-store precedence for the `ix-board` /
    /// `linear-api-key` identity. `cli_fallback` runs only when both are absent;
    /// invalid overrides and store access failures propagate without fallback.
    ///
    /// `endpoint` is the GraphQL URL, normally `https://api.linear.app/graphql`.
    /// Supplying these dependencies lets library consumers use the same startup
    /// path with their credential provider and an isolated HTTP service.
    pub fn from_credential_store<B: CredentialBackend>(
        store: &SecretStore<B>,
        environment_override: Option<OsString>,
        cli_fallback: impl FnOnce() -> Option<String>,
        endpoint: &str,
    ) -> Result<Self, Error> {
        let (value, _) = resolve_credentials(store, environment_override, cli_fallback)?
            .ok_or(Error::MissingApiKey)?;
        Self::with_secret(value, endpoint.to_owned())
    }

    /// Reports which configured credential source is available without exposing its value.
    #[implements("FR-050-AC-2")]
    pub fn credential_source() -> Result<Option<String>, Error> {
        if Self::fake_provider(None)?.is_some() {
            return Ok(Some("fixture-only".into()));
        }
        resolve_credentials_checked(
            &SecretStore::system(),
            std::env::var_os("LINEAR_API_KEY"),
            linear_cli_token_checked,
        )
        .map(|resolved| resolved.map(|(_, source)| source.to_owned()))
    }

    /// Fetches every workspace initiative through Linear's paged initiatives connection.
    pub fn fetch_initiatives(&self) -> Result<Vec<Initiative>, Error> {
        let mut initiatives = Vec::new();
        let mut after = None;
        for page in 0..PAGE_LIMIT {
            let result: InitiativeData = self.request(
                INITIATIVES_QUERY,
                PageVariables {
                    first: INITIATIVE_PAGE_SIZE,
                    after,
                },
            )?;
            let connection = result.initiatives;
            initiatives.extend(connection.nodes);
            if !connection.page_info.has_next_page {
                return Ok(initiatives);
            }
            after = Some(
                connection
                    .page_info
                    .end_cursor
                    .ok_or(Error::MissingCursor)?,
            );
            if page + 1 == PAGE_LIMIT {
                return Err(Error::PaginationLimit { pages: PAGE_LIMIT });
            }
        }
        Err(Error::PaginationLimit { pages: PAGE_LIMIT })
    }

    /// Collects current Linear scope and issue transitions for live priority-goal drift.
    pub fn collect_drift_evidence(&self, config: &DriftConfig) -> Result<DriftEvidence, Error> {
        self.collect_drift_evidence_cached(config)
            .map(|(evidence, _)| evidence)
    }

    /// Collects drift evidence with coordinated snapshot fallback provenance.
    pub fn collect_drift_evidence_cached(
        &self,
        config: &DriftConfig,
    ) -> Result<(DriftEvidence, Option<crate::CacheFreshness>), Error> {
        let report_epoch = crate::drift::timestamp_epoch(&config.report_time)?;
        let window_start = report_epoch - config.window_hours * 3600.0;
        let priority_goal_history_start = config
            .priority_goals
            .iter()
            .map(|goal| report_epoch - goal.no_progress_hours * 3600.0)
            .min_by(f64::total_cmp);
        let mut service = crate::ReadService::open(self.clone(), &self.quota_path)?;
        let snapshot = service.workspace_snapshot()?;
        let projects_by_id: HashMap<_, _> = snapshot
            .projects
            .iter()
            .map(|project| (project.id.0.as_str(), project))
            .collect();
        let milestones_by_id: HashMap<_, _> = snapshot
            .projects
            .iter()
            .flat_map(|project| {
                project
                    .milestones
                    .iter()
                    .map(move |milestone| (milestone.id.as_str(), milestone.name.as_str()))
            })
            .collect();
        let mut evidence = DriftEvidence {
            projects: snapshot
                .projects
                .iter()
                .map(|project| HistoricalProject {
                    id: project.id.0.clone(),
                    identifier: project.identifier.clone(),
                    team_keys: project
                        .team_keys
                        .iter()
                        .map(|team| team.0.clone())
                        .collect(),
                    status: project.status.clone(),
                    priority: project.priority,
                    sort_order: project.sort_order,
                })
                .collect(),
            ..DriftEvidence::default()
        };

        let mut history_issue_ids = HashSet::new();
        let mut priority_goal_team_keys = HashSet::new();
        let mut priority_goal_assignees = HashSet::new();
        for goal in &config.priority_goals {
            let project_exists = snapshot.projects.iter().any(|project| {
                project.identifier.as_deref() == Some(goal.goal.as_str())
                    || project.name == goal.goal
                    || project
                        .milestones
                        .iter()
                        .any(|milestone| milestone.name == goal.goal)
            }) || goal
                .ticket_ids
                .iter()
                .any(|id| snapshot.issues.iter().any(|issue| issue.identifier == *id));
            if !project_exists {
                evidence.missing.push(crate::MissingEvidence {
                    source: "linear.issues".to_owned(),
                    reason: format!("configured priority goal '{}' was not found", goal.goal),
                });
            }
            for ticket_id in &goal.ticket_ids {
                if !snapshot
                    .issues
                    .iter()
                    .any(|issue| issue.identifier.eq_ignore_ascii_case(ticket_id))
                {
                    evidence.missing.push(crate::MissingEvidence {
                        source: "linear.issues".to_owned(),
                        reason: format!(
                            "configured priority goal '{}' ticket '{}' was not found",
                            goal.goal, ticket_id
                        ),
                    });
                }
            }
        }

        let issue_matches_goal = |issue: &Issue| {
            let project_identifier = issue
                .project_id
                .as_ref()
                .and_then(|id| projects_by_id.get(id.0.as_str()))
                .map(|project| {
                    project
                        .identifier
                        .clone()
                        .unwrap_or_else(|| project.name.clone())
                });
            let milestone_identifier = issue
                .project_milestone_id
                .as_deref()
                .and_then(|id| milestones_by_id.get(id))
                .map(|name| (*name).to_owned());
            config.priority_goals.iter().any(|goal| {
                project_identifier.as_deref() == Some(goal.goal.as_str())
                    || milestone_identifier.as_deref() == Some(goal.goal.as_str())
                    || goal
                        .ticket_ids
                        .iter()
                        .any(|id| id.eq_ignore_ascii_case(&issue.identifier))
            })
        };
        let issues_by_id: HashMap<_, _> = snapshot
            .issues
            .iter()
            .map(|issue| (issue.id.0.as_str(), issue))
            .collect();
        let mut pending_blockers = Vec::new();
        for issue in snapshot
            .issues
            .iter()
            .filter(|issue| issue_matches_goal(issue))
        {
            priority_goal_team_keys.insert(issue.team_key.0.clone());
            if issue.state_type == WorkflowStateType::Started
                && let Some(assignee) = issue
                    .assignee_id
                    .as_deref()
                    .filter(|assignee| !assignee.trim().is_empty())
            {
                priority_goal_assignees.insert(assignee.to_owned());
            }
            if issue_is_open(issue) {
                pending_blockers.extend(issue.blocked_by.iter().map(|id| id.0.clone()));
            }
        }
        let mut visited_blockers = HashSet::new();
        while let Some(blocker_id) = pending_blockers.pop() {
            if !visited_blockers.insert(blocker_id.clone()) {
                continue;
            }
            history_issue_ids.insert(blocker_id.clone());
            if let Some(blocker) = issues_by_id.get(blocker_id.as_str()) {
                if blocker.state_type == WorkflowStateType::Started
                    && let Some(assignee) = blocker
                        .assignee_id
                        .as_deref()
                        .filter(|assignee| !assignee.trim().is_empty())
                {
                    priority_goal_assignees.insert(assignee.to_owned());
                }
                if issue_is_open(blocker) {
                    pending_blockers.extend(blocker.blocked_by.iter().map(|id| id.0.clone()));
                }
            }
        }

        for issue in &snapshot.issues {
            let project = issue
                .project_id
                .as_ref()
                .and_then(|id| projects_by_id.get(id.0.as_str()));
            let project_identifier = project.map(|project| {
                project
                    .identifier
                    .clone()
                    .unwrap_or_else(|| project.name.clone())
            });
            let milestone_identifier = issue
                .project_milestone_id
                .as_deref()
                .and_then(|id| milestones_by_id.get(id))
                .map(|name| (*name).to_owned());
            let belongs_to_goal = config.priority_goals.iter().any(|goal| {
                project_identifier.as_deref() == Some(goal.goal.as_str())
                    || milestone_identifier.as_deref() == Some(goal.goal.as_str())
                    || goal
                        .ticket_ids
                        .iter()
                        .any(|id| id.eq_ignore_ascii_case(&issue.identifier))
            });
            let relevant_to_goal_capacity = priority_goal_team_keys.contains(&issue.team_key.0)
                || issue
                    .assignee_id
                    .as_ref()
                    .is_some_and(|assignee| priority_goal_assignees.contains(assignee));
            // `updatedAt` advances when an issue transitions. Query across all
            // teams from the earliest configured goal cutoff so no transition
            // in any goal's interval is filtered by the general drift window.
            // Missing timestamps stay in scope because they cannot bound history.
            if should_fetch_issue_history(
                issue.updated_at.as_deref(),
                belongs_to_goal,
                relevant_to_goal_capacity,
                window_start,
                priority_goal_history_start,
            )? {
                history_issue_ids.insert(issue.id.0.clone());
            }
            let Some(created_at) = issue.created_at.clone() else {
                evidence.missing.push(crate::MissingEvidence {
                    source: "linear.issues".to_owned(),
                    reason: format!("{} has no creation timestamp", issue.identifier),
                });
                continue;
            };
            evidence.tickets.push(DriftTicket {
                id: issue.id.0.clone(),
                identifier: issue.identifier.clone(),
                team_key: issue.team_key.0.clone(),
                assignee_id: issue.assignee_id.clone(),
                project_id: issue.project_id.as_ref().map(|id| id.0.clone()),
                project_identifier,
                milestone_identifier,
                linked_pr_urls: issue
                    .attachment_urls
                    .iter()
                    .filter(|url| url.contains("github.com/") && url.contains("/pull/"))
                    .cloned()
                    .collect(),
                state: issue.state.clone(),
                state_type: issue.state_type,
                spec_state: "unknown".to_owned(),
                priority: issue.priority,
                sort_order: issue.sort_order,
                blocked_by: issue.blocked_by.iter().map(|id| id.0.clone()).collect(),
                created_at,
                updated_at: issue.updated_at.clone(),
                state_entered_at: None,
            });
        }

        // Goal progress depends on the whole transitive blocker chain, even when
        // a blocker itself has not recently changed state.

        let mut history_ids: Vec<_> = history_issue_ids.into_iter().collect();
        history_ids.sort();
        let mut state_events: HashMap<String, Vec<(String, Option<String>, String)>> =
            HashMap::new();
        for issue_id in history_ids {
            let mut after = None;
            for page in 0..PAGE_LIMIT {
                let result: IssueHistoryData = match self.request(
                    ISSUE_HISTORY_QUERY,
                    IssueHistoryVariables {
                        id: issue_id.clone(),
                        first: HISTORY_PAGE_SIZE,
                        after: after.clone(),
                    },
                ) {
                    Ok(result) => result,
                    Err(error) => {
                        evidence.missing.push(crate::MissingEvidence {
                            source: "linear.history".to_owned(),
                            reason: format!("history request failed for issue {issue_id}: {error}"),
                        });
                        break;
                    }
                };
                let Some(issue) = result.issue else {
                    evidence.missing.push(crate::MissingEvidence {
                        source: "linear.history".to_owned(),
                        reason: format!("history was unavailable for issue {issue_id}"),
                    });
                    break;
                };
                for event in issue.history.nodes {
                    let Some(to_state) = event.to_state else {
                        continue;
                    };
                    let to_state = canonical_issue_state(to_state.name, to_state.status_type);
                    let from_state = event
                        .from_state
                        .map(|state| canonical_issue_state(state.name, state.status_type));
                    state_events.entry(issue_id.clone()).or_default().push((
                        event.created_at.clone(),
                        from_state,
                        to_state.clone(),
                    ));
                    evidence.transitions.push(IssueTransition {
                        event_id: event.id,
                        issue_id: issue_id.clone(),
                        ticket_id: snapshot
                            .issues
                            .iter()
                            .find(|ticket| ticket.id.0 == issue_id)
                            .map(|ticket| ticket.identifier.clone())
                            .unwrap_or_else(|| issue_id.clone()),
                        to_state,
                        occurred_at: event.created_at,
                        queue_before: None,
                    });
                }
                if !issue.history.page_info.has_next_page {
                    break;
                }
                after = issue.history.page_info.end_cursor;
                if after.is_none() {
                    evidence.missing.push(crate::MissingEvidence {
                        source: "linear.history".to_owned(),
                        reason: format!("history page cursor was missing for issue {issue_id}"),
                    });
                    break;
                }
                if page + 1 == PAGE_LIMIT {
                    evidence.missing.push(crate::MissingEvidence {
                        source: "linear.history".to_owned(),
                        reason: format!(
                            "history exceeded the {PAGE_LIMIT}-page limit for issue {issue_id}"
                        ),
                    });
                }
            }
        }

        for issue in &snapshot.issues {
            let Some(ticket) = evidence.tickets.iter_mut().find(|row| row.id == issue.id.0) else {
                continue;
            };
            let created_epoch = crate::drift::timestamp_epoch(&ticket.created_at)?;
            if created_epoch > report_epoch {
                continue;
            }
            let events = state_events.entry(issue.id.0.clone()).or_default();
            events.sort_by(|left, right| {
                let left_at = crate::drift::timestamp_epoch(&left.0).unwrap_or(f64::NEG_INFINITY);
                let right_at = crate::drift::timestamp_epoch(&right.0).unwrap_or(f64::NEG_INFINITY);
                left_at.total_cmp(&right_at)
            });
            let future_state = events
                .iter()
                .filter_map(|(at, from_state, _)| {
                    let at_epoch = crate::drift::timestamp_epoch(at).ok()?;
                    (at_epoch > report_epoch).then_some((at_epoch, at, from_state))
                })
                .min_by(|left, right| left.0.total_cmp(&right.0));
            let prior_state = events
                .iter()
                .filter_map(|(at, _, to_state)| {
                    let at_epoch = crate::drift::timestamp_epoch(at).ok()?;
                    (at_epoch <= report_epoch).then_some((at_epoch, at, to_state))
                })
                .max_by(|left, right| left.0.total_cmp(&right.0));
            if let Some((_, _, Some(state))) = future_state {
                ticket.state = state.clone();
                ticket.state_entered_at = events
                    .iter()
                    .filter_map(|(at, _, to_state)| {
                        let at_epoch = crate::drift::timestamp_epoch(at).ok()?;
                        (at_epoch <= report_epoch && to_state == state)
                            .then_some((at_epoch, at.as_str()))
                    })
                    .max_by(|left, right| left.0.total_cmp(&right.0))
                    .map(|(_, at)| at.to_owned())
                    .or_else(|| Some(ticket.created_at.clone()));
            } else if let Some((_, entered_at, state)) = prior_state {
                ticket.state = state.clone();
                ticket.state_entered_at = Some(entered_at.clone());
            } else {
                ticket.state_entered_at = Some(ticket.created_at.clone());
            }
        }
        evidence.tickets.retain(|ticket| {
            crate::drift::timestamp_epoch(&ticket.created_at)
                .is_ok_and(|created| created <= report_epoch)
        });

        evidence.missing.extend([
            crate::MissingEvidence {
                source: "github.prs".to_owned(),
                reason: "live drift reads Linear issues and state history only".to_owned(),
            },
            crate::MissingEvidence {
                source: "github.commits".to_owned(),
                reason: "live drift reads Linear issues and state history only".to_owned(),
            },
            crate::MissingEvidence {
                source: "herdr.busy".to_owned(),
                reason: "no live Herdr source is configured".to_owned(),
            },
            crate::MissingEvidence {
                source: "otel.spend".to_owned(),
                reason: "no live OTel source is configured".to_owned(),
            },
        ]);
        Ok((evidence, service.cache_freshness().cloned()))
    }

    /// Reads one issue's complete state history for the retro commands; a history that stops
    /// before its last page is an error.
    pub fn fetch_state_changes(
        &self,
        issue_id: &str,
    ) -> Result<Vec<crate::retro::sources::StateChange>, String> {
        let events = crate::retro::sources::read_all_pages(|after| {
            let data: IssueHistoryData = self
                .request(
                    ISSUE_HISTORY_QUERY,
                    IssueHistoryVariables {
                        id: issue_id.to_owned(),
                        first: HISTORY_PAGE_SIZE,
                        after: after.map(str::to_owned),
                    },
                )
                .map_err(|error| error.to_string())?;
            let history = data
                .issue
                .ok_or_else(|| format!("issue {issue_id} not found"))?
                .history;
            Ok(crate::retro::sources::Page {
                items: history.nodes,
                has_next: history.page_info.has_next_page,
                cursor: history.page_info.end_cursor,
            })
        })?;
        events
            .into_iter()
            .filter(|event| event.from_state.is_some() || event.to_state.is_some())
            .map(|event| {
                let at = crate::drift::timestamp_epoch(&event.created_at)
                    .map_err(|error| error.to_string())?;
                Ok(crate::retro::sources::StateChange {
                    at,
                    from: event.from_state.map(|state| state.status_type),
                    to: event.to_state.map(|state| state.status_type),
                })
            })
            .collect()
    }

    /// Reads native state names for exact configured-state transitions.
    #[implements("FR-047-AC-1")]
    pub fn fetch_named_state_changes(
        &self,
        issue_id: &str,
    ) -> Result<Vec<NamedStateChange>, String> {
        let events = crate::retro::sources::read_all_pages(|after| {
            let data: IssueHistoryData = self
                .request(
                    ISSUE_HISTORY_QUERY,
                    IssueHistoryVariables {
                        id: issue_id.to_owned(),
                        first: HISTORY_PAGE_SIZE,
                        after: after.map(str::to_owned),
                    },
                )
                .map_err(|error| error.to_string())?;
            let history = data
                .issue
                .ok_or_else(|| format!("issue {issue_id} not found"))?
                .history;
            Ok(crate::retro::sources::Page {
                items: history.nodes,
                has_next: history.page_info.has_next_page,
                cursor: history.page_info.end_cursor,
            })
        })?;
        events
            .into_iter()
            .filter(|event| event.from_state.is_some() || event.to_state.is_some())
            .map(|event| {
                let at = crate::drift::timestamp_epoch(&event.created_at)
                    .map_err(|error| error.to_string())?;
                Ok(NamedStateChange {
                    at,
                    from: event.from_state.map(|state| state.name),
                    to: event.to_state.map(|state| state.name),
                })
            })
            .collect()
    }

    /// Reads dated state and blocker relation transitions used by the factory event log.
    #[implements("FR-088-AC-2", "FR-088-AC-11")]
    pub fn fetch_factory_issue_history(
        &self,
        issue_id: &str,
    ) -> Result<Vec<FactoryIssueHistory>, String> {
        let events = crate::retro::sources::read_all_pages(|after| {
            let data: IssueHistoryData = self
                .request(
                    ISSUE_HISTORY_QUERY,
                    IssueHistoryVariables {
                        id: issue_id.to_owned(),
                        first: HISTORY_PAGE_SIZE,
                        after: after.map(str::to_owned),
                    },
                )
                .map_err(|error| error.to_string())?;
            let history = data
                .issue
                .ok_or_else(|| format!("issue {issue_id} not found"))?
                .history;
            Ok(crate::retro::sources::Page {
                items: history.nodes,
                has_next: history.page_info.has_next_page,
                cursor: history.page_info.end_cursor,
            })
        })?;
        events
            .into_iter()
            .map(decode_factory_history_event)
            .collect()
    }

    /// Reads complete histories in input order, sharing a GraphQL request
    /// between independent issue connections and tracking each cursor separately.
    #[implements("FR-088-AC-6", "FR-088-AC-11", "FR-031-AC-5")]
    pub(crate) fn fetch_factory_issue_histories(
        &self,
        issue_ids: &[&str],
    ) -> Result<Vec<Vec<FactoryIssueHistory>>, String> {
        let mut histories = vec![Vec::new(); issue_ids.len()];
        for (ids, histories) in issue_ids
            .chunks(FACTORY_HISTORY_BATCH_SIZE)
            .zip(histories.chunks_mut(FACTORY_HISTORY_BATCH_SIZE))
        {
            let mut pending = ids
                .iter()
                .enumerate()
                .map(|(index, _)| (index, None))
                .collect::<Vec<_>>();
            for _ in 0..PAGE_LIMIT {
                let mut pages = self.factory_history_pages(ids, &pending)?;
                let mut next = Vec::new();
                for (index, cursor) in pending {
                    let id = ids[index];
                    let history = pages
                        .remove(&format!("issue{index}"))
                        .flatten()
                        .filter(|issue| issue.id == id)
                        .ok_or_else(|| {
                            format!("Linear returned no matching history for issue {id}")
                        })?
                        .history;
                    for event in history.nodes {
                        histories[index].push(decode_factory_history_event(event)?);
                    }
                    if history.page_info.has_next_page {
                        let after = history
                            .page_info
                            .end_cursor
                            .filter(|after| !after.is_empty() && Some(after) != cursor.as_ref())
                            .ok_or_else(|| {
                                format!(
                                    "Linear returned no advancing history cursor for issue {id}"
                                )
                            })?;
                        next.push((index, Some(after)));
                    }
                }
                if !pages.is_empty() {
                    return Err("Linear returned unexpected issue history aliases".to_owned());
                }
                pending = next;
                if pending.is_empty() {
                    break;
                }
            }
            if !pending.is_empty() {
                return Err(format!(
                    "Linear issue history exceeded the {PAGE_LIMIT}-page limit"
                ));
            }
        }
        Ok(histories)
    }

    fn factory_history_pages(
        &self,
        issue_ids: &[&str],
        pending: &[(usize, Option<String>)],
    ) -> Result<BTreeMap<String, Option<RawIssueHistory>>, String> {
        let mut query = String::from("query FactoryIssueHistories(");
        let mut fields = String::new();
        let mut variables = BTreeMap::new();
        for (index, cursor) in pending {
            write!(query, "$id{index}: String!, $after{index}: String, ")
                .map_err(|error| error.to_string())?;
            write!(fields, "issue{index}: issue(id: $id{index}) {{
                id
                history(first: {HISTORY_PAGE_SIZE}, after: $after{index}) {{
                    nodes {{ id createdAt toState {{ name type }} relationChanges {{ identifier type }} }}
                    pageInfo {{ hasNextPage endCursor }}
                }}
            }} ")
                .map_err(|error| error.to_string())?;
            variables.insert(format!("id{index}"), Some(issue_ids[*index]));
            variables.insert(format!("after{index}"), cursor.as_deref());
        }
        // One admission reserves the transport's maximum single-query
        // complexity. Settlement charges Linear's reported cost for all aliases.
        self.request(&format!("{query}) {{ {fields}}}"), variables)
            .map_err(|error| error.to_string())
    }

    /// Reads native state-entry events for department residence and bounce metrics.
    /// Equal timestamps deliberately retain unknown sequence rather than inventing order.
    pub fn fetch_department_state_events(
        &self,
        issue_id: &str,
        scope: &crate::retro::department::Scope,
        observed_at: &str,
    ) -> Result<Vec<crate::retro::department::Observation>, String> {
        use crate::retro::department::{Fact, Observation, StateFact};
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Data {
            issue: Option<History>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct History {
            #[serde(rename = "createdAt")]
            created_at: Option<String>,
            state: State,
            history: Connection<Event>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields, rename_all = "camelCase")]
        struct Event {
            id: String,
            created_at: String,
            from_state: Option<State>,
            to_state: Option<State>,
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct State {
            id: String,
        }
        let query = "query IssueHistory($id: String!, $first: Int!, $after: String) { issue(id: $id) { createdAt state { id } history(first: $first, after: $after) { nodes { id createdAt fromState { id } toState { id } } pageInfo { hasNextPage endCursor } } } }";
        let mut origin: Option<(String, String)> = None;
        let events = crate::retro::sources::read_all_pages(|after| {
            let data: Data = self
                .request(
                    query,
                    IssueHistoryVariables {
                        id: issue_id.into(),
                        first: HISTORY_PAGE_SIZE,
                        after: after.map(str::to_owned),
                    },
                )
                .map_err(|e| e.to_string())?;
            let issue = data.issue.ok_or("missing issue history")?;
            let created = issue
                .created_at
                .ok_or("missing native issue creation timestamp")?;
            let metadata = (created, issue.state.id);
            if origin.as_ref().is_some_and(|old| old != &metadata) {
                return Err("native issue state changed during history pagination".into());
            }
            origin = Some(metadata);
            let history = issue.history;
            Ok(crate::retro::sources::Page {
                items: history.nodes,
                has_next: history.page_info.has_next_page,
                cursor: history.page_info.end_cursor,
            })
        })?;
        let (created, current_state) = origin.ok_or("missing native issue origin")?;
        let created_epoch = crate::drift::timestamp_epoch(&created).map_err(|e| e.to_string())?;
        let earliest = events
            .iter()
            .filter(|event| event.to_state.is_some())
            .map(|event| {
                Ok((
                    crate::drift::timestamp_epoch(&event.created_at).map_err(|e| e.to_string())?,
                    event,
                ))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let first = earliest.iter().min_by(|(a, _), (b, _)| a.total_cmp(b));
        let initial_state = match first {
            None => Some(current_state),
            Some((at, event)) if *at > created_epoch => {
                if earliest.iter().filter(|(time, _)| time == at).count() != 1 {
                    return Err("ambiguous initial native state history".into());
                }
                Some(
                    event
                        .from_state
                        .as_ref()
                        .ok_or("missing initial native state history")?
                        .id
                        .clone(),
                )
            }
            Some((at, _)) if *at == created_epoch => None,
            _ => return Err("native state event precedes issue creation".into()),
        };
        let mut observations: Vec<Observation> = events
            .into_iter()
            .filter_map(|event| {
                let state = event.to_state?;
                Some(Observation {
                    event_id: event.id.clone(),
                    entity_id: issue_id.into(),
                    event_at: Some(event.created_at),
                    observed_at: Some(observed_at.into()),
                    sequence: None,
                    scope: scope.clone(),
                    complete: true,
                    source_ref: format!("linear:history:{}", event.id),
                    attribution: None,
                    fact: Fact::State(StateFact { state: state.id }),
                })
            })
            .collect();
        if let Some(state) = initial_state {
            observations.push(Observation {
                event_id: format!("linear:issue:{issue_id}:created"),
                entity_id: issue_id.into(),
                event_at: Some(created),
                observed_at: Some(observed_at.into()),
                sequence: None,
                scope: scope.clone(),
                complete: true,
                source_ref: format!("linear:issue:{issue_id}"),
                attribution: None,
                fact: Fact::State(StateFact { state }),
            });
        }
        Ok(observations)
    }

    /// Reads the first line of every comment whose body starts with `prefix` and contains
    /// `needle`. The rest of each comment is dropped.
    pub fn fetch_marker_lines(&self, prefix: &str, needle: &str) -> Result<Vec<String>, String> {
        Ok(self
            .fetch_marker_comments(prefix, needle, None)?
            .iter()
            .map(|comment| crate::retro::metrics::first_line(&comment.body).to_owned())
            .collect())
    }

    /// Reads complete attributed marker comments, optionally bounded by native creation time.
    /// Bodies remain source data and never become metric labels or instructions.
    pub fn fetch_marker_comments(
        &self,
        prefix: &str,
        needle: &str,
        since: Option<f64>,
    ) -> Result<Vec<MarkerComment>, String> {
        let query = marker_comments_query(since.is_some());
        crate::retro::sources::read_all_pages(|after| {
            let data: CommentData = self
                .request(
                    &query,
                    MarkerVariables {
                        first: ISSUE_PAGE_SIZE,
                        after: after.map(str::to_owned),
                        prefix: prefix.to_owned(),
                        needle: needle.to_owned(),
                        since: since.map(crate::drift::format_timestamp),
                    },
                )
                .map_err(|error| error.to_string())?;
            Ok(crate::retro::sources::Page {
                items: data.comments.nodes,
                has_next: data.comments.page_info.has_next_page,
                cursor: data.comments.page_info.end_cursor,
            })
        })
    }

    /// Like `fetch_marker_comments`, with the ticket each comment is on, for
    /// readers that apply the per-ticket SR id ownership rule. `None` reads the whole history.
    #[implements("FR-033-AC-10")]
    pub(crate) fn fetch_ticket_marker_comments(
        &self,
        prefix: &str,
        needle: &str,
        since: Option<f64>,
    ) -> Result<Vec<TicketComment>, String> {
        let query = marker_comments_query(since.is_some()).replace(
            "nodes { id createdAt body }",
            "nodes { id createdAt body issue { id } }",
        );
        crate::retro::sources::read_all_pages(|after| {
            let data: TicketCommentData = self
                .request(
                    &query,
                    MarkerVariables {
                        first: ISSUE_PAGE_SIZE,
                        after: after.map(str::to_owned),
                        prefix: prefix.to_owned(),
                        needle: needle.to_owned(),
                        since: since.map(crate::drift::format_timestamp),
                    },
                )
                .map_err(|error| error.to_string())?;
            Ok(crate::retro::sources::Page {
                items: data
                    .comments
                    .nodes
                    .into_iter()
                    .map(|c| TicketComment {
                        ticket: c.issue.id,
                        comment: MarkerComment {
                            id: c.id,
                            created_at: c.created_at,
                            body: c.body,
                        },
                    })
                    .collect(),
                has_next: data.comments.page_info.has_next_page,
                cursor: data.comments.page_info.end_cursor,
            })
        })
    }

    /// Last native comment time for a configured, lane-exclusive Linear author identity.
    #[implements("FR-034-AC-28")]
    pub(crate) fn latest_author_comment(&self, author: &str) -> Result<Option<u64>, String> {
        #[derive(Serialize)]
        struct AuthorVariables<'a> {
            first: i32,
            after: Option<String>,
            author: &'a str,
        }
        let comments = crate::retro::sources::read_all_pages(|after| {
            let data: CommentData = self.request(
                "query LaneAuthorComments($first:Int!,$after:String,$author:ID!) { comments(first:$first,after:$after,filter:{user:{id:{eq:$author}}}) { nodes { id createdAt body } pageInfo { hasNextPage endCursor } } }",
                AuthorVariables { first: ISSUE_PAGE_SIZE, after: after.map(str::to_owned), author },
            ).map_err(|e| e.to_string())?;
            Ok(crate::retro::sources::Page {
                items: data.comments.nodes,
                has_next: data.comments.page_info.has_next_page,
                cursor: data.comments.page_info.end_cursor,
            })
        })?;
        let times = comments
            .iter()
            .map(|comment| {
                comment
                    .created_at
                    .as_deref()
                    .and_then(|time| chrono::DateTime::parse_from_rfc3339(time).ok())
                    .and_then(|time| u64::try_from(time.timestamp()).ok())
                    .ok_or_else(|| "native comment creation time unavailable".to_owned())
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(times.into_iter().max())
    }

    /// Reads the id and update time of every issue updated at or after `since` (Unix seconds),
    /// to prove whether a cached workspace snapshot still describes them.
    pub fn fetch_issue_updates(&self, since: f64) -> Result<Vec<(String, String)>, String> {
        let since = crate::drift::format_timestamp(since.floor());
        let nodes = crate::retro::sources::read_all_pages(|after| {
            let data: IssueUpdateData = self
                .request(
                    ISSUE_UPDATES_QUERY,
                    UpdateVariables {
                        first: ISSUE_PAGE_SIZE,
                        after: after.map(str::to_owned),
                        since: since.clone(),
                    },
                )
                .map_err(|error| error.to_string())?;
            Ok(crate::retro::sources::Page {
                items: data.issues.nodes,
                has_next: data.issues.page_info.has_next_page,
                cursor: data.issues.page_info.end_cursor,
            })
        })?;
        Ok(nodes
            .into_iter()
            .map(|node| (node.id, node.updated_at))
            .collect())
    }

    /// Reads the open issues carrying one label.
    pub fn fetch_open_issues_with_label(
        &self,
        label: &str,
    ) -> Result<Vec<crate::retro::sources::LabeledIssue>, String> {
        let issues = crate::retro::sources::read_all_pages(|after| {
            let data: LabeledIssueData = self
                .request(
                    LABELED_ISSUES_QUERY,
                    LabelVariables {
                        first: ISSUE_PAGE_SIZE,
                        after: after.map(str::to_owned),
                        label: label.to_owned(),
                    },
                )
                .map_err(|error| error.to_string())?;
            Ok(crate::retro::sources::Page {
                items: data.issues.nodes,
                has_next: data.issues.page_info.has_next_page,
                cursor: data.issues.page_info.end_cursor,
            })
        })?;
        issues
            .into_iter()
            .map(|issue| {
                let created_at = crate::drift::timestamp_epoch(&issue.created_at)
                    .map_err(|error| error.to_string())?;
                Ok(crate::retro::sources::LabeledIssue {
                    identifier: issue.identifier,
                    created_at,
                })
            })
            .collect()
    }

    /// Reads identifiers of open issues with `label` that have no assigned owner.
    pub fn fetch_open_decisions_without_assignee(
        &self,
        label: &str,
    ) -> Result<Vec<String>, String> {
        let issues = crate::retro::sources::read_all_pages(|after| {
            let data: OpenDecisionIssueData = self
                .request(
                    OPEN_DECISIONS_QUERY,
                    LabelVariables {
                        first: ISSUE_PAGE_SIZE,
                        after: after.map(str::to_owned),
                        label: label.to_owned(),
                    },
                )
                .map_err(|error| error.to_string())?;
            Ok(crate::retro::sources::Page {
                items: data.issues.nodes,
                has_next: data.issues.page_info.has_next_page,
                cursor: data.issues.page_info.end_cursor,
            })
        })?;
        Ok(issues
            .into_iter()
            .filter(|issue| issue.assignee.is_none())
            .map(|issue| issue.identifier)
            .collect())
    }

    /// Reads the first entry into a Linear `started` state for a ticket identifier.
    ///
    /// `Ok(None)` means the complete issue history contains no started-state entry.
    #[implements("FR-047-AC-1")]
    pub fn fetch_ticket_started_at(&self, identifier: &str) -> Result<Option<f64>, String> {
        let data: TicketIdentityData = self
            .request(
                TICKET_IDENTITY_QUERY,
                TicketIdentityVariables {
                    identifier: identifier.to_owned(),
                },
            )
            .map_err(|error| error.to_string())?;
        if data.issues.page_info.has_next_page || data.issues.nodes.len() != 1 {
            return Err(format!(
                "Linear ticket identity is incomplete or ambiguous for {identifier}"
            ));
        }
        let issue = data
            .issues
            .nodes
            .into_iter()
            .next()
            .ok_or_else(|| format!("Linear ticket {identifier} was not found"))?;
        let created_at =
            crate::drift::timestamp_epoch(&issue.created_at).map_err(|error| error.to_string())?;
        let history = self.fetch_state_changes(&issue.id)?;
        let first_started = history
            .iter()
            .filter(|event| event.to == Some(crate::model::WorkflowStateType::Started))
            .map(|event| event.at)
            .min_by(f64::total_cmp);
        if first_started.is_some() {
            return Ok(first_started);
        }
        if history
            .iter()
            .min_by(|left, right| left.at.total_cmp(&right.at))
            .is_some_and(|event| event.from == Some(crate::model::WorkflowStateType::Started))
            || (history.is_empty() && issue.state.status_type == "started")
        {
            return Ok(Some(created_at));
        }
        Ok(None)
    }

    fn complete_relations(
        &self,
        deadline: Option<&Deadline<'_>>,
        issue_id: &str,
        connection: &mut Connection<RawRelation>,
        incoming: bool,
    ) -> Result<(), Error> {
        let mut cursors = HashSet::new();
        for _ in 1..PAGE_LIMIT {
            if !connection.page_info.has_next_page {
                return Ok(());
            }
            let cursor = connection
                .page_info
                .end_cursor
                .as_deref()
                .ok_or(Error::MissingCursor)?;
            if cursor.trim().is_empty() || !cursors.insert(cursor.to_owned()) {
                return Err(Error::InvalidCursor {
                    resource: format!(
                        "issue {issue_id} {} relations",
                        if incoming { "incoming" } else { "outgoing" }
                    ),
                });
            }
            let data: IssueRelationsData = self.request_within(
                deadline,
                if incoming {
                    INCOMING_RELATIONS_QUERY
                } else {
                    OUTGOING_RELATIONS_QUERY
                },
                IssueHistoryVariables {
                    id: issue_id.to_owned(),
                    first: RELATION_PAGE_SIZE,
                    after: Some(cursor.to_owned()),
                },
            )?;
            let page = data.issue.ok_or(Error::MissingWorkspaceData)?.relations;
            connection.nodes.extend(page.nodes);
            connection.page_info = page.page_info;
        }
        if connection.page_info.has_next_page {
            Err(Error::PaginationLimit { pages: PAGE_LIMIT })
        } else {
            Ok(())
        }
    }

    /// Reads the remaining attachment pages of one issue, at most [`ATTACHMENT_PAGE_LIMIT`].
    /// A list still reporting a next page after the limit, or one without a usable cursor,
    /// keeps that next page, so the issue's attachments stay incomplete.
    #[implements("FR-021-AC-2", "FR-021-AC-5")]
    fn complete_attachments(
        &self,
        deadline: Option<&Deadline<'_>>,
        issue_id: &str,
        connection: &mut Connection<RawAttachment>,
    ) -> Result<(), Error> {
        let mut cursors = HashSet::new();
        for _ in 0..ATTACHMENT_PAGE_LIMIT {
            if !connection.page_info.has_next_page {
                break;
            }
            let Some(cursor) = connection
                .page_info
                .end_cursor
                .clone()
                .filter(|cursor| !cursor.trim().is_empty() && cursors.insert(cursor.clone()))
            else {
                break;
            };
            let data: IssueAttachmentsData = self.request_within(
                deadline,
                ISSUE_ATTACHMENTS_QUERY,
                IssueHistoryVariables {
                    id: issue_id.to_owned(),
                    first: ATTACHMENT_PAGE_SIZE,
                    after: Some(cursor),
                },
            )?;
            let page = data.issue.ok_or(Error::MissingWorkspaceData)?.attachments;
            connection.nodes.extend(page.nodes);
            connection.page_info = page.page_info;
        }
        Ok(())
    }

    fn query<T: DeserializeOwned>(
        &self,
        query: &'static str,
        first: i32,
        after: Option<&str>,
        relation_first: Option<i32>,
        nested_first: Option<i32>,
    ) -> Result<T, Error> {
        self.query_within(None, query, first, after, relation_first, nested_first)
    }

    fn query_within<T: DeserializeOwned>(
        &self,
        deadline: Option<&Deadline<'_>>,
        query: &'static str,
        first: i32,
        after: Option<&str>,
        relation_first: Option<i32>,
        nested_first: Option<i32>,
    ) -> Result<T, Error> {
        self.request_within(
            deadline,
            query,
            Variables {
                first,
                relation_first,
                nested_first,
                after: after.map(str::to_owned),
                filter: None,
                include_archived: false,
            },
        )
    }

    pub(crate) fn request<T: DeserializeOwned, V: Serialize>(
        &self,
        query: &str,
        variables: V,
    ) -> Result<T, Error> {
        self.request_within(None, query, variables)
    }

    /// Sends one request. With a deadline, nothing is sent once it has expired and the
    /// request timeout is the lesser of the legacy timeout and the time remaining.
    pub(crate) fn request_within<T: DeserializeOwned, V: Serialize>(
        &self,
        deadline: Option<&Deadline<'_>>,
        query: &str,
        variables: V,
    ) -> Result<T, Error> {
        self.request_dated(deadline, query, variables)
            .map(|(data, _)| data)
    }

    /// All GraphQL operations, including the host probe, share this physical send fence.
    #[implements("FR-047-AC-9", "FR-066-AC-13", "FR-071-AC-17")]
    fn send_graphql<V: Serialize>(
        &self,
        deadline: Option<&Deadline<'_>>,
        query: &str,
        variables: V,
    ) -> Result<LinearReply, Error> {
        if let Some(budget) = self.retro_eval_budget.as_ref() {
            budget.admit_request()?;
        }
        let config = crate::quota::QuotaConfig::from_config(crate::settings::load()?.as_ref())?;
        let effective_deadline = deadline.or_else(|| {
            self.retro_eval_budget
                .as_ref()
                .map(|budget| &budget.deadline)
        });
        let quota =
            crate::quota::QuotaGate::open_within(&self.quota_path, &config, effective_deadline)?;
        const ESTIMATED_COMPLEXITY: u64 = 10_000;
        let caller = self
            .request_caller
            .clone()
            .unwrap_or_else(crate::quota::RequestCaller::from_process);
        let body = if self.fake_provider {
            let operation_name = query
                .split(|character: char| character.is_whitespace() || character == '(')
                .filter(|part| !part.is_empty())
                .nth(1)
                .ok_or(Error::InvalidConfiguration)?;
            let variables = serde_json::to_value(variables).map_err(Error::CacheEncode)?;
            serde_json::to_vec(&GraphQlRequest {
                query,
                variables: if variables.is_null() {
                    serde_json::json!({})
                } else {
                    variables
                },
                operation_name: Some(operation_name),
            })
        } else {
            serde_json::to_vec(&GraphQlRequest {
                query,
                variables,
                operation_name: None,
            })
        }
        .map_err(Error::CacheEncode)?;
        let attempt = crate::source::attempt::Proposal::linear(
            &self.cache_namespace,
            &body,
            crate::source::operation::admit(RequestLabel::of(query, self.acting).operation)?,
        )?;
        let budget = self.observation_budget();
        if let Some(budget) = &budget {
            budget.take()?;
        }
        let reservation = quota
            .reserve_attempt(
                ESTIMATED_COMPLEXITY,
                &caller,
                RequestLabel::of(query, self.acting),
                effective_deadline,
                Some(&attempt),
            )
            .inspect_err(|_| {
                if let Some(budget) = &budget {
                    budget.give_back();
                }
            })?;
        let mut request = self
            .client
            .post(&self.endpoint)
            .header(reqwest::header::AUTHORIZATION, self.api_key.expose_secret())
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body);
        let mut timeout = REQUEST_TIMEOUT;
        let mut deadline_bound = None;
        if let Some(deadline) = effective_deadline {
            let remaining = deadline.request_timeout(REQUEST_TIMEOUT)?;
            if remaining < timeout {
                timeout = remaining;
                deadline_bound = Some(deadline.limit());
            }
        }
        if let Some(budget) = self.retro_eval_budget.as_ref() {
            let remaining = budget.remaining()?;
            if remaining < timeout {
                timeout = remaining;
                deadline_bound = self
                    .retro_eval_budget
                    .as_ref()
                    .map(|budget| budget.deadline_limit);
            }
        }
        request = request.timeout(timeout);
        let transport_error = |error: reqwest::Error| match deadline_bound {
            Some(limit) if error.is_timeout() => Error::ReadTimeout { deadline: limit },
            _ => Error::Http(error),
        };
        quota.dispatch(&attempt, &reservation, effective_deadline)?;
        EVAL_REQUESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.metrics
            .requests
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        self.metrics
            .complexity
            .fetch_add(ESTIMATED_COMPLEXITY, std::sync::atomic::Ordering::Relaxed);
        let response = request.send().map_err(transport_error)?;
        let headers = response.headers().clone();
        if let Some(actual) = headers
            .get("x-complexity")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok())
        {
            self.metrics
                .reported_complexity
                .fetch_add(actual, std::sync::atomic::Ordering::Relaxed);
            self.metrics
                .reported_requests
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if actual >= ESTIMATED_COMPLEXITY {
                self.metrics.complexity.fetch_add(
                    actual - ESTIMATED_COMPLEXITY,
                    std::sync::atomic::Ordering::Relaxed,
                );
            } else {
                self.metrics.complexity.fetch_sub(
                    ESTIMATED_COMPLEXITY - actual,
                    std::sync::atomic::Ordering::Relaxed,
                );
            }
        }
        Ok(LinearReply {
            quota,
            reservation,
            response,
            deadline_bound,
        })
    }

    pub(crate) fn request_dated<T: DeserializeOwned, V: Serialize>(
        &self,
        deadline: Option<&Deadline<'_>>,
        query: &str,
        variables: V,
    ) -> Result<(T, Option<i64>), Error> {
        let LinearReply {
            quota,
            reservation,
            response,
            deadline_bound,
        } = self.send_graphql(deadline, query, variables)?;
        let effective_deadline = deadline.or_else(|| {
            self.retro_eval_budget
                .as_ref()
                .map(|budget| &budget.deadline)
        });
        let status = response.status().as_u16();
        let headers = response.headers().clone();
        let transport_error = |error: reqwest::Error| match deadline_bound {
            Some(limit) if error.is_timeout() => Error::ReadTimeout { deadline: limit },
            _ => Error::Http(error),
        };
        let status_error = response.error_for_status_ref().err();
        let retry_after = rate_limit_delay(response.headers(), std::time::SystemTime::now());
        // Linear deliberately uses HTTP 400 for GraphQL RATELIMITED responses.
        // Inspect its structured errors before returning the HTTP status error.
        let value = match response.json::<serde_json::Value>() {
            Ok(value) => value,
            Err(error) => {
                let decision = quota.observe_evaluated_within(
                    reservation,
                    status,
                    &headers,
                    None,
                    effective_deadline,
                )?;
                if status == 429 {
                    return Err(Error::QuotaAdmissionRefused {
                        decision: Box::new(decision),
                    });
                }
                return Err(match status_error {
                    Some(status) => Error::Http(status),
                    None => transport_error(error),
                });
            }
        };
        let decision = quota.observe_evaluated_within(
            reservation,
            status,
            &headers,
            Some(&value),
            effective_deadline,
        )?;
        if status == 429
            || value
                .get("errors")
                .and_then(serde_json::Value::as_array)
                .is_some_and(|errors| {
                    errors.iter().any(|error| {
                        error
                            .pointer("/extensions/code")
                            .and_then(serde_json::Value::as_str)
                            == Some("RATELIMITED")
                    })
                })
        {
            return Err(Error::QuotaAdmissionRefused {
                decision: Box::new(decision),
            });
        }
        let response: GraphQlResponse<T> =
            serde_json::from_value(value).map_err(Error::LinearDecode)?;
        if let Some(errors) = response.errors.filter(|errors| !errors.is_empty()) {
            if errors.iter().any(|error| {
                error
                    .extensions
                    .as_ref()
                    .and_then(|ext| ext.code.as_deref())
                    == Some("RATELIMITED")
            }) {
                return Err(Error::LinearRateLimited { retry_after });
            }
            return Err(Error::GraphQl {
                messages: errors
                    .into_iter()
                    .map(|error| error.message)
                    .collect::<Vec<_>>()
                    .join("; "),
            });
        }
        if let Some(error) = status_error {
            return Err(Error::Http(error));
        }
        let answered_at = headers
            .get(reqwest::header::DATE)
            .and_then(|date| date.to_str().ok())
            .and_then(|date| chrono::DateTime::parse_from_rfc2822(date).ok())
            .map(|date| date.timestamp());
        response
            .data
            .map(|data| (data, answered_at))
            .ok_or(Error::MissingWorkspaceData)
    }
}

impl WorkspaceSource for LinearGraphQlSource {
    fn refresh_workspace(
        &self,
        baseline: Option<&WorkspaceSnapshot>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<WorkspaceSnapshot, Error> {
        self.refresh_measured(deadline, baseline)
            .map_err(Error::legacy_rate_limit)
    }
    fn refresh_workspace_evaluated(
        &self,
        baseline: Option<&WorkspaceSnapshot>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<WorkspaceSnapshot, Error> {
        self.refresh_measured(deadline, baseline)
    }
    fn configure_cache(&mut self, path: &std::path::Path) -> Result<(), Error> {
        self.quota_path = path.to_owned();
        Ok(())
    }
    fn cache_namespace(&self) -> String {
        self.cache_namespace.clone()
    }

    fn fetch_workspace(&self) -> Result<WorkspaceSnapshot, Error> {
        self.fetch_workspace_within(None)
            .map_err(Error::legacy_rate_limit)
    }

    fn supports_bounded_read(&self) -> bool {
        true
    }

    fn fetch_workspace_bounded(&self, deadline: &Deadline<'_>) -> Result<WorkspaceSnapshot, Error> {
        self.fetch_workspace_within(Some(deadline))
            .map_err(Error::legacy_rate_limit)
    }
}

impl LinearGraphQlSource {
    fn fetch_workspace_within(
        &self,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<WorkspaceSnapshot, Error> {
        self.refresh_measured(deadline, None)
    }

    fn refresh_measured(
        &self,
        deadline: Option<&Deadline<'_>>,
        baseline: Option<&WorkspaceSnapshot>,
    ) -> Result<WorkspaceSnapshot, Error> {
        let metrics = self.metrics_start();
        crate::cache_status::begin_refresh(&self.quota_path, deadline)?;
        let result = self.fetch_workspace_delta(deadline, baseline);
        if deadline.is_none_or(|deadline| deadline.remaining().is_ok()) {
            self.record_metrics_within(
                metrics,
                if baseline.is_some() {
                    "incremental"
                } else {
                    "full"
                },
                result.is_ok(),
                deadline,
            )?;
        }
        result
    }

    fn fetch_workspace_delta(
        &self,
        deadline: Option<&Deadline<'_>>,
        baseline: Option<&WorkspaceSnapshot>,
    ) -> Result<WorkspaceSnapshot, Error> {
        let since =
            baseline.and_then(|snapshot| workspace_updated_at_lower_bound(snapshot.fetched_at));
        let mut removed_projects = BTreeSet::new();
        let mut removed_issues = BTreeSet::new();
        let mut projects = Vec::new();
        let mut after = None;
        let mut cursors = BTreeSet::new();
        for page in 0..PAGE_LIMIT {
            let result: ProjectData = self.request_within(
                deadline,
                PROJECT_QUERY,
                Variables {
                    first: PROJECT_PAGE_SIZE,
                    after: after.clone(),
                    relation_first: None,
                    nested_first: Some(PROJECT_NESTED_PAGE_SIZE),
                    filter: since.as_deref().map(UpdatedFilter::new),
                    include_archived: baseline.is_some(),
                },
            )?;
            let connection = result.projects;
            for raw in connection.nodes {
                if raw.archived_at.is_some() || raw.trashed == Some(true) {
                    removed_projects.insert(ProjectId(raw.id));
                    continue;
                }
                if raw.teams.page_info.has_next_page {
                    return Err(Error::NestedPaginationLimit {
                        resource: format!("project {} teams", raw.id),
                    });
                }
                if raw.project_milestones.page_info.has_next_page {
                    return Err(Error::NestedPaginationLimit {
                        resource: format!("project {} milestones", raw.id),
                    });
                }
                if raw.initiatives.page_info.has_next_page {
                    return Err(Error::NestedPaginationLimit {
                        resource: format!("project {} initiatives", raw.id),
                    });
                }
                let status_category = raw.status.status_type;
                let status_name = raw.status.name.clone();
                projects.push(Project {
                    initiatives: raw.initiatives.nodes,
                    id: ProjectId(raw.id),
                    identifier: raw.identifier,
                    name: raw.name,
                    updated_at: raw.updated_at,
                    description: raw.description,
                    content: raw.content,
                    status: canonical_project_status(raw.status.name, status_category),
                    status_name: Some(status_name),
                    status_category,
                    priority: raw.priority,
                    sort_order: raw.sort_order,
                    target_date: raw.target_date,
                    team_keys: raw
                        .teams
                        .nodes
                        .into_iter()
                        .map(|team| TeamKey(team.key))
                        .collect(),
                    milestones: raw
                        .project_milestones
                        .nodes
                        .into_iter()
                        .map(|milestone| Milestone {
                            id: milestone.id,
                            name: milestone.name,
                            description: milestone.description,
                            sort_order: milestone.sort_order,
                            target_date: milestone.target_date,
                        })
                        .collect(),
                });
            }
            if !connection.page_info.has_next_page {
                break;
            }
            after = Some(crate::source::continuation(
                &mut cursors,
                connection.page_info.end_cursor,
                "workspace",
            )?);
            if page + 1 == PAGE_LIMIT {
                return Err(Error::PaginationLimit { pages: PAGE_LIMIT });
            }
        }

        let mut raw_issues = Vec::new();
        let mut after = None;
        let mut cursors = BTreeSet::new();
        for page in 0..PAGE_LIMIT {
            let result: IssueData = self.request_within(
                deadline,
                ISSUE_QUERY,
                Variables {
                    first: ISSUE_PAGE_SIZE,
                    after: after.clone(),
                    relation_first: Some(INITIAL_RELATION_PAGE_SIZE),
                    nested_first: None,
                    filter: since.as_deref().map(UpdatedFilter::new),
                    include_archived: baseline.is_some(),
                },
            )?;
            let connection = result.issues;
            for mut raw in connection.nodes {
                if raw.archived_at.is_some() || raw.trashed == Some(true) {
                    removed_issues.insert(IssueId(raw.id));
                    continue;
                }
                self.complete_relations(deadline, &raw.id, &mut raw.relations, false)?;
                self.complete_relations(deadline, &raw.id, &mut raw.inverse_relations, true)?;
                if let Some(attachments) = raw.attachments.as_mut() {
                    self.complete_attachments(deadline, &raw.id, attachments)?;
                }
                raw_issues.push(raw);
            }
            if !connection.page_info.has_next_page {
                break;
            }
            after = Some(crate::source::continuation(
                &mut cursors,
                connection.page_info.end_cursor,
                "workspace",
            )?);
            if page + 1 == PAGE_LIMIT {
                return Err(Error::PaginationLimit { pages: PAGE_LIMIT });
            }
        }

        let blocked_by = collect_blocked_by(&raw_issues);
        let mut referenced_milestones = Vec::new();
        let changed_issue_ids: BTreeSet<_> = raw_issues
            .iter()
            .map(|issue| IssueId(issue.id.clone()))
            .collect();
        let issues: Vec<Issue> = raw_issues
            .into_iter()
            .map(|raw| {
                let mut raw = raw;
                let milestone = raw.project_milestone.take();
                let mut issue = map_issue(raw, &blocked_by);
                if let Some(milestone) = milestone {
                    issue.project_milestone_id = Some(milestone.id.clone());
                    referenced_milestones.push(milestone);
                }
                issue
            })
            .collect();
        if let Some(baseline) = baseline {
            let mut merged_projects: BTreeMap<_, _> = baseline
                .projects
                .iter()
                .cloned()
                .map(|project| (project.id.clone(), project))
                .collect();
            for id in &removed_projects {
                merged_projects.remove(id);
            }
            for project in projects {
                merged_projects.insert(project.id.clone(), project);
            }
            projects = merged_projects.into_values().collect();
            for initiative in self.fetch_initiative_changes(baseline.fetched_at, deadline)? {
                for project in &mut projects {
                    project
                        .initiatives
                        .retain(|member| member.id != initiative.initiative.id);
                    if !initiative.archived
                        && !initiative.trashed
                        && initiative.project_ids.contains(&project.id)
                    {
                        // Detail snapshots carry no initiative slug: a full read does
                        // not fetch it, so a delta must not add it either.
                        project.initiatives.push(Initiative {
                            identifier: String::new(),
                            ..initiative.initiative.clone()
                        });
                        project.initiatives.sort_by(|a, b| a.id.cmp(&b.id));
                    }
                }
            }
            let mut merged_issues: BTreeMap<_, _> = baseline
                .issues
                .iter()
                .cloned()
                .map(|issue| (issue.id.clone(), issue))
                .collect();
            for id in &removed_issues {
                merged_issues.remove(id);
            }
            for issue in issues {
                merged_issues.insert(issue.id.clone(), issue);
            }
            let issues = merged_issues
                .into_values()
                .map(|mut issue| {
                    issue.blocked_by.retain(|id| {
                        !removed_issues.contains(id) && !changed_issue_ids.contains(id)
                    });
                    issue.blocked_by.extend(
                        blocked_by
                            .get(&issue.id.0)
                            .into_iter()
                            .flatten()
                            .cloned()
                            .map(IssueId),
                    );
                    issue.blocked_by.sort();
                    issue.blocked_by.dedup();
                    if issue
                        .project_id
                        .as_ref()
                        .is_some_and(|id| removed_projects.contains(id))
                    {
                        issue.project_id = None;
                        issue.project_milestone_id = None;
                    }
                    issue
                })
                .collect();
            add_referenced_milestones(&mut projects, &referenced_milestones);
            return Ok(WorkspaceSnapshot {
                projects,
                issues,
                fetched_at: SystemClock.now_epoch_seconds(),
            });
        }
        add_referenced_milestones(&mut projects, &referenced_milestones);
        Ok(WorkspaceSnapshot {
            projects,
            issues,
            fetched_at: SystemClock.now_epoch_seconds(),
        })
    }
}

impl ProjectMutationSource for LinearGraphQlSource {
    fn set_project_status(
        &self,
        project_id: &ProjectId,
        status: ProjectRunStatus,
    ) -> Result<(), Error> {
        let scope: ProjectStatusScopeData = self.request(
            PROJECT_STATUS_SCOPE_QUERY,
            ProjectIdVariables {
                id: project_id.0.clone(),
            },
        )?;
        let Some(project) = scope.project else {
            return Err(Error::ProjectNotFound {
                identifier: project_id.0.clone(),
            });
        };
        let team_id = project.status.team.map(|team| team.id);
        let statuses = self.project_statuses()?;
        let status_id = resolve_project_status_id(&statuses, status, team_id.as_deref())?;
        self.update_project(
            project_id,
            ProjectUpdateInput {
                status_id: Some(status_id),
                priority: None,
                sort_order: None,
            },
        )
    }

    fn set_project_priority(
        &self,
        project_id: &ProjectId,
        priority: ProjectPriority,
    ) -> Result<(), Error> {
        self.update_project(
            project_id,
            ProjectUpdateInput {
                status_id: None,
                priority: Some(priority.linear_value()),
                sort_order: None,
            },
        )
    }

    fn set_project_sort_order(&self, project_id: &ProjectId, sort_order: f64) -> Result<(), Error> {
        if !sort_order.is_finite() {
            return Err(Error::InvalidProjectSortOrder);
        }
        self.update_project(
            project_id,
            ProjectUpdateInput {
                status_id: None,
                priority: None,
                sort_order: Some(sort_order),
            },
        )
    }
}

impl LinearGraphQlSource {
    /// Resolve the live status before claiming, then verify the write against Linear.
    /// A failed or uncertain mutation is never retried by the watcher.
    #[implements("FR-061-AC-4")]
    pub(crate) fn start_approved(
        &self,
        id: &str,
        updated_at: &str,
        claim: impl FnOnce() -> Result<(), String>,
    ) -> Result<(), String> {
        let statuses = self.project_statuses().map_err(|e| e.to_string())?;
        let read = || -> Result<RawProjectStatusScope, String> {
            let result: ProjectStatusScopeData = self
                .request(
                    PROJECT_STATUS_SCOPE_QUERY,
                    ProjectIdVariables { id: id.to_owned() },
                )
                .map_err(|e| e.to_string())?;
            result
                .project
                .filter(|p| p.id == id)
                .ok_or_else(|| "project unavailable".into())
        };
        let current = read()?;
        if current.updated_at.as_deref() != Some(updated_at)
            || !matches!(
                current.status.status_type,
                ProjectStatusCategory::Backlog | ProjectStatusCategory::Planned
            )
            || current
                .status
                .name
                .as_deref()
                .is_none_or(|s| s.eq_ignore_ascii_case("paused"))
        {
            return Err("project changed before start".into());
        }
        let status_id = resolve_project_status_id(
            &statuses,
            ProjectRunStatus::Started,
            current.status.team.as_ref().map(|t| t.id.as_str()),
        )
        .map_err(|e| e.to_string())?;
        claim()?;
        self.update_project(
            &ProjectId(id.into()),
            ProjectUpdateInput {
                status_id: Some(status_id),
                priority: None,
                sort_order: None,
            },
        )
        .map_err(|e| e.to_string())?;
        let status = read()?.status;
        if status.status_type != ProjectStatusCategory::Started
            || status
                .name
                .as_deref()
                .is_none_or(|s| s.eq_ignore_ascii_case("paused"))
        {
            return Err("could not verify Started".into());
        }
        Ok(())
    }

    fn project_statuses(&self) -> Result<Vec<RawProjectStatusOption>, Error> {
        let mut statuses = Vec::new();
        let mut after = None;
        for page in 0..PAGE_LIMIT {
            let result: ProjectStatusesData = self.query(
                PROJECT_STATUSES_QUERY,
                PROJECT_PAGE_SIZE,
                after.as_deref(),
                None,
                None,
            )?;
            let connection = result.project_statuses;
            statuses.extend(connection.nodes);
            if !connection.page_info.has_next_page {
                return Ok(statuses);
            }
            after = Some(
                connection
                    .page_info
                    .end_cursor
                    .ok_or(Error::MissingCursor)?,
            );
            if page + 1 == PAGE_LIMIT {
                return Err(Error::PaginationLimit { pages: PAGE_LIMIT });
            }
        }
        Err(Error::PaginationLimit { pages: PAGE_LIMIT })
    }

    fn update_project(
        &self,
        project_id: &ProjectId,
        input: ProjectUpdateInput,
    ) -> Result<(), Error> {
        let result: ProjectUpdateData = self.request(
            PROJECT_UPDATE_MUTATION,
            ProjectUpdateVariables {
                id: project_id.0.clone(),
                input,
            },
        )?;
        let payload = result.project_update;
        if !payload.success
            || payload
                .project
                .is_none_or(|project| project.id != project_id.0)
        {
            return Err(Error::ProjectUpdateRejected {
                identifier: project_id.0.clone(),
            });
        }
        Ok(())
    }
}

fn should_fetch_issue_history(
    updated_at: Option<&str>,
    belongs_to_goal: bool,
    relevant_to_goal_capacity: bool,
    window_start: f64,
    priority_goal_history_start: Option<f64>,
) -> Result<bool, Error> {
    if belongs_to_goal {
        return Ok(true);
    }
    let Some(updated_at) = updated_at else {
        return Ok(priority_goal_history_start.is_some());
    };
    let updated_at = crate::drift::timestamp_epoch(updated_at)?;
    Ok(
        priority_goal_history_start.is_some_and(|start| updated_at >= start)
            || (updated_at >= window_start && relevant_to_goal_capacity),
    )
}

fn resolve_project_status_id(
    statuses: &[RawProjectStatusOption],
    requested: ProjectRunStatus,
    team_id: Option<&str>,
) -> Result<String, Error> {
    let matching = statuses
        .iter()
        .filter(|status| status.team.as_ref().map(|team| team.id.as_str()) == team_id)
        .filter(|status| match requested {
            ProjectRunStatus::Started => status.status_type == ProjectStatusCategory::Started,
            ProjectRunStatus::Paused => status.name == "Paused",
        })
        .collect::<Vec<_>>();
    match matching.as_slice() {
        [status] => Ok(status.id.clone()),
        [] => Err(Error::ProjectStatusUnavailable {
            status: requested.as_str().to_owned(),
        }),
        _ => Err(Error::ProjectStatusAmbiguous {
            status: requested.as_str().to_owned(),
        }),
    }
}

fn canonical_project_status(name: String, status_type: ProjectStatusCategory) -> String {
    if name == ProjectRunStatus::Paused.as_str() {
        ProjectRunStatus::Paused.as_str().to_owned()
    } else if status_type == ProjectStatusCategory::Started {
        ProjectRunStatus::Started.as_str().to_owned()
    } else {
        name
    }
}

fn collect_blocked_by(raw_issues: &[RawIssue]) -> BTreeMap<String, BTreeSet<String>> {
    let mut blocked_by = BTreeMap::<String, BTreeSet<String>>::new();
    for issue in raw_issues {
        for relation in issue
            .relations
            .nodes
            .iter()
            .chain(&issue.inverse_relations.nodes)
        {
            if relation.relation_type == "blocks" {
                blocked_by
                    .entry(relation.related_issue.id.clone())
                    .or_default()
                    .insert(relation.issue.id.clone());
            }
        }
    }
    blocked_by
}

#[derive(Serialize)]
struct GraphQlRequest<'a, V> {
    query: &'a str,
    variables: V,
    #[serde(rename = "operationName", skip_serializing_if = "Option::is_none")]
    operation_name: Option<&'a str>,
}

#[derive(Serialize)]
struct Variables<'a> {
    first: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "relationFirst")]
    relation_first: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "nestedFirst")]
    nested_first: Option<i32>,
    after: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    filter: Option<UpdatedFilter<'a>>,
    #[serde(rename = "includeArchived")]
    include_archived: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
/// Typed optional root filter shared by detail and native summary queries.
pub(crate) struct UpdatedFilter<'a> {
    updated_at: UpdatedLowerBound<'a>,
}

impl<'a> UpdatedFilter<'a> {
    /// Includes records updated at or after the non-null source watermark.
    pub(crate) fn new(gte: &'a str) -> Self {
        Self {
            updated_at: UpdatedLowerBound { gte },
        }
    }
}

#[derive(Serialize)]
struct UpdatedLowerBound<'a> {
    gte: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PageVariables {
    first: i32,
    after: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IssueHistoryVariables {
    id: String,
    first: i32,
    after: Option<String>,
}

#[derive(Serialize)]
struct ProjectIdVariables {
    id: String,
}

#[derive(Serialize)]
struct ProjectUpdateVariables {
    id: String,
    input: ProjectUpdateInput,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectUpdateInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    status_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    priority: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sort_order: Option<f64>,
}

#[derive(Deserialize)]
struct GraphQlResponse<T> {
    data: Option<T>,
    errors: Option<Vec<GraphQlError>>,
}

#[derive(Deserialize)]
struct GraphQlError {
    message: String,
    extensions: Option<GraphQlErrorExtensions>,
}

// GraphQL error extensions are an open metadata map. Consume the selected
// discriminant while allowing Linear's unrelated error metadata.
#[derive(Deserialize)]
struct GraphQlErrorExtensions {
    code: Option<String>,
}

fn rate_limit_delay(
    headers: &reqwest::header::HeaderMap,
    now: std::time::SystemTime,
) -> std::time::Duration {
    let now_ms = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    // Multiple quotas can be exhausted at once; wait until all indicated
    // request/endpoint/complexity reset times have elapsed.
    let reset_ms = ["requests", "endpoint-requests", "complexity"]
        .into_iter()
        .filter_map(|quota| {
            let remaining = headers
                .get(format!("x-ratelimit-{quota}-remaining"))?
                .to_str()
                .ok()?;
            if remaining.parse::<u64>().ok()? != 0 {
                return None;
            }
            headers
                .get(format!("x-ratelimit-{quota}-reset"))?
                .to_str()
                .ok()?
                .parse::<u64>()
                .ok()
        })
        .max();
    reset_ms
        .and_then(|reset| u64::try_from(u128::from(reset).saturating_sub(now_ms)).ok())
        .map(std::time::Duration::from_millis)
        .unwrap_or(std::time::Duration::from_secs(60))
        .max(std::time::Duration::from_secs(60))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct Connection<T> {
    nodes: Vec<T>,
    page_info: PageInfo,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectData {
    projects: Connection<RawProject>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct InitiativeData {
    initiatives: Connection<Initiative>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct ProjectStatusesData {
    project_statuses: Connection<RawProjectStatusOption>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectStatusScopeData {
    project: Option<RawProjectStatusScope>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProjectStatusScope {
    id: String,
    #[serde(rename = "updatedAt")]
    updated_at: Option<String>,
    status: RawProjectStatusScopeStatus,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProjectStatusScopeStatus {
    name: Option<String>,
    #[serde(rename = "type", default)]
    status_type: ProjectStatusCategory,
    team: Option<RawStatusTeam>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStatusTeam {
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct ProjectUpdateData {
    project_update: ProjectUpdatePayload,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProjectUpdatePayload {
    success: bool,
    project: Option<UpdatedProject>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct UpdatedProject {
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawProject {
    id: String,
    identifier: Option<String>,
    #[serde(default)]
    archived_at: Option<String>,
    #[serde(default)]
    trashed: Option<bool>,
    name: String,
    updated_at: Option<String>,
    description: String,
    content: Option<String>,
    priority: i32,
    sort_order: f64,
    target_date: Option<String>,
    status: RawProjectStatus,
    teams: Connection<RawTeam>,
    project_milestones: Connection<RawMilestone>,
    initiatives: Connection<Initiative>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProjectStatus {
    name: String,
    #[serde(rename = "type", default)]
    status_type: ProjectStatusCategory,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawProjectStatusOption {
    id: String,
    name: String,
    #[serde(rename = "type")]
    status_type: ProjectStatusCategory,
    team: Option<RawStatusTeam>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTeam {
    key: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawUser {
    id: String,
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawMilestone {
    id: String,
    name: String,
    description: Option<String>,
    sort_order: f64,
    target_date: Option<String>,
}

#[derive(Serialize)]
struct MarkerVariables {
    first: i32,
    after: Option<String>,
    prefix: String,
    needle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    since: Option<String>,
}

#[derive(Serialize)]
struct UpdateVariables {
    first: i32,
    after: Option<String>,
    since: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IssueUpdateData {
    issues: Connection<RawIssueUpdate>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawIssueUpdate {
    id: String,
    updated_at: String,
}

#[derive(Serialize)]
struct LabelVariables {
    first: i32,
    after: Option<String>,
    label: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TicketCommentData {
    comments: Connection<RawTicketComment>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTicketComment {
    #[serde(default)]
    id: Option<String>,
    #[serde(default, rename = "createdAt")]
    created_at: Option<String>,
    body: String,
    issue: RawIssueRef,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawIssueRef {
    id: String,
}

/// A marker comment with the native id of the ticket it is on.
#[derive(Clone, Debug)]
pub struct TicketComment {
    /// Native issue id.
    pub ticket: String,
    /// The comment.
    pub comment: MarkerComment,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CommentData {
    comments: Connection<MarkerComment>,
}

/// Native tracker comment retained for attributed review evidence.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MarkerComment {
    /// Native comment ID, absent in older selected projections.
    #[serde(default)]
    pub id: Option<String>,
    /// Source creation time, never inferred from prose.
    #[serde(default, rename = "createdAt")]
    pub created_at: Option<String>,
    /// Structured marker/data payload, kept outside metric labels.
    pub body: String,
}

/// One event-time tracker state transition with the native state names.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedStateChange {
    /// Unix seconds of the transition.
    pub at: f64,
    /// State name left, if supplied by Linear.
    pub from: Option<String>,
    /// State name entered, if supplied by Linear.
    pub to: Option<String>,
}

/// One native workflow state recorded by an issue history row.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedWorkflowState {
    /// Linear state display name.
    pub name: String,
    /// Linear workflow category.
    pub state_type: WorkflowStateType,
}

/// One native blocker relation change recorded by an issue history row.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedRelationChange {
    /// Ticket identifier on the other end of the relation.
    pub identifier: String,
    /// Linear's relation change code (`ab`, `rb`, `ax`, or `rx` for blockers).
    pub change: String,
}

/// The state and relation changes recorded at one tracker event time.
#[derive(Clone, Debug, PartialEq)]
pub struct FactoryIssueHistory {
    /// Unix seconds of the history row.
    pub at: f64,
    /// Workflow state entered, if the row records a transition.
    pub to_state: Option<NamedWorkflowState>,
    /// Relations changed by the row.
    pub relations: Vec<NamedRelationChange>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LabeledIssueData {
    issues: Connection<RawLabeledIssue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenDecisionIssueData {
    issues: Connection<RawOpenDecisionIssue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TicketIdentityData {
    issues: Connection<RawTicketIdentity>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawTicketIdentity {
    id: String,
    created_at: String,
    state: RawTicketState,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTicketState {
    #[serde(rename = "type")]
    status_type: String,
}

#[derive(Serialize)]
struct TicketIdentityVariables {
    identifier: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOpenDecisionIssue {
    identifier: String,
    assignee: Option<RawUser>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawLabeledIssue {
    identifier: String,
    created_at: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IssueData {
    issues: Connection<RawIssue>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IssueAttachmentsData {
    issue: Option<RawIssueAttachments>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawIssueAttachments {
    attachments: Connection<RawAttachment>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IssueRelationsData {
    issue: Option<RawIssueRelations>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawIssueRelations {
    relations: Connection<RawRelation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IssueHistoryData {
    issue: Option<RawIssueHistory>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawIssueHistory {
    id: String,
    history: Connection<RawIssueHistoryEvent>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawIssueHistoryEvent {
    id: String,
    created_at: String,
    from_state: Option<RawState>,
    to_state: Option<RawState>,
    #[serde(default)]
    relation_changes: Option<Vec<RawRelationChange>>,
}

fn decode_factory_history_event(
    event: RawIssueHistoryEvent,
) -> Result<FactoryIssueHistory, String> {
    let at = crate::drift::timestamp_epoch(&event.created_at).map_err(|error| error.to_string())?;
    Ok(FactoryIssueHistory {
        at,
        to_state: event.to_state.map(|state| NamedWorkflowState {
            name: state.name,
            state_type: state.status_type,
        }),
        relations: event
            .relation_changes
            .unwrap_or_default()
            .into_iter()
            .map(|change| NamedRelationChange {
                identifier: change.identifier,
                change: change.change,
            })
            .collect(),
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawRelationChange {
    identifier: String,
    #[serde(rename = "type")]
    change: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawIssue {
    id: String,
    identifier: String,
    #[serde(default)]
    archived_at: Option<String>,
    #[serde(default)]
    trashed: Option<bool>,
    title: String,
    description: Option<String>,
    priority: f64,
    sort_order: f64,
    created_at: Option<String>,
    updated_at: Option<String>,
    #[serde(default)]
    started_at: Option<String>,
    #[serde(default)]
    completed_at: Option<String>,
    state: RawState,
    team: RawTeam,
    assignee: Option<RawUser>,
    project: Option<RawIssueProject>,
    project_milestone: Option<RawIssueMilestone>,
    parent: Option<RawIssueProject>,
    relations: Connection<RawRelation>,
    inverse_relations: Connection<RawRelation>,
    attachments: Option<Connection<RawAttachment>>,
    labels: Option<Connection<RawLabel>>,
}

/// An issue label name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLabel {
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawAttachment {
    url: String,
    #[serde(default)]
    source_type: Option<String>,
    #[serde(default)]
    metadata: Option<serde_json::Value>,
}

/// The subset of a GitHub attachment's metadata that describes its pull request.
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPullMetadata {
    number: Option<u64>,
    repo_name: Option<String>,
    status: Option<String>,
    draft: Option<bool>,
    created_at: Option<String>,
    merged_at: Option<String>,
    updated_at: Option<String>,
}

/// Parses `https://github.com/<owner>/<repo>/pull/<n>` into its repo name and number.
fn parse_pull_url(url: &str) -> Option<(String, u64)> {
    let rest = url.strip_prefix("https://github.com/")?;
    let mut parts = rest.split('/');
    let _owner = parts.next().filter(|part| !part.is_empty())?;
    let repo = parts.next().filter(|part| !part.is_empty())?;
    if parts.next()? != "pull" {
        return None;
    }
    let number = parts.next()?.parse().ok()?;
    Some((repo.to_owned(), number))
}

/// Pull-request facts from a connection, keeping the first attachment of each URL.
fn pull_request_facts(attachments: Option<&Connection<RawAttachment>>) -> Vec<PullRequestFact> {
    let mut seen = BTreeSet::new();
    attachments
        .into_iter()
        .flat_map(|attachments| attachments.nodes.iter())
        .filter_map(pull_request_fact)
        .filter(|fact| seen.insert(fact.url.clone()))
        .collect()
}

fn pull_request_fact(attachment: &RawAttachment) -> Option<PullRequestFact> {
    if attachment
        .source_type
        .as_deref()
        .is_some_and(|source| source != "github")
    {
        return None;
    }
    let (url_repo, url_number) = parse_pull_url(&attachment.url)?;
    let metadata = attachment
        .metadata
        .clone()
        .and_then(|value| serde_json::from_value::<RawPullMetadata>(value).ok())
        .unwrap_or_default();
    let status = PullRequestStatus::from_metadata(metadata.status.as_deref());
    Some(PullRequestFact {
        url: attachment.url.clone(),
        repo: metadata.repo_name.unwrap_or(url_repo),
        number: metadata.number.unwrap_or(url_number),
        status,
        draft: metadata.draft.unwrap_or(status == PullRequestStatus::Draft),
        created_at: metadata.created_at,
        merged_at: metadata.merged_at,
        updated_at: metadata.updated_at,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawState {
    name: String,
    #[serde(rename = "type")]
    status_type: WorkflowStateType,
}

fn canonical_issue_state(name: String, status_type: WorkflowStateType) -> String {
    match status_type {
        WorkflowStateType::Completed => "Completed".to_owned(),
        WorkflowStateType::Canceled => "Canceled".to_owned(),
        WorkflowStateType::Duplicate => "Duplicate".to_owned(),
        WorkflowStateType::Triage
        | WorkflowStateType::Backlog
        | WorkflowStateType::Unstarted
        | WorkflowStateType::Started => name,
    }
}

fn resolve_credentials<B: CredentialBackend>(
    store: &SecretStore<B>,
    environment_override: Option<OsString>,
    cli_fallback: impl FnOnce() -> Option<String>,
) -> Result<Option<(SecretValue, &'static str)>, Error> {
    let scope = AppScope::try_from("ix-board")?;
    let key = SecretKey::try_from("linear-api-key")?;
    let environment = environment_override.map(|value| ("LINEAR_API_KEY", value));
    if let Some(resolved) = store.resolve_from(None, environment, &scope, &key)? {
        return Ok(Some((resolved.value, resolved.source.as_str())));
    }
    Ok(cli_fallback().map(|value| (SecretValue::new(value), "linear_cli")))
}

fn resolve_credentials_checked<B: CredentialBackend>(
    store: &SecretStore<B>,
    environment_override: Option<OsString>,
    cli_fallback: impl FnOnce() -> Result<Option<String>, Error>,
) -> Result<Option<(SecretValue, &'static str)>, Error> {
    let scope = AppScope::try_from("ix-board")?;
    let key = SecretKey::try_from("linear-api-key")?;
    let environment = environment_override.map(|value| ("LINEAR_API_KEY", value));
    if let Some(resolved) = store.resolve_from(None, environment, &scope, &key)? {
        return Ok(Some((resolved.value, resolved.source.as_str())));
    }
    Ok(cli_fallback()?.map(|value| (SecretValue::new(value), "linear_cli")))
}

fn linear_cli_token() -> Option<String> {
    let output = ProcessCommand::new("linear")
        .args(["auth", "token"])
        .stdin(std::process::Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let token = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (!token.is_empty()).then_some(token)
}

fn linear_cli_token_checked() -> Result<Option<String>, Error> {
    let output = match ProcessCommand::new("linear")
        .args(["auth", "token"])
        .stdin(std::process::Stdio::null())
        .output()
    {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(Error::LinearCliUnavailable),
    };
    if !output.status.success() {
        return Err(Error::LinearCliUnavailable);
    }
    let token = String::from_utf8(output.stdout).map_err(|_| Error::LinearCliUnavailable)?;
    let token = token.trim().to_owned();
    Ok((!token.is_empty()).then_some(token))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawIssueProject {
    id: String,
}

/// An issue's milestone, with enough of its record to add one the cached project lacks.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawIssueMilestone {
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    sort_order: Option<f64>,
    #[serde(default)]
    target_date: Option<String>,
    #[serde(default)]
    project: Option<RawIssueProject>,
}

/// Adds each referenced milestone that its project does not hold yet. Creating a milestone
/// does not move its project's `updatedAt`, so an incremental project read can miss it
/// while the changed issues already name it. Records without a name, order or owning
/// project add nothing.
fn add_referenced_milestones<'a>(
    projects: &mut [Project],
    referenced: impl IntoIterator<Item = &'a RawIssueMilestone>,
) {
    for milestone in referenced {
        let (Some(name), Some(sort_order), Some(owner)) =
            (&milestone.name, milestone.sort_order, &milestone.project)
        else {
            continue;
        };
        let Some(project) = projects.iter_mut().find(|project| project.id.0 == owner.id) else {
            continue;
        };
        if project
            .milestones
            .iter()
            .any(|held| held.id == milestone.id)
        {
            continue;
        }
        project.milestones.push(Milestone {
            id: milestone.id.clone(),
            name: name.clone(),
            // The issue query leaves it out; the next full read of the project fills it.
            description: None,
            sort_order,
            target_date: milestone.target_date.clone(),
        });
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename_all = "camelCase")]
struct RawRelation {
    #[serde(rename = "type")]
    relation_type: String,
    issue: RawRelationIssue,
    related_issue: RawRelationIssue,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRelationIssue {
    id: String,
}

#[cfg(test)]
pub(crate) use tests::{MockResponse, mock_linear_http};

#[cfg(test)]
mod tests {
    use std::{
        io::{Read, Write},
        net::{TcpListener, TcpStream},
        sync::Arc,
        thread::JoinHandle,
    };

    use ix_trace_rs::trace;
    use serde_json::Value;
    use sha2::{Digest, Sha256};

    use super::{
        ATTACHMENT_PAGE_LIMIT, CACHE_MODEL_VERSION, INITIATIVE_PAGE_SIZE, ISSUE_PAGE_SIZE,
        IssueData, LinearGraphQlSource, LinearRequestBudget, PROJECT_PAGE_SIZE,
        PROJECT_UPDATE_MUTATION, ProjectData, ProjectUpdateInput, RawProjectStatusOption,
        canonical_project_status, collect_blocked_by, resolve_project_status_id,
        should_fetch_issue_history,
    };
    use crate::{
        Clock, Error, Issue, IssueId, Project, ProjectCompletion, ProjectId, ProjectMutationSource,
        ProjectPriority, ProjectRunStatus, ProjectStatusCategory, PullRequestStatus, ReadService,
        TeamKey, WorkspaceSnapshot, WorkspaceSource,
    };

    #[derive(Clone)]
    struct TestClock(Arc<std::sync::atomic::AtomicI64>);

    impl Clock for TestClock {
        fn now_epoch_seconds(&self) -> i64 {
            self.0.load(std::sync::atomic::Ordering::Relaxed)
        }
    }

    #[test]
    #[trace("FR-047-AC-9")]
    fn retro_eval_request_budget_stops_at_shared_cap() {
        let budget = LinearRequestBudget::with_deadline_at(
            1,
            std::time::Instant::now() + std::time::Duration::from_secs(10),
            std::time::Duration::from_secs(30),
        );
        assert!(budget.admit_request().is_ok());
        assert!(matches!(
            budget.admit_request(),
            Err(Error::RetroEvaluationRequestBudgetExceeded { limit: 1 })
        ));
        assert_eq!(budget.used.load(std::sync::atomic::Ordering::Relaxed), 1);
    }

    #[test]
    #[trace("FR-047-AC-9")]
    fn retro_eval_scope_shares_one_cap_across_new_source_instances() {
        let budget = std::sync::Arc::new(LinearRequestBudget::with_deadline_at(
            1,
            std::time::Instant::now() + std::time::Duration::from_secs(10),
            std::time::Duration::from_secs(30),
        ));
        let _scope = super::LinearRequestScope::enter(std::sync::Arc::clone(&budget));
        let first = LinearGraphQlSource::with_endpoint("test-key", "http://127.0.0.1:1")
            .expect("first fixture source");
        let second = LinearGraphQlSource::with_endpoint("test-key", "http://127.0.0.1:1")
            .expect("second fixture source");
        assert_eq!(
            first
                .retro_eval_budget
                .as_ref()
                .unwrap()
                .remaining_requests(),
            1
        );
        assert!(
            first
                .retro_eval_budget
                .as_ref()
                .unwrap()
                .admit_request()
                .is_ok()
        );
        assert_eq!(
            second
                .retro_eval_budget
                .as_ref()
                .unwrap()
                .remaining_requests(),
            0
        );
        let result = second.request::<Value, _>("query Test { test }", ());
        assert!(matches!(
            result,
            Err(Error::RetroEvaluationRequestBudgetExceeded { limit: 1 })
        ));
    }

    #[test]
    #[trace("FR-047-AC-9")]
    fn expired_retro_eval_deadline_refuses_request_before_transport() {
        let budget = std::sync::Arc::new(LinearRequestBudget::with_deadline_at(
            5,
            std::time::Instant::now() - std::time::Duration::from_secs(1),
            std::time::Duration::from_secs(5),
        ));
        let _scope = super::LinearRequestScope::enter(budget);
        let source = LinearGraphQlSource::with_endpoint("test-key", "http://127.0.0.1:1")
            .expect("fixture source");
        let result = source.request::<Value, _>("query Test { test }", ());
        match result {
            Err(Error::ReadTimeout { deadline }) => {
                assert_eq!(deadline, std::time::Duration::from_secs(5));
            }
            other => panic!("expired invocation deadline must refuse the request: {other:?}"),
        }
    }

    #[test]
    #[trace("FR-047-AC-9")]
    fn exhausted_retro_eval_budget_refuses_request_before_transport() {
        let budget = std::sync::Arc::new(LinearRequestBudget::with_deadline_at(
            0,
            std::time::Instant::now() + std::time::Duration::from_secs(10),
            std::time::Duration::from_secs(30),
        ));
        let _scope = super::LinearRequestScope::enter(budget);
        let source = LinearGraphQlSource::with_endpoint("test-key", "http://127.0.0.1:1")
            .expect("fixture source");
        let result = source.request::<Value, _>("query Test { test }", ());
        assert!(matches!(
            result,
            Err(Error::RetroEvaluationRequestBudgetExceeded { limit: 0 })
        ));
    }

    struct CachedSnapshotSource {
        namespace: String,
        snapshot: WorkspaceSnapshot,
    }

    impl WorkspaceSource for CachedSnapshotSource {
        fn fetch_workspace(&self) -> Result<WorkspaceSnapshot, crate::Error> {
            Ok(self.snapshot.clone())
        }

        fn cache_namespace(&self) -> String {
            self.namespace.clone()
        }
    }

    #[test]
    #[trace("FR-034-AC-28")]
    fn lane_author_comments_use_native_author_and_paginate_before_confirming_absence() {
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data":{"comments":{"nodes":[{"id":"one","createdAt":"1970-01-01T00:00:10Z","body":"ordinary lane report"}],"pageInfo":{"hasNextPage":true,"endCursor":"page-2"}}}}),
            serde_json::json!({"data":{"comments":{"nodes":[{"id":"two","createdAt":"1970-01-01T00:00:20Z","body":"follow-up"}],"pageInfo":{"hasNextPage":false,"endCursor":null}}}}),
            serde_json::json!({"data":{"comments":{"nodes":[],"pageInfo":{"hasNextPage":false,"endCursor":null}}}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint).unwrap();
        assert_eq!(
            source.latest_author_comment("native-lane-author").unwrap(),
            Some(20)
        );
        assert_eq!(source.latest_author_comment("other-author").unwrap(), None);
        let requests = server.join().unwrap();
        assert_eq!(requests[0]["variables"]["author"], "native-lane-author");
        assert!(
            requests[0]["query"]
                .as_str()
                .unwrap()
                .contains("user:{id:{eq:$author}}")
        );
        assert_eq!(requests[1]["variables"]["after"], "page-2");
    }

    fn mock_linear(responses: Vec<Value>) -> (String, JoinHandle<Vec<Value>>) {
        mock_linear_http(
            responses
                .into_iter()
                .map(|body| (200, Vec::new(), body))
                .collect(),
        )
    }

    #[test]
    fn workspace_initiatives_follow_recorded_pages() {
        let first: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/linear/initiative-page-one.json"
        ))
        .expect("decode first recorded initiative page");
        let second: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/linear/initiative-page-two.json"
        ))
        .expect("decode second recorded initiative page");
        let (endpoint, server) = mock_linear(vec![first, second]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");
        let initiatives = source.fetch_initiatives().expect("all initiative pages");
        let requests = server.join().expect("mock server");
        assert_eq!(
            initiatives
                .iter()
                .map(|item| item.name.as_str())
                .collect::<Vec<_>>(),
            ["QSL Core", "QSL Ecosystem"]
        );
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0]["variables"]["first"], INITIATIVE_PAGE_SIZE);
        assert!(requests[0]["variables"]["after"].is_null());
        assert_eq!(requests[1]["variables"]["after"], "cursor-core");
    }

    #[test]
    #[trace("FR-076-AC-29")]
    fn full_workspace_refresh_counts_every_paginated_linear_request() {
        let project_page = |has_next: bool, cursor: Option<String>| {
            serde_json::json!({
                "data": { "projects": {
                    "nodes": [],
                    "pageInfo": { "hasNextPage": has_next, "endCursor": cursor }
                }}
            })
        };
        let mut responses = (0..60)
            .map(|index| project_page(true, Some(format!("project-cursor-{index}"))))
            .collect::<Vec<_>>();
        responses.push(project_page(false, None));
        responses.push(serde_json::json!({
            "data": { "issues": {
                "nodes": [],
                "pageInfo": { "hasNextPage": false, "endCursor": null }
            }}
        }));

        let (endpoint, server) = mock_linear(responses);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint).unwrap();
        source
            .fetch_workspace()
            .expect("complete paginated snapshot");
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 62);
        assert_eq!(requests[0]["variables"]["after"], Value::Null);
        assert_eq!(requests[60]["variables"]["after"], "project-cursor-59");
        assert!(
            requests[61]["query"]
                .as_str()
                .unwrap()
                .contains("WorkspaceIssues")
        );
    }

    #[test]
    #[trace("FR-076-AC-29")]
    fn controller_request_total_drops_from_paginated_refresh_to_review_reads() {
        let issue_page = |nodes: Value| {
            serde_json::json!({
                "data": { "issues": {
                    "nodes": nodes,
                    "pageInfo": { "hasNextPage": false, "endCursor": null }
                }}
            })
        };
        let workspace_pages = |project_page_count: usize| {
            let project_page = |has_next: bool, cursor: Option<String>| {
                serde_json::json!({
                    "data": { "projects": {
                        "nodes": [],
                        "pageInfo": { "hasNextPage": has_next, "endCursor": cursor }
                    }}
                })
            };
            let mut responses = (0..project_page_count)
                .map(|index| project_page(true, Some(format!("project-cursor-{index}"))))
                .collect::<Vec<_>>();
            responses.push(project_page(false, None));
            responses.push(issue_page(serde_json::json!([])));
            responses
        };
        let review_response = || {
            serde_json::json!({
                "data": { "comments": {
                    "nodes": [],
                    "pageInfo": { "hasNextPage": false, "endCursor": null }
                }}
            })
        };
        let stale_by = crate::cache::ordinary_ttl().unwrap() + 1;
        let make_source = |responses: Vec<Value>| {
            let dated = |response| {
                let date = ("Date", http_date(system_seconds()));
                (200, vec![date], response)
            };
            let (endpoint, server) = mock_linear_http(responses.into_iter().map(dated).collect());
            (
                LinearGraphQlSource::with_endpoint("fixture", endpoint).unwrap(),
                server,
            )
        };

        let pull_json = serde_json::json!({
            "data": { "repository": { "pullRequests": {
                "nodes": [{
                    "number": 42,
                    "url": "https://github.com/example-org/example-repo/pull/42",
                    "title": "EX-1 fixture pull request",
                    "body": "",
                    "headRefName": "fixture",
                    "headRefOid": "head-42",
                    "isDraft": false,
                    "mergeable": "MERGEABLE",
                    "createdAt": "2026-01-01T00:00:00Z",
                    "mergedAt": null,
                    "updatedAt": "2026-01-01T00:00:00Z",
                    "headRepository": { "nameWithOwner": "example-org/example-repo" },
                    "timelineItems": { "nodes": [] }
                }],
                "pageInfo": { "hasNextPage": false, "endCursor": null }
            }}}
        })
        .to_string();
        let github_reads = || {
            let (address, server) = crate::fleet::github::fixture::serve(vec![
                pull_json.clone(),
                pull_json.clone(),
                "[]".to_owned(),
            ]);
            (
                crate::fleet::github::PullRequestReads::new(
                    &format!("http://{address}/graphql"),
                    Some("fixture-token".to_owned()),
                    std::time::Duration::from_secs(10),
                ),
                server,
            )
        };

        // Seed one shared cache page set, then measure a stale-cache controller run through
        // Live::observed. The full refresh contributes 62 actual HTTP requests plus the
        // tracker's time, the read of new review records and the search for the older pull request.
        let mut before_responses = workspace_pages(0);
        before_responses.push(review_response());
        before_responses.push(review_response());
        before_responses.push(review_response());
        before_responses.extend(workspace_pages(60));
        let (before_source, before_server) = make_source(before_responses);
        let before_clock = TestClock(Arc::new(std::sync::atomic::AtomicI64::new(1_767_225_600)));
        let before_dir = tempfile::tempdir().unwrap();
        let before_path = before_dir.path().join("cache.sqlite3");
        let mut seed =
            ReadService::with_clock(before_source.clone(), &before_path, before_clock.clone())
                .unwrap();
        seed.workspace_snapshot().unwrap();
        drop(seed);
        before_clock
            .0
            .fetch_add(stale_by, std::sync::atomic::Ordering::Relaxed);
        let before_request_start = before_source.metrics_start();
        let (before_github, before_github_server) = github_reads();
        let baseline = crate::plan::observe::Live::new(
            "FPC".to_owned(),
            vec!["example-org/example-repo".to_owned()],
            Some(
                crate::flow::pack::Pack::load(std::path::Path::new(
                    "tests/fixtures/plan-packs/change",
                ))
                .unwrap(),
            ),
            crate::plan::document::Plan::default(),
            i64::MAX,
        )
        .with_linear_source(before_source.clone())
        .with_tracker_cache_path(before_path.clone())
        .with_github_reads(before_github);
        let baseline_result = baseline.observed();
        assert!(
            baseline_result.is_ok(),
            "baseline controller observation failed: {:?}",
            baseline_result.as_ref().err()
        );
        let baseline_controller_requests = before_source
            .metrics
            .requests
            .load(std::sync::atomic::Ordering::Relaxed)
            .saturating_sub(before_request_start.0);
        before_github_server.join().unwrap();
        let before_requests = before_server.join().unwrap();
        assert_eq!(baseline_controller_requests, 65);
        assert_eq!(
            before_requests.len(),
            67,
            "two cache seed requests plus 65 controller requests"
        );

        // The controller reads the same stale cache without refreshing or querying review records.
        let mut after_responses = workspace_pages(0);
        let stale_closed_issue = serde_json::json!({
            "id": "issue-ex-1",
            "identifier": "EX-1",
            "title": "Closed fixture issue",
            "description": null,
            "priority": 0.0,
            "sortOrder": 0.0,
            "createdAt": "2026-01-01T00:00:00Z",
            "updatedAt": "2026-01-01T00:00:00Z",
            "state": { "name": "Done", "type": "completed" },
            "team": { "key": "EX" },
            "assignee": null,
            "project": null,
            "projectMilestone": null,
            "parent": null,
            "relations": { "nodes": [], "pageInfo": { "hasNextPage": false, "endCursor": null } },
            "inverseRelations": { "nodes": [], "pageInfo": { "hasNextPage": false, "endCursor": null } },
            "attachments": { "nodes": [], "pageInfo": { "hasNextPage": false, "endCursor": null } },
            "labels": { "nodes": [], "pageInfo": { "hasNextPage": false, "endCursor": null } }
        });
        *after_responses.last_mut().unwrap() = issue_page(serde_json::json!([stale_closed_issue]));
        let (after_source, after_server) = make_source(after_responses);
        let after_clock = TestClock(Arc::new(std::sync::atomic::AtomicI64::new(1_767_225_600)));
        let after_dir = tempfile::tempdir().unwrap();
        let after_path = after_dir.path().join("cache.sqlite3");
        let mut seed =
            ReadService::with_clock(after_source.clone(), &after_path, after_clock.clone())
                .unwrap();
        seed.workspace_snapshot().unwrap();
        drop(seed);
        after_clock
            .0
            .fetch_add(stale_by, std::sync::atomic::Ordering::Relaxed);
        let after_request_start = after_source.metrics_start();
        let (after_github, after_github_server) = github_reads();
        let due_plan = crate::plan::document::Plan {
            changes: vec![crate::plan::document::Change {
                ticket: "EX-1".to_owned(),
                repository: "example-org/example-repo".to_owned(),
                radius: None,
                status: crate::plan::document::Status {
                    lifecycle: "EXAMPLE-JOB".to_owned(),
                    state: "Checking".to_owned(),
                    since_ms: 1_767_225_600_000,
                    lane: None,
                    wait: None,
                    ended: false,
                },
            }],
            ..Default::default()
        };
        let controller = crate::plan::observe::Live::new(
            "FPC".to_owned(),
            vec!["example-org/example-repo".to_owned()],
            Some(
                crate::flow::pack::Pack::load(std::path::Path::new(
                    "tests/fixtures/plan-packs/change",
                ))
                .unwrap(),
            ),
            due_plan.clone(),
            i64::MAX,
        )
        .for_controller()
        .with_linear_source(after_source.clone())
        .with_tracker_cache_path(after_path.clone())
        .with_github_reads(after_github);
        let mut pack =
            crate::flow::pack::Pack::load(std::path::Path::new("tests/fixtures/plan-packs/change"))
                .unwrap();
        pack.operations.get_mut("finish").unwrap().when =
            [("closed".to_owned(), true)].into_iter().collect();
        let original_lifecycle_json =
            std::fs::read_to_string(pack.lifecycle_file.as_ref().unwrap()).unwrap();
        let lifecycle_json =
            original_lifecycle_json.replace("\"guard\": \"FinishOnlyChecked\"", "\"guard\": null");
        assert_ne!(lifecycle_json, original_lifecycle_json);
        let unguarded_lifecycle_path = after_dir.path().join("unguarded-lifecycle.json");
        std::fs::write(&unguarded_lifecycle_path, lifecycle_json).unwrap();
        pack.lifecycle_file = Some(unguarded_lifecycle_path);
        let lifecycle = crate::plan::lifecycle::Lifecycle::load(&pack).unwrap();
        let rules = crate::plan::rules::Rules::from_kinds(
            [(
                crate::plan::document::Kind::Change,
                crate::plan::rules::KindRules { pack, lifecycle },
            )]
            .into_iter()
            .collect(),
            Box::new(crate::plan::rules::Fsl(std::path::PathBuf::from("fsl"))),
        )
        .with_observations(Box::new(controller));
        let mut editor = crate::plan::edit::Editor::new(due_plan, &rules, "controller", "test", 0)
            .for_program("FPC");
        // The seeded stale cache says EX-1 is closed, which would make this unguarded move due.
        // The controller must reject that fact because the snapshot is stale.
        editor.controller().unwrap();
        assert!(editor.events().is_empty());
        assert_eq!(editor.plan.change("EX-1").unwrap().status.state, "Checking");
        let finish = editor
            .skipped
            .iter()
            .find(|skip| skip.operation == "finish")
            .expect("tracker-dependent finish was skipped");
        assert!(
            finish.reason.contains("closed") || finish.reason.contains("pull request"),
            "{finish:?}"
        );
        let cached_controller_requests = after_source
            .metrics
            .requests
            .load(std::sync::atomic::Ordering::Relaxed)
            .saturating_sub(after_request_start.0);
        after_github_server.join().unwrap();
        let after_requests = after_server.join().unwrap();
        assert_eq!(
            cached_controller_requests, 0,
            "a stale workspace snapshot is rejected without any tracker calls"
        );
        assert_eq!(
            after_requests.len(),
            2,
            "only the two cache seed requests should reach Linear"
        );
    }

    /// A tracker over HTTP that holds an empty workspace and `comments`, and answers any number
    /// of requests.
    fn comment_tracker(
        comments: Arc<std::sync::Mutex<Vec<crate::flow::review_evidence::tests::Comment>>>,
    ) -> LinearGraphQlSource {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}/graphql", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let request = read_request(&mut stream).0;
                let query = request["query"].as_str().unwrap();
                let empty = |name: &str| {
                    serde_json::json!({ name: { "nodes": [],
                        "pageInfo": { "hasNextPage": false, "endCursor": null } } })
                };
                let data = if query.contains("comments(") {
                    crate::flow::review_evidence::tests::answer(
                        &comments.lock().unwrap(),
                        query,
                        &request["variables"],
                    )
                } else if query.contains("query CompleteStates") {
                    serde_json::json!({ "issue": {
                        "id": "issue-1", "completedAt": "2026-01-01T00:00:00Z",
                        "state": { "type": "completed" }, "team": { "states": { "nodes": [] } },
                    } })
                } else if query.contains("projects(") {
                    empty("projects")
                } else {
                    empty("issues")
                };
                let body = serde_json::json!({ "data": data }).to_string();
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nDate: {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    http_date(system_seconds()),
                    body.len()
                )
                .unwrap();
            }
        });
        LinearGraphQlSource::with_endpoint("fixture", endpoint).unwrap()
    }

    fn review_of(number: u64, at: i64) -> crate::flow::review_evidence::tests::Comment {
        use crate::review::record;
        let marker = record::marker(
            &record::Provenance {
                repo: "example-org/example-repo".to_owned(),
                visibility: "private".to_owned(),
                quoin: "1.2.3".to_owned(),
                module: "spec-artifacts-process@v1.0.0".to_owned(),
                model: "fixture".to_owned(),
                run: "run-1".to_owned(),
            },
            "SR-001",
            &format!("{number:040x}"),
            &record::MarkerKind::Review {
                method: "code-review",
                lang: "rust",
                pr: &format!("example-repo#{number}"),
            },
        )
        .unwrap();
        let data = record::data_section(&record::ReviewData {
            clean: true,
            scope: Vec::new(),
            findings: Vec::new(),
            bindings: Vec::new(),
        })
        .unwrap();
        crate::flow::review_evidence::tests::Comment {
            id: format!("review-{number}"),
            ticket: format!("ticket-{number}"),
            created: at,
            updated: at,
            body: format!("{marker}\n\n**SR-001 · #{number} · PASS**\n\n{data}"),
        }
    }

    fn http_date(at: i64) -> String {
        chrono::DateTime::from_timestamp(at, 0)
            .unwrap()
            .format("%a, %d %b %Y %H:%M:%S GMT")
            .to_string()
    }

    fn system_seconds() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64
    }

    #[test]
    #[trace("FR-076-AC-29", "FR-076-AC-30", "FR-071-AC-15")]
    fn a_controller_run_costs_one_request_after_unrelated_work_in_the_program() {
        use crate::{
            flow::pack::{FactValue, time_text},
            request_runs::CONTROLLER_OBSERVATION_LIMIT,
        };
        let old = crate::drift::timestamp_epoch("2026-01-01T00:00:00Z").unwrap() as i64;
        let comments = Arc::new(std::sync::Mutex::new(
            (1..=680)
                .map(|number| review_of(number, old))
                .collect::<Vec<_>>(),
        ));
        let source = comment_tracker(Arc::clone(&comments));
        let dir = tempfile::tempdir().unwrap();
        let cache_path = dir.path().join("cache.sqlite3");
        ReadService::open(source.clone(), &cache_path)
            .unwrap()
            .workspace_snapshot()
            .unwrap();
        let node = |number: u64, created: i64| {
            serde_json::json!({
                "number": number,
                "url": format!("https://github.com/example-org/example-repo/pull/{number}"),
                "title": format!("EX-{number} fixture pull request"),
                "body": "",
                "headRefName": format!("fixture-{number}"),
                "headRefOid": format!("{number:040x}"),
                "isDraft": false,
                "mergeable": "MERGEABLE",
                "createdAt": time_text(created),
                "mergedAt": null,
                "updatedAt": time_text(created),
                "headRepository": null,
                "timelineItems": {"nodes": []}
            })
        };
        // One timer run: a new process, so nothing but the database is carried over. Gives the
        // tracker requests it made, the pull requests with a recorded review and those deferred.
        let run = |nodes: &[Value]| {
            let listing = serde_json::json!({"data":{"repository":{"pullRequests":{"nodes":nodes,"pageInfo":{"hasNextPage":false,"endCursor":null}}}}}).to_string();
            let (address, server) =
                crate::fleet::github::fixture::serve(vec![listing.clone(), listing]);
            let before = source.metrics_start().0;
            let controller = crate::plan::observe::Live::new(
                "FPC".to_owned(),
                vec!["example-org/example-repo".to_owned()],
                Some(
                    crate::flow::pack::Pack::load(std::path::Path::new(
                        "tests/fixtures/plan-packs/change",
                    ))
                    .unwrap(),
                ),
                crate::plan::document::Plan::default(),
                i64::MAX,
            )
            .for_controller()
            .with_linear_source(source.clone())
            .with_tracker_cache_path(cache_path.clone())
            .with_github_reads(crate::fleet::github::PullRequestReads::new(
                &format!("http://{address}/graphql"),
                Some("fixture-token".to_owned()),
                std::time::Duration::from_secs(10),
            ));
            let observed = controller.observed().as_ref().unwrap();
            let (mut reviewed, mut deferred) = (0, 0);
            for subject in &observed.subjects {
                match subject.facts.get("review_recorded") {
                    Some(fact) => {
                        reviewed += usize::from(fact.value == FactValue::Boolean(true));
                    }
                    None => {
                        let reason = &subject.missing["review_recorded"];
                        assert!(reason.contains("deferred"), "{reason}");
                        deferred += 1;
                    }
                }
            }
            assert_eq!(observed.deferred.reviews.len(), deferred);
            assert_eq!(
                crate::plan::observe::Observations::deferred(&controller).is_some(),
                deferred > 0
            );
            server.join().unwrap();
            (source.metrics_start().0 - before, reviewed, deferred)
        };

        let mut nodes = (1..=680)
            .map(|number| node(number, old))
            .collect::<Vec<_>>();
        // Reading 680 pull requests takes far more than one run may ask. Each run goes on where the
        // last one stopped, also when an older version empties its own review cache in between.
        let database = rusqlite::Connection::open(&cache_path).unwrap();
        database
            .execute_batch("CREATE TABLE workspace_review_records (key TEXT)")
            .unwrap();
        let mut answered = 0;
        let mut runs = 0;
        while answered < 680 {
            let (requests, reviewed, deferred) = run(&nodes);
            assert!(
                requests <= CONTROLLER_OBSERVATION_LIMIT as u64,
                "{requests}"
            );
            assert_eq!(
                reviewed + deferred,
                680,
                "a deferred review is never absent"
            );
            assert!(reviewed >= answered, "no answer is lost");
            answered = reviewed;
            database
                .execute_batch("DELETE FROM workspace_review_records")
                .unwrap();
            runs += 1;
        }
        // At least 68 searches and ticket reads, of which a run makes five.
        assert!((14..=25).contains(&runs), "{runs} runs");

        // Between two timer runs one merged pull request was touched, which moves it to the front
        // of GitHub's listing, and one was pushed to. Neither changes a review record.
        nodes.rotate_right(1);
        nodes[7]["headRefOid"] = Value::from("f".repeat(40));
        assert_eq!(run(&nodes), (1, 679, 0));

        // One pull request was opened and reviewed: only its ticket is read.
        let now = system_seconds();
        nodes.insert(0, node(681, now));
        comments.lock().unwrap().push(review_of(681, now));
        assert_eq!(run(&nodes), (2, 680, 0));
        assert_eq!(run(&nodes), (1, 680, 0));
    }

    #[test]
    #[trace("FR-076-AC-30")]
    fn every_client_of_a_run_spends_one_observation_limit_and_actions_are_not_held_back() {
        use crate::{
            request_runs::{BudgetScope, ObservationBudget},
            tracker::GraphQl,
        };
        let query = "query Projects { projects(first: 1) { nodes { id } } }";
        let ask = |source: &LinearGraphQlSource| source.call(query, serde_json::json!({}));
        let first = comment_tracker(Arc::default());
        let scope = BudgetScope::enter(ObservationBudget::new(2));
        // Made during the run, as a second reader of the controller makes its own.
        let second = comment_tracker(Arc::default());
        ask(&first).unwrap();
        ask(&second).unwrap();
        for source in [&first, &second] {
            let sent = source.metrics_start().0;
            let refused = ask(source).unwrap_err();
            assert!(refused.contains("limit of 2"), "{refused}");
            assert_eq!(source.metrics_start().0, sent, "nothing is sent");
        }
        ask(&second.clone().for_action()).unwrap();
        drop(scope);
        ask(&first).unwrap();
        assert!(ask(&second).is_err(), "a client of the run keeps its limit");
    }

    #[test]
    #[trace("FR-076-AC-30")]
    fn a_run_that_used_its_limit_still_closes_a_ticket_and_reads_that_it_is_closed() {
        use crate::{
            plan::observe::Observations,
            request_runs::{BudgetScope, ObservationBudget},
            tracker::{Completion, GraphQl},
        };
        let source = comment_tracker(Arc::default());
        let live = crate::plan::observe::Live::new(
            "FPC".to_owned(),
            Vec::new(),
            None,
            crate::plan::document::Plan::default(),
            0,
        )
        .with_linear_source(source.clone());
        let _scope = BudgetScope::enter(ObservationBudget::new(0));
        let observing = source.call("query Projects { projects { nodes { id } } }", Value::Null);
        assert!(observing.unwrap_err().contains("limit of 0"));
        let until = (system_seconds() + 60) * 1_000;
        assert_eq!(live.close_ticket("EX-1"), Ok(Completion::Already));
        assert_eq!(live.read_close("EX-1"), Ok(true));
        assert_eq!(
            live.close_ticket_before("EX-1", until),
            Ok(Completion::Already)
        );
        assert_eq!(source.metrics_start().0, 3);
    }

    #[test]
    #[trace("FR-071-AC-17")]
    fn an_answer_carries_the_time_linear_gives_and_none_when_it_gives_none() {
        use crate::tracker::GraphQl;
        let at = 1_798_000_000;
        for (date, wanted) in [
            (Some(http_date(at)), Some(at)),
            (Some("soon".to_owned()), None),
            (None, None),
        ] {
            let headers = date.map(|date| ("Date", date)).into_iter().collect();
            let body = serde_json::json!({"data": {"b": 1}});
            let (endpoint, server) = mock_linear_http(vec![(200, headers, body)]);
            let source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
            let answer = source.try_call("query A { b }", Value::Null).unwrap();
            server.join().unwrap();
            assert_eq!(answer.answered_at, wanted);
            assert_eq!(answer.data["b"], 1);
        }
    }

    #[test]
    #[trace("FR-066-AC-17", "FR-071-AC-15")]
    fn a_request_the_tracker_refuses_is_told_from_one_it_holds_back() {
        use crate::tracker::{CallFailure, GraphQl};
        let answer = |status: u16, code: &str| {
            let body = serde_json::json!({"errors": [{
                "message": "no", "extensions": {"code": code}}]});
            let (endpoint, server) = mock_linear_http(vec![(status, vec![], body)]);
            let source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
            let failure = source.try_call("query A { b }", Value::Null).unwrap_err();
            server.join().unwrap();
            (failure, source)
        };
        assert!(matches!(
            answer(400, "INVALID_INPUT").0,
            CallFailure::Refused(_)
        ));
        let (limited, source) = answer(400, "RATELIMITED");
        assert!(matches!(limited, CallFailure::Held(_)));
        // The local gate now holds the next request back, and sends nothing.
        let sent = source.metrics_start().0;
        let held = source.try_call("query A { b }", Value::Null).unwrap_err();
        assert!(matches!(held, CallFailure::Held(_)), "{held:?}");
        assert_eq!(source.metrics_start().0, sent);
    }

    #[test]
    #[trace("FR-071-AC-15")]
    fn concurrent_first_reads_of_review_evidence_share_one_tracker_burst() {
        let old = system_seconds() - 86_400;
        let comments = Arc::new(std::sync::Mutex::new(vec![review_of(1, old)]));
        let source = comment_tracker(comments);
        let dir = tempfile::tempdir().unwrap();
        let cache_path = dir.path().join("cache.sqlite3");
        let pr = crate::fleet::github::ChangePullRequest {
            repository: "example-org/example-repo".to_owned(),
            number: 1,
            url: "https://github.com/example-org/example-repo/pull/1".to_owned(),
            title: "EX-1 fixture pull request".to_owned(),
            body: String::new(),
            head_ref: "fixture".to_owned(),
            head: "1".repeat(40),
            head_repository: Some("example-org/example-repo".to_owned()),
            draft: false,
            conflicting: Some(false),
            created_at: old,
            merged_at: None,
            draft_change: None,
            updated_at: old,
        };
        let before = source.metrics_start().0;
        let gate = std::sync::Barrier::new(2);
        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| {
                    gate.wait();
                    let found = crate::flow::sources::kept_reviews(
                        &source,
                        std::slice::from_ref(&pr),
                        false,
                        Some(&cache_path),
                    )
                    .unwrap()
                    .0;
                    assert_eq!(found["ticket-1"].reviews.len(), 1);
                });
            }
        });
        assert_eq!(
            source.metrics_start().0 - before,
            5,
            "the time, updates, search and ticket for the first caller, updates for the second"
        );
    }

    #[test]
    fn priority_goal_history_fetch_covers_cross_team_goal_interval() {
        let start = crate::drift::timestamp_epoch("2026-10-01T00:00:00Z")
            .expect("valid priority history start");
        let window_start = crate::drift::timestamp_epoch("2026-10-19T00:00:00Z")
            .expect("valid general window start");
        assert!(
            should_fetch_issue_history(
                Some("2026-10-01T00:00:00Z"),
                false,
                false,
                window_start,
                Some(start),
            )
            .expect("valid timestamp")
        );
        assert!(
            should_fetch_issue_history(
                Some("2026-10-05T00:00:00Z"),
                false,
                false,
                window_start,
                Some(start),
            )
            .expect("valid timestamp")
        );
        assert!(
            !should_fetch_issue_history(
                Some("2026-09-30T23:59:59Z"),
                false,
                false,
                window_start,
                Some(start),
            )
            .expect("valid timestamp")
        );
        assert!(
            should_fetch_issue_history(None, false, false, window_start, Some(start),)
                .expect("missing updated time is fetched conservatively")
        );
        assert!(
            should_fetch_issue_history(
                Some("2020-01-01T00:00:00Z"),
                true,
                false,
                window_start,
                None,
            )
            .expect("goal history is always fetched")
        );
    }

    pub(crate) type MockResponse = (u16, Vec<(&'static str, String)>, Value);

    #[trace("FR-029-AC-4", "FR-029-AC-8", "FR-029-AC-9")]
    #[test]
    fn department_native_state_http_pages_retain_real_creation_context_and_refuse_partial_history()
    {
        let created = "2027-01-15T07:58:10Z";
        let page = |nodes: Value, next: bool| serde_json::json!({"data":{"issue":{"createdAt":created,"state":{"id":"A"},"history":{"nodes":nodes,"pageInfo":{"hasNextPage":next,"endCursor":if next{Some("next")}else{None}}}}}});
        let first = page(
            serde_json::json!([{"id":"b1","createdAt":"2027-01-15T07:58:30Z","fromState":{"id":"A"},"toState":{"id":"B"}}]),
            true,
        );
        let last = page(
            serde_json::json!([{"id":"a1","createdAt":"2027-01-15T07:58:40Z","fromState":{"id":"B"},"toState":{"id":"A"}},{"id":"b2","createdAt":"2027-01-15T07:58:50Z","fromState":{"id":"A"},"toState":{"id":"B"}},{"id":"a2","createdAt":"2027-01-15T07:59:00Z","fromState":{"id":"B"},"toState":{"id":"A"}}]),
            false,
        );
        let scope = crate::retro::department::Scope::default();
        let (endpoint, server) =
            mock_linear_http(vec![(200, vec![], first.clone()), (200, vec![], last)]);
        let source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
        let rows = source
            .fetch_department_state_events("issue-a", &scope, "2027-01-15T08:00:00Z")
            .unwrap();
        assert_eq!(server.join().unwrap().len(), 2);
        assert_eq!(rows.len(), 5);
        let context = rows
            .iter()
            .find(|row| row.event_id == "linear:issue:issue-a:created")
            .unwrap();
        assert_eq!(context.event_at.as_deref(), Some(created));
        assert_eq!(
            context.fact,
            crate::retro::department::Fact::State(crate::retro::department::StateFact {
                state: "A".into()
            })
        );
        assert_eq!(context.sequence, None);
        let (endpoint, server) = mock_linear_http(vec![
            (200, vec![], first),
            (200, vec![], serde_json::json!({"data":{"issue":null}})),
        ]);
        let source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
        assert!(
            source
                .fetch_department_state_events("issue-a", &scope, "2027-01-15T08:00:00Z")
                .unwrap_err()
                .contains("last page")
        );
        assert_eq!(server.join().unwrap().len(), 2);
    }

    pub(crate) fn mock_linear_http(
        responses: Vec<MockResponse>,
    ) -> (String, JoinHandle<Vec<Value>>) {
        timed_linear(responses, None)
    }

    fn timed_linear(
        responses: Vec<MockResponse>,
        clock: Option<TestClock>,
    ) -> (String, JoinHandle<Vec<Value>>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind mock Linear endpoint");
        let endpoint = format!(
            "http://{}/graphql",
            listener.local_addr().expect("local addr")
        );
        let server = std::thread::spawn(move || {
            let mut requests = Vec::new();
            for (status, headers, response) in responses {
                let (mut stream, _) = listener.accept().expect("accept GraphQL request");
                requests.push(read_request(&mut stream).0);
                if let Some(now) = &clock {
                    now.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
                let body = serde_json::to_vec(&response).expect("encode GraphQL response");
                write!(
                    stream,
                    "HTTP/1.1 {status} Response\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n",
                    body.len()
                )
                .expect("write response headers");
                for (name, value) in headers {
                    write!(stream, "{name}: {value}\r\n").expect("write quota header");
                }
                stream.write_all(b"\r\n").expect("end headers");
                stream.write_all(&body).expect("write response body");
            }
            requests
        });
        (endpoint, server)
    }

    #[test]
    #[trace("FR-088-AC-6", "FR-030-AC-3")]
    fn repeated_workspace_continuation_keeps_the_last_complete_interval_until_retry() {
        use serde_json::json;
        let page =
            |nodes: Value| json!({"nodes":nodes,"pageInfo":{"hasNextPage":false,"endCursor":null}});
        let known = json!({"id":"p1","name":"known","description":"Goal","priority":2,"sortOrder":1.0,
            "updatedAt":"2026-11-20T00:00:00Z","status":{"name":"Started","type":"started"},
            "teams":page(json!([{"key":"SWM"}])),"projectMilestones":page(json!([])),"initiatives":page(json!([]))});
        let projects = json!({"data":{"projects":page(json!([]))}});
        let issues = json!({"data":{"issues":page(json!([]))}});
        let repeated = json!({"data":{"issues":{"nodes":[],"pageInfo":{"hasNextPage":true,"endCursor":"again"}}}});
        let clock = TestClock(Arc::new(std::sync::atomic::AtomicI64::new(1_800_000_000)));
        let replies = vec![
            json!({"data":{"projects":page(json!([known]))}}),
            issues.clone(),
            projects.clone(),
            repeated.clone(),
            repeated,
            projects,
            issues,
            json!({"data":{"initiatives":page(json!([]))}}),
        ];
        let (endpoint, server) = timed_linear(
            replies.into_iter().map(|v| (200, vec![], v)).collect(),
            Some(clock.clone()),
        );
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("cache.sqlite");
        let source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
        let mut reader = ReadService::with_clock(source, &db, clock.clone()).unwrap();
        let before = reader.workspace_snapshot().unwrap();
        assert_eq!(before.fetched_at, 1_800_000_000);
        assert_eq!(reader.force_refresh_workspace().unwrap(), before);
        assert!(reader.cache_freshness().unwrap().stale);
        assert_eq!(
            reader.cached_workspace_snapshot().unwrap(),
            Some(before.clone())
        );
        let bound = clock.now_epoch_seconds();
        let after = reader.force_refresh_workspace().unwrap();
        assert_eq!(after.projects, before.projects);
        assert_eq!(after.fetched_at, bound);
        assert!(clock.now_epoch_seconds() > bound);
        let requests = server.join().unwrap();
        assert_eq!(requests[4]["variables"]["after"], "again");
        let since = chrono::DateTime::from_timestamp(before.fetched_at - 60, 0)
            .unwrap()
            .to_rfc3339();
        for request in &requests[2..] {
            assert_eq!(request["variables"]["filter"]["updatedAt"]["gte"], since);
        }
        let db = rusqlite::Connection::open(db).unwrap();
        let sends: usize = db
            .query_row(
                "SELECT COUNT(*) FROM source_attempts WHERE dispatched IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(sends, requests.len());
    }

    #[test]
    #[trace("FR-050-AC-2", "FR-031-AC-8")]
    fn host_check_is_one_fenced_physical_request() {
        let (endpoint, server) = mock_linear_http(vec![(401, vec![], serde_json::json!({}))]);
        let dir = tempfile::tempdir().unwrap();
        let mut source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
        source.quota_path = dir.path().join("quota.sqlite");
        assert_eq!(source.auth_status().unwrap(), 401);
        assert_eq!(server.join().unwrap().len(), 1);
        let db = rusqlite::Connection::open(source.quota_path).unwrap();
        assert_eq!(
            db.query_row(
                "SELECT count(*) FROM source_attempt_events WHERE kind IN ('E232','E224')",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            2
        );
    }

    #[test]
    #[trace("FR-066-AC-13")]
    fn review_post_source_records_program_and_lane_for_reads_and_mutations() {
        let (endpoint, server) = mock_linear_http(vec![
            (200, vec![], serde_json::json!({"data": {"ok": true}})),
            (200, vec![], serde_json::json!({"data": {"ok": true}})),
        ]);
        let directory = tempfile::tempdir().unwrap();
        let mut source = LinearGraphQlSource::with_endpoint("fixture-only", endpoint).unwrap();
        source.quota_path = directory.path().join("quota.sqlite3");
        let identity = crate::quota::RequestCaller {
            command: "review.post".into(),
            program: Some("AIDLC".into()),
            lane: Some("draco:aidlc:aidlc-lead".into()),
        };
        let source = source.with_request_caller(identity.clone());
        source.request::<Value, _>("query Test { ok }", ()).unwrap();
        source
            .request::<Value, _>("mutation Test { ok }", ())
            .unwrap();
        assert_eq!(server.join().unwrap().len(), 2);
        let gate = crate::quota::QuotaGate::open(
            &source.quota_path,
            &crate::quota::QuotaConfig::default(),
        )
        .unwrap();
        let callers = gate.request_caller_counts_last_hour().unwrap();
        assert_eq!(callers.len(), 1);
        assert_eq!(callers[0].command, identity.command);
        assert_eq!(callers[0].program, identity.program);
        assert_eq!(callers[0].lane, identity.lane);
        assert_eq!(callers[0].requests, 2);
    }

    fn read_request(stream: &mut TcpStream) -> (Value, String) {
        let mut bytes = Vec::new();
        let mut buffer = [0_u8; 4096];
        let (header_end, content_length) = loop {
            let count = stream.read(&mut buffer).expect("read request");
            assert_ne!(count, 0, "request ended before headers completed");
            bytes.extend_from_slice(&buffer[..count]);
            if let Some(header_end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
                let header_text = String::from_utf8_lossy(&bytes[..header_end]);
                let content_length = header_text
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().expect("content length"))
                    })
                    .expect("Content-Length header");
                break (header_end + 4, content_length);
            }
        };
        while bytes.len() < header_end + content_length {
            let count = stream.read(&mut buffer).expect("read request body");
            assert_ne!(count, 0, "request ended before body completed");
            bytes.extend_from_slice(&buffer[..count]);
        }
        let headers = String::from_utf8_lossy(&bytes[..header_end]).into_owned();
        let body = serde_json::from_slice(&bytes[header_end..header_end + content_length])
            .expect("decode GraphQL request");
        (body, headers)
    }

    fn satisfy_unused_mock_requests(endpoint: &str, count: usize) {
        let authority = endpoint
            .strip_prefix("http://")
            .and_then(|value| value.strip_suffix("/graphql"))
            .expect("mock endpoint authority");
        let body = br#"{"query":"mock shutdown","variables":{}}"#;
        for _ in 0..count {
            if let Ok(mut stream) = TcpStream::connect(authority) {
                let _ = write!(
                    stream,
                    "POST /graphql HTTP/1.1\r\nHost: {authority}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(body);
            }
        }
    }

    fn connection(nodes: Value) -> Value {
        serde_json::json!({
            "nodes": nodes,
            "pageInfo": {"hasNextPage": false, "endCursor": null}
        })
    }

    fn relation_page(nodes: Vec<Value>, has_next: bool, cursor: Value) -> Value {
        serde_json::json!({"nodes": nodes, "pageInfo": {"hasNextPage": has_next, "endCursor": cursor}})
    }

    fn blocking_relation(source: &str, target: &str) -> Value {
        serde_json::json!({"type": "blocks", "issue": {"id": source}, "relatedIssue": {"id": target}})
    }

    fn relation_issue(id: &str) -> Value {
        serde_json::json!({
            "id": id, "identifier": id, "title": id, "description": null,
            "priority": 2.0, "sortOrder": 1.0, "state": {"name": "Specced", "type": "started"},
            "team": {"key": "SWM"}, "project": null,
            "relations": connection(serde_json::json!([])),
            "inverseRelations": connection(serde_json::json!([]))
        })
    }

    fn relation_responses(issue: Value, pages: Vec<Value>) -> Vec<Value> {
        let mut responses = vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([issue]))}}),
        ];
        responses.extend(pages);
        responses
    }

    #[trace("FR-011-AC-3", "FR-011-AC-5", "FR-011-AC-6", "FR-004-AC-8")]
    #[test]
    fn workspace_relations_paginate_both_directions_and_deduplicate_stable_endpoints() {
        let mut issue = relation_issue("hub");
        issue["relations"] = relation_page(
            vec![blocking_relation("hub", "dependent")],
            true,
            serde_json::json!("out-1"),
        );
        issue["inverseRelations"] = relation_page(
            vec![blocking_relation("first", "hub")],
            true,
            serde_json::json!("in-1"),
        );
        let outgoing = relation_page(
            vec![blocking_relation("hub", "dependent")],
            false,
            Value::Null,
        );
        let incoming: Vec<_> = (0..101)
            .rev()
            .map(|index| blocking_relation(&format!("blocker-{index:03}"), "hub"))
            .collect();
        let pages = vec![
            outgoing,
            relation_page(incoming[..50].to_vec(), true, serde_json::json!("in-2")),
            relation_page(incoming[50..100].to_vec(), true, serde_json::json!("in-3")),
            relation_page(vec![incoming[100].clone(), blocking_relation("first", "hub"), serde_json::json!({"type": "related", "issue": {"id": "ignored"}, "relatedIssue": {"id": "hub"}})], false, Value::Null),
        ].into_iter().map(|page| serde_json::json!({"data": {"issue": {"relations": page}}})).collect();
        let (endpoint, server) = mock_linear(relation_responses(issue, pages));
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint).unwrap();
        let snapshot = source.fetch_workspace().expect("complete relation pages");
        let expected: Vec<_> = (0..101)
            .map(|index| IssueId(format!("blocker-{index:03}")))
            .chain([IssueId("first".to_owned())])
            .collect();
        assert_eq!(snapshot.issues[0].blocked_by, expected);
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 6);
        assert_eq!(requests[1]["variables"]["first"], 50);
        assert_eq!(requests[1]["variables"]["relationFirst"], 10);
        for (request, cursor) in requests[2..].iter().zip(["out-1", "in-1", "in-2", "in-3"]) {
            assert_eq!(request["variables"]["id"], "hub");
            assert_eq!(request["variables"]["after"], cursor);
            assert_eq!(request["variables"]["first"], 50);
        }
        assert!(
            requests[2]["query"]
                .as_str()
                .unwrap()
                .contains("relations(first:")
        );
        assert!(
            requests[3]["query"]
                .as_str()
                .unwrap()
                .contains("relations: inverseRelations(first:")
        );
    }

    #[trace("FR-011-AC-5", "FR-004-AC-3")]
    #[test]
    fn workspace_relations_refuse_incomplete_pages_without_caching_partial_snapshots() {
        for incoming in [false, true] {
            for failure in [
                "missing",
                "blank",
                "repeated",
                "malformed",
                "graphql",
                "missing-issue",
                "missing-connection",
            ] {
                let mut issue = relation_issue("hub");
                let field = if incoming {
                    "inverseRelations"
                } else {
                    "relations"
                };
                issue[field] = relation_page(
                    vec![blocking_relation("first", "hub")],
                    true,
                    serde_json::json!("start"),
                );
                let later = match failure {
                    "graphql" => serde_json::json!({"errors": [{"message": "later page failed"}]}),
                    "missing-issue" => serde_json::json!({"data": {"issue": null}}),
                    "missing-connection" => serde_json::json!({"data": {"issue": {}}}),
                    _ => {
                        let cursor = match failure {
                            "missing" => Value::Null,
                            "blank" => serde_json::json!("  "),
                            "repeated" => serde_json::json!("start"),
                            "malformed" => serde_json::json!(42),
                            _ => unreachable!(),
                        };
                        serde_json::json!({"data": {"issue": {"relations": relation_page(vec![], true, cursor)}}})
                    }
                };
                let mut responses = relation_responses(issue, vec![later]);
                responses.extend(relation_responses(relation_issue("healthy"), vec![]));
                let (endpoint, server) = mock_linear(responses);
                let source = LinearGraphQlSource::with_endpoint("test-key", endpoint).unwrap();
                let directory = tempfile::tempdir().unwrap();
                let mut service =
                    ReadService::open(source, &directory.path().join("cache.sqlite3")).unwrap();
                let error = service
                    .workspace_snapshot()
                    .expect_err("partial relations must fail");
                match failure {
                    "missing" => assert!(matches!(error, Error::MissingCursor)),
                    "blank" | "repeated" => assert!(matches!(error, Error::InvalidCursor { .. })),
                    "malformed" | "missing-connection" => {
                        assert!(matches!(error, Error::LinearDecode(_)))
                    }
                    "graphql" => assert!(matches!(error, Error::GraphQl { .. })),
                    "missing-issue" => assert!(matches!(error, Error::MissingWorkspaceData)),
                    _ => unreachable!(),
                }
                let complete = service
                    .workspace_snapshot()
                    .expect("retry must refresh rather than use partial cache");
                assert_eq!(complete.issues.len(), 1);
                assert_eq!(complete.issues[0].id, IssueId("healthy".to_owned()));
                assert_eq!(server.join().unwrap().len(), 5);
            }
        }
    }

    #[trace("FR-011-AC-3", "FR-011-AC-5", "FR-011-AC-6")]
    #[test]
    fn paginated_relations_preserve_transitive_scope_blocker_order() {
        let mut hub = relation_issue("hub");
        hub["relations"] = relation_page(vec![], true, serde_json::json!("out"));
        hub["inverseRelations"] = relation_page(vec![], true, serde_json::json!("in"));
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([hub, relation_issue("dependent"), relation_issue("prerequisite")]))}}),
            serde_json::json!({"data": {"issue": {"relations": connection(serde_json::json!([blocking_relation("hub", "dependent")]))}}}),
            serde_json::json!({"data": {"issue": {"relations": connection(serde_json::json!([blocking_relation("prerequisite", "hub")]))}}}),
        ]);
        let directory = tempfile::tempdir().unwrap();
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint).unwrap();
        let mut service =
            ReadService::open(source, &directory.path().join("cache.sqlite3")).unwrap();
        let selection = crate::ScopeSelectors {
            issues: vec!["dependent".to_owned()],
            ..Default::default()
        };
        let expansion = service
            .scope_expand(&selection)
            .expect("complete blocker closure");
        assert_eq!(
            expansion.blocker_layers,
            vec![
                vec!["prerequisite".to_owned()],
                vec!["hub".to_owned()],
                vec!["dependent".to_owned()]
            ]
        );
        assert_eq!(service.scope_expand(&selection).unwrap(), expansion);
        assert_eq!(server.join().unwrap().len(), 4);
    }

    fn project_status_response() -> Value {
        serde_json::json!({"data": {"project": {"id": "project-id", "status": {"team": null}}}})
    }

    fn project_statuses_response() -> Value {
        serde_json::json!({"data": {"projectStatuses": connection(serde_json::json!([
            {"id": "823c10d9-99c0-44ab-bb7a-26a453d3412f", "name": "In Progress", "type": "started", "team": null},
            {"id": "aa78afd2-2630-412e-82af-45e504471946", "name": "Paused", "type": "planned", "team": null},
            {"id": "planned-id", "name": "Planned", "type": "planned", "team": null}
        ]))}})
    }

    fn update_response() -> Value {
        serde_json::json!({"data": {"projectUpdate": {"success": true, "project": {"id": "project-id"}}}})
    }

    #[test]
    #[trace("FR-061-AC-4")]
    fn automation_start_requires_live_version_claim_and_linear_readback() {
        let status = |name: &str, kind: &str| {
            serde_json::json!({"data":{"project":{
                "id":"project-id","updatedAt":"stamp","status":{"name":name,"type":kind,"team":null}
            }}})
        };
        let (endpoint, server) = mock_linear(vec![
            project_statuses_response(),
            status("Paused", "planned"),
            project_statuses_response(),
            status("Planned", "planned"),
            project_statuses_response(),
            status("Planned", "planned"),
            project_statuses_response(),
            status("Planned", "planned"),
            update_response(),
            status("In Progress", "started"),
            project_statuses_response(),
            status("Planned", "planned"),
            update_response(),
            status("Paused", "planned"),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint).unwrap();
        assert!(
            source
                .start_approved("project-id", "stamp", || panic!("paused"))
                .is_err()
        );
        assert!(
            source
                .start_approved("project-id", "stale", || panic!("old"))
                .is_err()
        );
        assert!(
            source
                .start_approved("project-id", "stamp", || Err("revoked".into()))
                .is_err()
        );
        source
            .start_approved("project-id", "stamp", || Ok(()))
            .unwrap();
        assert!(
            source
                .start_approved("project-id", "stamp", || Ok(()))
                .is_err()
        );
        let requests = server.join().unwrap();
        assert_eq!(
            requests
                .iter()
                .filter(|r| r["query"]
                    .as_str()
                    .unwrap()
                    .contains("mutation ProjectUpdate"))
                .count(),
            2
        );
    }

    #[test]
    fn status_mutations_discover_live_status_ids_and_write_only_status_id() {
        let (endpoint, server) = mock_linear(vec![
            project_status_response(),
            project_statuses_response(),
            update_response(),
            project_status_response(),
            project_statuses_response(),
            update_response(),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");

        source
            .set_project_status(
                &ProjectId("project-id".to_owned()),
                ProjectRunStatus::Started,
            )
            .expect("set Started");
        source
            .set_project_status(
                &ProjectId("project-id".to_owned()),
                ProjectRunStatus::Paused,
            )
            .expect("set Paused");

        let requests = server.join().expect("mock server");
        let updates = requests
            .iter()
            .filter(|request| {
                request["query"]
                    .as_str()
                    .is_some_and(|query| query.contains("mutation ProjectUpdate"))
            })
            .collect::<Vec<_>>();
        assert_eq!(updates.len(), 2);
        assert_eq!(
            updates[0]["variables"]["input"],
            serde_json::json!({
                "statusId": "823c10d9-99c0-44ab-bb7a-26a453d3412f"
            })
        );
        assert_eq!(
            updates[1]["variables"]["input"],
            serde_json::json!({
                "statusId": "aa78afd2-2630-412e-82af-45e504471946"
            })
        );
    }

    /// Trace: FR-011-AC-6, FR-012-AC-1
    #[test]
    fn decoded_started_project_snapshot_remains_in_next_queue() {
        let project = serde_json::json!({
            "id": "project-id", "identifier": "SWM-P1", "name": "Project", "description": "Goal",
            "content": null, "priority": 2, "sortOrder": 1.0, "targetDate": "2026-12-01",
            "status": {"name": "In Progress", "type": "started"},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "initiatives": connection(serde_json::json!([])),
            "projectMilestones": connection(serde_json::json!([{
                "id": "milestone-id", "name": "M1", "description": null, "sortOrder": 1.0,
                "targetDate": "2026-11-20"
            }]))
        });
        let issue = serde_json::json!({
            "id": "issue-id", "identifier": "SWM-3", "title": "Project ticket", "description": null,
            "priority": 2.0, "sortOrder": 1.0, "state": {"name": "Specced", "type": "started"}, "team": {"key": "SWM"},
            "project": {"id": "project-id"},
            "projectMilestone": {"id": "milestone-id"},
            "inverseRelations": connection(serde_json::json!([])),
            "relations": connection(serde_json::json!([]))
        });
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([project]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([issue]))}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");
        let cache_path = std::env::temp_dir().join(format!(
            "ix-board-linear-transport-{}.sqlite",
            std::process::id()
        ));
        let mut service = ReadService::open(source, &cache_path).expect("open read service");
        let queue = service.next("SWM").expect("read next queue");
        let snapshot = service.workspace_snapshot().expect("workspace snapshot");
        let requests = server.join().expect("mock server");
        let _ = std::fs::remove_file(cache_path);

        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0].identifier, "SWM-3");
        assert_eq!(queue[0].project, "SWM-P1");
        assert_eq!(
            snapshot.issues[0].project_milestone_id.as_deref(),
            Some("milestone-id")
        );
        assert_eq!(
            snapshot.projects[0].target_date.as_deref(),
            Some("2026-12-01")
        );
        assert_eq!(
            snapshot.projects[0].milestones[0].target_date.as_deref(),
            Some("2026-11-20")
        );
        assert_eq!(snapshot.issues[0].state_name, "Specced");
        assert_eq!(requests.len(), 2);
        assert!(
            requests[0]["query"]
                .as_str()
                .unwrap()
                .contains("projects(first:")
        );
        assert!(
            requests[0]["query"]
                .as_str()
                .unwrap()
                .contains("targetDate")
        );
        assert!(
            requests[1]["query"]
                .as_str()
                .unwrap()
                .contains("issues(first:")
        );
        assert!(
            requests[1]["query"]
                .as_str()
                .unwrap()
                .contains("projectMilestone { id name sortOrder targetDate project { id } }")
        );
        assert_eq!(requests[0]["variables"]["first"], PROJECT_PAGE_SIZE);
        assert_eq!(requests[1]["variables"]["first"], ISSUE_PAGE_SIZE);
        assert!(requests.iter().all(|request| {
            !request["query"]
                .as_str()
                .is_some_and(|query| query.contains("github"))
        }));
    }

    #[test]
    fn decoded_paused_project_snapshot_is_excluded_from_next_queue() {
        let project = serde_json::json!({
            "id": "project-id", "identifier": "SWM-P1", "name": "Project", "description": "Goal",
            "content": null, "priority": 2, "sortOrder": 1.0,
            "status": {"name": "Paused", "type": "planned"},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "initiatives": connection(serde_json::json!([])),
            "projectMilestones": connection(serde_json::json!([]))
        });
        let issue = serde_json::json!({
            "id": "issue-id", "identifier": "SWM-3", "title": "Project ticket", "description": null,
            "priority": 2.0, "sortOrder": 1.0, "state": {"name": "Specced", "type": "started"}, "team": {"key": "SWM"},
            "project": {"id": "project-id"},
            "inverseRelations": connection(serde_json::json!([])),
            "relations": connection(serde_json::json!([]))
        });
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([project]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([issue]))}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");
        let cache_path = std::env::temp_dir().join(format!(
            "ix-board-linear-paused-transport-{}.sqlite",
            std::process::id()
        ));
        let mut service = ReadService::open(source, &cache_path).expect("open read service");
        let queue = service.next("SWM").expect("read next queue");
        server.join().expect("mock server");
        let _ = std::fs::remove_file(cache_path);

        assert!(queue.is_empty());
    }

    #[test]
    /// FR-001-AC-2, FR-001-AC-4: verify Linear workflow type mapping and blocker completion.
    fn completed_type_unblocks_and_canceled_type_remains_unresolved() {
        let project = serde_json::json!({
            "id": "project-id", "identifier": "SWM-P1", "name": "Project", "description": "Goal",
            "content": null, "priority": 2, "sortOrder": 1.0,
            "status": {"name": "In Progress", "type": "started"},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "initiatives": connection(serde_json::json!([{ "id": "init", "identifier": "I-10", "name": "Delivery" }])),
            "projectMilestones": connection(serde_json::json!([]))
        });
        let completed_blocker = serde_json::json!({
            "id": "completed-blocker", "identifier": "SWM-2", "title": "Done prerequisite",
            "description": null, "priority": 2.0, "sortOrder": 1.0,
            "state": {"name": "Done", "type": "completed"}, "team": {"key": "SWM"},
            "project": null,
            "inverseRelations": connection(serde_json::json!([])),
            "relations": connection(serde_json::json!([{
                "type": "blocks", "issue": {"id": "completed-blocker"},
                "relatedIssue": {"id": "ready-ticket"}
            }]))
        });
        let canceled_blocker = serde_json::json!({
            "id": "canceled-blocker", "identifier": "SWM-5", "title": "Canceled prerequisite",
            "description": null, "priority": 2.0, "sortOrder": 2.0,
            "state": {"name": "Canceled", "type": "canceled"}, "team": {"key": "SWM"},
            "project": null,
            "inverseRelations": connection(serde_json::json!([])),
            "relations": connection(serde_json::json!([{
                "type": "blocks", "issue": {"id": "canceled-blocker"},
                "relatedIssue": {"id": "canceled-dependent"}
            }]))
        });
        let ready_ticket = serde_json::json!({
            "parent": {"id": "completed-blocker"}, "id": "ready-ticket", "identifier": "SWM-6", "title": "Now unblocked",
            "description": null, "priority": 2.0, "sortOrder": 3.0,
            "state": {"name": "Specced", "type": "started"}, "team": {"key": "SWM"},
            "project": {"id": "project-id"}, "inverseRelations": connection(serde_json::json!([])), "relations": connection(serde_json::json!([]))
        });
        let canceled_dependent = serde_json::json!({
            "id": "canceled-dependent", "identifier": "SWM-7", "title": "Still blocked",
            "description": null, "priority": 2.0, "sortOrder": 4.0,
            "state": {"name": "Specced", "type": "started"}, "team": {"key": "SWM"},
            "project": {"id": "project-id"}, "inverseRelations": connection(serde_json::json!([])), "relations": connection(serde_json::json!([]))
        });
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([project]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([
                completed_blocker,
                canceled_blocker,
                ready_ticket,
                canceled_dependent
            ]))}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");
        let cache_path = std::env::temp_dir().join(format!(
            "ix-board-linear-completed-transport-{}.sqlite",
            std::process::id()
        ));
        let mut service = ReadService::open(source, &cache_path).expect("open read service");
        let queue = service.next("SWM").expect("read next queue");
        let snapshot = service.workspace_snapshot().unwrap();
        assert_eq!(snapshot.projects[0].initiatives[0].id, "init");
        let child = snapshot
            .issues
            .iter()
            .find(|i| i.identifier == "SWM-6")
            .unwrap();
        assert_eq!(child.parent_id, Some(IssueId("completed-blocker".into())));
        assert_eq!(child.state_type, crate::WorkflowStateType::Started);
        assert!(snapshot.fetched_at > 0);
        server.join().expect("mock server");
        let _ = std::fs::remove_file(cache_path);

        assert_eq!(
            queue
                .iter()
                .map(|item| item.identifier.as_str())
                .collect::<Vec<_>>(),
            ["SWM-6"]
        );
    }

    #[test]
    fn pre_canonicalization_cache_with_done_blocker_is_refetched() {
        let cache_path = std::env::temp_dir().join(format!(
            "ix-board-linear-cache-version-{}.sqlite",
            std::process::id()
        ));
        let old_namespace = format!(
            "linear:v2:sha256:{:x}",
            Sha256::digest("test-key".as_bytes())
        );
        let stale_snapshot = WorkspaceSnapshot {
            fetched_at: 0,

            projects: vec![Project {
                initiatives: Vec::new(),

                id: ProjectId("project-id".to_owned()),
                identifier: Some("SWM-P1".to_owned()),
                name: "Project".to_owned(),
                updated_at: None,
                description: "Goal".to_owned(),
                content: None,
                status: "Started".to_owned(),
                status_name: None,
                status_category: ProjectStatusCategory::Unknown,
                priority: 2,
                sort_order: 1.0,
                target_date: None,
                team_keys: vec![TeamKey("SWM".to_owned())],
                milestones: Vec::new(),
            }],
            issues: vec![
                Issue {
                    parent_id: None,
                    state_type: crate::WorkflowStateType::Unstarted,

                    id: IssueId("blocker-id".to_owned()),
                    identifier: "SWM-2".to_owned(),
                    title: "Done blocker cached before canonicalization".to_owned(),
                    description: None,
                    state: "Done".to_owned(),
                    state_name: "Done".to_owned(),
                    team_key: TeamKey("SWM".to_owned()),
                    assignee_id: None,
                    assignee_name: None,
                    project_id: None,
                    project_milestone_id: None,
                    priority: 2.0,
                    sort_order: 1.0,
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
                Issue {
                    parent_id: None,
                    state_type: crate::WorkflowStateType::Unstarted,

                    id: IssueId("ready-ticket".to_owned()),
                    identifier: "SWM-6".to_owned(),
                    title: "Ready after refresh".to_owned(),
                    description: None,
                    state: "Specced".to_owned(),
                    state_name: "Specced".to_owned(),
                    team_key: TeamKey("SWM".to_owned()),
                    assignee_id: None,
                    assignee_name: None,
                    project_id: Some(ProjectId("project-id".to_owned())),
                    project_milestone_id: None,
                    priority: 2.0,
                    sort_order: 2.0,
                    blocked_by: vec![IssueId("blocker-id".to_owned())],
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
            ],
        };
        {
            let mut old_service = ReadService::open(
                CachedSnapshotSource {
                    namespace: old_namespace.clone(),
                    snapshot: stale_snapshot,
                },
                &cache_path,
            )
            .expect("open v2 cache seed service");
            assert!(
                old_service
                    .next("SWM")
                    .expect("read v2 cached queue")
                    .is_empty()
            );
        }

        let project = serde_json::json!({
            "id": "project-id", "identifier": "SWM-P1", "name": "Project", "description": "Goal",
            "content": null, "priority": 2, "sortOrder": 1.0,
            "status": {"name": "In Progress", "type": "started"},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "initiatives": connection(serde_json::json!([])),
            "projectMilestones": connection(serde_json::json!([]))
        });
        let blocker = serde_json::json!({
            "id": "blocker-id", "identifier": "SWM-2", "title": "Done blocker",
            "description": null, "priority": 2.0, "sortOrder": 1.0,
            "state": {"name": "Done", "type": "completed"}, "team": {"key": "SWM"},
            "project": null,
            "inverseRelations": connection(serde_json::json!([])),
            "relations": connection(serde_json::json!([{
                "type": "blocks", "issue": {"id": "blocker-id"},
                "relatedIssue": {"id": "ready-ticket"}
            }]))
        });
        let ready_ticket = serde_json::json!({
            "id": "ready-ticket", "identifier": "SWM-6", "title": "Ready after refresh",
            "description": null, "priority": 2.0, "sortOrder": 2.0,
            "state": {"name": "Specced", "type": "started"}, "team": {"key": "SWM"},
            "project": {"id": "project-id"}, "inverseRelations": connection(serde_json::json!([])), "relations": connection(serde_json::json!([]))
        });
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([project]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([
                blocker,
                ready_ticket
            ]))}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint.clone())
            .expect("source with local endpoint");
        assert_ne!(source.cache_namespace(), old_namespace);
        let mut service =
            ReadService::open(source, &cache_path).expect("open current cache service");
        let queue = service
            .next("SWM")
            .expect("refresh old cache and read next");
        drop(service);
        satisfy_unused_mock_requests(&endpoint, 2);
        let requests = server.join().expect("mock server");
        let _ = std::fs::remove_file(cache_path);

        assert_eq!(queue.len(), 1);
        assert_eq!(queue[0].identifier, "SWM-6");
        assert!(requests.iter().any(|request| {
            request["query"]
                .as_str()
                .is_some_and(|query| query.contains("query WorkspaceProjects"))
        }));
        assert!(requests.iter().any(|request| {
            request["query"]
                .as_str()
                .is_some_and(|query| query.contains("query WorkspaceIssues"))
        }));
    }

    /// Trace: FR-004-AC-9, FR-004-AC-10
    #[test]
    fn http_400_rate_limit_is_typed_and_keeps_quota_reset_delay() {
        let (endpoint, server) = mock_linear_http(vec![(
            400,
            vec![
                ("X-RateLimit-Requests-Remaining", "0".into()),
                ("X-RateLimit-Requests-Reset", "1".into()),
            ],
            serde_json::json!({"errors": [{"message": "quota exceeded", "extensions": {"code": "RATELIMITED", "type": "extra server metadata"}}]}),
        )]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint).unwrap();
        let error = source.fetch_workspace().unwrap_err();
        let crate::Error::LinearRateLimited { retry_after } = error else {
            panic!("wrong error: {error:?}")
        };
        assert_eq!(retry_after, std::time::Duration::from_secs(60));
        assert!(
            crate::Error::LinearRateLimited { retry_after }
                .to_string()
                .contains("rate limited")
        );
        assert_eq!(server.join().unwrap().len(), 1);
    }

    /// Trace: FR-004-AC-9, FR-004-AC-10
    #[test]
    fn rate_limit_delay_uses_exhausted_quotas_and_rejects_invalid_metadata() {
        let now = std::time::UNIX_EPOCH + std::time::Duration::from_secs(100);
        let mut headers = reqwest::header::HeaderMap::new();
        for (name, value) in [
            ("x-ratelimit-requests-remaining", "0"),
            ("x-ratelimit-requests-reset", "200000"),
            ("x-ratelimit-endpoint-requests-remaining", "0"),
            ("x-ratelimit-endpoint-requests-reset", "400000"),
            ("x-ratelimit-complexity-remaining", "1"),
            ("x-ratelimit-complexity-reset", "999999"),
        ] {
            headers.insert(name, value.parse().unwrap());
        }
        assert_eq!(
            super::rate_limit_delay(&headers, now),
            std::time::Duration::from_secs(300)
        );
        headers.insert("x-ratelimit-complexity-remaining", "0".parse().unwrap());
        assert_eq!(
            super::rate_limit_delay(&headers, now),
            std::time::Duration::from_millis(899999)
        );
        headers.clear();
        headers.insert("x-ratelimit-requests-remaining", "bad".parse().unwrap());
        headers.insert("x-ratelimit-requests-reset", "bad".parse().unwrap());
        assert_eq!(
            super::rate_limit_delay(&headers, now),
            std::time::Duration::from_secs(60)
        );
        headers.insert("x-ratelimit-requests-remaining", "0".parse().unwrap());
        headers.insert("x-ratelimit-requests-reset", "1".parse().unwrap());
        assert_eq!(
            super::rate_limit_delay(&headers, now),
            std::time::Duration::from_secs(60)
        );
    }

    /// Trace: FR-004-AC-9, FR-004-AC-10
    #[test]
    fn non_rate_graphql_and_http_failures_remain_distinct() {
        for (body, graphql) in [
            (
                serde_json::json!({"errors": [{"message": "invalid query", "extensions": {"code": "OTHER"}}]}),
                true,
            ),
            (serde_json::json!({"proxy": "unavailable"}), false),
        ] {
            let (endpoint, server) = mock_linear_http(vec![(400, vec![], body)]);
            let source = LinearGraphQlSource::with_endpoint("test-key", endpoint).unwrap();
            let error = source.fetch_workspace().unwrap_err();
            match error {
                crate::Error::GraphQl { messages } => {
                    assert!(graphql);
                    assert_eq!(messages, "invalid query");
                }
                crate::Error::Http(error) => {
                    assert!(!graphql);
                    assert_eq!(error.status(), Some(reqwest::StatusCode::BAD_REQUEST));
                }
                other => panic!("wrong error: {other:?}"),
            }
            assert_eq!(server.join().unwrap().len(), 1);
        }
    }

    /// Trace: FR-004-AC-7, FR-004-AC-8
    #[test]
    fn workspace_transport_uses_linear_complexity_safe_page_size() {
        let empty = connection(serde_json::json!([]));
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": empty.clone()}}),
            serde_json::json!({"data": {"issues": empty}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");

        source.fetch_workspace().expect("fetch empty workspace");

        let requests = server.join().expect("mock server");
        assert_eq!(requests.len(), 2);
        assert!(
            requests[0]["query"]
                .as_str()
                .is_some_and(|query| query.contains("status { name type }"))
        );
        assert_eq!(requests[0]["variables"]["first"], 20);
        assert_eq!(requests[0]["variables"]["nestedFirst"], 50);
        assert!(requests[1]["query"].as_str().is_some_and(|query| {
            query.contains("state { name type }") && query.contains("assignee { id name }")
        }));
        assert_eq!(requests[1]["variables"]["first"], 50);
        assert!(requests[1]["variables"]["nestedFirst"].is_null());
    }

    /// Trace: FR-021-AC-2
    #[test]
    fn reconcile_does_not_claim_all_prs_merged_from_truncated_linear_attachments() {
        let project = serde_json::json!({
            "id": "project-reconcile",
            "identifier": "SWM",
            "name": "Program Review",
            "updatedAt": null,
            "description": "",
            "content": null,
            "priority": 0,
            "sortOrder": 0.0,
            "targetDate": null,
            "status": {"name": "Started", "type": "started"},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "projectMilestones": connection(serde_json::json!([])),
            "initiatives": connection(serde_json::json!([]))
        });
        let project_response = serde_json::json!({
            "data": {"projects": connection(serde_json::json!([project]))}
        });
        let issue_response: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/reconcile/linear-oversubscribed-issue-attachments.json"
        ))
        .expect("decode Linear response with more than 50 attachments");
        // Every follow-up page still reports another, so the list stops at the page limit.
        let mut responses = vec![project_response, issue_response];
        responses.extend((0..ATTACHMENT_PAGE_LIMIT).map(|page| {
            serde_json::json!({"data": {"issue": {"attachments": {"nodes": [],
                "pageInfo": {"hasNextPage": true, "endCursor": format!("empty-{page}")}}}}})
        }));
        let (endpoint, server) = mock_linear(responses);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");
        let snapshot = source.fetch_workspace().expect("fetch fixture workspace");
        server.join().expect("mock server");

        let issue = snapshot.issues.first().expect("fixture issue");
        assert_eq!(issue.attachment_urls.len(), 50);
        assert!(!issue.attachments_complete);
        let evidence: crate::reconcile::ReconcileEvidence = serde_json::from_str(include_str!(
            "../tests/fixtures/reconcile/github-oversubscribed-prs.json"
        ))
        .expect("decode GitHub evidence with an unseen open PR");
        let pull_requests = &evidence.pull_requests["agent-ix/reconcile-demo"];
        assert_eq!(pull_requests.len(), 51);
        assert_eq!(pull_requests[50].state, "OPEN");
        assert!(!issue.attachment_urls.contains(&pull_requests[50].url));
        let report = crate::reconcile::evaluate_reconcile(
            snapshot.projects.first().expect("fixture project"),
            &snapshot.issues,
            &evidence,
            vec!["agent-ix/reconcile-demo".to_owned()],
            crate::reconcile::DEFAULT_STALE_DAYS,
            crate::drift::timestamp_epoch("2026-10-21T00:00:00Z").unwrap(),
        )
        .expect("reconcile fixture evidence");

        assert!(report.findings.merged_pr_open_ticket.is_empty());
        assert!(report.warnings.iter().any(|warning| {
            warning.contains("incomplete attachment data")
                && warning.contains("all-linked-PRs-merged")
        }));
    }

    fn attachment_page(first: usize, count: usize, has_next: bool, cursor: Value) -> Value {
        let nodes: Vec<Value> = (first..first + count)
            .map(|n| {
                serde_json::json!({"url": format!("https://github.com/agent-ix/demo/pull/{n}"),
                    "sourceType": "github", "metadata": null})
            })
            .collect();
        serde_json::json!({"nodes": nodes,
            "pageInfo": {"hasNextPage": has_next, "endCursor": cursor}})
    }

    /// One project, then one issue whose first attachment page holds 50 URLs and reports a
    /// next page at `attachment-50`, then `follow_ups` as the issue's attachment pages.
    fn fetch_paged_attachments(follow_ups: Vec<Value>) -> (Issue, JoinHandle<Vec<Value>>) {
        let project = serde_json::json!({
            "id": "project-paged", "identifier": "SWM", "name": "Paged",
            "updatedAt": null, "description": "", "content": null, "priority": 0,
            "sortOrder": 0.0, "targetDate": null,
            "status": {"name": "Started", "type": "started"},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "projectMilestones": connection(serde_json::json!([])),
            "initiatives": connection(serde_json::json!([]))
        });
        let issue = serde_json::json!({
            "id": "issue-paged", "identifier": "SWM-1", "title": "Many attachments",
            "description": null, "priority": 0.0, "sortOrder": 0.0,
            "createdAt": "2026-11-20T00:00:00Z", "updatedAt": "2026-11-24T12:00:00Z",
            "state": {"name": "Done", "type": "completed"}, "team": {"key": "SWM"},
            "assignee": null, "project": {"id": "project-paged"}, "projectMilestone": null,
            "parent": null,
            "relations": connection(serde_json::json!([])),
            "inverseRelations": connection(serde_json::json!([])),
            "attachments": attachment_page(0, 50, true, serde_json::json!("attachment-50"))
        });
        let mut responses = vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([project]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([issue]))}}),
        ];
        responses.extend(
            follow_ups
                .into_iter()
                .map(|page| serde_json::json!({"data": {"issue": {"attachments": page}}})),
        );
        let (endpoint, server) = mock_linear(responses);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");
        let snapshot = source.fetch_workspace().expect("fetch paged workspace");
        (snapshot.issues[0].clone(), server)
    }

    #[trace("FR-030-AC-8")]
    #[test]
    fn issue_labels_are_read_with_their_completeness_under_a_new_cache_key() {
        assert_eq!(CACHE_MODEL_VERSION, "v17");
        assert!(super::ISSUE_QUERY.contains("labels(first: 50)"));
        let project = serde_json::json!({
            "id": "project-labels", "identifier": "SWM", "name": "Labels",
            "updatedAt": null, "description": "", "content": null, "priority": 0,
            "sortOrder": 0.0, "targetDate": null,
            "status": {"name": "Started", "type": "started"},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "projectMilestones": connection(serde_json::json!([])),
            "initiatives": connection(serde_json::json!([]))
        });
        let issue = |identifier: &str, labels: Value| {
            let mut issue = serde_json::json!({
                "id": format!("id-{identifier}"), "identifier": identifier, "title": "t",
                "description": null, "priority": 0.0, "sortOrder": 0.0,
                "createdAt": "2026-11-20T00:00:00Z", "updatedAt": "2026-11-24T12:00:00Z",
                "state": {"name": "Todo", "type": "unstarted"}, "team": {"key": "SWM"},
                "assignee": null, "project": {"id": "project-labels"}, "projectMilestone": null,
                "parent": null,
                "relations": connection(serde_json::json!([])),
                "inverseRelations": connection(serde_json::json!([]))
            });
            if !labels.is_null() {
                issue["labels"] = labels;
            }
            issue
        };
        let names = serde_json::json!([{"name": "block/limits"}, {"name": "Bug"}]);
        let issues = serde_json::json!([
            issue("SWM-1", connection(names.clone())),
            issue(
                "SWM-2",
                relation_page(
                    names.as_array().unwrap().clone(),
                    true,
                    serde_json::json!("c")
                )
            ),
            issue("SWM-3", Value::Null),
        ]);
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([project]))}}),
            serde_json::json!({"data": {"issues": connection(issues)}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");
        let snapshot = source.fetch_workspace().expect("fetch labelled workspace");
        server.join().expect("mock server");
        let by_id = |identifier: &str| {
            snapshot
                .issues
                .iter()
                .find(|issue| issue.identifier == identifier)
                .expect("issue read")
        };
        assert_eq!(by_id("SWM-1").labels, ["block/limits", "Bug"]);
        assert!(by_id("SWM-1").labels_complete);
        assert_eq!(by_id("SWM-2").labels.len(), 2);
        assert!(!by_id("SWM-2").labels_complete);
        assert!(by_id("SWM-3").labels.is_empty());
        assert!(!by_id("SWM-3").labels_complete);
    }

    #[trace("FR-021-AC-5")]
    #[test]
    fn an_issue_attachment_list_with_a_next_page_is_read_to_its_last_page() {
        let (issue, server) = fetch_paged_attachments(vec![
            attachment_page(50, 250, true, serde_json::json!("attachment-300")),
            attachment_page(300, 20, false, Value::Null),
        ]);
        assert!(issue.attachments_complete);
        let requests = server.join().expect("mock server");
        assert_eq!(issue.attachment_urls.len(), 320);
        assert_eq!(issue.pull_requests.len(), 320);
        assert_eq!(requests.len(), 4);
        for (request, after) in requests[2..]
            .iter()
            .zip(["attachment-50", "attachment-300"])
        {
            assert_eq!(request["variables"]["id"], "issue-paged");
            assert_eq!(request["variables"]["first"], 250);
            assert_eq!(request["variables"]["after"], after);
        }
    }

    #[trace("FR-021-AC-5")]
    #[test]
    fn an_issue_attachment_list_past_the_page_limit_stays_incomplete() {
        let pages = (0..ATTACHMENT_PAGE_LIMIT)
            .map(|page| {
                let first = 50 + page * 250;
                attachment_page(
                    first,
                    250,
                    true,
                    serde_json::json!(format!("attachment-{}", first + 250)),
                )
            })
            .collect();
        let (issue, server) = fetch_paged_attachments(pages);
        assert!(!issue.attachments_complete);
        let requests = server.join().expect("mock server");
        assert_eq!(
            issue.attachment_urls.len(),
            50 + ATTACHMENT_PAGE_LIMIT * 250
        );
        assert_eq!(requests.len(), 2 + ATTACHMENT_PAGE_LIMIT);
    }

    /// Trace: FR-045-AC-7, FR-045-AC-8, FR-045-AC-9
    #[test]
    fn github_attachments_decode_into_pull_request_facts() {
        let project = serde_json::json!({
            "id": "project-activity",
            "identifier": "SWM",
            "name": "Activity",
            "updatedAt": null,
            "description": "",
            "content": null,
            "priority": 0,
            "sortOrder": 0.0,
            "targetDate": null,
            "status": {"name": "Started", "type": "started"},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "projectMilestones": connection(serde_json::json!([])),
            "initiatives": connection(serde_json::json!([]))
        });
        let issue_response: Value = serde_json::from_str(include_str!(
            "../tests/fixtures/scope-activity/linear-issues.json"
        ))
        .expect("decode Linear activity fixture");
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([project]))}}),
            issue_response,
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint)
            .expect("source with local endpoint");
        let snapshot = source.fetch_workspace().expect("fetch fixture workspace");
        server.join().expect("mock server");

        let closed = &snapshot.issues[0];
        assert_eq!(closed.started_at.as_deref(), Some("2026-11-24T10:00:00Z"));
        assert_eq!(closed.completed_at.as_deref(), Some("2026-11-24T10:05:00Z"));
        assert!(closed.attachments_complete);
        assert_eq!(closed.attachment_urls.len(), 7);
        let prs = &closed.pull_requests;
        assert_eq!(
            prs.len(),
            4,
            "only GitHub pull attachments become PR facts, once per URL"
        );
        assert_eq!(
            (
                prs[0].status,
                prs[0].draft,
                prs[0].number,
                prs[0].repo.as_str()
            ),
            (PullRequestStatus::Merged, false, 128, "filament-examples")
        );
        assert_eq!(prs[0].created_at.as_deref(), Some("2026-11-24T09:00:00Z"));
        assert_eq!(prs[0].merged_at.as_deref(), Some("2026-11-24T10:00:00Z"));
        assert_eq!(prs[0].updated_at.as_deref(), Some("2026-11-24T10:01:00Z"));
        assert_eq!(prs[2].updated_at, None);
        assert_eq!(
            (prs[1].status, prs[1].draft),
            (PullRequestStatus::Draft, true)
        );
        assert_eq!(
            (prs[2].status, prs[2].merged_at.as_deref()),
            (PullRequestStatus::Open, None)
        );
        let fallback = &prs[3];
        assert_eq!(
            (
                fallback.status,
                fallback.repo.as_str(),
                fallback.number,
                fallback.draft
            ),
            (PullRequestStatus::Unknown, "quire-rs", 31, false)
        );
        assert_eq!(fallback.created_at, None);

        let truncated = &snapshot.issues[1];
        assert!(!truncated.attachments_complete);
        assert_eq!(truncated.pull_requests.len(), 1);
        assert_eq!(truncated.pull_requests[0].number, 12);
    }

    #[test]
    fn typed_graphql_records_decode_selected_camel_case_fields() {
        let project: ProjectData = serde_json::from_value(serde_json::json!({
            "projects": {
                "nodes": [{
                    "id": "project-uuid",
                    "identifier": "SWM-P1",
                    "name": "Project",
                    "description": "Goal",
                    "content": "Project content",
                    "priority": 1,
                    "sortOrder": 2.0,
                    "status": {"name": "In Progress", "type": "started"},
                    "teams": {
                        "nodes": [{"key": "SWM"}],
                        "pageInfo": {"hasNextPage": false}
                    },
                    "initiatives": connection(serde_json::json!([])),
            "projectMilestones": {
                        "nodes": [{
                            "id": "milestone-uuid",
                            "name": "Milestone",
                            "description": null,
                            "sortOrder": 1.0
                        }],
                        "pageInfo": {"hasNextPage": false}
                    }
                }],
                "pageInfo": {"hasNextPage": false, "endCursor": null}
            }
        }))
        .expect("project response");
        assert_eq!(project.projects.nodes[0].status.name, "In Progress");
        assert_eq!(
            project.projects.nodes[0].status.status_type,
            ProjectStatusCategory::Started
        );
        assert_eq!(
            project.projects.nodes[0].project_milestones.nodes[0].name,
            "Milestone"
        );

        let issues: IssueData = serde_json::from_value(serde_json::json!({
            "issues": {
                "nodes": [{
                    "id": "issue-uuid",
                    "identifier": "SWM-2",
                    "title": "Issue",
                    "description": null,
                    "priority": 2.0,
                    "sortOrder": 3.0,
                    "state": {"name": "Specced", "type": "started"},
                    "team": {"key": "SWM"},
                    "assignee": {"id": "worker-uuid", "name": "Worker One"},
                    "project": {"id": "project-uuid"},
                    "inverseRelations": connection(serde_json::json!([])),
                    "relations": {
                        "nodes": [{
                            "type": "blocks",
                            "issue": {"id": "blocker-uuid"},
                            "relatedIssue": {"id": "issue-uuid"}
                        }],
                        "pageInfo": {"hasNextPage": false}
                    }
                }],
                "pageInfo": {"hasNextPage": false, "endCursor": null}
            }
        }))
        .expect("issue response");
        assert_eq!(
            issues.issues.nodes[0].relations.nodes[0].relation_type,
            "blocks"
        );
        assert_eq!(
            issues.issues.nodes[0].relations.nodes[0].issue.id,
            "blocker-uuid"
        );
        assert_eq!(
            issues.issues.nodes[0]
                .assignee
                .as_ref()
                .map(|assignee| assignee.id.as_str()),
            Some("worker-uuid")
        );
        assert_eq!(
            issues.issues.nodes[0]
                .assignee
                .as_ref()
                .and_then(|assignee| assignee.name.as_deref()),
            Some("Worker One")
        );
        assert!(
            collect_blocked_by(&issues.issues.nodes)
                .get("issue-uuid")
                .is_some_and(|ids| ids.contains("blocker-uuid"))
        );
    }

    #[test]
    fn status_resolution_uses_semantic_type_and_team_scope() {
        let statuses = [
            RawProjectStatusOption {
                id: "started-id".to_owned(),
                name: "In Progress".to_owned(),
                status_type: ProjectStatusCategory::Started,
                team: None,
            },
            RawProjectStatusOption {
                id: "paused-id".to_owned(),
                name: "Paused".to_owned(),
                status_type: ProjectStatusCategory::Planned,
                team: None,
            },
            RawProjectStatusOption {
                id: "team-started-id".to_owned(),
                name: "Team Started".to_owned(),
                status_type: ProjectStatusCategory::Started,
                team: Some(super::RawStatusTeam {
                    id: "team-id".to_owned(),
                }),
            },
        ];

        assert_eq!(
            resolve_project_status_id(&statuses, ProjectRunStatus::Started, None)
                .expect("global started status"),
            "started-id"
        );
        assert_eq!(
            resolve_project_status_id(&statuses, ProjectRunStatus::Paused, None)
                .expect("global paused status"),
            "paused-id"
        );
        assert_eq!(
            resolve_project_status_id(&statuses, ProjectRunStatus::Started, Some("team-id"))
                .expect("team started status"),
            "team-started-id"
        );
    }

    #[test]
    fn status_resolution_refuses_missing_and_ambiguous_matches() {
        let status = RawProjectStatusOption {
            id: "started-id".to_owned(),
            name: "Started".to_owned(),
            status_type: ProjectStatusCategory::Started,
            team: None,
        };
        assert!(matches!(
            resolve_project_status_id(&[], ProjectRunStatus::Started, None),
            Err(crate::Error::ProjectStatusUnavailable { .. })
        ));
        assert!(matches!(
            resolve_project_status_id(&[status.clone(), status], ProjectRunStatus::Started, None),
            Err(crate::Error::ProjectStatusAmbiguous { .. })
        ));
    }

    #[test]
    fn project_statuses_canonicalize_started_by_type_and_preserve_paused_by_name() {
        assert_eq!(
            canonical_project_status("In Progress".to_owned(), ProjectStatusCategory::Started),
            "Started"
        );
        assert_eq!(
            canonical_project_status("Paused".to_owned(), ProjectStatusCategory::Planned),
            "Paused"
        );
        assert_eq!(
            canonical_project_status("Completed".to_owned(), ProjectStatusCategory::Completed),
            "Completed"
        );
    }

    fn status_project(id: &str, status_name: &str, status_type: &str) -> Value {
        serde_json::json!({
            "id": id, "identifier": null, "name": id, "description": "Goal",
            "content": null, "priority": 2, "sortOrder": 1.0,
            "status": {"name": status_name, "type": status_type},
            "teams": connection(serde_json::json!([{"key": "SWM"}])),
            "initiatives": connection(serde_json::json!([])),
            "projectMilestones": connection(serde_json::json!([]))
        })
    }

    fn cached_payload(path: &std::path::Path, key: &str) -> Option<Vec<u8>> {
        rusqlite::Connection::open(path)
            .expect("open cache for inspection")
            .query_row(
                "SELECT payload FROM workspace_snapshot WHERE cache_key = ?1",
                [key],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .ok()
    }

    #[test]
    fn native_project_status_category_and_name_survive_normalization() {
        let done_issue = serde_json::json!({
            "id": "done-issue", "identifier": "SWM-9", "title": "Finished work",
            "description": null, "priority": 2.0, "sortOrder": 1.0,
            "state": {"name": "Done", "type": "completed"}, "team": {"key": "SWM"},
            "project": {"id": "misleading-done"},
            "inverseRelations": connection(serde_json::json!([])),
            "relations": connection(serde_json::json!([]))
        });
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([
                status_project("shipped", "Shipped", "completed"),
                status_project("dropped", "Dropped", "canceled"),
                status_project("misleading-done", "Done", "started"),
                status_project("misleading-canceled", "Canceled", "planned"),
                status_project("custom-started", "Building", "started"),
                status_project("paused", "Paused", "paused"),
                status_project("future", "Archived", "archived")
            ]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([done_issue]))}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint.clone())
            .expect("source with local endpoint");
        let snapshot = source.fetch_workspace().expect("normalized workspace");
        satisfy_unused_mock_requests(&endpoint, 2);
        server.join().expect("mock server");

        let observed = snapshot
            .projects
            .iter()
            .map(|project| {
                (
                    project.id.0.as_str(),
                    project.status.as_str(),
                    project.status_name.as_deref(),
                    project.status_category,
                    project.completion(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            observed,
            [
                (
                    "shipped",
                    "Shipped",
                    Some("Shipped"),
                    ProjectStatusCategory::Completed,
                    ProjectCompletion::Terminal
                ),
                (
                    "dropped",
                    "Dropped",
                    Some("Dropped"),
                    ProjectStatusCategory::Canceled,
                    ProjectCompletion::Terminal
                ),
                (
                    "misleading-done",
                    "Started",
                    Some("Done"),
                    ProjectStatusCategory::Started,
                    ProjectCompletion::Nonterminal
                ),
                (
                    "misleading-canceled",
                    "Canceled",
                    Some("Canceled"),
                    ProjectStatusCategory::Planned,
                    ProjectCompletion::Nonterminal
                ),
                (
                    "custom-started",
                    "Started",
                    Some("Building"),
                    ProjectStatusCategory::Started,
                    ProjectCompletion::Nonterminal
                ),
                (
                    "paused",
                    "Paused",
                    Some("Paused"),
                    ProjectStatusCategory::Paused,
                    ProjectCompletion::Nonterminal
                ),
                (
                    "future",
                    "Archived",
                    Some("Archived"),
                    ProjectStatusCategory::Unknown,
                    ProjectCompletion::Unknown
                ),
            ]
        );

        let encoded = serde_json::to_vec(&snapshot).expect("encode snapshot");
        let decoded: WorkspaceSnapshot = serde_json::from_slice(&encoded).expect("decode snapshot");
        assert_eq!(decoded, snapshot);
    }

    #[test]
    fn status_categories_default_to_unknown_when_absent_or_unsupported() {
        for value in [serde_json::json!("archived"), serde_json::json!("")] {
            assert_eq!(
                serde_json::from_value::<ProjectStatusCategory>(value).expect("tolerant decode"),
                ProjectStatusCategory::Unknown
            );
        }
        assert_eq!(
            ProjectStatusCategory::default().completion(),
            ProjectCompletion::Unknown
        );
    }

    #[test]
    fn missing_native_status_type_normalizes_to_unknown_category() {
        let mut missing_type = status_project("no-type", "Completed", "completed");
        missing_type["status"] = serde_json::json!({"name": "Completed"});
        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([missing_type]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([]))}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint.clone())
            .expect("source with local endpoint");
        let result = source.fetch_workspace();
        satisfy_unused_mock_requests(&endpoint, 2);
        server.join().expect("mock server");

        let snapshot = result.expect("missing native type decodes as Unknown");
        let project = &snapshot.projects[0];
        assert_eq!(project.status_name.as_deref(), Some("Completed"));
        assert_eq!(project.status_category, ProjectStatusCategory::Unknown);
        assert_eq!(project.completion(), ProjectCompletion::Unknown);
    }

    #[test]
    fn status_category_snapshots_coexist_with_prior_model_cache_entries() {
        let cache_path = std::env::temp_dir().join(format!(
            "ix-board-status-category-cache-{}.sqlite",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&cache_path);
        let old_namespace = format!(
            "linear:v12:sha256:{:x}",
            Sha256::digest("test-key".as_bytes())
        );
        let old_payload = serde_json::to_vec(&serde_json::json!({
            "fetched_at": 1,
            "projects": [{
                "id": "old-project", "identifier": null, "name": "Old", "updated_at": null,
                "description": "Goal", "content": null, "status": "Completed", "priority": 2,
                "sort_order": 1.0, "target_date": null, "team_keys": ["SWM"],
                "milestones": [], "initiatives": []
            }],
            "issues": []
        }))
        .expect("encode prior-model payload");
        crate::cache::SnapshotCache::open(&cache_path, &old_namespace).expect("create cache");
        rusqlite::Connection::open(&cache_path)
            .expect("open cache for seeding")
            .execute(
                "INSERT INTO workspace_snapshot(cache_key, fetched_at, payload) VALUES (?1, 1, ?2)",
                rusqlite::params![old_namespace, old_payload],
            )
            .expect("seed prior-model entry");

        let (endpoint, server) = mock_linear(vec![
            serde_json::json!({"data": {"projects": connection(serde_json::json!([
                status_project("shipped", "Shipped", "completed")
            ]))}}),
            serde_json::json!({"data": {"issues": connection(serde_json::json!([]))}}),
        ]);
        let source = LinearGraphQlSource::with_endpoint("test-key", endpoint.clone())
            .expect("source with local endpoint");
        let new_namespace = source.cache_namespace();
        let mut service = ReadService::open(source, &cache_path).expect("open current service");
        service.next("SWM").expect("refresh into current namespace");
        drop(service);
        satisfy_unused_mock_requests(&endpoint, 2);
        server.join().expect("mock server");

        assert_ne!(new_namespace, old_namespace);
        assert!(new_namespace.starts_with(&format!("linear:{CACHE_MODEL_VERSION}:")));
        let old_row = cached_payload(&cache_path, &old_namespace).expect("prior entry remains");
        assert_eq!(old_row, old_payload);
        let old_value: Value = serde_json::from_slice(&old_row).expect("prior payload");
        assert!(old_value["projects"][0].get("status_category").is_none());
        assert!(old_value["projects"][0].get("status_name").is_none());

        let new_row = cached_payload(&cache_path, &new_namespace).expect("current entry");
        let new_value: Value = serde_json::from_slice(&new_row).expect("current payload");
        assert_eq!(new_value["projects"][0]["status_category"], "completed");
        assert_eq!(new_value["projects"][0]["status_name"], "Shipped");

        let legacy: WorkspaceSnapshot =
            serde_json::from_slice(&old_row).expect("new reader decodes prior record");
        let _ = std::fs::remove_file(cache_path);
        assert_eq!(legacy.projects[0].status, "Completed");
        assert_eq!(legacy.projects[0].status_name, None);
        assert_eq!(
            legacy.projects[0].status_category,
            ProjectStatusCategory::Unknown
        );
        assert_eq!(legacy.projects[0].completion(), ProjectCompletion::Unknown);
    }

    #[test]
    fn project_update_input_serializes_only_the_requested_field() {
        let status = serde_json::to_value(ProjectUpdateInput {
            status_id: Some("status-id".to_owned()),
            priority: None,
            sort_order: None,
        })
        .expect("serialize status update");
        assert_eq!(status, serde_json::json!({"statusId": "status-id"}));

        let priority = serde_json::to_value(ProjectUpdateInput {
            status_id: None,
            priority: Some(ProjectPriority::Urgent.linear_value()),
            sort_order: None,
        })
        .expect("serialize priority update");
        assert_eq!(priority, serde_json::json!({"priority": 1}));

        let order = serde_json::to_value(ProjectUpdateInput {
            status_id: None,
            priority: None,
            sort_order: Some(3.5),
        })
        .expect("serialize order update");
        assert_eq!(order, serde_json::json!({"sortOrder": 3.5}));
    }

    #[trace("FR-015-AC-1", "FR-015-AC-2")]
    #[test]
    fn protected_credential_preserves_authentication_and_cache_identity() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = format!("http://{}/graphql", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let (_, headers) = read_request(&mut stream);
            let body =
                br#"{"data":{"projectUpdate":{"success":true,"project":{"id":"project-id"}}}}"#;
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
            stream.write_all(body).unwrap();
            headers
        });
        let source = LinearGraphQlSource::with_endpoint("fictional-test-token", endpoint).unwrap();
        let debug = format!("{:?}", source.api_key);
        assert_eq!(debug, "SecretValue([REDACTED])");
        assert!(!debug.contains("fictional-test-token"));
        assert_eq!(
            source.cache_namespace,
            format!(
                "linear:{CACHE_MODEL_VERSION}:detail:sha256:{:x}",
                Sha256::digest(format!("{}:fictional-test-token", source.endpoint).as_bytes())
            )
        );
        source
            .request::<Value, _>(PROJECT_UPDATE_MUTATION, serde_json::json!({}))
            .unwrap();
        let headers = server.join().unwrap();
        assert!(
            headers
                .lines()
                .any(|line| line.eq_ignore_ascii_case("authorization: fictional-test-token"))
        );
    }

    /// Trace: FR-015-AC-3
    #[test]
    fn empty_credential_inputs_remain_missing() {
        for value in ["", "  ", "\t\n"] {
            assert!(matches!(
                LinearGraphQlSource::new(value),
                Err(Error::MissingApiKey)
            ));
        }
    }
}

/// Decode a single complete native issue node captured by an exact provider query.
pub fn decode_exact_linear_issue(value: serde_json::Value) -> Result<Issue, String> {
    for field in [
        "archivedAt",
        "trashed",
        "createdAt",
        "startedAt",
        "completedAt",
        "assignee",
        "parent",
        "project",
        "description",
    ] {
        if value.get(field).is_none() {
            return Err(format!("exact Linear issue lacks {field}"));
        }
    }
    if !value["archivedAt"].is_null() || value["trashed"] != false {
        return Err("exact Linear issue is archived or trashed".into());
    }
    let raw: RawIssue = serde_json::from_value(value).map_err(|error| error.to_string())?;
    if raw.relations.page_info.has_next_page
        || raw.inverse_relations.page_info.has_next_page
        || raw
            .attachments
            .as_ref()
            .is_none_or(|items| items.page_info.has_next_page)
    {
        return Err("exact Linear issue has incomplete relation or attachment coverage".into());
    }
    let blocked_by = collect_blocked_by(std::slice::from_ref(&raw));
    Ok(map_issue(raw, &blocked_by))
}

fn map_issue(raw: RawIssue, blocked_by: &BTreeMap<String, BTreeSet<String>>) -> Issue {
    let state_type = raw.state.status_type;
    let state_name = raw.state.name;
    let state = canonical_issue_state(state_name.clone(), state_type);
    Issue {
        id: IssueId(raw.id.clone()),
        identifier: raw.identifier,
        title: raw.title,
        description: raw.description,
        state,
        state_name,
        state_type,
        parent_id: raw.parent.map(|p| IssueId(p.id)),
        team_key: TeamKey(raw.team.key),
        assignee_id: raw.assignee.as_ref().map(|assignee| assignee.id.clone()),
        assignee_name: raw.assignee.and_then(|assignee| assignee.name),
        project_id: raw.project.map(|project| ProjectId(project.id)),
        project_milestone_id: raw.project_milestone.map(|milestone| milestone.id),
        priority: raw.priority,
        sort_order: raw.sort_order,
        blocked_by: blocked_by
            .get(&raw.id)
            .into_iter()
            .flat_map(|ids| ids.iter().cloned())
            .map(IssueId)
            .collect(),
        created_at: raw.created_at,
        updated_at: raw.updated_at,
        started_at: raw.started_at,
        completed_at: raw.completed_at,
        pull_requests: pull_request_facts(raw.attachments.as_ref()),
        labels_complete: raw
            .labels
            .as_ref()
            .is_some_and(|labels| !labels.page_info.has_next_page),
        labels: raw
            .labels
            .into_iter()
            .flat_map(|labels| labels.nodes)
            .map(|label| label.name)
            .collect(),
        attachments_complete: raw
            .attachments
            .as_ref()
            .is_some_and(|attachments| !attachments.page_info.has_next_page),
        attachment_urls: raw
            .attachments
            .into_iter()
            .flat_map(|attachments| attachments.nodes)
            .map(|item| item.url)
            .collect(),
    }
}
