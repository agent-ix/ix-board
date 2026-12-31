// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeSet;

use ix_board::{Issue, WorkspaceSnapshot, decode_exact_linear_issue, tracker::GraphQl};
use serde_json::{Value, json};

use super::{Result, evidence};

const QUERY: &str = r#"query FixtureIssueAuthority($identifier: String!) {
  organization { id }
  issues(first: 2, filter: { identifier: { eq: $identifier } }) {
    pageInfo { hasNextPage endCursor }
    nodes {
      id identifier title description priority sortOrder createdAt updatedAt
      startedAt completedAt archivedAt trashed state { id name type }
      team { key } project { id } parent { id } assignee { id name }
      attachments(first: 50) { nodes { url sourceType metadata } pageInfo { hasNextPage endCursor } }
      relations(first: 50) { nodes { type issue { id } relatedIssue { id } } pageInfo { hasNextPage endCursor } }
      inverseRelations(first: 50) { nodes { type issue { id } relatedIssue { id } } pageInfo { hasNextPage endCursor } }
    }
  }
}"#;

pub(super) struct ExactIssue {
    pub(super) issue: Issue,
    pub(super) workspace: String,
    pub(super) state_id: String,
}

pub(super) fn read(
    source: &impl GraphQl,
    snapshot: Option<&WorkspaceSnapshot>,
    identifier: &str,
) -> Result<ExactIssue> {
    let raw = source.call(QUERY, json!({"identifier": identifier}))?;
    let issue_batch = &raw["issues"];
    let [issue] = issue_batch["nodes"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
    else {
        return Err(
            format!("fixture_ticket_history {identifier}: no unique exact provider issue").into(),
        );
    };
    if issue_batch["pageInfo"]["hasNextPage"] != false || issue["identifier"] != identifier {
        return Err(format!(
            "fixture_ticket_history {identifier}: incomplete exact provider issue"
        )
        .into());
    }
    let state_id = evidence::exact_text(&issue["state"], "id")?.to_owned();
    let workspace = evidence::exact_text(&raw["organization"], "id")?.to_owned();
    let mut issue = issue.clone();
    issue["state"]
        .as_object_mut()
        .ok_or("fixture ticket has no provider state")?
        .remove("id");
    let issue = decode_exact_linear_issue(issue)?;
    if !evidence::looks_like_uuid(&workspace)
        || !evidence::looks_like_uuid(&state_id)
        || !evidence::looks_like_uuid(&issue.id.0)
    {
        return Err(
            "fixture_ticket_history: invalid provider issue, state or workspace identity".into(),
        );
    }
    verify_snapshot_row(snapshot, &issue, false)?;
    Ok(ExactIssue {
        issue,
        workspace,
        state_id,
    })
}

fn matches_cached(cached: &Issue, live: &Issue) -> bool {
    cached.id == live.id
        && cached.description == live.description
        && cached.state_name == live.state_name
        && cached.state_type == live.state_type
        && cached.team_key == live.team_key
        && cached.project_id == live.project_id
        && cached.parent_id == live.parent_id
        && cached.assignee_id == live.assignee_id
        && cached.assignee_name == live.assignee_name
        && cached.created_at == live.created_at
        && cached.started_at == live.started_at
        && cached.completed_at == live.completed_at
        && BTreeSet::from_iter(&cached.blocked_by) == BTreeSet::from_iter(&live.blocked_by)
        && cached.attachments_complete
        && BTreeSet::from_iter(&cached.attachment_urls)
            == BTreeSet::from_iter(&live.attachment_urls)
        && cached.pull_requests == live.pull_requests
}

pub(super) fn verify_snapshot_row(
    snapshot: Option<&WorkspaceSnapshot>,
    issue: &Issue,
    required: bool,
) -> Result<()> {
    let mut cached = snapshot
        .into_iter()
        .flat_map(|snapshot| &snapshot.issues)
        .filter(|row| row.identifier == issue.identifier);
    match cached.next() {
        Some(row) if cached.next().is_none() && matches_cached(row, issue) => Ok(()),
        Some(_) => Err(format!("fixture_ticket_due {}: current provider facts differ from the warm snapshot", issue.identifier).into()),
        None if required => Err(format!("fixture_tracker_runtime_cache {}: exact admitted issue missing from native cache; refresh the source before staging", issue.identifier).into()),
        None => Ok(()),
    }
}

pub(super) fn verify_snapshot_age(snapshot: Option<&WorkspaceSnapshot>, now: i64) -> Result<()> {
    if snapshot.is_none_or(|snapshot| {
        !(0..=ix_board::CACHE_TTL_SECONDS).contains(&now.saturating_sub(snapshot.fetched_at))
    }) {
        return Err("fixture_tracker_runtime_cache: native cache snapshot is missing or stale; refresh the source before staging".into());
    }
    Ok(())
}
