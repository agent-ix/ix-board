// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Linear ticket state and blocker facts for `factory ingest` (FR-088).

use std::cell::OnceCell;

use ix_trace_rs::implements;

use crate::{Issue, LinearGraphQlSource, ReadService};

use super::super::event::{Empty, EventId, NewEvent, Payload};
use super::super::model::{Source, Subject, Ticket, Timestamp};
use super::{Adapter, Facts, Unreadable};

/// Reads a factory ingest's tickets and their prerequisite links from Linear.
/// Repo routing and tracker history share the same verified scope selection.
pub struct TrackerEvents {
    source: Option<LinearGraphQlSource>,
    unavailable: Option<String>,
    tickets: Vec<Ticket>,
    scope: Option<crate::work_scope::Scope>,
    candidates: OnceCell<Result<Vec<Issue>, Unreadable>>,
    backfill: bool,
}

impl TrackerEvents {
    /// Reads `tickets` using the configured Linear credential.
    #[must_use]
    pub fn new(
        source: LinearGraphQlSource,
        tickets: Vec<Ticket>,
        scope: Option<crate::work_scope::Scope>,
    ) -> Self {
        Self {
            source: Some(source),
            unavailable: None,
            tickets,
            scope,
            candidates: OnceCell::new(),
            backfill: false,
        }
    }

    /// Resolves the configured Linear credential and creates an adapter.
    pub fn from_env(tickets: Vec<Ticket>, scope: Option<crate::work_scope::Scope>) -> Self {
        if tickets.is_empty() && !scope_selects_project_or_initiative(scope.as_ref()) {
            return Self {
                source: None,
                unavailable: None,
                tickets,
                scope,
                candidates: OnceCell::new(),
                backfill: false,
            };
        }
        match LinearGraphQlSource::from_env() {
            Ok(source) => Self::new(source, tickets, scope.clone()),
            Err(error) => Self {
                source: None,
                unavailable: Some(error.to_string()),
                tickets,
                scope,
                candidates: OnceCell::new(),
                backfill: false,
            },
        }
    }

    /// Revalidates workspace membership before an explicit historical read.
    pub(crate) fn with_backfill(mut self, backfill: bool) -> Self {
        self.backfill = backfill;
        self
    }

    /// Reads the Linear issues that can route a scoped repository pull request.
    pub fn repo_issue_candidates(&self) -> Result<Vec<Issue>, Unreadable> {
        self.issue_candidates().map(<[Issue]>::to_vec)
    }

    fn issue_candidates(&self) -> Result<&[Issue], Unreadable> {
        self.candidates
            .get_or_init(|| self.read_issue_candidates())
            .as_deref()
            .map_err(Clone::clone)
    }

    fn source_client(&self) -> Result<&LinearGraphQlSource, Unreadable> {
        self.source.as_ref().ok_or_else(|| {
            Unreadable(
                self.unavailable
                    .clone()
                    .unwrap_or_else(|| "Linear is unavailable".to_owned()),
            )
        })
    }

    #[implements("FR-088-AC-6")]
    fn read_issue_candidates(&self) -> Result<Vec<Issue>, Unreadable> {
        if self.tickets.is_empty() && !scope_selects_project_or_initiative(self.scope.as_ref()) {
            return Ok(Vec::new());
        }
        let source = self.source_client()?;
        let mut service = ReadService::open(source.clone(), source.cache_path())
            .map_err(|error| Unreadable(error.to_string()))?;
        let snapshot = if self.backfill {
            service.force_refresh_workspace()
        } else {
            service.workspace_snapshot()
        }
        .map_err(|error| Unreadable(error.to_string()))?;
        if let Some(freshness) = service
            .cache_freshness()
            .filter(|freshness| freshness.stale)
        {
            return Err(Unreadable(freshness.failure_reason.clone().unwrap_or_else(
                || "Linear workspace snapshot freshness could not be verified".to_owned(),
            )));
        }
        let wanted = self
            .tickets
            .iter()
            .map(|ticket| ticket.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        Ok(snapshot
            .issues
            .iter()
            .filter(|issue| {
                wanted.contains(issue.identifier.as_str())
                    || self
                        .scope
                        .as_ref()
                        .is_some_and(|scope| issue_in_scope(issue, &snapshot, scope))
            })
            .cloned()
            .collect())
    }
}

impl Adapter for TrackerEvents {
    fn source(&self) -> Source {
        Source::Tracker
    }

    #[implements("FR-088-AC-2", "FR-088-AC-6", "FR-088-AC-11")]
    fn read(&self, since: Option<Timestamp>) -> Result<Facts, Unreadable> {
        let issues = self.issue_candidates()?;
        if issues.is_empty() {
            return Ok(Facts::default());
        }
        let issue_ids = issues
            .iter()
            .map(|issue| issue.id.0.as_str())
            .collect::<Vec<_>>();
        let histories = self
            .source_client()?
            .fetch_factory_issue_histories(&issue_ids)
            .map_err(Unreadable)?;
        let mut facts = Facts::default();
        for (issue, history) in issues.iter().zip(histories) {
            let ticket = Ticket::new(issue.identifier.clone())
                .map_err(|error| Unreadable(error.to_string()))?;
            for change in &history {
                let at = unix_seconds(change.at).map_err(Unreadable)?;
                if since.is_some_and(|cut| at < cut) {
                    continue;
                }
                if let Some(state) = &change.to_state {
                    let id = EventId::ticket_state_changed(&ticket, &state.name, at)
                        .map_err(|error| Unreadable(error.to_string()))?;
                    facts.facts.push(
                        NewEvent::exact(
                            raw_event_id(&id)?,
                            at,
                            Subject::Change(ticket.clone()),
                            Payload::TrackerTicketStateChanged(
                                super::super::event::TicketStateChanged {
                                    state: state.name.clone(),
                                },
                            ),
                        )
                        .map_err(|error| Unreadable(error.to_string()))?,
                    );
                    if state.state_type == crate::WorkflowStateType::Completed {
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
                for relation in &change.relations {
                    let (subject_ticket, blocker, added) = match relation.change.as_str() {
                        "ab" => (&ticket, Ticket::new(relation.identifier.clone()), true),
                        "rb" => (&ticket, Ticket::new(relation.identifier.clone()), false),
                        "ax" => {
                            let subject = Ticket::new(relation.identifier.clone())
                                .map_err(|error| Unreadable(error.to_string()))?;
                            let blocker = ticket.clone();
                            emit_blocker(&mut facts, &subject, &blocker, true, at)?;
                            continue;
                        }
                        "rx" => {
                            let subject = Ticket::new(relation.identifier.clone())
                                .map_err(|error| Unreadable(error.to_string()))?;
                            let blocker = ticket.clone();
                            emit_blocker(&mut facts, &subject, &blocker, false, at)?;
                            continue;
                        }
                        _ => continue,
                    };
                    let blocker = blocker.map_err(|error| Unreadable(error.to_string()))?;
                    emit_blocker(&mut facts, subject_ticket, &blocker, added, at)?;
                }
            }
        }
        Ok(facts)
    }
}

fn issue_in_scope(
    issue: &crate::Issue,
    snapshot: &crate::WorkspaceSnapshot,
    scope: &crate::work_scope::Scope,
) -> bool {
    let selected_projects = scope
        .refs
        .iter()
        .filter(|reference| reference.kind == crate::work_scope::ScopeRefKind::Project)
        .map(|reference| reference.id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let selected_initiatives = scope
        .refs
        .iter()
        .filter(|reference| reference.kind == crate::work_scope::ScopeRefKind::Initiative)
        .map(|reference| reference.id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    issue
        .project_id
        .as_ref()
        .is_some_and(|project| selected_projects.contains(project.0.as_str()))
        || issue
            .project_id
            .as_ref()
            .and_then(|project| {
                snapshot
                    .projects
                    .iter()
                    .find(|candidate| candidate.id == *project)
            })
            .is_some_and(|project| {
                project
                    .initiatives
                    .iter()
                    .any(|initiative| selected_initiatives.contains(initiative.id.as_str()))
            })
}

fn scope_selects_project_or_initiative(scope: Option<&crate::work_scope::Scope>) -> bool {
    scope.is_some_and(|scope| {
        scope.refs.iter().any(|reference| {
            matches!(
                reference.kind,
                crate::work_scope::ScopeRefKind::Project
                    | crate::work_scope::ScopeRefKind::Initiative
            )
        })
    })
}

fn emit_blocker(
    facts: &mut Facts,
    ticket: &Ticket,
    blocker: &Ticket,
    added: bool,
    at: Timestamp,
) -> Result<(), Unreadable> {
    let id = if added {
        EventId::blocker_added(ticket, blocker, at)
            .map_err(|error| Unreadable(error.to_string()))?
    } else {
        EventId::new(
            Source::Tracker,
            &format!(
                "{}:blocker_removed:{}:{at}",
                ticket.as_str(),
                blocker.as_str()
            ),
        )
        .map_err(|error| Unreadable(error.to_string()))?
    };
    facts.facts.push(
        NewEvent::exact(
            raw_event_id(&id)?,
            at,
            Subject::Change(ticket.clone()),
            if added {
                Payload::TrackerBlockerAdded(super::super::event::Blocker {
                    blocker: blocker.clone(),
                })
            } else {
                Payload::TrackerBlockerRemoved(super::super::event::Blocker {
                    blocker: blocker.clone(),
                })
            },
        )
        .map_err(|error| Unreadable(error.to_string()))?,
    );
    Ok(())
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

    /// Trace: FR-088-AC-2, FR-088-AC-11.
    #[test]
    fn blocker_history_keeps_add_and_remove_as_distinct_events() {
        let ticket = Ticket::new("SWM-1167").unwrap();
        let blocker = Ticket::new("SWM-1166").unwrap();
        let at = Timestamp::parse("2026-01-01T00:00:00Z").unwrap();
        let mut facts = Facts::default();
        emit_blocker(&mut facts, &ticket, &blocker, true, at).unwrap();
        emit_blocker(&mut facts, &ticket, &blocker, false, at).unwrap();
        assert_eq!(facts.facts.len(), 2);
        assert_eq!(facts.facts[0].kind().as_str(), "blocker_added");
        assert_eq!(facts.facts[1].kind().as_str(), "blocker_removed");
        assert_ne!(facts.facts[0].id, facts.facts[1].id);
    }

    #[test]
    fn empty_tracker_selection_needs_no_linear_source() {
        let adapter = TrackerEvents::from_env(Vec::new(), None);
        assert!(adapter.read(None).unwrap().facts.is_empty());
    }
}
