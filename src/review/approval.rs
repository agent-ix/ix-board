// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `review approval`: the evidence in Linear's own history that one person approved a change by
//! moving its issue into one workflow state.

use chrono::{DateTime, SecondsFormat, Utc};
use clap::Args;
use ix_trace_rs::implements;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::tracker::{HistoryError, HistoryEvent, IssueHistory, Tracker};

const FORMAT: &str = "linear-approval/1";

pub(super) const HELP: &str = "\
Read one issue's complete history from Linear and print the evidence that one
person approved a change by moving the issue into one workflow state. Only ids
are matched, never names. Nothing is written to Linear.

The evidence says who moved the issue and when. Whether that person was entitled
to approve is for the caller to decide.

At least one of --expires-at and --max-age-seconds is required; with both, the
earlier end counts.

Output: one JSON object
  {\"format\":\"linear-approval/1\",\"workspace_id\",\"issue_id\",\"ticket\",
   \"state_id\",\"event_id\",\"actor_id\",\"event_at\",\"expires_at\",\"read_at\",
   \"events_read\",\"history_digest\",\"digest\"}
On a refusal: {\"error\":<reason>,\"message\"}.

Exit status:
  0  the approval holds
  1  refused: expired, wrong_workspace, wrong_issue, event_repeated,
     event_out_of_order, event_missing, history_broken, wrong_state,
     not_a_person, wrong_actor, actor_inactive, moved_out
  3  invalid_request
  4  the history was not read: read_failed, history_truncated,
     changed_during_read, or tracker (no credential)";

/// `review approval` inputs.
#[derive(Args, Debug)]
#[command(group = clap::ArgGroup::new("end").required(true).multiple(true))]
pub struct ApprovalArgs {
    /// Id of the Linear organization the issue belongs to.
    #[arg(long)]
    pub workspace_id: String,
    /// Id of the issue; its key, such as TEAM-12, is not an id.
    #[arg(long)]
    pub issue_id: String,
    /// Id of the workflow state whose entry is the approval.
    #[arg(long)]
    pub state_id: String,
    /// Id of the history event that moved the issue.
    #[arg(long)]
    pub event_id: String,
    /// Id of the user who approved.
    #[arg(long)]
    pub actor_id: String,
    /// RFC 3339 time from which the approval no longer counts.
    #[arg(long, group = "end")]
    pub expires_at: Option<String>,
    /// Longest time since the event for which the approval counts.
    #[arg(long, group = "end", value_parser = clap::value_parser!(u32).range(1..))]
    pub max_age_seconds: Option<u32>,
}

/// Why there is no evidence. The text holds nothing the tracker returned.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub(super) enum Refusal {
    #[error("an id or the expiry of the request is invalid")]
    InvalidRequest,
    #[error("the approval has expired")]
    Expired,
    #[error("the issue history could not be read from Linear")]
    ReadFailed,
    #[error("the issue history stops before its last page")]
    HistoryTruncated,
    #[error("the issue changed while its history was read")]
    ChangedDuringRead,
    #[error("the credential reads another workspace than the pinned one")]
    WrongWorkspace,
    #[error("Linear returned another issue than the pinned one, or an event of another issue")]
    WrongIssue,
    #[error("the issue history repeats an event")]
    EventRepeated,
    #[error("the issue history is not in time order")]
    EventOutOfOrder,
    #[error("the pinned event is not in the issue history")]
    EventMissing,
    #[error("the state moves of the issue history do not follow each other")]
    HistoryBroken,
    #[error("the pinned event did not move the issue into the pinned state")]
    WrongState,
    #[error("the pinned event was not made by a person")]
    NotAPerson,
    #[error("the pinned event was made by another user")]
    WrongActor,
    #[error("the user's account is deactivated or no longer available")]
    ActorInactive,
    #[error("the issue left the pinned state after the pinned event")]
    MovedOut,
}

impl Refusal {
    pub(super) fn exit(self) -> u8 {
        match self {
            Self::InvalidRequest => 3,
            Self::ReadFailed | Self::HistoryTruncated | Self::ChangedDuringRead => 4,
            _ => 1,
        }
    }
}

impl From<HistoryError> for Refusal {
    fn from(error: HistoryError) -> Self {
        match error {
            HistoryError::Failed => Self::ReadFailed,
            HistoryError::Truncated => Self::HistoryTruncated,
            HistoryError::Changed => Self::ChangedDuringRead,
        }
    }
}

fn identifier(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 256
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

fn text(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn digest(value: &Value) -> Result<String, Refusal> {
    let bytes =
        ix_cli_kit::json::encode_canonical(value, false).map_err(|_| Refusal::ReadFailed)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

impl ApprovalArgs {
    /// The request's own expiry, once its ids are valid and that expiry is still ahead.
    #[implements("FR-096-AC-6")]
    pub(super) fn expiry(&self, now: DateTime<Utc>) -> Result<Option<DateTime<Utc>>, Refusal> {
        let ids = [
            &self.workspace_id,
            &self.issue_id,
            &self.state_id,
            &self.event_id,
            &self.actor_id,
        ];
        if !ids.into_iter().all(|id| identifier(id)) {
            return Err(Refusal::InvalidRequest);
        }
        let end = self
            .expires_at
            .as_deref()
            .map(|at| DateTime::parse_from_rfc3339(at).map(|at| at.to_utc()))
            .transpose()
            .map_err(|_| Refusal::InvalidRequest)?;
        if end.is_some_and(|end| end <= now) {
            return Err(Refusal::Expired);
        }
        Ok(end)
    }

    /// The pinned event, once the history around it is complete and consistent.
    #[implements("FR-096-AC-3")]
    fn event<'a>(
        &self,
        history: &'a IssueHistory,
        now: DateTime<Utc>,
    ) -> Result<&'a HistoryEvent, Refusal> {
        let events = &history.events;
        if history.workspace_id != self.workspace_id {
            return Err(Refusal::WrongWorkspace);
        }
        if history.issue_id != self.issue_id
            || events.iter().any(|event| event.issue_id != self.issue_id)
        {
            return Err(Refusal::WrongIssue);
        }
        let mut seen = std::collections::BTreeSet::new();
        if !events.iter().all(|event| seen.insert(&event.id)) {
            return Err(Refusal::EventRepeated);
        }
        let moves = moves(history);
        if events.first().is_some_and(|newest| newest.at > now)
            || events.windows(2).any(|pair| pair[0].at < pair[1].at)
            || moves.windows(2).any(|pair| pair[0].at == pair[1].at)
        {
            return Err(Refusal::EventOutOfOrder);
        }
        let event = events
            .iter()
            .find(|event| event.id == self.event_id)
            .ok_or(Refusal::EventMissing)?;
        if moves
            .first()
            .is_some_and(|newest| newest.to_state_id.as_ref() != Some(&history.state_id))
            || moves.windows(2).any(|pair| {
                pair[0].from_state_id.is_none() || pair[0].from_state_id != pair[1].to_state_id
            })
        {
            return Err(Refusal::HistoryBroken);
        }
        Ok(event)
    }

    /// Whether the pinned person made the pinned move and the issue stayed there.
    #[implements("FR-096-AC-4", "FR-096-AC-5")]
    fn check_move(&self, event: &HistoryEvent, history: &IssueHistory) -> Result<(), Refusal> {
        let state = Some(&self.state_id);
        if event.to_state_id.as_ref() != state
            || event.from_state_id.is_none()
            || event.from_state_id.as_ref() == state
        {
            return Err(Refusal::WrongState);
        }
        let actor_id = event.actor_id.as_ref().ok_or(Refusal::NotAPerson)?;
        if event.automated || event.actor.is_some_and(|actor| actor.app) {
            return Err(Refusal::NotAPerson);
        }
        if *actor_id != self.actor_id {
            return Err(Refusal::WrongActor);
        }
        if !event.actor.is_some_and(|actor| actor.active) {
            return Err(Refusal::ActorInactive);
        }
        if moves(history)
            .first()
            .is_none_or(|newest| newest.id != event.id)
        {
            return Err(Refusal::MovedOut);
        }
        Ok(())
    }
}

/// The events that moved the issue between states, newest first.
fn moves(history: &IssueHistory) -> Vec<&HistoryEvent> {
    history
        .events
        .iter()
        .filter(|event| event.from_state_id.is_some() || event.to_state_id.is_some())
        .collect()
}

/// Reads the history and returns the evidence, or the first check that fails.
#[implements("FR-096-AC-1", "FR-096-AC-6", "FR-096-AC-7")]
pub(super) fn read(
    args: &ApprovalArgs,
    expiry: Option<DateTime<Utc>>,
    tracker: &dyn Tracker,
    clock: &dyn Fn() -> DateTime<Utc>,
) -> Result<Value, Refusal> {
    let history = tracker.issue_history(&args.issue_id)?;
    // The clock is read after the history, so the evidence is never newer than its read time.
    let now = clock();
    let event = args.event(&history, now)?;
    args.check_move(event, &history)?;
    let aged = args
        .max_age_seconds
        .map(|age| event.at + chrono::Duration::seconds(i64::from(age)));
    let expires_at = expiry
        .into_iter()
        .chain(aged)
        .min()
        .ok_or(Refusal::InvalidRequest)?;
    if expires_at <= now {
        return Err(Refusal::Expired);
    }
    let events: Vec<Value> = history
        .events
        .iter()
        .map(|event| {
            json!({
                "id": event.id,
                "at": text(event.at),
                "from_state_id": event.from_state_id,
                "to_state_id": event.to_state_id,
                "actor_id": event.actor_id,
            })
        })
        .collect();
    let mut evidence = json!({
        "format": FORMAT,
        "workspace_id": history.workspace_id,
        "issue_id": history.issue_id,
        "ticket": history.ticket,
        "state_id": event.to_state_id,
        "event_id": event.id,
        "actor_id": event.actor_id,
        "event_at": text(event.at),
        "expires_at": text(expires_at),
        "read_at": text(now),
        "events_read": events.len(),
        "history_digest": digest(&Value::Array(events))?,
    });
    evidence["digest"] = json!(digest(&evidence)?);
    Ok(evidence)
}

#[cfg(test)]
mod tests;
