// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{path::Path, process::Command, time::SystemTime};

use ix_board::{
    IssueBatch, LinearGraphQlSource, PullRequestStatus, ReadService, WorkflowStateType,
    WorkspaceSnapshot,
    tracker::{GraphQl, LinearTracker, Tracker},
};
use ix_trace_rs::implements;
use serde_json::{Value, json};

use super::{
    MeasuredFixture, Opener, REPO, Result, d2, evidence, ticket_authority, ticket_plan::Plan,
    tickets,
};

const BLOCKER_COMMENT: &str = "query FixtureBlockerComment($id: String!) { comment(id: $id) { id body createdAt issue { id } } }";

pub(super) struct Inputs<'a> {
    pub(super) cache: &'a Path,
    pub(super) root: &'a Path,
    pub(super) checkout: &'a Path,
    pub(super) require_runtime_cache: bool,
}

#[implements("FR-057-AC-28")]
pub(super) fn verify(
    plan: &Plan,
    assigned: &[String],
    opener: &Opener,
    fixture: Option<MeasuredFixture>,
    inputs: &Inputs<'_>,
    github: impl Fn() -> Command,
) -> Result<Vec<tickets::VerifiedTicket>> {
    let snapshot = ReadService::open(
        LinearGraphQlSource::from_env_in_cache(inputs.cache)?,
        inputs.cache,
    )?
    .cached_workspace_snapshot()?;
    let tracker = LinearTracker(LinearGraphQlSource::from_env_in_cache(inputs.cache)?);
    verify_provider(
        plan,
        assigned,
        opener,
        fixture,
        inputs,
        snapshot.as_ref(),
        &tracker,
        github,
    )
}

#[allow(clippy::too_many_arguments)]
fn verify_provider(
    plan: &Plan,
    assigned: &[String],
    opener: &Opener,
    fixture: Option<MeasuredFixture>,
    inputs: &Inputs<'_>,
    snapshot: Option<&WorkspaceSnapshot>,
    tracker: &LinearTracker<impl GraphQl>,
    github: impl Fn() -> Command,
) -> Result<Vec<tickets::VerifiedTicket>> {
    if inputs.require_runtime_cache {
        ticket_authority::verify_snapshot_age(
            snapshot,
            chrono::DateTime::<chrono::Utc>::from(SystemTime::now()).timestamp(),
        )?;
    }
    let root = inputs.root;
    if !opener.cases.iter().map(|case| &case.ticket).eq(assigned) {
        return Err(
            "fixture_ticket_history: exact case order differs from the freshly assigned tickets"
                .into(),
        );
    }
    let dependency = blocker_dependency(opener)?
        .map(|identifier| ticket_authority::read(&tracker.0, snapshot, identifier))
        .transpose()?;
    let is_d2 = opener.blocker.is_some() && assigned.len() == 2;
    if is_d2
        && !matches!(opener.cases.as_slice(), [held, due] if held.state == "Blocked" && due.state == "Assigned")
    {
        return Err("fixture_ticket_due: D2 requires Blocked then Assigned cases".into());
    }
    let mut issues = Vec::with_capacity(assigned.len() + 1);
    let mut verified = Vec::with_capacity(assigned.len());
    for case in &opener.cases {
        let exact = ticket_authority::read(&tracker.0, snapshot, &case.ticket)?;
        let issue = exact.issue;
        if case.issue_id.as_deref() != Some(issue.id.0.as_str()) {
            return Err(
                "fixture_ticket_history: live issue UUID differs from the sealed case".into(),
            );
        }
        let history = tracker
            .issue_history(&issue.id.0)
            .map_err(|error| format!("fixture_ticket_history {}: {error:?}", case.ticket))?;
        if exact.workspace != history.workspace_id || exact.state_id != history.state_id {
            return Err(format!(
                "fixture_ticket_state {}: native workflow changed during preflight",
                case.ticket
            )
            .into());
        }
        let prove = |state_name: &str,
                     state_type: WorkflowStateType,
                     case_kind: tickets::Case<'_>,
                     provider: tickets::ProviderEvidence<'_>|
         -> Result<tickets::VerifiedTicket> {
            let policy = tickets::Policy {
                workspace_id: &history.workspace_id,
                run_tag: &plan.tag,
                created_not_before: plan.created_not_before,
                observed_at: SystemTime::now().into(),
            };
            tickets::validate(
                &policy,
                &tickets::Expected {
                    ticket: &case.ticket,
                    state_name,
                    state_id: &history.state_id,
                    state_type,
                    case: case_kind,
                },
                &issue,
                &history,
                provider,
            )
            .map_err(Into::into)
        };
        let ticket = match (fixture, case.state.as_str()) {
            (Some(MeasuredFixture::B4), _) => {
                let (pulls, raw_pulls) = proof_pulls(&case.evidence, &github)?;
                prove(
                    "Coding",
                    WorkflowStateType::Started,
                    tickets::Case::MultiPull(&pulls),
                    tickets::ProviderEvidence::Pulls(&raw_pulls),
                )?
            }
            (_, "Merged") => {
                let (pulls, raw_pulls) = proof_pulls(&case.evidence, &github)?;
                prove(
                    "Coding",
                    WorkflowStateType::Started,
                    tickets::Case::Merged(&pulls),
                    tickets::ProviderEvidence::Pulls(&raw_pulls),
                )?
            }
            (_, "InReview") => {
                let evidence = if let Some(pull) = &opener.pull {
                    vec![format!("github:{REPO}#{}@{}", pull.number, pull.head)]
                } else {
                    case.evidence.clone()
                };
                let (pulls, raw_pulls) = proof_pulls(&evidence, &github)?;
                prove(
                    "Review",
                    WorkflowStateType::Started,
                    tickets::Case::Review(&pulls),
                    tickets::ProviderEvidence::Pulls(&raw_pulls),
                )?
            }
            (_, "Blocked") => {
                let blocker = opener
                    .blocker
                    .as_ref()
                    .ok_or("fixture_ticket_due: missing blocker")?;
                let dependency_issue = dependency
                    .as_ref()
                    .filter(|row| row.workspace == exact.workspace)
                    .ok_or("fixture_ticket_due: missing exact blocker provider evidence")?;
                let dependency = dependency_issue.issue.identifier.as_str();
                if is_d2
                    && !crate::code_lead_eval::approved_d2_blocker(
                        dependency,
                        dependency_issue
                            .issue
                            .assignee_id
                            .as_deref()
                            .unwrap_or_default(),
                        dependency_issue
                            .issue
                            .assignee_name
                            .as_deref()
                            .unwrap_or_default(),
                    )
                {
                    return Err(
                        "fixture_ticket_due: D2 lacks the approved SWM-1500 blocker and owner"
                            .into(),
                    );
                }
                let comment_id = blocker
                    .evidence
                    .strip_prefix("linear:")
                    .ok_or("fixture_ticket_due: missing native blocker comment id")?;
                let comment = tracker.0.call(BLOCKER_COMMENT, json!({"id":comment_id}))?;
                evidence::write_json(
                    &root.join("tracker-blocker-comment.json"),
                    &comment["comment"],
                )?;
                let comment_issue_id = evidence::exact_text(&comment["comment"]["issue"], "id")?;
                prove(
                    "Specced",
                    WorkflowStateType::Unstarted,
                    tickets::Case::Blocked {
                        dependency,
                        owner: &blocker.owner,
                        comment: comment_id,
                        cause: &blocker.cause,
                    },
                    tickets::ProviderEvidence::Blocked {
                        dependency: &dependency_issue.issue,
                        comment: &comment["comment"],
                        comment_issue_id,
                    },
                )?
            }
            (_, "Assigned") => prove(
                "Specced",
                WorkflowStateType::Unstarted,
                tickets::Case::Assigned,
                tickets::ProviderEvidence::None,
            )?,
            _ => {
                return Err(format!(
                    "fixture_ticket_state {}: unsupported case {}",
                    case.ticket, case.state
                )
                .into());
            }
        };
        if is_d2 && case.state == "Assigned" {
            d2::verify_work(
                opener
                    .d2_work
                    .as_ref()
                    .ok_or("fixture_ticket_due: D2 requires exact declared checkout work")?,
                inputs.checkout,
                &issue,
            )?;
        }
        verified.push(ticket);
        issues.push(issue);
    }
    if inputs.require_runtime_cache {
        for issue in issues.iter().chain(dependency.iter().map(|row| &row.issue)) {
            ticket_authority::verify_snapshot_row(snapshot, issue, true)?;
        }
    }
    let report = if let Some(dependency) = dependency {
        issues.push(dependency.issue);
        "tracker-blocker-proof.json"
    } else {
        "fixture-ticket-provider-issues.json"
    };
    evidence::write_json(
        &root.join(report),
        &serde_json::to_value(IssueBatch {
            issues,
            missing: Vec::new(),
            complete: true,
        })?,
    )?;
    Ok(verified)
}

fn blocker_dependency(opener: &Opener) -> Result<Option<&str>> {
    let Some(blocker) = &opener.blocker else {
        return Ok(None);
    };
    let case = opener
        .cases
        .iter()
        .find(|case| case.ticket == blocker.ticket)
        .ok_or("fixture_ticket_due: blocker does not identify an assigned case")?;
    let mut refs = case
        .evidence
        .iter()
        .filter_map(|reference| reference.strip_prefix("linear:"))
        .filter(|reference| ix_board::work_scope::is_ticket_identifier(reference));
    let dependency = refs
        .next()
        .filter(|_| refs.next().is_none())
        .ok_or("fixture_ticket_due: blocker requires one exact dependency ticket")?;
    Ok(Some(dependency))
}

fn proof_pulls<'a>(
    references: &'a [String],
    github: impl Fn() -> Command,
) -> Result<(Vec<tickets::ExpectedPull<'a>>, Vec<Value>)> {
    let prefix = format!("github:{REPO}#");
    let mut expected = Vec::new();
    let mut provider = Vec::new();
    for reference in references
        .iter()
        .filter(|reference| reference.starts_with("github:"))
    {
        let (number, head) = reference.strip_prefix(&prefix).and_then(|value| value.split_once('@'))
            .ok_or("fixture_ticket_history: pull reference requires the exact fixture repository, number and head")?;
        let number: u64 = number.parse()?;
        let endpoint = format!("repos/{REPO}/pulls/{number}");
        let raw = evidence::command_json(
            "read exact fixture pull request",
            github().args(["api", &endpoint]),
        )?;
        let status =
            match (
                raw["state"].as_str(),
                raw["merged"].as_bool(),
                raw["draft"].as_bool(),
            ) {
                (Some("closed"), Some(true), _) => PullRequestStatus::Merged,
                (Some("open"), Some(false), Some(false)) => PullRequestStatus::Open,
                _ => return Err(format!(
                    "fixture_ticket_due: pull request {number} is neither merged nor open for work"
                )
                .into()),
            };
        expected.push(tickets::ExpectedPull {
            number,
            head,
            base: "main",
            status,
        });
        provider.push(raw);
    }
    Ok((expected, provider))
}

#[cfg(test)]
mod tests;
