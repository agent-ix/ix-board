// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_board::{
    Clock, Error, Issue, IssueId, Project, ProjectId, PullRequestFact, PullRequestStatus,
    ReadService, ScopeSelectors, ScopeStatus, TeamKey, WorkflowStateType, WorkspaceSnapshot,
    WorkspaceSource,
};
use tempfile::TempDir;

/// 2026-11-25T12:00:00Z.
const NOW: i64 = 1_795_608_000;
const FOUR_HOURS: u64 = 4 * 3600;

struct FixedClock;

impl Clock for FixedClock {
    fn now_epoch_seconds(&self) -> i64 {
        NOW
    }
}

struct FixtureSource(WorkspaceSnapshot);

impl WorkspaceSource for FixtureSource {
    fn cache_namespace(&self) -> String {
        "scope-blocked-stalled".to_owned()
    }

    fn fetch_workspace(&self) -> Result<WorkspaceSnapshot, Error> {
        Ok(self.0.clone())
    }
}

fn ago(hours: f64) -> String {
    let seconds = NOW - (hours * 3600.0) as i64;
    chrono::DateTime::from_timestamp(seconds, 0)
        .expect("timestamp in range")
        .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn project(number: usize) -> Project {
    Project {
        initiatives: Vec::new(),
        id: ProjectId(format!("p{number}")),
        identifier: Some(format!("SWM-P{number}")),
        name: format!("Project {number}"),
        updated_at: None,
        description: String::new(),
        content: None,
        status: "Started".to_owned(),
        status_name: None,
        status_category: Default::default(),
        priority: 2,
        sort_order: number as f64,
        target_date: None,
        team_keys: vec![TeamKey("SWM".to_owned())],
        milestones: Vec::new(),
    }
}

fn issue(
    number: usize,
    project: usize,
    state: &str,
    state_type: WorkflowStateType,
    updated_hours_ago: f64,
    blocked_by: &[usize],
) -> Issue {
    Issue {
        id: IssueId(format!("i{number}")),
        identifier: format!("SWM-{number}"),
        title: format!("Title {number}"),
        description: None,
        state: state.to_owned(),
        state_name: state.to_owned(),
        state_type,
        parent_id: None,
        team_key: TeamKey("SWM".to_owned()),
        assignee_id: None,
        assignee_name: None,
        project_id: Some(ProjectId(format!("p{project}"))),
        project_milestone_id: None,
        priority: 1.0,
        sort_order: number as f64,
        blocked_by: blocked_by
            .iter()
            .map(|id| IssueId(format!("i{id}")))
            .collect(),
        created_at: None,
        updated_at: Some(ago(updated_hours_ago)),
        attachment_urls: Vec::new(),
        attachments_complete: true,
        labels: Vec::new(),
        labels_complete: true,
        started_at: None,
        completed_at: None,
        pull_requests: Vec::new(),
    }
}

fn started(number: usize, project: usize, updated_hours_ago: f64) -> Issue {
    issue(
        number,
        project,
        "In Progress",
        WorkflowStateType::Started,
        updated_hours_ago,
        &[],
    )
}

/// Project one holds an active, a stalled, a blocked and two Paused tickets; project two
/// holds one ready ticket.
fn fixture() -> Vec<Issue> {
    vec![
        started(1, 1, 1.0),
        started(2, 1, 10.0),
        issue(3, 1, "Specced", WorkflowStateType::Unstarted, 1.0, &[1]),
        issue(4, 1, "Paused", WorkflowStateType::Backlog, 1.0, &[1]),
        issue(5, 1, "Paused", WorkflowStateType::Backlog, 1.0, &[]),
        issue(6, 2, "Specced", WorkflowStateType::Unstarted, 1.0, &[]),
    ]
}

fn status(issues: Vec<Issue>, stalled_after_seconds: u64) -> ScopeStatus {
    let directory = TempDir::new().expect("temporary directory");
    let snapshot = WorkspaceSnapshot {
        fetched_at: NOW,
        projects: vec![project(1), project(2)],
        issues,
    };
    let mut service = ReadService::with_clock(
        FixtureSource(snapshot),
        &directory.path().join("cache.sqlite"),
        FixedClock,
    )
    .expect("open service");
    service
        .scope_status_windowed(
            &ScopeSelectors {
                projects: vec!["SWM-P1".to_owned(), "SWM-P2".to_owned()],
                ..Default::default()
            },
            &[],
            48 * 3600,
            stalled_after_seconds,
        )
        .expect("scope status")
}

fn counts(status: &ScopeStatus, identifier: &str) -> (usize, usize) {
    let project = status
        .projects
        .iter()
        .find(|project| project.identifier == identifier)
        .expect("project row");
    (project.blocked, project.stalled)
}

/// Trace: FR-070-AC-1
#[test]
fn blocked_and_stalled_are_counted_on_the_project_that_holds_them() {
    let status = status(fixture(), FOUR_HOURS);
    assert_eq!(counts(&status, "SWM-P1"), (1, 1));
    assert_eq!(counts(&status, "SWM-P2"), (0, 0));
    let unmilestoned = &status.projects[0].unmilestoned;
    assert_eq!((unmilestoned.blocked, unmilestoned.stalled), (1, 1));
    let json = serde_json::to_value(&status).expect("json");
    assert_eq!(json["projects"][0]["blocked"], 1);
    assert_eq!(json["projects"][0]["stalled"], 1);
}

/// Trace: FR-070-AC-3
#[test]
fn a_shorter_stalled_after_counts_more_started_tickets() {
    let status = status(fixture(), 30 * 60);
    assert_eq!(counts(&status, "SWM-P1"), (1, 2));
}

/// Trace: FR-070-AC-4, FR-001-AC-1
#[test]
fn a_paused_ticket_is_not_in_progress_stalled_blocked_or_ready() {
    let status = status(fixture(), FOUR_HOURS);
    let project = &status.projects[0];
    assert!(
        project
            .in_progress
            .iter()
            .all(|issue| issue.identifier != "SWM-4" && issue.identifier != "SWM-5")
    );
    // SWM-4 would be blocked by SWM-1 if it were not Paused.
    assert_eq!(project.blocked, 1);
    let ready = status
        .ready_queue
        .iter()
        .map(|item| item.identifier.as_str())
        .collect::<Vec<_>>();
    assert_eq!(ready, ["SWM-6"]);
}

/// Trace: FR-070-AC-2
#[test]
fn last_activity_is_the_latest_of_update_and_pull_request_times() {
    let mut worked = started(2, 1, 10.0);
    worked.pull_requests.push(PullRequestFact {
        url: "https://github.com/agent-ix/repo/pull/9".to_owned(),
        repo: "repo".to_owned(),
        number: 9,
        status: PullRequestStatus::Open,
        draft: false,
        created_at: Some(ago(20.0)),
        merged_at: None,
        updated_at: Some(ago(2.0)),
    });
    let mut idle = started(1, 1, 1.0);
    idle.updated_at = None;
    let status = status(vec![idle, worked], FOUR_HOURS);
    let project = &status.projects[0];
    let by_id = |id: &str| {
        project
            .in_progress
            .iter()
            .find(|issue| issue.identifier == id)
            .expect("in progress")
    };
    assert_eq!(by_id("SWM-2").last_activity_at, Some(ago(2.0)));
    assert_eq!(by_id("SWM-1").last_activity_at, None);
    // The PR keeps SWM-2 active, and SWM-1 has no known activity to be stale.
    assert_eq!(project.stalled, 0);
}
