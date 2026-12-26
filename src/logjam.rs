// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `logjam`: started tickets of a program that have had no activity for longer than a threshold,
//! each with the cause of the wait, an action and an owner.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use crate::logjam_facts::WaitFacts;
use crate::model::{Issue, IssueId, PullRequestStatus, WorkflowStateType, WorkspaceSnapshot};
use crate::scope_activity::{PAUSED_STATE, epoch, has_open_prerequisite, last_activity_at};

/// The report's schema version.
pub const SCHEMA_VERSION: u32 = 1;
/// Default `--stuck-after` threshold: 30 minutes.
pub const DEFAULT_STUCK_AFTER_SECONDS: u64 = 30 * 60;
/// Text printed where a cause, action or owner has no structured source.
pub const NOT_RECORDED: &str = "not recorded";

/// Why a ticket is stuck, from structured facts only.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// A direct prerequisite is not completed or canceled.
    Dependency,
    /// A linked pull request is open or a draft.
    Review,
    /// The plan holds the ticket on the owner.
    WaitingOnOwner,
    /// The ticket has an ix-build request queued or admitted.
    BuildQueue,
    /// The main branch of a repository of the ticket fails its checks.
    FailingMain,
    /// The shared Linear allowance is in a server cooldown.
    ApiLimit,
    /// No structured fact explains the wait.
    NotRecorded,
    /// A gate explicitly recorded on the plan.
    #[serde(untagged)]
    RecordedWait(crate::plan::document::WaitKind),
}

/// One stuck ticket.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Flag {
    /// Ticket identifier.
    pub ticket: String,
    /// Ticket title.
    pub title: String,
    /// Seconds since the ticket's last activity.
    pub idle_seconds: u64,
    /// Unix milliseconds the ticket became stuck: its last activity plus the threshold.
    pub stuck_since_ms: i64,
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
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LogjamReport {
    /// The report's schema version.
    pub schema_version: u32,
    /// The program.
    pub program: String,
    /// Unix seconds of the Linear snapshot.
    pub snapshot_fetched_at: i64,
    /// The threshold in seconds.
    pub stuck_after_seconds: u64,
    /// Causes whose source was not read, so a ticket they explain shows `not_recorded`.
    pub causes_not_read: Vec<String>,
    /// Why each of `causes_not_read` was not read.
    pub not_read_reasons: BTreeMap<String, String>,
    /// Stuck tickets, longest idle first.
    pub flags: Vec<Flag>,
}

/// Everything the report reads.
#[derive(Clone)]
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
    /// The plan's owner holds, the build queue and the state of main.
    pub facts: &'a WaitFacts,
}

/// Flags every started leaf ticket of the program idle for longer than the threshold.
#[must_use]
#[implements(
    "FR-085-AC-1",
    "FR-085-AC-2",
    "FR-085-AC-3",
    "FR-085-AC-4",
    "FR-085-AC-5",
    "FR-085-AC-7",
    "FR-085-AC-8",
    "FR-085-AC-9"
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
                flag(issue, idle, &by_id, api_limited, input)
            })
        })
        .collect();
    flags.sort_by(|a, b| {
        b.idle_seconds
            .cmp(&a.idle_seconds)
            .then_with(|| a.ticket.cmp(&b.ticket))
    });
    let not_read = if flags.is_empty() {
        BTreeMap::new()
    } else {
        not_read(input.facts, &flags)
    };
    LogjamReport {
        schema_version: SCHEMA_VERSION,
        program: input.program.to_owned(),
        snapshot_fetched_at: input.snapshot.fetched_at,
        stuck_after_seconds: input.stuck_after_seconds,
        causes_not_read: not_read.keys().cloned().collect(),
        not_read_reasons: not_read,
        flags,
    }
}

/// The causes whose source was not read for a flagged ticket, with why.
fn not_read(facts: &WaitFacts, flags: &[Flag]) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    if let Err(reason) = &facts.build_queue {
        found.insert("build_queue".to_owned(), reason.clone());
    }
    match &facts.failing_main {
        Err(reason) => {
            found.insert("failing_main".to_owned(), reason.clone());
        }
        Ok(_) => {
            let unread = flags
                .iter()
                .find_map(|flag| facts.main_unread.get(&flag.ticket.to_ascii_uppercase()));
            if let Some(reason) = unread {
                found.insert("failing_main".to_owned(), reason.clone());
            }
        }
    }
    found
}

/// Builds the report with the owner holds alone, and when something is stuck reads the build
/// queue and the checks of main once, for the flagged tickets only, and builds it again.
#[must_use]
#[implements("FR-085-AC-7", "FR-085-AC-8")]
pub fn build_reading(
    input: &LogjamInput<'_>,
    read: impl FnOnce(&BTreeSet<String>) -> WaitFacts,
) -> LogjamReport {
    let first = build(input);
    if first.flags.is_empty() {
        return first;
    }
    let flagged = first
        .flags
        .iter()
        .map(|flag| flag.ticket.to_ascii_uppercase())
        .collect();
    let facts = read(&flagged);
    build(&LogjamInput {
        facts: &facts,
        ..input.clone()
    })
}

/// Cause, evidence, action and owner of a stuck ticket.
type Explained = (Cause, Vec<String>, String, String);

fn flag(
    issue: &Issue,
    idle_seconds: u64,
    by_id: &BTreeMap<IssueId, &Issue>,
    api: bool,
    input: &LogjamInput<'_>,
) -> Flag {
    let explanation = explain(issue, by_id, input.facts, api);
    let last_activity = input
        .now
        .saturating_sub(i64::try_from(idle_seconds).unwrap_or(i64::MAX));
    let threshold = i64::try_from(input.stuck_after_seconds).unwrap_or(i64::MAX);
    Flag {
        idle_seconds,
        stuck_since_ms: last_activity.saturating_add(threshold).saturating_mul(1000),
        ..explanation
    }
}

/// Applies logjam's first-match cause rules to `issue`, regardless of its tracker state.
///
/// This is shared with the factory view, whose eligibility comes from the fold rather than from
/// the tracker's started-ticket filter.
pub(crate) fn explain(
    issue: &Issue,
    by_id: &BTreeMap<IssueId, &Issue>,
    facts: &WaitFacts,
    api_limited: bool,
) -> Flag {
    let assignee = || {
        issue
            .assignee_name
            .clone()
            .unwrap_or_else(|| NOT_RECORDED.to_owned())
    };
    let key = issue.identifier.to_ascii_uppercase();
    let (cause, evidence, action, owner) = recorded_wait(&key, facts)
        .or_else(|| dependency(issue, by_id, &assignee))
        .or_else(|| review(issue, &assignee))
        .or_else(|| waiting_on_owner(&key, facts))
        .or_else(|| build_queue(&key, facts, &assignee))
        .or_else(|| failing_main(&key, facts, &assignee))
        .or_else(|| {
            api_limited.then(|| {
                (
                    Cause::ApiLimit,
                    Vec::new(),
                    "wait for the Linear cooldown to end".to_owned(),
                    assignee(),
                )
            })
        })
        .unwrap_or_else(|| {
            (
                Cause::NotRecorded,
                Vec::new(),
                NOT_RECORDED.to_owned(),
                assignee(),
            )
        });
    Flag {
        ticket: issue.identifier.clone(),
        title: issue.title.clone(),
        idle_seconds: 0,
        stuck_since_ms: 0,
        cause,
        evidence,
        action,
        owner,
    }
}

fn dependency(
    issue: &Issue,
    by_id: &BTreeMap<IssueId, &Issue>,
    assignee: &dyn Fn() -> String,
) -> Option<Explained> {
    if !has_open_prerequisite(issue, by_id) {
        return None;
    }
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
    Some((Cause::Dependency, names, action, owner))
}

fn review(issue: &Issue, assignee: &dyn Fn() -> String) -> Option<Explained> {
    let pr = issue.pull_requests.iter().find(|pr| {
        matches!(
            pr.status,
            PullRequestStatus::Open | PullRequestStatus::Draft
        )
    })?;
    let name = format!("{}#{}", pr.repo, pr.number);
    let action = if pr.status == PullRequestStatus::Draft {
        format!("mark {name} ready or close it")
    } else {
        format!("review and merge {name}")
    };
    Some((Cause::Review, vec![pr.url.clone()], action, assignee()))
}

fn recorded_wait(key: &str, facts: &WaitFacts) -> Option<Explained> {
    let (item, wait) = facts.recorded_gates.get(key)?;
    Some((
        Cause::RecordedWait(wait.kind?),
        vec![wait.reason.clone()],
        format!("resolve the recorded wait and run ix-board plan release {item}"),
        wait.on.clone()?,
    ))
}

fn waiting_on_owner(key: &str, facts: &WaitFacts) -> Option<Explained> {
    let reason = facts.owner_holds.get(key)?;
    Some((
        Cause::WaitingOnOwner,
        vec![reason.clone()],
        "the owner answers the plan hold, then release it".to_owned(),
        crate::logjam_facts::OWNER.to_owned(),
    ))
}

fn build_queue(key: &str, facts: &WaitFacts, assignee: &dyn Fn() -> String) -> Option<Explained> {
    let requests = facts.build_queue.as_ref().ok()?.get(key)?;
    Some((
        Cause::BuildQueue,
        requests.clone(),
        "wait for ix-build to admit the queued request".to_owned(),
        assignee(),
    ))
}

fn failing_main(key: &str, facts: &WaitFacts, assignee: &dyn Fn() -> String) -> Option<Explained> {
    let repos = facts.failing_main.as_ref().ok()?.get(key)?;
    Some((
        Cause::FailingMain,
        repos.clone(),
        format!("fix the failing checks of main in {}", repos.join(", ")),
        assignee(),
    ))
}

impl Cause {
    /// The text shown for the cause.
    #[must_use]
    pub const fn text(self) -> &'static str {
        match self {
            Self::Dependency => "dependency",
            Self::Review => "review",
            Self::WaitingOnOwner => "waiting on the owner",
            Self::BuildQueue => "build queue",
            Self::FailingMain => "failing main",
            Self::ApiLimit => "api limit",
            Self::NotRecorded => NOT_RECORDED,
            Self::RecordedWait(kind) => kind.as_str(),
        }
    }
}

/// Renders the report as text.
#[must_use]
pub fn render_text(report: &LogjamReport) -> String {
    let not_read = if report.causes_not_read.is_empty() {
        String::new()
    } else {
        format!("; not read: {}", report.causes_not_read.join(", "))
    };
    let mut lines = vec![format!(
        "Logjam of {} (idle over {}m{not_read})",
        report.program,
        report.stuck_after_seconds / 60,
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
            facts: &WaitFacts::default(),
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
    fn cause_explanation_is_available_for_a_backlog_ticket() {
        let blocker = issue("SWM-9", 10);
        let mut backlog = issue("SWM-1", 3600);
        backlog.state_type = WorkflowStateType::Backlog;
        backlog.blocked_by = vec![blocker.id.clone()];
        let issues = [backlog.clone(), blocker];
        let by_id = issues
            .iter()
            .map(|issue| (issue.id.clone(), issue))
            .collect();

        let explanation = explain(&backlog, &by_id, &WaitFacts::default(), false);

        assert_eq!(explanation.cause, Cause::Dependency);
        assert_eq!(explanation.evidence, ["SWM-9"]);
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
        assert!(text.contains("not read: build_queue, failing_main"));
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
            facts: &WaitFacts::default(),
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

    fn with_facts(issues: Vec<Issue>, facts: &WaitFacts) -> LogjamReport {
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
            api_limit_until: Some(NOW + 60),
            facts,
        })
    }

    fn facts() -> WaitFacts {
        WaitFacts {
            recorded_gates: BTreeMap::new(),
            owner_holds: BTreeMap::from([("SWM-1".to_owned(), "needs a decision".to_owned())]),
            build_queue: Ok(BTreeMap::from([(
                "SWM-2".to_owned(),
                vec!["s:r1".to_owned()],
            )])),
            failing_main: Ok(BTreeMap::from([(
                "SWM-3".to_owned(),
                vec!["agent-ix/ix-board".to_owned()],
            )])),
            main_unread: BTreeMap::new(),
        }
    }

    #[test]
    #[trace("FR-085-AC-7")]
    fn a_queued_build_is_the_build_queue_below_dependency_and_review() {
        let mut reviewing = issue("SWM-2", 3600);
        reviewing.pull_requests = vec![pr(PullRequestStatus::Open)];
        let report = with_facts(vec![issue("SWM-2", 3600)], &facts());
        assert_eq!(report.flags[0].cause, Cause::BuildQueue);
        assert_eq!(report.flags[0].evidence, ["s:r1"]);
        assert_eq!(report.flags[0].owner, "Ada");
        let report = with_facts(vec![reviewing], &facts());
        assert_eq!(report.flags[0].cause, Cause::Review);
        let unread = WaitFacts {
            build_queue: Err("ix-build: not found".to_owned()),
            ..facts()
        };
        let report = with_facts(vec![issue("SWM-2", 3600)], &unread);
        assert_eq!(report.flags[0].cause, Cause::ApiLimit);
        assert!(report.causes_not_read.iter().any(|c| c == "build_queue"));
        assert_eq!(
            report.not_read_reasons["build_queue"],
            "ix-build: not found"
        );
    }

    #[test]
    #[trace("FR-085-AC-8")]
    fn a_failing_main_explains_a_ticket_after_the_causes_above_it() {
        let report = with_facts(vec![issue("SWM-3", 3600)], &facts());
        assert_eq!(report.flags[0].cause, Cause::FailingMain);
        assert_eq!(report.flags[0].evidence, ["agent-ix/ix-board"]);
        assert_eq!(
            report.flags[0].action,
            "fix the failing checks of main in agent-ix/ix-board"
        );
        let unread = WaitFacts {
            failing_main: Err("rate limited".to_owned()),
            ..facts()
        };
        let report = with_facts(vec![issue("SWM-3", 3600)], &unread);
        assert_eq!(report.flags[0].cause, Cause::ApiLimit);
        assert!(report.causes_not_read.iter().any(|c| c == "failing_main"));
    }

    #[test]
    #[trace("FR-085-AC-9")]
    fn a_plan_hold_on_the_owner_names_the_owner_as_the_party_awaited() {
        let report = with_facts(vec![issue("SWM-1", 3600)], &facts());
        let flag = &report.flags[0];
        assert_eq!(flag.cause, Cause::WaitingOnOwner);
        assert_eq!(flag.evidence, ["needs a decision"]);
        assert_eq!(flag.owner, "owner");
        assert_eq!(flag.cause.text(), "waiting on the owner");
    }

    #[test]
    #[trace("FR-085-AC-9", "FR-090-AC-5")]
    fn recorded_wait_kinds_explain_a_ticket_from_the_clearer_and_the_reason() {
        use crate::plan::document::{Wait, WaitKind};
        let mut plan = crate::factory::tests::plan();
        plan.changes[0].ticket = "SWM-1".into();
        plan.batches[0].members = vec!["SWM-1".into()];
        plan.batches[0].status.wait = Some(Wait {
            kind: Some(WaitKind::PermissionOrSafetyRefusal),
            on: Some("safety lead".into()),
            reason: "approval refused to an agent".into(),
            since_ms: NOW,
            by: "coordinator".into(),
            resumes_to: "Coding".into(),
        });
        let mut input = facts();
        input.recorded_gates = crate::logjam_facts::recorded_gates(&plan);
        let report = with_facts(vec![issue("SWM-1", 3600)], &input);
        let flag = &report.flags[0];
        assert_eq!(flag.owner, "safety lead");
        assert!(flag.action.ends_with("plan release B-1"), "{}", flag.action);
        assert_eq!(flag.evidence, ["approval refused to an agent"]);
        assert_eq!(
            flag.cause,
            Cause::RecordedWait(WaitKind::PermissionOrSafetyRefusal)
        );
        let wire = serde_json::to_value(flag).unwrap();
        assert_eq!(wire["cause"], "permission_or_safety_refusal");
        assert_eq!(serde_json::from_value::<Flag>(wire).unwrap(), *flag);
    }

    #[test]
    #[trace("FR-085-AC-11")]
    fn the_stuck_mark_begins_when_the_limit_is_passed() {
        let report = run(vec![issue("SWM-1", 3600)], None);
        assert_eq!(report.flags[0].stuck_since_ms, (NOW - 3600 + 1800) * 1000);
    }

    #[test]
    #[trace("FR-085-AC-7", "FR-085-AC-8")]
    fn a_clean_run_lists_no_cause_as_not_read() {
        let report = run(vec![issue("SWM-1", 60)], None);
        assert!(report.flags.is_empty());
        assert!(report.causes_not_read.is_empty());
        assert!(report.not_read_reasons.is_empty());
        let report = run(vec![issue("SWM-1", 3600)], None);
        assert_eq!(report.causes_not_read, ["build_queue", "failing_main"]);
    }

    #[test]
    #[trace("FR-085-AC-8")]
    fn an_unreadable_repository_drops_failing_main_only_for_its_tickets() {
        let facts = WaitFacts {
            failing_main: Ok(BTreeMap::from([(
                "SWM-3".to_owned(),
                vec!["o/a".to_owned()],
            )])),
            main_unread: BTreeMap::from([("SWM-4".to_owned(), "o/b: boom".to_owned())]),
            ..facts()
        };
        let report = with_facts(vec![issue("SWM-3", 3600), issue("SWM-4", 3500)], &facts);
        assert_eq!(report.flags[0].cause, Cause::FailingMain);
        assert_eq!(report.flags[1].cause, Cause::ApiLimit);
        assert_eq!(report.not_read_reasons["failing_main"], "o/b: boom");
        let report = with_facts(vec![issue("SWM-3", 3600)], &facts);
        assert!(
            report.causes_not_read.is_empty()
                || !report.causes_not_read.iter().any(|c| c == "failing_main")
        );
    }

    #[test]
    #[trace("FR-085-AC-7", "FR-085-AC-8")]
    fn the_build_queue_and_main_are_read_once_and_only_when_something_is_stuck() {
        let members = BTreeSet::from(["SWM-1".to_owned(), "SWM-2".to_owned()]);
        let owner_only = WaitFacts::default();
        let run_with = |idles: [i64; 2], reads: &mut Vec<Vec<String>>| {
            let snapshot = WorkspaceSnapshot {
                projects: Vec::new(),
                issues: vec![issue("SWM-1", idles[0]), issue("SWM-2", idles[1])],
                fetched_at: NOW,
            };
            build_reading(
                &LogjamInput {
                    program: "p",
                    snapshot: &snapshot,
                    members: &members,
                    now: NOW,
                    stuck_after_seconds: DEFAULT_STUCK_AFTER_SECONDS,
                    api_limit_until: None,
                    facts: &owner_only,
                },
                |flagged| {
                    reads.push(flagged.iter().cloned().collect());
                    facts()
                },
            )
        };
        let mut reads = Vec::new();
        let clean = run_with([60, 60], &mut reads);
        assert!(reads.is_empty());
        assert!(clean.flags.is_empty());
        let report = run_with([60, 3600], &mut reads);
        assert_eq!(reads, [["SWM-2"]]);
        // The second pass has the facts: SWM-2 is in the build queue.
        assert_eq!(report.flags[0].cause, Cause::BuildQueue);
        assert!(report.causes_not_read.is_empty());
    }

    #[test]
    #[trace("FR-085-AC-12")]
    fn failing_main_is_listed_unread_with_the_reason_when_github_is_off() {
        let off = WaitFacts {
            failing_main: Err(crate::logjam_facts::GITHUB_OFF.to_owned()),
            ..facts()
        };
        let report = with_facts(vec![issue("SWM-3", 3600)], &off);
        assert_eq!(report.flags[0].cause, Cause::ApiLimit);
        assert_eq!(report.causes_not_read, ["failing_main"]);
        assert_eq!(
            report.not_read_reasons["failing_main"],
            "not read: GitHub reads off"
        );
    }

    #[test]
    #[trace("FR-085-AC-4")]
    fn the_report_reads_back_as_the_same_value() {
        let report = with_facts(vec![issue("SWM-1", 3600), issue("SWM-2", 3000)], &facts());
        let json = serde_json::to_string(&report).unwrap();
        let back: LogjamReport = serde_json::from_str(&json).unwrap();
        assert_eq!(back, report);
    }
}
