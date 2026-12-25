// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Recently closed tickets and linked pull-request events for scope status.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use crate::model::{
    Issue, IssueId, PullRequestFact, PullRequestStatus, ScopeActivity, ScopeActivityKind,
    ScopeActivityPr, ScopeIssue, WorkflowStateType,
};

/// Default `--closed-since` window: 48 hours.
pub const DEFAULT_CLOSED_SINCE_SECONDS: u64 = 48 * 60 * 60;
/// Display name of the workflow state that parks a ticket: not blocked, stalled or ready.
pub(crate) const PAUSED_STATE: &str = "Paused";
/// Default `--stalled-after` threshold: 4 hours.
pub const DEFAULT_STALLED_AFTER_SECONDS: u64 = 4 * 60 * 60;
const RECENTLY_CLOSED_CAP: usize = 50;
const ACTIVITY_CAP: usize = 200;
/// Clock skew tolerated between Linear or GitHub timestamps and the local clock.
const FORWARD_SKEW_SECONDS: i64 = 5 * 60;

pub(crate) fn epoch(value: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|parsed| parsed.timestamp())
}

/// The time window activity is reported over.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ActivityWindow {
    /// Unix seconds treated as now.
    pub now: i64,
    /// Window length in seconds.
    pub closed_since_seconds: u64,
    /// Age in seconds past which a started issue without activity is stalled.
    pub stalled_after_seconds: u64,
}

impl ActivityWindow {
    fn cutoff(self) -> i64 {
        let span = i64::try_from(self.closed_since_seconds).unwrap_or(i64::MAX);
        self.now.saturating_sub(span)
    }

    fn contains(self, timestamp: Option<&str>) -> bool {
        let latest = self.now.saturating_add(FORWARD_SKEW_SECONDS);
        timestamp
            .and_then(epoch)
            .is_some_and(|at| at >= self.cutoff() && at <= latest)
    }
}

/// Builds the scope summary of an issue, with `state` as its displayed state.
pub(crate) fn scope_issue_with_state(issue: &Issue, state: String) -> ScopeIssue {
    ScopeIssue {
        id: issue.id.clone(),
        identifier: issue.identifier.clone(),
        title: issue.title.clone(),
        state,
        assignee: issue.assignee_name.clone(),
        started_at: issue.started_at.clone(),
        completed_at: issue.completed_at.clone(),
        prs: issue.pull_requests.clone(),
        last_activity_at: last_activity_at(issue),
    }
}

/// Latest of the issue's update time and its pull requests' created, updated and merged
/// times, as the text the source gave.
#[implements("FR-070-AC-2")]
pub(crate) fn last_activity_at(issue: &Issue) -> Option<String> {
    issue
        .updated_at
        .iter()
        .chain(issue.pull_requests.iter().flat_map(|pr| {
            [&pr.created_at, &pr.updated_at, &pr.merged_at]
                .into_iter()
                .flatten()
        }))
        .filter_map(|text| epoch(text).map(|at| (at, text)))
        .max_by_key(|(at, _)| *at)
        .map(|(_, text)| text.clone())
}

/// Started leaf issues whose last activity is older than the stalled threshold.
#[implements("FR-070-AC-1", "FR-070-AC-3", "FR-070-AC-6")]
pub(crate) fn stalled_count(
    issues: &[&Issue],
    leaf_ids: &BTreeSet<IssueId>,
    window: ActivityWindow,
    by_id: &BTreeMap<IssueId, &Issue>,
) -> usize {
    let span = i64::try_from(window.stalled_after_seconds).unwrap_or(i64::MAX);
    let cutoff = window.now.saturating_sub(span);
    issues
        .iter()
        .filter(|issue| leaf_ids.contains(&issue.id))
        .filter(|issue| issue.state_type == WorkflowStateType::Started)
        .filter(|issue| issue.state_name != PAUSED_STATE && !has_open_prerequisite(issue, by_id))
        .filter_map(|issue| last_activity_at(issue).as_deref().and_then(epoch))
        .filter(|at| *at < cutoff)
        .count()
}

/// Started leaf issues with an unresolved prerequisite, excluding Paused work.
#[implements("FR-070-AC-1", "FR-070-AC-4", "FR-070-AC-6")]
pub(crate) fn blocked_count(
    issues: &[&Issue],
    leaf_ids: &BTreeSet<IssueId>,
    by_id: &BTreeMap<IssueId, &Issue>,
) -> usize {
    issues
        .iter()
        .filter(|issue| leaf_ids.contains(&issue.id))
        .filter(|issue| {
            issue.state_type == WorkflowStateType::Started && issue.state_name != PAUSED_STATE
        })
        .filter(|issue| has_open_prerequisite(issue, by_id))
        .count()
}

pub(crate) fn has_open_prerequisite(issue: &Issue, by_id: &BTreeMap<IssueId, &Issue>) -> bool {
    issue.blocked_by.iter().any(|id| {
        by_id.get(id).is_none_or(|blocker| {
            !matches!(
                blocker.state_type,
                WorkflowStateType::Completed | WorkflowStateType::Canceled
            )
        })
    })
}

/// Completed issues whose completion falls inside the window, newest first, capped at 50.
pub(crate) fn recently_closed(issues: &[&Issue], window: ActivityWindow) -> Vec<ScopeIssue> {
    let mut closed = issues
        .iter()
        .copied()
        .filter(|issue| {
            issue.state_type == WorkflowStateType::Completed
                && window.contains(issue.completed_at.as_deref())
        })
        .map(|issue| {
            let at = issue
                .completed_at
                .as_deref()
                .and_then(epoch)
                .unwrap_or(i64::MIN);
            (at, scope_issue_with_state(issue, issue.state_name.clone()))
        })
        .collect::<Vec<_>>();
    closed.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.1.identifier.cmp(&right.1.identifier))
    });
    closed
        .into_iter()
        .take(RECENTLY_CLOSED_CAP)
        .map(|(_, issue)| issue)
        .collect()
}

/// Dated events for the issues of one project, unsorted and not yet capped.
pub(crate) fn project_events(
    project_name: &str,
    issues: &[&Issue],
    window: ActivityWindow,
) -> Vec<(i64, ScopeActivity)> {
    let mut events = Vec::new();
    let mut push = |kind, timestamp: &str, issue: &Issue, pr: Option<&PullRequestFact>| {
        if let Some(at_epoch) = epoch(timestamp) {
            events.push((
                at_epoch,
                ScopeActivity {
                    at: timestamp.to_owned(),
                    kind,
                    identifier: issue.identifier.clone(),
                    title: issue.title.clone(),
                    project: project_name.to_owned(),
                    pr: pr.map(|pr| ScopeActivityPr {
                        url: pr.url.clone(),
                        repo: pr.repo.clone(),
                        number: pr.number,
                    }),
                },
            ));
        }
    };
    for issue in issues {
        for pr in &issue.pull_requests {
            if let Some(at) = pr
                .merged_at
                .as_deref()
                .filter(|at| window.contains(Some(at)))
            {
                push(ScopeActivityKind::Merged, at, issue, Some(pr));
            }
            if let Some(at) = pr
                .created_at
                .as_deref()
                .filter(|at| window.contains(Some(at)))
            {
                push(ScopeActivityKind::Opened, at, issue, Some(pr));
            }
        }
        if issue.state_type == WorkflowStateType::Completed
            && let Some(at) = issue
                .completed_at
                .as_deref()
                .filter(|at| window.contains(Some(at)))
        {
            push(ScopeActivityKind::Closed, at, issue, None);
        }
    }
    events
}

/// Orders events newest first, drops repeats of (kind, identifier, pr url), and caps at 200.
pub(crate) fn finish_activity(mut events: Vec<(i64, ScopeActivity)>) -> Vec<ScopeActivity> {
    events.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.1.identifier.cmp(&right.1.identifier))
            .then_with(|| left.1.kind.cmp(&right.1.kind))
    });
    let mut seen = BTreeSet::new();
    events
        .into_iter()
        .map(|(_, event)| event)
        .filter(|event| {
            seen.insert((
                event.kind,
                event.identifier.clone(),
                event.pr.as_ref().map(|pr| pr.url.clone()),
            ))
        })
        .take(ACTIVITY_CAP)
        .collect()
}

impl PullRequestStatus {
    /// Maps Linear attachment metadata status text to a status; anything else is unknown.
    pub(crate) fn from_metadata(status: Option<&str>) -> Self {
        match status {
            Some("open") => Self::Open,
            Some("draft") => Self::Draft,
            Some("merged") => Self::Merged,
            Some("closed") => Self::Closed,
            _ => Self::Unknown,
        }
    }
}
