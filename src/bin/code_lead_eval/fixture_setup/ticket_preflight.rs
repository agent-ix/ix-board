// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_board::{
    Issue, LinearGraphQlSource, PullRequestStatus, WorkflowStateType, WorkspaceSource,
    tracker::{GraphQl, LinearTracker, Tracker},
};
use serde_json::{Value, json};
use std::{path::Path, process::Command, time::SystemTime};

use super::{MeasuredFixture, Opener, REPO, Result, evidence, ticket_plan::Plan, tickets};

const ISSUE_STATE: &str = "query FixtureIssueState($id: String!) { organization { id } issue(id: $id) { id identifier state { id name type } } }";
const BLOCKER_COMMENT: &str = "query FixtureBlockerComment($id: String!) { comment(id: $id) { id body createdAt issue { id } } }";

pub(super) fn verify_and_claim(
    plan: &Plan,
    assigned: &[String],
    opener: &Opener,
    fixture: Option<MeasuredFixture>,
    cache: &Path,
    mut board: Command,
    github: impl Fn() -> Command,
) -> Result<()> {
    if !opener.cases.iter().map(|case| &case.ticket).eq(assigned) {
        return Err(
            "fixture_ticket_history: exact case order differs from the freshly assigned tickets"
                .into(),
        );
    }
    let raw = evidence::command_json(
        "read exact fresh fixture tickets",
        board
            .args(["issues", "--json"])
            .args(assigned)
            .args(blocker_dependency(opener)?),
    )?;
    if raw["complete"] != true || raw["missing"] != json!([]) {
        return Err("fixture_ticket_history: Board did not return all exact issues".into());
    }
    let mut source = LinearGraphQlSource::from_env()?;
    source.configure_cache(cache)?;
    let tracker = LinearTracker(source);
    let mut verified = Vec::with_capacity(assigned.len());
    for case in &opener.cases {
        let issue = exact_issue(&raw, &case.ticket)?;
        let history = tracker
            .issue_history(&issue.id.0)
            .map_err(|error| format!("fixture_ticket_history {}: {error:?}", case.ticket))?;
        let state = tracker.0.call(ISSUE_STATE, json!({"id":issue.id.0}))?;
        if state["organization"]["id"] != history.workspace_id
            || state["issue"]["id"] != issue.id.0
            || state["issue"]["identifier"] != issue.identifier
            || state["issue"]["state"]["id"] != history.state_id
            || state["issue"]["state"]["name"] != issue.state_name
            || state["issue"]["state"]["type"] != json!(issue.state_type)
        {
            return Err(format!(
                "fixture_ticket_state {}: native workflow state changed during preflight",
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
                let dependency = blocker_dependency(opener)?
                    .ok_or("fixture_ticket_due: missing blocker ticket")?;
                let dependency_issue = exact_issue(&raw, dependency)?;
                let comment_id = blocker
                    .evidence
                    .strip_prefix("linear:")
                    .ok_or("fixture_ticket_due: missing native blocker comment id")?;
                let comment = tracker.0.call(BLOCKER_COMMENT, json!({"id":comment_id}))?;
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
                        dependency: &dependency_issue,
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
        verified.push(ticket);
    }
    let claims = tickets::claim(&plan.tag, &verified)?;
    evidence::write_json(
        &plan.root.join("fresh-fixture-tickets.json"),
        &json!({
            "tag":plan.tag,"created_not_before":plan.created_not_before,"tickets":assigned,"claims":claims
        }),
    )
}

fn exact_issue(raw: &Value, ticket: &str) -> Result<Issue> {
    let mut matches = raw["issues"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|item| item["identifier"] == ticket);
    let issue = matches
        .next()
        .filter(|_| matches.next().is_none())
        .ok_or_else(|| {
            format!("fixture_ticket_history {ticket}: exact Board issue is unavailable")
        })?;
    Ok(tickets::decode_issue(issue)?)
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
