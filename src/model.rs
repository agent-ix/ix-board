// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Typed records and command results for structured Linear reads.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

use crate::{Error, ReferenceWarning};

/// Stable Linear issue UUID used for relationships.
#[derive(
    Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, JsonSchema,
)]
#[serde(transparent)]
pub struct IssueId(pub String);

/// Stable Linear project UUID used for lookup and relationships.
#[derive(
    Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, JsonSchema,
)]
#[serde(transparent)]
pub struct ProjectId(pub String);

/// Linear team key used as a read scope.
#[derive(
    Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, JsonSchema,
)]
#[serde(transparent)]
pub struct TeamKey(pub String);

/// Project lifecycle command accepted by the project status mutation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectRunStatus {
    /// Run the project and include its otherwise-ready tickets in `next`.
    Started,
    /// Hold the project and exclude its tickets from `next`.
    Paused,
}

impl ProjectRunStatus {
    /// Canonical CLI token for this run status.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Started => "Started",
            Self::Paused => "Paused",
        }
    }
}

impl Display for ProjectRunStatus {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for ProjectRunStatus {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Started" => Ok(Self::Started),
            "Paused" => Ok(Self::Paused),
            _ => Err(Error::InvalidProjectStatus {
                value: value.to_owned(),
            }),
        }
    }
}

/// Linear project priority accepted by the project priority mutation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProjectPriority {
    /// Linear priority value 0.
    None,
    /// Linear priority value 1.
    Urgent,
    /// Linear priority value 2.
    High,
    /// Linear priority value 3.
    Medium,
    /// Linear priority value 4.
    Low,
}

impl ProjectPriority {
    /// Numeric Linear API value for this priority.
    pub fn linear_value(self) -> i32 {
        match self {
            Self::None => 0,
            Self::Urgent => 1,
            Self::High => 2,
            Self::Medium => 3,
            Self::Low => 4,
        }
    }

    /// Human-readable Linear priority label.
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "No priority",
            Self::Urgent => "Urgent",
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
        }
    }
}

impl Display for ProjectPriority {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{} ({})", self.linear_value(), self.label())
    }
}

impl FromStr for ProjectPriority {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "0" => Ok(Self::None),
            "1" => Ok(Self::Urgent),
            "2" => Ok(Self::High),
            "3" => Ok(Self::Medium),
            "4" => Ok(Self::Low),
            _ => Err(Error::InvalidProjectPriority {
                value: value.to_owned(),
            }),
        }
    }
}

/// Linear's native project-status category, independent of the status display name.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ProjectStatusCategory {
    /// Not yet planned.
    Backlog,
    /// Planned but not started.
    Planned,
    /// In progress.
    Started,
    /// On hold.
    Paused,
    /// Finished.
    Completed,
    /// Abandoned.
    Canceled,
    /// Absent or unsupported evidence, including records cached before categories were kept.
    #[default]
    #[serde(other)]
    Unknown,
}

impl ProjectStatusCategory {
    /// Classifies completion from the category alone, never from names or task counts.
    pub fn completion(self) -> ProjectCompletion {
        match self {
            Self::Completed | Self::Canceled => ProjectCompletion::Terminal,
            Self::Backlog | Self::Planned | Self::Started | Self::Paused => {
                ProjectCompletion::Nonterminal
            }
            Self::Unknown => ProjectCompletion::Unknown,
        }
    }
}

/// Whether a project's native status category ends its lifecycle.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ProjectCompletion {
    /// Completed or canceled.
    Terminal,
    /// Backlog, planned, started or paused.
    Nonterminal,
    /// The category is absent or unsupported.
    Unknown,
}

/// Stable structured project record fetched from Linear.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Project {
    /// Linear UUID.
    pub id: ProjectId,
    /// Human-readable project identifier, when configured.
    pub identifier: Option<String>,
    /// Project name.
    pub name: String,
    /// UTC timestamp of the latest Linear project activity.
    pub updated_at: Option<String>,
    /// Project description, used as the project goal.
    pub description: String,
    /// Project content in markdown.
    pub content: Option<String>,
    /// Canonical run state (`Started`) or the Linear display name for other statuses.
    pub status: String,
    /// Exact native status display name, including custom names; absent on records cached
    /// before it was kept.
    #[serde(default)]
    pub status_name: Option<String>,
    /// Native status category; `Unknown` when the record predates it or Linear sent an
    /// unsupported value.
    #[serde(default)]
    pub status_category: ProjectStatusCategory,
    /// Linear project priority; zero means unprioritized, while lower nonzero values rank higher.
    pub priority: i32,
    /// Linear manual project order.
    pub sort_order: f64,
    /// Linear project target date, when configured.
    pub target_date: Option<String>,
    /// Teams associated with this project.
    pub team_keys: Vec<TeamKey>,
    /// Project milestones in Linear order.
    pub milestones: Vec<Milestone>,
    /// Initiatives containing this project.
    pub initiatives: Vec<Initiative>,
}

impl Project {
    /// Completion classification from the native status category.
    pub fn completion(&self) -> ProjectCompletion {
        self.status_category.completion()
    }
}

/// A project milestone record.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Milestone {
    /// Linear UUID.
    pub id: String,
    /// Milestone name.
    pub name: String,
    /// Milestone description.
    pub description: Option<String>,
    /// Linear manual order.
    pub sort_order: f64,
    /// Linear milestone target date, when configured.
    pub target_date: Option<String>,
}

/// A structured Linear issue record and its prerequisite identifiers.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Issue {
    /// Linear UUID.
    pub id: IssueId,
    /// Human-readable issue identifier.
    pub identifier: String,
    /// Issue title.
    pub title: String,
    /// Issue description, searched as structured issue data only.
    pub description: Option<String>,
    /// Workflow state name.
    pub state: String,
    /// Linear workflow-state display name before terminal-state canonicalization.
    pub state_name: String,
    /// Linear workflow category, independent of its display name.
    pub state_type: WorkflowStateType,
    /// Parent ticket UUID, distinct from prerequisite dependencies.
    pub parent_id: Option<IssueId>,
    /// Team identifier.
    pub team_key: TeamKey,
    /// Linear UUID of the current assignee, when assigned.
    pub assignee_id: Option<String>,
    /// Display name of the current assignee, when Linear provides it.
    #[serde(default)]
    pub assignee_name: Option<String>,
    /// Associated project UUID.
    pub project_id: Option<ProjectId>,
    /// Associated project milestone UUID, when the issue belongs to a milestone.
    pub project_milestone_id: Option<String>,
    /// Linear numeric priority; zero means unprioritized, while lower nonzero values rank higher.
    pub priority: f64,
    /// Linear manual issue order.
    pub sort_order: f64,
    /// UUIDs of issues this issue is blocked by.
    pub blocked_by: Vec<IssueId>,
    /// UTC creation timestamp from Linear.
    pub created_at: Option<String>,
    /// UTC last-update timestamp from Linear.
    pub updated_at: Option<String>,
    /// Structured attachment URLs returned by Linear.
    pub attachment_urls: Vec<String>,
    /// Whether Linear returned every attachment record for this issue.
    pub attachments_complete: bool,
    /// UTC time Linear recorded the issue entering a started state.
    #[serde(default)]
    pub started_at: Option<String>,
    /// UTC time Linear recorded the issue completing.
    #[serde(default)]
    pub completed_at: Option<String>,
    /// GitHub pull-request facts from Linear attachments.
    #[serde(default)]
    pub pull_requests: Vec<PullRequestFact>,
    /// Label names on the issue, as Linear returned them.
    #[serde(default)]
    pub labels: Vec<String>,
    /// Whether Linear returned every label of the issue. A Block decision refuses an issue
    /// whose label list is incomplete.
    #[serde(default)]
    pub labels_complete: bool,
}

/// Lifecycle state of a linked GitHub pull request.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PullRequestStatus {
    Open,
    Draft,
    Merged,
    Closed,
    Unknown,
}

/// A GitHub pull request attached to a Linear issue, as Linear recorded it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PullRequestFact {
    /// Pull-request URL.
    pub url: String,
    /// Repository name without the owner.
    pub repo: String,
    /// Pull-request number.
    pub number: u64,
    /// Lifecycle state from the attachment metadata.
    pub status: PullRequestStatus,
    /// Whether the pull request is a draft.
    pub draft: bool,
    /// UTC creation time, when Linear recorded it.
    pub created_at: Option<String>,
    /// UTC merge time, when Linear recorded it.
    pub merged_at: Option<String>,
    /// UTC time Linear last updated the attachment, when recorded.
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Exact issue records returned for a batch, including unresolved selectors.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct IssueBatch {
    /// Found issues in first-request order, with duplicate issues removed.
    pub issues: Vec<Issue>,
    /// Unknown selectors in first-request order.
    pub missing: Vec<String>,
    /// True when every selector resolved.
    pub complete: bool,
}

/// A complete structured read snapshot used by all read commands.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceSnapshot {
    /// Projects in the Linear workspace.
    pub projects: Vec<Project>,
    /// Issues in the Linear workspace, including cross-team prerequisites.
    pub issues: Vec<Issue>,
    /// Unix seconds of the actual source fetch, preserved by cached reads.
    pub fetched_at: i64,
}

/// Next step inferred from a structured spec state.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum NextStep {
    /// The issue should be specified.
    Specify,
    /// The issue can move to coding.
    Coding,
}

/// One eligible issue in a team's ready queue.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadyItem {
    /// Project identifier or name.
    pub project: String,
    /// Issue identifier.
    pub identifier: String,
    /// Issue title.
    pub title: String,
    /// Next spec step.
    pub next_step: NextStep,
    /// Human-readable facts grounding readiness and order.
    pub reason: String,
}

/// All data returned by `project-chunk`.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectChunk {
    /// Project identifier, falling back to its Linear UUID.
    pub identifier: String,
    /// Project name.
    pub name: String,
    /// Project goal from its structured description.
    pub goal: String,
    /// Milestones in manual order.
    pub milestones: Vec<Milestone>,
    /// Open project issues in identifier order.
    pub open_tickets: Vec<ChunkIssue>,
    /// Dependency layers reachable from open project tickets, prerequisites before dependents.
    pub blocker_layers: Vec<Vec<String>>,
    /// Unavailable references of the open tickets; omitted when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<ReferenceWarning>,
}

/// Inline selectors resolved into a deterministic Linear workspace scope.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ScopeSelectors {
    /// Initiative UUIDs, identifiers, or exact names.
    pub initiatives: Vec<String>,
    /// Project UUIDs, identifiers, or exact names.
    pub projects: Vec<String>,
    /// Milestone UUIDs or exact names; a name must identify one milestone.
    pub milestones: Vec<String>,
    /// Issue UUIDs or identifiers, including descendants.
    pub issues: Vec<String>,
}

/// Scope expansion for a single current workspace snapshot.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeExpansion {
    /// Unix seconds when the source snapshot was fetched.
    pub fetched_at: i64,
    /// Selected projects and their milestone/project-level issues.
    pub projects: Vec<ScopeProject>,
    /// Deduplicated union of all scope issues.
    pub scope_issues: Vec<ScopeIssue>,
    /// Issues selected by explicit issue selectors and their descendants.
    pub issue_selector_issues: Vec<ScopeIssue>,
    /// Complete blocker closures, prerequisites before dependents.
    pub blocker_layers: Vec<Vec<String>>,
    /// Unavailable references of the scope; omitted when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<ReferenceWarning>,
}

/// Combined scope status, blocker attribution, and eligible ready work.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeStatus {
    /// Unix seconds when the source snapshot was fetched.
    pub fetched_at: i64,
    /// Exact milestone IDs or names limiting blocker roots and ready work; empty means all scope work.
    pub work_milestones: Vec<String>,
    /// Ready issues outside the selected work milestones; zero without a filter.
    pub excluded_ready_count: usize,
    /// Selected projects and milestone status, in deterministic order.
    pub projects: Vec<ScopeProjectStatus>,
    /// Complete prerequisite closure in FR-002 layer order.
    pub blocker_layers: Vec<Vec<ScopeBlocker>>,
    /// Scope issues eligible under FR-001, in its deterministic order.
    pub ready_queue: Vec<ReadyItem>,
    /// Scope issues held by no project row: unprojected, or referencing an unavailable
    /// project. Omitted when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outside_projects: Option<ScopeUnmilestonedStatus>,
    /// Unavailable references of the scope; omitted when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<ReferenceWarning>,
    /// Merges, closures and PR openings inside the closed-since window, newest first.
    #[serde(default)]
    pub activity: Vec<ScopeActivity>,
}

/// Kind of scope activity event.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, PartialEq, Ord, PartialOrd, Serialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum ScopeActivityKind {
    Merged,
    Closed,
    Opened,
}

/// Pull request named by an activity event.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeActivityPr {
    /// Pull-request URL.
    pub url: String,
    /// Repository name without the owner.
    pub repo: String,
    /// Pull-request number.
    pub number: u64,
}

/// One dated event on an in-scope issue.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeActivity {
    /// UTC event time.
    pub at: String,
    /// What happened.
    pub kind: ScopeActivityKind,
    /// Issue identifier.
    pub identifier: String,
    /// Issue title.
    pub title: String,
    /// Project name.
    pub project: String,
    /// Pull request, for merged and opened events.
    pub pr: Option<ScopeActivityPr>,
}

/// One saved scope member, identified by its canonical Linear ID.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize, JsonSchema)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum ScopeMember {
    Initiative(String),
    Project(String),
    Milestone(String),
    Issue(String),
}

/// A bounded dependency-ordered handoff for an inline scope.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopePlanChunk {
    /// Unix seconds when the source snapshot was fetched.
    pub fetched_at: i64,
    /// Exact milestone IDs or names limiting handoff roots; empty means all scope work.
    pub work_milestones: Vec<String>,
    /// Ordered open scope issues included in the handoff.
    pub issues: Vec<ScopePlanIssue>,
    /// Unavailable references of the whole scope, regardless of the size limit; omitted
    /// when there are none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<ReferenceWarning>,
}

/// One open scope issue in a dependency-ordered handoff.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopePlanIssue {
    /// Stable Linear issue identifier.
    pub identifier: String,
    /// Issue title.
    pub title: String,
    /// Milestone name, or null for project-level and unprojected issues.
    pub milestone: Option<String>,
    /// Longest-path dependency layer from an issue without prerequisites.
    pub dependency_layer: usize,
    /// Whether this issue satisfies FR-001 ready-queue eligibility.
    pub ready: bool,
    /// Structured facts explaining its FR-001 readiness result.
    pub reasons: Vec<String>,
    /// Sorted identifiers of other open scope issues transitively blocked by this issue.
    pub unblocks: Vec<String>,
    /// Bounded Acceptance Criteria section excerpt from the structured description.
    pub acceptance_criteria: Option<String>,
    /// The Block slug when the issue carries exactly one `block/<slug>` label and its label
    /// list is complete; null for none, several or an incomplete list.
    pub block: Option<String>,
}

/// Status summary for one selected Linear project.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeProjectStatus {
    /// Linear project UUID.
    pub id: ProjectId,
    /// Human-readable project identifier, falling back to its UUID.
    pub identifier: String,
    /// Project name.
    pub name: String,
    /// Whether the entire project was selected or this row shows partial scope work.
    pub membership: ScopeProjectMembership,
    /// Linear project target date, when configured.
    pub target_date: Option<String>,
    /// Open scope issue counts by Linear workflow-state display name.
    pub open_by_state: Vec<ScopeStateCount>,
    /// Started scope issues assigned to this project.
    pub in_progress: Vec<ScopeIssue>,
    /// Issues completed inside the closed-since window, newest first.
    #[serde(default)]
    pub recently_closed: Vec<ScopeIssue>,
    /// Progress over countable scope leaf issues assigned to this project.
    pub progress: ScopeProgress,
    /// Open tickets not in a started state, without a Paused state, held by an open prerequisite.
    #[serde(default)]
    pub blocked: usize,
    /// Started tickets with no activity inside the stalled threshold.
    #[serde(default)]
    pub stalled: usize,
    /// Selected milestone status, in Linear milestone order.
    pub milestones: Vec<ScopeMilestoneStatus>,
    /// Status of scope issues assigned to the project without a milestone of the project.
    pub unmilestoned: ScopeUnmilestonedStatus,
}

/// Scope represented by one project status row.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ScopeProjectMembership {
    FullProject,
    PartialScope,
}

/// Status summary for one selected Linear project milestone.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeMilestoneStatus {
    /// Linear milestone UUID.
    pub id: String,
    /// Milestone name.
    pub name: String,
    /// Linear milestone target date, when configured.
    pub target_date: Option<String>,
    /// Open scope issue counts by Linear workflow-state display name.
    pub open_by_state: Vec<ScopeStateCount>,
    /// Started scope issues assigned to this milestone.
    pub in_progress: Vec<ScopeIssue>,
    /// Issues completed inside the closed-since window, newest first.
    #[serde(default)]
    pub recently_closed: Vec<ScopeIssue>,
    /// Progress over countable scope leaf issues assigned to this milestone.
    pub progress: ScopeProgress,
    /// Open tickets not in a started state, without a Paused state, held by an open prerequisite.
    #[serde(default)]
    pub blocked: usize,
    /// Started tickets with no activity inside the stalled threshold.
    #[serde(default)]
    pub stalled: usize,
}

/// Status of a group of scope issues outside any milestone: a project's issues without
/// one of its milestones, or the issues outside every project row.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeUnmilestonedStatus {
    /// Open scope issue counts by Linear workflow-state display name.
    pub open_by_state: Vec<ScopeStateCount>,
    /// Started scope issues without a milestone.
    pub in_progress: Vec<ScopeIssue>,
    /// Issues completed inside the closed-since window, newest first.
    #[serde(default)]
    pub recently_closed: Vec<ScopeIssue>,
    /// Progress over countable scope leaf issues without a milestone.
    pub progress: ScopeProgress,
    /// Open tickets not in a started state, without a Paused state, held by an open prerequisite.
    #[serde(default)]
    pub blocked: usize,
    /// Started tickets with no activity inside the stalled threshold.
    #[serde(default)]
    pub stalled: usize,
}

/// Open issue count for one workflow-state display name.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeStateCount {
    /// Linear workflow-state display name.
    pub state: String,
    /// Number of open resolved scope issues in this state and group.
    pub count: usize,
}

/// Leaf progress counts and completion percentage for one scope group.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeProgress {
    /// Completed countable leaf issues.
    pub done: usize,
    /// All countable leaf issues, excluding canceled and duplicate leaves.
    pub total: usize,
    /// Completion percentage from zero through 100, or null for no countable leaves.
    pub completed_percent: Option<f64>,
}

/// One issue in the complete prerequisite closure with its scope roots.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeBlocker {
    /// Stable Linear issue identifier.
    pub identifier: String,
    /// Issue title.
    pub title: String,
    /// Linear workflow-state display name.
    pub state: String,
    /// FR-001 classification of the issue state.
    pub classification: ScopeIssueClassification,
    /// Sorted stable identifiers of scope issues whose blocker closure contains this issue.
    pub scope_root_ids: Vec<String>,
}

/// FR-001 open and terminal workflow-state classes.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "PascalCase")]
pub enum ScopeIssueClassification {
    /// Issue is completed.
    Completed,
    /// Issue is canceled.
    Canceled,
    /// Issue remains open under FR-001.
    Open,
}

/// One selected project with issues grouped by their milestone association.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeProject {
    /// Linear project UUID.
    pub id: ProjectId,
    /// Human-readable project identifier, falling back to UUID.
    pub identifier: String,
    /// Project name.
    pub name: String,
    /// Project milestones in deterministic Linear order.
    pub milestones: Vec<ScopeMilestone>,
    /// Issues assigned to this project without a milestone.
    pub project_level_issues: Vec<ScopeIssue>,
}

/// Milestone metadata and its selected issues.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeMilestone {
    /// Linear milestone UUID.
    pub id: String,
    /// Milestone name.
    pub name: String,
    /// Optional milestone description.
    pub description: Option<String>,
    /// Issues assigned to this milestone.
    pub issues: Vec<ScopeIssue>,
}

/// Stable summary of a Linear issue included in scope.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScopeIssue {
    /// Linear issue UUID.
    pub id: IssueId,
    /// Human-readable issue identifier.
    pub identifier: String,
    /// Issue title.
    pub title: String,
    /// Workflow state name.
    pub state: String,
    /// Assignee display name, when assigned.
    #[serde(default)]
    pub assignee: Option<String>,
    /// UTC time the issue started, when Linear recorded it.
    #[serde(default)]
    pub started_at: Option<String>,
    /// UTC time the issue completed, when Linear recorded it.
    #[serde(default)]
    pub completed_at: Option<String>,
    /// Linked GitHub pull requests; empty when none.
    #[serde(default)]
    pub prs: Vec<PullRequestFact>,
    /// Latest of the issue's update time and its pull requests' created, updated and merged
    /// times; null when none is known.
    #[serde(default)]
    pub last_activity_at: Option<String>,
}

/// Issue summary included in a project chunk.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChunkIssue {
    /// Issue identifier.
    pub identifier: String,
    /// Issue title.
    pub title: String,
    /// Structured issue description.
    pub description: Option<String>,
    /// Workflow state name.
    pub state: String,
    /// Direct prerequisite identifiers, including completed and cross-team issues.
    pub blocked_by: Vec<String>,
}

/// Kind of record returned from structured search.
#[derive(
    Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum SearchKind {
    /// Project record.
    Project,
    /// Issue record.
    Issue,
}

/// One matching structured project or issue.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SearchResult {
    /// Record kind.
    pub kind: SearchKind,
    /// Structured identifier, or UUID where no project identifier exists.
    pub identifier: String,
    /// Structured name or title.
    pub name: String,
}

pub(crate) fn issue_is_open(issue: &Issue) -> bool {
    !matches!(
        issue.state_type,
        WorkflowStateType::Completed | WorkflowStateType::Canceled | WorkflowStateType::Duplicate
    )
}

pub(crate) fn compare_f64(left: f64, right: f64) -> Ordering {
    left.total_cmp(&right)
}

#[cfg(test)]
mod tests {
    use super::{ProjectPriority, ProjectRunStatus};
    use std::str::FromStr;

    #[test]
    fn project_priority_tokens_map_exactly_to_linear_values() {
        let priorities = [
            ("0", ProjectPriority::None, "No priority"),
            ("1", ProjectPriority::Urgent, "Urgent"),
            ("2", ProjectPriority::High, "High"),
            ("3", ProjectPriority::Medium, "Medium"),
            ("4", ProjectPriority::Low, "Low"),
        ];
        for (token, priority, label) in priorities {
            let parsed = ProjectPriority::from_str(token).expect("supported priority");
            assert_eq!(parsed, priority);
            assert_eq!(
                parsed.linear_value(),
                i32::from_str(token).expect("integer token")
            );
            assert_eq!(parsed.label(), label);
        }
        for token in ["-1", "5", "1.0", "Urgent", "01"] {
            assert!(matches!(
                ProjectPriority::from_str(token),
                Err(crate::Error::InvalidProjectPriority { .. })
            ));
        }
    }

    #[test]
    fn project_status_tokens_are_exact_and_closed() {
        assert_eq!(
            ProjectRunStatus::from_str("Started").expect("Started token"),
            ProjectRunStatus::Started
        );
        assert_eq!(
            ProjectRunStatus::from_str("Paused").expect("Paused token"),
            ProjectRunStatus::Paused
        );
        assert!(matches!(
            ProjectRunStatus::from_str("Completed"),
            Err(crate::Error::InvalidProjectStatus { .. })
        ));
    }
}

/// Initiative identity and name attached to a project.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Initiative {
    /// Linear UUID.
    pub id: String,
    /// Human-readable Linear initiative identifier, such as I-10.
    #[serde(default)]
    pub identifier: String,
    /// Initiative name.
    pub name: String,
}

/// Linear workflow category catalog.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum WorkflowStateType {
    /// Requires triage.
    Triage,
    /// Deferred work.
    Backlog,
    /// Work not yet started.
    Unstarted,
    /// Work in progress.
    Started,
    /// Completed work.
    Completed,
    /// Canceled work.
    Canceled,
    /// Duplicate work.
    Duplicate,
}
