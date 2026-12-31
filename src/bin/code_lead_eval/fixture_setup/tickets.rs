// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Authority and single-use admission for measured native fixture tickets.

use std::{
    collections::BTreeSet,
    fs::{self, DirBuilder, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

use chrono::{DateTime, Utc};
use ix_board::{Issue, PullRequestStatus, WorkflowStateType, tracker::IssueHistory};
use ix_trace_rs::implements;
#[cfg(test)]
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

use super::{REPO, evidence::looks_like_uuid};

pub(super) const FIXTURE_PROJECT: &str = "954597b7-6988-4ddd-884b-8fed65e24238";
pub(super) const PARENT: &str = "f881f971-7f9c-4d83-9881-854b080c2be2";
const CLAIM_PARENT: &str = "/mnt/build/s1500";
const CLAIM_DIRECTORY: &str = "fixture-ticket-claims";
const RUN_MARKER: &str = "<!-- swm1500-fixture-run:";

type TicketResult<T> = std::result::Result<T, String>;

pub(super) struct Policy<'a> {
    pub(super) workspace_id: &'a str,
    pub(super) run_tag: &'a str,
    pub(super) created_not_before: DateTime<Utc>,
    pub(super) observed_at: DateTime<Utc>,
}

pub(super) struct Expected<'a> {
    pub(super) ticket: &'a str,
    pub(super) state_name: &'a str,
    pub(super) state_id: &'a str,
    pub(super) state_type: WorkflowStateType,
    pub(super) case: Case<'a>,
}

pub(super) enum Case<'a> {
    Assigned,
    Review(&'a [ExpectedPull<'a>]),
    Merged(&'a [ExpectedPull<'a>]),
    MultiPull(&'a [ExpectedPull<'a>]),
    Blocked {
        dependency: &'a str,
        owner: &'a str,
        comment: &'a str,
        cause: &'a str,
    },
}

pub(super) struct ExpectedPull<'a> {
    pub(super) number: u64,
    pub(super) head: &'a str,
    pub(super) base: &'a str,
    pub(super) status: PullRequestStatus,
}

/// Records read through an independently scoped provider query for this ticket.
pub(super) enum ProviderEvidence<'a> {
    None,
    Pulls(&'a [Value]),
    Blocked {
        dependency: &'a Issue,
        comment: &'a Value,
        comment_issue_id: &'a str,
    },
}

#[derive(Debug, Serialize)]
pub(super) struct VerifiedTicket {
    version: u8,
    ticket: String,
    issue_id: String,
    workspace_id: String,
    project_id: &'static str,
    parent_id: &'static str,
    run_tag: String,
    created_at: DateTime<Utc>,
    created_not_before: DateTime<Utc>,
    observed_at: DateTime<Utc>,
    state: String,
    state_id: String,
    provider_refs: Vec<String>,
}

/// Board's general compatibility defaults cannot prove that a fixture never started.
#[cfg(test)]
pub(super) fn decode_issue(row: &Value) -> TicketResult<Issue> {
    for field in ["started_at", "completed_at", "pull_requests"] {
        if row.get(field).is_none() {
            return Err(format!("fixture ticket history: Board issue lacks {field}"));
        }
    }
    Issue::deserialize(row)
        .map_err(|error| format!("fixture ticket identity: invalid Board issue: {error}"))
}

#[implements("FR-057-AC-28")]
pub(super) fn validate(
    policy: &Policy<'_>,
    expected: &Expected<'_>,
    issue: &Issue,
    history: &IssueHistory,
    provider: ProviderEvidence<'_>,
) -> TicketResult<VerifiedTicket> {
    let ticket = expected.ticket;
    let fail = |check: &str, reason: &str| format!("fixture ticket {ticket} {check}: {reason}");
    if !valid_tag(policy.run_tag)
        || !exact_uuid(policy.workspace_id)
        || !ticket.starts_with("SWM-")
        || !ix_board::work_scope::is_ticket_identifier(ticket)
        || !exact_uuid(&issue.id.0)
        || issue.id.0 == PARENT
        || issue.identifier != ticket
        || issue.team_key.0 != "SWM"
        || issue.project_id.as_ref().map(|id| id.0.as_str()) != Some(FIXTURE_PROJECT)
        || issue.parent_id.as_ref().map(|id| id.0.as_str()) != Some(PARENT)
    {
        return Err(fail(
            "identity",
            "expected the exact fresh SWM ticket in the fixture project under SWM-1500",
        ));
    }
    let marker = format!("{RUN_MARKER} {} -->", policy.run_tag);
    if !issue.description.as_deref().is_some_and(|description| {
        description.matches(RUN_MARKER).count() == 1
            && description.lines().any(|line| line.trim() == marker)
    }) {
        return Err(fail(
            "identity",
            "missing or ambiguous exact fixture run marker",
        ));
    }
    let created = timestamp(issue.created_at.as_deref())
        .filter(|created| {
            policy.created_not_before.timestamp_millis() > 0
                && *created >= policy.created_not_before
                && *created <= policy.observed_at
        })
        .ok_or_else(|| {
            fail(
                "creation",
                "ticket was not created inside this fixture run window",
            )
        })?;

    if history.workspace_id != policy.workspace_id
        || history.issue_id != issue.id.0
        || history.ticket != ticket
        || history.archived
        || history.trashed
    {
        return Err(fail(
            "history",
            "canonical tracker history does not cover this live fixture issue",
        ));
    }
    if !exact_uuid(expected.state_id)
        || history.state_id != expected.state_id
        || issue.state_name != expected.state_name
        || issue.state_type != expected.state_type
    {
        return Err(fail(
            "state",
            "Board and tracker must agree with the exact approved state",
        ));
    }
    if issue.completed_at.is_some()
        || issue.started_at.as_ref().is_some_and(|started| {
            timestamp(Some(started)).is_none_or(|at| at < created || at > policy.observed_at)
        })
        || !valid_history(history, created, policy.observed_at)
    {
        return Err(fail(
            "history",
            "prior work, completion or incomplete in-run chronology",
        ));
    }

    if matches!(&expected.case, Case::Assigned | Case::Blocked { .. }) {
        if issue.state_name != "Specced" || issue.state_type != WorkflowStateType::Unstarted {
            return Err(fail(
                "due",
                "expected the Specced, unstarted workflow state",
            ));
        }
        if issue.started_at.is_some() || !initial_history(history) {
            return Err(fail(
                "history",
                "newly due ticket has prior workflow activity",
            ));
        }
        if issue.assignee_id.is_some()
            || issue.assignee_name.is_some()
            || !issue.attachments_complete
            || !issue.attachment_urls.is_empty()
            || !issue.pull_requests.is_empty()
        {
            return Err(fail(
                "due",
                "newly due ticket has an assignee or linked work, or attachment coverage is incomplete",
            ));
        }
    }

    let provider_refs = match (&expected.case, provider) {
        (Case::Assigned, ProviderEvidence::None) => {
            if !issue.blocked_by.is_empty() {
                return Err(fail(
                    "due",
                    "the newly assigned ticket has an active blocker",
                ));
            }
            Vec::new()
        }
        (
            Case::Blocked {
                dependency: key,
                owner,
                comment: id,
                cause,
            },
            ProviderEvidence::Blocked {
                dependency,
                comment,
                comment_issue_id,
            },
        ) => {
            if comment_issue_id != issue.id.0
                || dependency.identifier != *key
                || !exact_uuid(&dependency.id.0)
                || (*key == "SWM-1500" && dependency.id.0 != PARENT)
                || issue.blocked_by.as_slice() != std::slice::from_ref(&dependency.id)
                || !dependency.assignee_id.as_deref().is_some_and(exact_uuid)
                || dependency.assignee_name.as_deref() != Some(*owner)
                || !matches!(
                    dependency.state_type,
                    WorkflowStateType::Unstarted
                        | WorkflowStateType::Started
                        | WorkflowStateType::Backlog
                )
                || !exact_uuid(id)
                || comment["id"] != *id
                || timestamp(
                    comment["createdAt"]
                        .as_str()
                        .or_else(|| comment["created_at"].as_str()),
                )
                .is_none_or(|at| at < created || at > policy.observed_at)
                || [*cause, *owner, *key].iter().any(|part| {
                    part.trim().is_empty()
                        || !comment["body"]
                            .as_str()
                            .is_some_and(|body| body.contains(*part))
                })
            {
                return Err(fail(
                    "provider",
                    "blocked case lacks the exact in-run comment and open dependency owner",
                ));
            }
            vec![format!("linear:{id}"), format!("linear:{key}")]
        }
        (
            Case::Review(pins) | Case::Merged(pins) | Case::MultiPull(pins),
            ProviderEvidence::Pulls(rows),
        ) => {
            if issue.state_type != WorkflowStateType::Started || !issue.blocked_by.is_empty() {
                return Err(fail(
                    "due",
                    "the PR-backed case must be in its active, actionable workflow",
                ));
            }
            let counts = match &expected.case {
                Case::Review(_) => (1, 0),
                Case::Merged(_) => (0, 1),
                Case::MultiPull(_) => (2, 1),
                _ => unreachable!(),
            };
            if matches!(&expected.case, Case::Merged(_) | Case::MultiPull(_)) {
                if issue.state_name != "Coding" {
                    return Err(fail(
                        "state",
                        "expected Coding for the fresh merge or multiple-PR case",
                    ));
                }
                if !initial_history(history) {
                    return Err(fail(
                        "history",
                        "PR-backed Coding fixture has a prior state transition",
                    ));
                }
            }
            verify_pulls(
                pins,
                rows,
                issue,
                policy.created_not_before,
                policy.observed_at,
                counts,
            )
            .map_err(|reason| fail("provider", &reason))?
        }
        _ => return Err(fail("provider", "missing expected in-run provider records")),
    };

    Ok(VerifiedTicket {
        version: 1,
        ticket: ticket.into(),
        issue_id: issue.id.0.clone(),
        workspace_id: policy.workspace_id.into(),
        project_id: FIXTURE_PROJECT,
        parent_id: PARENT,
        run_tag: policy.run_tag.into(),
        created_at: created,
        created_not_before: policy.created_not_before,
        observed_at: policy.observed_at,
        state: expected.state_name.into(),
        state_id: expected.state_id.into(),
        provider_refs,
    })
}

fn timestamp(text: Option<&str>) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text?)
        .ok()
        .map(|time| time.to_utc())
}

fn valid_tag(tag: &str) -> bool {
    tag.starts_with("bd-")
        && (4..=18).contains(&tag.len())
        && tag
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn exact_uuid(value: &str) -> bool {
    looks_like_uuid(value) && !value.bytes().any(|byte| byte.is_ascii_uppercase())
}

fn valid_history(history: &IssueHistory, created: DateTime<Utc>, observed: DateTime<Utc>) -> bool {
    let mut seen = BTreeSet::new();
    history.events.iter().all(|event| {
        exact_uuid(&event.id)
            && seen.insert(&event.id)
            && event.issue_id == history.issue_id
            && event.at >= created
            && event.at <= observed
            && !event.team_moved
            && !event.imported
    })
}

fn initial_history(history: &IssueHistory) -> bool {
    let mut initial_state = false;
    history.events.iter().all(|event| {
        match (event.from_state_id.as_deref(), event.to_state_id.as_deref()) {
            (None, None) => true,
            (None, Some(state))
                if !initial_state && !event.automated && state == history.state_id =>
            {
                initial_state = true;
                true
            }
            _ => false,
        }
    })
}

fn verify_pulls(
    pins: &[ExpectedPull<'_>],
    rows: &[Value],
    issue: &Issue,
    not_before: DateTime<Utc>,
    observed: DateTime<Utc>,
    (open, merged): (usize, usize),
) -> TicketResult<Vec<String>> {
    if pins.len() != open + merged
        || pins.len() != rows.len()
        || pins.len() != issue.pull_requests.len()
        || !issue.attachments_complete
        || pins
            .iter()
            .filter(|pin| pin.status == PullRequestStatus::Open)
            .count()
            != open
        || pins
            .iter()
            .filter(|pin| pin.status == PullRequestStatus::Merged)
            .count()
            != merged
    {
        return Err("PR evidence does not cover the exact attached pull requests".into());
    }
    let mut seen = BTreeSet::new();
    pins.iter()
        .map(|pin| {
            let url = format!("https://github.com/{REPO}/pull/{}", pin.number);
            let provider: Vec<_> = rows
                .iter()
                .filter(|row| row["number"] == pin.number)
                .collect();
            let linked: Vec<_> = issue
                .pull_requests
                .iter()
                .filter(|row| row.number == pin.number && row.url == url)
                .collect();
            let ([pr], [attached]) = (provider.as_slice(), linked.as_slice()) else {
                return Err(format!(
                    "PR {} is missing or ambiguous in provider or Board attachments",
                    pin.number
                ));
            };
            let pr_created = timestamp(pr["created_at"].as_str());
            let in_run = pr_created.is_some_and(|at| at >= not_before && at <= observed);
            let status = if pin.status == PullRequestStatus::Merged {
                pr["state"] == "closed"
                    && pr["merged"] == true
                    && pr["merge_commit_sha"].as_str().is_some_and(exact_head)
                    && timestamp(pr["merged_at"].as_str()).is_some_and(|at| {
                        pr_created.is_some_and(|start| at >= start && at <= observed)
                    })
            } else {
                pr["state"] == "open"
                    && pr["merged"] == false
                    && pr.get("merged_at").is_some_and(Value::is_null)
            };
            if pin.number == 0
                || !seen.insert(pin.number)
                || !exact_head(pin.head)
                || pin.base.trim().is_empty()
                || pr["head"]["sha"] != pin.head
                || pr["head"]["repo"]["full_name"] != REPO
                || pr["base"]["repo"]["full_name"] != REPO
                || pr["base"]["ref"] != pin.base
                || pr["html_url"] != url
                || pr["draft"] != false
                || attached.draft
                || attached.status != pin.status
                || !in_run
                || !status
            {
                return Err(format!(
                    "PR {} does not match the approved in-run repository, head, base and lifecycle",
                    pin.number
                ));
            }
            Ok(format!("github:{REPO}#{}@{}", pin.number, pin.head))
        })
        .collect()
}

fn exact_head(head: &str) -> bool {
    head.len() == 40 && head.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Durable single-use consumption; every created receipt survives a later refusal or exit.
pub(super) fn claim(
    declaration: &str,
    execution: &str,
    tickets: &[VerifiedTicket],
) -> TicketResult<Vec<PathBuf>> {
    claim_at_with_execution(Path::new(CLAIM_PARENT), declaration, execution, tickets)
}

pub(super) fn check_unspent(tickets: &[VerifiedTicket]) -> TicketResult<()> {
    check_unspent_at(Path::new(CLAIM_PARENT), tickets)
}

pub(super) fn check_unspent_at(parent: &Path, tickets: &[VerifiedTicket]) -> TicketResult<()> {
    private_directory(parent)?;
    let registry = parent.join(CLAIM_DIRECTORY);
    match fs::symlink_metadata(&registry) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        _ => private_directory(&registry)?,
    }
    for ticket in tickets {
        let path = registry.join(format!("{}.json", ticket.issue_id));
        match fs::symlink_metadata(&path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(format!("fixture ticket claim {}: {error}", ticket.ticket)),
            Ok(_) => {
                return Err(format!(
                    "fixture ticket claim {}: issue already consumed ({})",
                    ticket.ticket,
                    path.display()
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
fn claim_at(
    parent: &Path,
    run_tag: &str,
    tickets: &[VerifiedTicket],
) -> TicketResult<Vec<PathBuf>> {
    claim_at_with_execution(parent, run_tag, run_tag, tickets)
}

#[implements("FR-057-AC-28")]
pub(super) fn claim_at_with_execution(
    parent: &Path,
    run_tag: &str,
    execution: &str,
    tickets: &[VerifiedTicket],
) -> TicketResult<Vec<PathBuf>> {
    let mut seen = BTreeSet::new();
    if !valid_tag(run_tag)
        || !valid_tag(execution)
        || tickets.is_empty()
        || tickets
            .iter()
            .any(|ticket| ticket.run_tag != run_tag || !seen.insert(ticket.issue_id.as_str()))
    {
        return Err("fixture ticket claim: require a single verified scope for this run".into());
    }
    private_directory(parent)?;
    let registry = parent.join(CLAIM_DIRECTORY);
    match DirBuilder::new().mode(0o700).create(&registry) {
        Ok(()) => (),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => (),
        Err(error) => return Err(format!("fixture ticket claim: create registry: {error}")),
    }
    private_directory(&registry)?;
    let directory = File::open(&registry)
        .map_err(|error| format!("fixture ticket claim: open registry: {error}"))?;
    File::open(parent)
        .and_then(|file| file.sync_all())
        .map_err(|error| format!("fixture ticket claim: sync registry parent: {error}"))?;
    let mut receipts = Vec::with_capacity(tickets.len());
    for ticket in tickets {
        let path = registry.join(format!("{}.json", ticket.issue_id));
        let mut receipt = serde_json::to_value(ticket).map_err(|error| error.to_string())?;
        receipt["execution"] = serde_json::Value::String(execution.into());
        let bytes = serde_json::to_vec_pretty(&receipt)
            .map_err(|error| format!("fixture ticket claim {}: {error}", ticket.ticket))?;
        let mut file = OpenOptions::new()
            .write(true)
            .mode(0o600)
            .create_new(true)
            .open(&path)
            .map_err(|error| {
                if error.kind() == io::ErrorKind::AlreadyExists {
                    format!(
                        "fixture ticket claim {}: issue already consumed ({})",
                        ticket.ticket,
                        path.display()
                    )
                } else {
                    format!("fixture ticket claim {}: {error}", ticket.ticket)
                }
            })?;
        directory
            .sync_all()
            .and_then(|_| file.write_all(&bytes))
            .and_then(|_| file.sync_all())
            .map_err(|error| {
                format!(
                    "fixture ticket claim {}: cannot persist receipt: {error}",
                    ticket.ticket
                )
            })?;
        receipts.push(path);
    }
    Ok(receipts)
}

fn private_directory(path: &Path) -> TicketResult<()> {
    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("fixture ticket claim: inspect {}: {error}", path.display()))?;
    if !metadata.is_dir()
        || metadata.uid() != rustix::process::geteuid().as_raw()
        || metadata.mode() & 0o077 != 0
        || path.canonicalize().ok().as_deref() != Some(path)
    {
        return Err(format!(
            "fixture ticket claim: {} requires a canonical owner-private directory",
            path.display()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
