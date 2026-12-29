// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One issue's complete Linear history, read page by page and checked for changes on the way.

use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::json;

use super::{GraphQl, IdNode, LinearTracker, PAGE_LIMIT, PageInfo};

const HISTORY_QUERY: &str = r#"
query ApprovalHistory($id: String!, $after: String) {
  organization { id }
  issue(id: $id) {
    id identifier updatedAt state { id }
    history(first: 100, after: $after, includeArchived: true, orderBy: createdAt) {
      nodes {
        id createdAt fromStateId toStateId actorId autoClosed
        issue { id } actor { active app } botActor { type }
      }
      pageInfo { hasNextPage endCursor }
    }
  }
}"#;

/// Why no complete history was read, without what the tracker answered.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryError {
    /// A request failed or its answer is not a history.
    Failed,
    /// The pages stop before the last one.
    Truncated,
    /// The issue or its history changed between two requests.
    Changed,
}

/// The state of the account that made a change.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub struct HistoryActor {
    /// Whether the account is active now.
    pub active: bool,
    /// Whether the account is an application.
    pub app: bool,
}

/// One entry of the issue's history.
#[derive(Clone, Debug)]
pub struct HistoryEvent {
    /// Native event id.
    pub id: String,
    /// The issue the event belongs to.
    pub issue_id: String,
    /// When it occurred.
    pub at: DateTime<Utc>,
    /// The state left, when the event moved the issue.
    pub from_state_id: Option<String>,
    /// The state entered, when the event moved the issue.
    pub to_state_id: Option<String>,
    /// The user who made the change, when one is recorded.
    pub actor_id: Option<String>,
    /// That user's account, when it still exists.
    pub actor: Option<HistoryActor>,
    /// Whether a bot, an integration or an automatic close made the change.
    pub automated: bool,
}

/// One issue with every event of its history.
#[derive(Clone, Debug)]
pub struct IssueHistory {
    /// The organization the credential reads.
    pub workspace_id: String,
    /// Native issue id.
    pub issue_id: String,
    /// The issue's current key, such as `TEAM-12`.
    pub ticket: String,
    /// The issue's current state.
    pub state_id: String,
    /// Every event in the order the tracker returns them, newest first.
    pub events: Vec<HistoryEvent>,
}

#[derive(Deserialize)]
struct Bot {
    #[serde(rename = "type")]
    _kind: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEvent {
    id: String,
    created_at: DateTime<Utc>,
    from_state_id: Option<String>,
    to_state_id: Option<String>,
    actor_id: Option<String>,
    auto_closed: Option<bool>,
    issue: IdNode,
    actor: Option<HistoryActor>,
    bot_actor: Option<Bot>,
}

impl From<RawEvent> for HistoryEvent {
    fn from(raw: RawEvent) -> Self {
        Self {
            id: raw.id,
            issue_id: raw.issue.id,
            at: raw.created_at,
            from_state_id: raw.from_state_id,
            to_state_id: raw.to_state_id,
            actor_id: raw.actor_id,
            actor: raw.actor,
            automated: raw.bot_actor.is_some() || raw.auto_closed == Some(true),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryPage {
    nodes: Vec<serde_json::Value>,
    page_info: PageInfo,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawIssue {
    id: String,
    identifier: String,
    updated_at: String,
    state: IdNode,
    history: HistoryPage,
}

#[derive(Deserialize)]
struct HistoryData {
    organization: IdNode,
    issue: RawIssue,
}

/// What must stay the same from the first request to the last.
#[derive(Eq, PartialEq)]
struct Marker {
    workspace_id: String,
    issue_id: String,
    ticket: String,
    updated_at: String,
    state_id: String,
}

impl<G: GraphQl> LinearTracker<G> {
    fn history_page(
        &self,
        issue_id: &str,
        after: Option<&str>,
    ) -> Result<(Marker, HistoryPage), HistoryError> {
        let data: HistoryData = self
            .call(HISTORY_QUERY, json!({"id": issue_id, "after": after}))
            .map_err(|_| HistoryError::Failed)?;
        let issue = data.issue;
        let marker = Marker {
            workspace_id: data.organization.id,
            issue_id: issue.id,
            ticket: issue.identifier,
            updated_at: issue.updated_at,
            state_id: issue.state.id,
        };
        Ok((marker, issue.history))
    }

    #[implements("FR-096-AC-2")]
    pub(super) fn read_issue_history(&self, issue_id: &str) -> Result<IssueHistory, HistoryError> {
        let (marker, mut page) = self.history_page(issue_id, None)?;
        let head = page.nodes.clone();
        let mut nodes = Vec::new();
        let mut cursors = BTreeSet::new();
        while page.page_info.has_next_page {
            let cursor = page
                .page_info
                .end_cursor
                .filter(|cursor| {
                    !page.nodes.is_empty()
                        && cursors.insert(cursor.clone())
                        && cursors.len() < PAGE_LIMIT
                })
                .ok_or(HistoryError::Truncated)?;
            nodes.append(&mut page.nodes);
            let (current, next) = self.history_page(issue_id, Some(&cursor))?;
            if current != marker {
                return Err(HistoryError::Changed);
            }
            page = next;
        }
        nodes.append(&mut page.nodes);
        let (current, first) = self.history_page(issue_id, None)?;
        if current != marker || first.nodes != head {
            return Err(HistoryError::Changed);
        }
        let events = nodes
            .into_iter()
            .map(|node| serde_json::from_value::<RawEvent>(node).map(HistoryEvent::from))
            .collect::<Result<_, _>>()
            .map_err(|_| HistoryError::Failed)?;
        Ok(IssueHistory {
            workspace_id: marker.workspace_id,
            issue_id: marker.issue_id,
            ticket: marker.ticket,
            state_id: marker.state_id,
            events,
        })
    }
}
