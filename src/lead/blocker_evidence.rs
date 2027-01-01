// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Cached tracker blocker attribution for an exact code-lead Stop.

use std::collections::{BTreeMap, HashMap, VecDeque};

use ix_trace_rs::implements;
use serde::Serialize;

use crate::{Issue, IssueId, WorkflowStateType};

/// A relation identity that joins a fresh tracker observation to its recorded creator.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Relation {
    pub(crate) source: String,
    pub(crate) id: String,
    pub(crate) kind: String,
    pub(crate) blocker: IssueId,
    pub(crate) blocked: IssueId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Observation {
    pub(crate) relation: Relation,
    pub(crate) observed_at: i64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Creator {
    pub(crate) relation: Relation,
    pub(crate) lane: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub(crate) enum Evidence {
    Verified { relations: Vec<String> },
    SelfCreated,
    Unknown,
}

#[derive(Default)]
pub(crate) struct Tracker<'a> {
    pub(crate) source: &'a str,
    pub(crate) observations: &'a [Observation],
    pub(crate) creators: &'a [Creator],
}

impl Tracker<'_> {
    fn edge(&self, blocked: &IssueId, blocker: &IssueId, lane: &str, now: i64) -> Evidence {
        let mut exact = self.observations.iter().filter(|row| {
            let relation = &row.relation;
            relation.source == self.source
                && relation.kind == "blocks"
                && &relation.blocked == blocked
                && &relation.blocker == blocker
        });
        let Some(row) = exact.next() else {
            return Evidence::Unknown;
        };
        if exact.any(|other| other != row)
            || self
                .observations
                .iter()
                .any(|other| conflicting_relation(&row.relation, &other.relation))
            || self
                .creators
                .iter()
                .any(|other| conflicting_relation(&row.relation, &other.relation))
            || !relay_core::scope::is_uuid(&row.relation.id)
            || !now
                .checked_sub(row.observed_at)
                .is_some_and(|age| (0..=crate::CACHE_TTL_SECONDS).contains(&age))
        {
            return Evidence::Unknown;
        }
        let mut creators = self
            .creators
            .iter()
            .filter(|creator| creator.relation == row.relation);
        let Some(creator) = creators.next() else {
            return Evidence::Unknown;
        };
        if !crate::relay_address::is_valid(&creator.lane)
            || creators.any(|other| !other.lane.eq_ignore_ascii_case(&creator.lane))
        {
            return Evidence::Unknown;
        }
        if creator.lane.eq_ignore_ascii_case(lane) {
            Evidence::SelfCreated
        } else {
            Evidence::Verified {
                relations: vec![row.relation.id.clone()],
            }
        }
    }

    #[implements("FR-057-AC-34", "FR-057-AC-35")]
    pub(crate) fn paths(
        &self,
        root: &Issue,
        issues: &HashMap<&IssueId, &Issue>,
        lane: &str,
        now: i64,
    ) -> BTreeMap<String, Evidence> {
        let mut best = HashMap::new();
        let mut pending = VecDeque::from([(root, Evidence::Verified { relations: vec![] })]);
        while let Some((issue, path)) = pending.pop_front() {
            for reference in &issue.blocked_by {
                let Some(blocker) = issues.get(reference).copied() else {
                    continue;
                };
                if blocker.id == root.id || blocker.state_type == WorkflowStateType::Completed {
                    continue;
                }
                let next = path.extend(self.edge(&issue.id, reference, lane, now));
                if best
                    .get(reference)
                    .is_some_and(|prior: &Evidence| prior.rank() >= next.rank())
                {
                    continue;
                }
                best.insert(reference, next.clone());
                pending.push_back((blocker, next));
            }
        }
        best.into_iter()
            .filter_map(|(id, evidence)| {
                let ticket = &issues.get(id)?.identifier;
                crate::work_scope::is_ticket_identifier(ticket)
                    .then(|| (ticket.to_ascii_uppercase(), evidence))
            })
            .collect()
    }
}

fn conflicting_relation(original: &Relation, other: &Relation) -> bool {
    original.source == other.source
        && original.id.eq_ignore_ascii_case(&other.id)
        && original != other
}

impl Evidence {
    fn rank(&self) -> u8 {
        match self {
            Self::Unknown => 0,
            Self::SelfCreated => 1,
            Self::Verified { .. } => 2,
        }
    }

    fn extend(&self, edge: Self) -> Self {
        match (self, edge) {
            (Self::SelfCreated, _) | (_, Self::SelfCreated) => Self::SelfCreated,
            (Self::Verified { relations }, Self::Verified { relations: next })
                if relations.len() < 64 =>
            {
                Self::Verified {
                    relations: relations.iter().cloned().chain(next).collect(),
                }
            }
            _ => Self::Unknown,
        }
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    #[test]
    #[trace("FR-057-AC-34", "FR-057-AC-35")]
    fn blocker_guard_requires_a_fresh_exact_nonself_relation_path() {
        let (_, _, mut snapshot) = crate::lead::tests::fixture();
        let root = snapshot.issues[0].id.clone();
        let first = snapshot.issues[1].id.clone();
        let last = snapshot.issues[2].id.clone();
        snapshot.issues[0].blocked_by.push(first.clone());
        snapshot.issues[1].blocked_by.push(last.clone());
        let issues = snapshot
            .issues
            .iter()
            .map(|issue| (&issue.id, issue))
            .collect();
        let own = "titan:factory:tools";
        let peer = "titan:factory:other";
        let now = snapshot.fetched_at;
        let mut observations = [
            Observation {
                relation: Relation {
                    source: "workspace".into(),
                    id: "c0a80100-0000-4000-8000-000000000001".into(),
                    kind: "blocks".into(),
                    blocker: first.clone(),
                    blocked: root,
                },
                observed_at: now,
            },
            Observation {
                relation: Relation {
                    source: "workspace".into(),
                    id: "c0a80100-0000-4000-8000-000000000002".into(),
                    kind: "blocks".into(),
                    blocker: last,
                    blocked: first,
                },
                observed_at: now,
            },
        ];
        let mut makers = observations.clone().map(|row| Creator {
            relation: row.relation,
            lane: peer.to_owned(),
        });
        let evidence = |observations: &[Observation], creators: &[Creator]| {
            Tracker {
                source: "workspace",
                observations,
                creators,
            }
            .paths(&snapshot.issues[0], &issues, own, now)
        };
        assert_eq!(
            evidence(&observations, &makers)["QSL-3"],
            Evidence::Verified {
                relations: observations
                    .iter()
                    .map(|row| row.relation.id.clone())
                    .collect(),
            }
        );
        makers[0].lane = own.to_ascii_uppercase();
        assert_eq!(
            evidence(&observations, &makers)["QSL-3"],
            Evidence::SelfCreated
        );
        makers[0].lane = peer.to_owned();
        assert_eq!(evidence(&observations, &[])["QSL-3"], Evidence::Unknown);
        observations[1].observed_at -= crate::CACHE_TTL_SECONDS + 1;
        assert_eq!(evidence(&observations, &makers)["QSL-3"], Evidence::Unknown);
        observations[1].observed_at = now;
        let mut conflicting = observations.to_vec();
        let mut reused = observations[1].clone();
        reused.relation.blocked = snapshot.issues[0].id.clone();
        conflicting.push(reused);
        assert_eq!(evidence(&conflicting, &makers)["QSL-3"], Evidence::Unknown);
        observations[1].relation.id = "c0a80100-0000-4000-8000-000000000003".into();
        assert_eq!(evidence(&observations, &makers)["QSL-3"], Evidence::Unknown);
    }
}
