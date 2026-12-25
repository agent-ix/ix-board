// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `logjam`: started tickets of a program that have had no activity for longer than a threshold,
//! each with the cause of the wait, an action and an owner.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::Serialize;

use crate::model::{Issue, IssueId, PullRequestStatus, WorkflowStateType, WorkspaceSnapshot};
use crate::scope_activity::{PAUSED_STATE, epoch, has_open_prerequisite, last_activity_at};

/// The report's schema version.
pub const SCHEMA_VERSION: u32 = 1;
/// Default `--stuck-after` threshold: 30 minutes.
pub const DEFAULT_STUCK_AFTER_SECONDS: u64 = 30 * 60;
/// Text printed where a cause, action or owner has no structured source.
pub const NOT_RECORDED: &str = "not recorded";
/// Causes the report never reads: a stuck ticket they explain shows `not_recorded`.
pub const CAUSES_NOT_READ: [&str; 3] = ["build_queue", "failing_main", "waiting_on_owner"];

/// Why a ticket is stuck, from structured facts only.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// A direct prerequisite is not completed or canceled.
    Dependency,
    /// A linked pull request is open or a draft.
    Review,
    /// The shared Linear allowance is in a server cooldown.
    ApiLimit,
    /// No structured fact explains the wait.
    NotRecorded,
}

/// One stuck ticket.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Flag {
    /// Ticket identifier.
    pub ticket: String,
    /// Ticket title.
    pub title: String,
    /// Seconds since the ticket's last activity.
    pub idle_seconds: u64,
    /// The cause of the wait.
    pub cause: Cause,
    /// What the cause names: blocker tickets or pull requests; empty when none.
    pub evidence: Vec<String>,
    /// What to do next.
    pub action: String,
    /// Who does it, or `not recorded`.
    pub owner: String,
}

/// The logjam report.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct LogjamReport {
    /// The report's schema version.
    pub schema_version: u32,
    /// The program.
    pub program: String,
    /// Unix seconds of the Linear snapshot.
    pub snapshot_fetched_at: i64,
    /// The threshold in seconds.
    pub stuck_after_seconds: u64,
    /// Causes this report does not read.
    pub causes_not_read: Vec<&'static str>,
    /// Stuck tickets, longest idle first.
    pub flags: Vec<Flag>,
}

/// Everything the report reads.
pub struct LogjamInput<'a> {
    /// The program name.
    pub program: &'a str,
    /// The Linear snapshot.
    pub snapshot: &'a WorkspaceSnapshot,
    /// Upper-case identifiers of the program's tickets.
    pub members: &'a BTreeSet<String>,
    /// Unix seconds treated as now.
    pub now: i64,
    /// Idle age in seconds past which a started ticket is stuck.
    pub stuck_after_seconds: u64,
    /// End of the shared Linear server cooldown, Unix seconds, when one is active.
    pub api_limit_until: Option<i64>,
}

/// Flags every started leaf ticket of the program idle for longer than the threshold.
#[must_use]
#[implements(
    "FR-085-AC-1",
    "FR-085-AC-2",
    "FR-085-AC-3",
    "FR-085-AC-4",
    "FR-085-AC-5"
)]
pub fn build(input: &LogjamInput<'_>) -> LogjamReport {
    let by_id: BTreeMap<IssueId, &Issue> = input
        .snapshot
        .issues
        .iter()
        .map(|issue| (issue.id.clone(), issue))
        .collect();
    let parents: BTreeSet<&IssueId> = input
        .snapshot
        .issues
        .iter()
        .filter_map(|issue| issue.parent_id.as_ref())
        .collect();
    let span = i64::try_from(input.stuck_after_seconds).unwrap_or(i64::MAX);
    let cutoff = input.now.saturating_sub(span);
    let api_limited = input.api_limit_until.is_some_and(|until| until > input.now);
    let mut flags: Vec<Flag> = input
        .snapshot
        .issues
        .iter()
        .filter(|issue| {
            input
                .members
                .contains(&issue.identifier.to_ascii_uppercase())
        })
        .filter(|issue| issue.state_type == WorkflowStateType::Started)
        .filter(|issue| issue.state_name != PAUSED_STATE && !parents.contains(&issue.id))
        .filter_map(|issue| {
            let at = last_activity_at(issue).as_deref().and_then(epoch)?;
            (at < cutoff).then(|| {
                let idle = u64::try_from(input.now.saturating_sub(at)).unwrap_or(0);
                flag(issue, idle, &by_id, api_limited)
            })
        })
        .collect();
    flags.sort_by(|a, b| {
        b.idle_seconds
            .cmp(&a.idle_seconds)
            .then_with(|| a.ticket.cmp(&b.ticket))
    });
    LogjamReport {
        schema_version: SCHEMA_VERSION,
        program: input.program.to_owned(),
        snapshot_fetched_at: input.snapshot.fetched_at,
        stuck_after_seconds: input.stuck_after_seconds,
        causes_not_read: CAUSES_NOT_READ.to_vec(),
        flags,
    }
}

fn flag(issue: &Issue, idle_seconds: u64, by_id: &BTreeMap<IssueId, &Issue>, api: bool) -> Flag {
    let assignee = || {
        issue
            .assignee_name
            .clone()
            .unwrap_or_else(|| NOT_RECORDED.to_owned())
    };
    let (cause, evidence, action, owner) = if has_open_prerequisite(issue, by_id) {
        let open: Vec<&Issue> = issue
            .blocked_by
            .iter()
            .filter_map(|id| by_id.get(id).copied())
            .filter(|blocker| {
                !matches!(
                    blocker.state_type,
                    WorkflowStateType::Completed | WorkflowStateType::Canceled
                )
            })
            .collect();
        let names: Vec<String> = open.iter().map(|b| b.identifier.clone()).collect();
        let action = if names.is_empty() {
            "find the unrecorded prerequisite".to_owned()
        } else {
            format!("finish or unblock {}", names.join(", "))
        };
        let owner = open
            .iter()
            .find_map(|blocker| blocker.assignee_name.clone())
            .unwrap_or_else(assignee);
        (Cause::Dependency, names, action, owner)
    } else if let Some(pr) = issue.pull_requests.iter().find(|pr| {
        matches!(
            pr.status,
            PullRequestStatus::Open | PullRequestStatus::Draft
        )
    }) {
        let name = format!("{}#{}", pr.repo, pr.number);
        let action = if pr.status == PullRequestStatus::Draft {
            format!("mark {name} ready or close it")
        } else {
            format!("review and merge {name}")
        };
        (Cause::Review, vec![pr.url.clone()], action, assignee())
    } else if api {
        (
            Cause::ApiLimit,
            Vec::new(),
            "wait for the Linear cooldown to end".to_owned(),
            assignee(),
        )
    } else {
        (
            Cause::NotRecorded,
            Vec::new(),
            NOT_RECORDED.to_owned(),
            assignee(),
        )
    };
    Flag {
        ticket: issue.identifier.clone(),
        title: issue.title.clone(),
        idle_seconds,
        cause,
        evidence,
        action,
        owner,
    }
}

impl Cause {
    /// The text shown for the cause.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Dependency => "dependency",
            Self::Review => "review",
            Self::ApiLimit => "api limit",
            Self::NotRecorded => NOT_RECORDED,
        }
    }
}

/// Renders the report as text.
#[must_use]
pub fn render_text(report: &LogjamReport) -> String {
    let mut lines = vec![format!(
        "Logjam of {} (idle over {}m; not read: {})",
        report.program,
        report.stuck_after_seconds / 60,
        report.causes_not_read.join(", ")
    )];
    if report.flags.is_empty() {
        lines.push("  (nothing stuck)".to_owned());
    }
    for flag in &report.flags {
        lines.push(format!(
            "  {} idle {}m: cause {}; action {}; owner {}",
            flag.ticket,
            flag.idle_seconds / 60,
            flag.cause.text(),
            flag.action,
            flag.owner
        ));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{PullRequestFact, TeamKey};
    use ix_trace_rs::trace;

    const NOW: i64 = 1_800_000_000;

    fn stamp(seconds_ago: i64) -> String {
        chrono::DateTime::from_timestamp(NOW - seconds_ago, 0)
            .expect("timestamp")
            .to_rfc3339()
    }

    fn issue(identifier: &str, idle: i64) -> Issue {
        Issue {
            id: IssueId(format!("id-{identifier}")),
            identifier: identifier.to_owned(),
            title: format!("title {identifier}"),
            description: None,
            state: "In Progress".to_owned(),
            state_name: "In Progress".to_owned(),
            state_type: WorkflowStateType::Started,
            parent_id: None,
            team_key: TeamKey("SWM".to_owned()),
            assignee_id: None,
            assignee_name: Some("Ada".to_owned()),
            project_id: None,
            project_milestone_id: None,
            priority: 0.0,
            sort_order: 0.0,
            blocked_by: Vec::new(),
            created_at: None,
            updated_at: Some(stamp(idle)),
            attachment_urls: Vec::new(),
            attachments_complete: true,
            started_at: None,
            completed_at: None,
            pull_requests: Vec::new(),
            labels: Vec::new(),
            labels_complete: true,
        }
    }

    fn pr(status: PullRequestStatus) -> PullRequestFact {
        PullRequestFact {
            url: "https://github.com/agent-ix/ix-board/pull/7".to_owned(),
            repo: "ix-board".to_owned(),
            number: 7,
            status,
            draft: false,
            created_at: None,
            merged_at: None,
            updated_at: None,
        }
    }

    fn run(issues: Vec<Issue>, limit: Option<i64>) -> LogjamReport {
        let members = issues
            .iter()
            .map(|i| i.identifier.to_ascii_uppercase())
            .collect();
        let snapshot = WorkspaceSnapshot {
            projects: Vec::new(),
            issues,
            fetched_at: NOW,
        };
        build(&LogjamInput {
            program: "p",
            snapshot: &snapshot,
            members: &members,
            now: NOW,
            stuck_after_seconds: DEFAULT_STUCK_AFTER_SECONDS,
            api_limit_until: limit,
        })
    }

    #[test]
    #[trace("FR-085-AC-1")]
    fn only_started_tickets_idle_past_the_threshold_are_flagged() {
        let mut paused = issue("SWM-3", 7200);
        paused.state_name = PAUSED_STATE.to_owned();
        let mut done = issue("SWM-4", 7200);
        done.state_type = WorkflowStateType::Completed;
        let report = run(
            vec![issue("SWM-1", 3600), issue("SWM-2", 600), paused, done],
            None,
        );
        let tickets: Vec<_> = report.flags.iter().map(|f| f.ticket.as_str()).collect();
        assert_eq!(tickets, ["SWM-1"]);
        assert_eq!(report.flags[0].idle_seconds, 3600);
    }

    #[test]
    #[trace("FR-085-AC-2")]
    fn an_open_prerequisite_is_a_dependency_owned_by_the_blockers_assignee() {
        let mut blocker = issue("SWM-9", 10);
        blocker.assignee_name = Some("Grace".to_owned());
        let mut stuck = issue("SWM-1", 3600);
        stuck.blocked_by = vec![blocker.id.clone()];
        let report = run(vec![stuck, blocker], None);
        let flag = &report.flags[0];
        assert_eq!(flag.cause, Cause::Dependency);
        assert_eq!(flag.evidence, ["SWM-9"]);
        assert_eq!(flag.action, "finish or unblock SWM-9");
        assert_eq!(flag.owner, "Grace");
    }

    #[test]
    #[trace("FR-085-AC-2")]
    fn an_open_pull_request_is_review_and_a_draft_asks_to_be_readied() {
        let mut open = issue("SWM-1", 3600);
        open.pull_requests = vec![pr(PullRequestStatus::Open)];
        let mut draft = issue("SWM-2", 3000);
        draft.pull_requests = vec![pr(PullRequestStatus::Draft)];
        let report = run(vec![open, draft], None);
        assert_eq!(report.flags[0].cause, Cause::Review);
        assert_eq!(report.flags[0].action, "review and merge ix-board#7");
        assert_eq!(report.flags[1].action, "mark ix-board#7 ready or close it");
    }

    #[test]
    #[trace("FR-085-AC-2")]
    fn a_merged_pull_request_explains_nothing() {
        let mut merged = issue("SWM-1", 3600);
        merged.pull_requests = vec![pr(PullRequestStatus::Merged)];
        let report = run(vec![merged], None);
        assert_eq!(report.flags[0].cause, Cause::NotRecorded);
    }

    #[test]
    #[trace("FR-085-AC-3")]
    fn an_active_cooldown_is_the_api_limit_only_when_nothing_more_specific_applies() {
        let mut reviewing = issue("SWM-1", 7200);
        reviewing.pull_requests = vec![pr(PullRequestStatus::Open)];
        let report = run(vec![reviewing, issue("SWM-2", 3600)], Some(NOW + 60));
        assert_eq!(report.flags[0].cause, Cause::Review);
        assert_eq!(report.flags[1].cause, Cause::ApiLimit);
        let expired = run(vec![issue("SWM-2", 3600)], Some(NOW - 1));
        assert_eq!(expired.flags[0].cause, Cause::NotRecorded);
    }

    #[test]
    #[trace("FR-085-AC-4")]
    fn an_unexplained_wait_prints_not_recorded_and_unassigned_owner_too() {
        let mut bare = issue("SWM-1", 3600);
        bare.assignee_name = None;
        let report = run(vec![bare], None);
        let flag = &report.flags[0];
        assert_eq!(flag.cause, Cause::NotRecorded);
        assert_eq!(flag.action, NOT_RECORDED);
        assert_eq!(flag.owner, NOT_RECORDED);
        let text = render_text(&report);
        assert!(text.contains("cause not recorded; action not recorded; owner not recorded"));
        assert!(text.contains("waiting_on_owner"));
    }

    #[test]
    #[trace("FR-085-AC-2")]
    fn an_unassigned_prerequisite_falls_back_to_the_tickets_assignee() {
        let mut blocker = issue("SWM-9", 10);
        blocker.assignee_name = None;
        let mut stuck = issue("SWM-1", 3600);
        stuck.blocked_by = vec![blocker.id.clone()];
        let report = run(vec![stuck, blocker], None);
        assert_eq!(report.flags[0].cause, Cause::Dependency);
        assert_eq!(report.flags[0].owner, "Ada");
    }

    #[test]
    #[trace("FR-085-AC-2")]
    fn a_prerequisite_missing_from_the_snapshot_is_a_dependency_with_no_evidence() {
        let mut stuck = issue("SWM-1", 3600);
        stuck.blocked_by = vec![IssueId("id-gone".to_owned())];
        let report = run(vec![stuck], None);
        let flag = &report.flags[0];
        assert_eq!(flag.cause, Cause::Dependency);
        assert!(flag.evidence.is_empty());
        assert_eq!(flag.action, "find the unrecorded prerequisite");
        assert_eq!(flag.owner, "Ada");
    }

    #[test]
    #[trace("FR-085-AC-1")]
    fn members_activity_boundary_and_pull_request_time_decide_who_is_flagged() {
        let outside = issue("SWM-1", 3600);
        let mut unknown = issue("SWM-2", 3600);
        unknown.updated_at = None;
        let mut recent_pr = issue("SWM-3", 3600);
        let mut fact = pr(PullRequestStatus::Open);
        fact.updated_at = Some(stamp(60));
        recent_pr.pull_requests = vec![fact];
        let exact = issue("SWM-4", 1800);
        let just_over = issue("SWM-5", 1801);
        let issues = vec![outside, unknown, recent_pr, exact, just_over];
        let members = ["SWM-2", "SWM-3", "SWM-4", "SWM-5"]
            .iter()
            .map(|id| (*id).to_owned())
            .collect();
        let snapshot = WorkspaceSnapshot {
            projects: Vec::new(),
            issues,
            fetched_at: NOW,
        };
        let report = build(&LogjamInput {
            program: "p",
            snapshot: &snapshot,
            members: &members,
            now: NOW,
            stuck_after_seconds: DEFAULT_STUCK_AFTER_SECONDS,
            api_limit_until: None,
        });
        let tickets: Vec<_> = report.flags.iter().map(|f| f.ticket.as_str()).collect();
        assert_eq!(tickets, ["SWM-5"]);
    }

    #[test]
    #[trace("FR-085-AC-4")]
    fn json_and_text_carry_the_documented_fields() {
        let report = run(vec![issue("SWM-1", 3600)], None);
        let json = serde_json::to_value(&report).expect("json");
        for key in [
            "schema_version",
            "program",
            "snapshot_fetched_at",
            "stuck_after_seconds",
            "causes_not_read",
            "flags",
        ] {
            assert!(json.get(key).is_some(), "missing {key}");
        }
        let flag = &json["flags"][0];
        for key in [
            "ticket",
            "title",
            "idle_seconds",
            "cause",
            "evidence",
            "action",
            "owner",
        ] {
            assert!(flag.get(key).is_some(), "missing {key}");
        }
        assert_eq!(flag["cause"], "not_recorded");
        assert!(
            render_text(&report)
                .contains("  SWM-1 idle 60m: cause not recorded; action not recorded; owner Ada")
        );
    }

    #[test]
    #[trace("FR-085-AC-5")]
    fn a_parent_is_not_flagged_and_the_longest_idle_comes_first() {
        let mut child = issue("SWM-2", 1900);
        let parent = issue("SWM-1", 9000);
        child.parent_id = Some(parent.id.clone());
        let older = issue("SWM-3", 5000);
        let report = run(vec![parent, child, older], None);
        let tickets: Vec<_> = report.flags.iter().map(|f| f.ticket.as_str()).collect();
        assert_eq!(tickets, ["SWM-3", "SWM-2"]);
    }
}
