// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Linear ticket state and blocker facts for `factory ingest` (FR-088).

use crate::{LinearGraphQlSource, WorkspaceSource};

use super::super::event::{Blocker, Empty, EventId, NewEvent, Payload};
use super::super::model::{Source, Subject, Ticket, Timestamp};
use super::{Adapter, Facts, Unreadable};

/// Reads the configured tickets and their prerequisite links from Linear.
pub struct TrackerEvents {
    source: Option<LinearGraphQlSource>,
    unavailable: Option<String>,
    tickets: Vec<Ticket>,
}

impl TrackerEvents {
    /// Reads `tickets` using the configured Linear credential.
    #[must_use]
    pub fn new(source: LinearGraphQlSource, tickets: Vec<Ticket>) -> Self {
        Self {
            source: Some(source),
            unavailable: None,
            tickets,
        }
    }

    /// Resolves the configured Linear credential and creates an adapter.
    pub fn from_env(tickets: Vec<Ticket>) -> Self {
        match LinearGraphQlSource::from_env() {
            Ok(source) => Self::new(source, tickets),
            Err(error) => Self {
                source: None,
                unavailable: Some(error.to_string()),
                tickets,
            },
        }
    }
}

impl Adapter for TrackerEvents {
    fn source(&self) -> Source {
        Source::Tracker
    }

    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let source = self.source.as_ref().ok_or_else(|| {
            Unreadable(
                self.unavailable
                    .clone()
                    .unwrap_or_else(|| "Linear is unavailable".to_owned()),
            )
        })?;
        let snapshot = source
            .fetch_workspace()
            .map_err(|error| Unreadable(error.to_string()))?;
        let wanted = self
            .tickets
            .iter()
            .map(|ticket| ticket.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        let issues = snapshot
            .issues
            .iter()
            .filter(|issue| wanted.contains(issue.identifier.as_str()))
            .collect::<Vec<_>>();
        let by_id = snapshot
            .issues
            .iter()
            .map(|issue| (issue.id.0.as_str(), issue.identifier.as_str()))
            .collect::<std::collections::BTreeMap<_, _>>();
        let mut facts = Facts::default();
        for issue in issues {
            let ticket = Ticket::new(issue.identifier.clone())
                .map_err(|error| Unreadable(error.to_string()))?;
            let history = source
                .fetch_named_state_changes(&issue.id.0)
                .map_err(|error| Unreadable(error.to_string()))?;
            for change in history {
                let Some(state) = change.to else { continue };
                let at = unix_seconds(change.at).map_err(Unreadable)?;
                if since.is_some_and(|cut| at < cut) {
                    continue;
                }
                let id = EventId::ticket_state_changed(&ticket, &state, at)
                    .map_err(|error| Unreadable(error.to_string()))?;
                facts.facts.push(
                    NewEvent::exact(
                        raw_event_id(&id)?,
                        at,
                        Subject::Change(ticket.clone()),
                        Payload::TrackerTicketStateChanged(
                            super::super::event::TicketStateChanged { state },
                        ),
                    )
                    .map_err(|error| Unreadable(error.to_string()))?,
                );
            }
            if issue.state_type == crate::WorkflowStateType::Completed {
                if let Some(updated_at) = issue.updated_at.as_deref() {
                    let at = Timestamp::parse(updated_at)
                        .map_err(|error| Unreadable(error.to_string()))?;
                    if since.is_none_or(|cut| at >= cut) {
                        facts.facts.push(
                            NewEvent::exact(
                                &format!("{}:ticket_closed:{at}", ticket.as_str()),
                                at,
                                Subject::Change(ticket.clone()),
                                Payload::TrackerTicketClosed(Empty {}),
                            )
                            .map_err(|error| Unreadable(error.to_string()))?,
                        );
                    }
                }
            }
            if let Some(updated_at) = issue.updated_at.as_deref() {
                let at =
                    Timestamp::parse(updated_at).map_err(|error| Unreadable(error.to_string()))?;
                if since.is_none_or(|cut| at >= cut) {
                    for blocker_id in &issue.blocked_by {
                        let Some(blocker_name) = by_id.get(blocker_id.0.as_str()) else {
                            continue;
                        };
                        let blocker = Ticket::new((*blocker_name).to_owned())
                            .map_err(|error| Unreadable(error.to_string()))?;
                        let id = EventId::blocker_added(&ticket, &blocker, at)
                            .map_err(|error| Unreadable(error.to_string()))?;
                        facts.facts.push(
                            NewEvent::exact(
                                raw_event_id(&id)?,
                                at,
                                Subject::Change(ticket.clone()),
                                Payload::TrackerBlockerAdded(Blocker { blocker }),
                            )
                            .map_err(|error| Unreadable(error.to_string()))?,
                        );
                    }
                }
            }
        }
        Ok(facts)
    }
}

fn raw_event_id(id: &EventId) -> Result<&str, Unreadable> {
    id.as_str()
        .strip_prefix("tracker:")
        .ok_or_else(|| Unreadable("tracker event id has the wrong source".to_owned()))
}

fn unix_seconds(seconds: f64) -> Result<Timestamp, String> {
    if !seconds.is_finite() || seconds < 0.0 || seconds > (i64::MAX / 1000) as f64 {
        return Err(format!(
            "Linear returned an invalid state-change time: {seconds}"
        ));
    }
    Timestamp::from_millis((seconds * 1000.0).round() as i64).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trace: FR-088-AC-2, FR-088-AC-11.
    #[test]
    fn state_change_identity_includes_state_and_source_time() {
        let ticket = Ticket::new("SWM-1167").unwrap();
        let at = Timestamp::parse("2026-01-01T00:00:00Z").unwrap();
        let first = EventId::ticket_state_changed(&ticket, "Started", at).unwrap();
        let repeated = EventId::ticket_state_changed(&ticket, "Started", at).unwrap();
        let next_state = EventId::ticket_state_changed(&ticket, "Done", at).unwrap();
        assert_eq!(first, repeated);
        assert_ne!(first, next_state);
    }
}
