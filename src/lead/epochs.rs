// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! An approved append is a new scope revision but not a new assignment for
//! retained tickets. Relay writes the revision and epochs in the same transaction.

use ix_trace_rs::implements;
use relay_work_wire::{AssignmentEpochs, ScopeRefKind, Snapshot};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, time::Duration};

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(transparent)]
pub(crate) struct Epochs(AssignmentEpochs);

/// Exact relay assignment generation used to fence declared child bindings.
#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AssignmentRevision {
    pub(crate) revision: String,
    pub(crate) set_at_ms: i64,
    pub(crate) tickets: BTreeMap<String, i64>,
}

impl Epochs {
    /// Return a complete, non-fallback revision for the exact current ticket scope.
    #[implements("FR-035-AC-26", "FR-057-AC-23")]
    pub(crate) fn assignment_revision(&self, work: &Snapshot) -> Option<AssignmentRevision> {
        let scope = work.scope.as_ref()?;
        let epochs = &self.0;
        if epochs.revision.trim().is_empty()
            || epochs.revision.len() > 128
            || epochs.revision.chars().any(char::is_control)
            || epochs.set_at_ms <= 0
            || epochs.set_at_ms != scope.set_at_ms
            || scope.refs.is_empty()
            || epochs.tickets.len() != scope.refs.len()
        {
            return None;
        }
        let mut tickets = BTreeMap::new();
        for reference in &scope.refs {
            if reference.kind != ScopeRefKind::Ticket
                || !crate::work_scope::is_ticket_identifier(&reference.id)
            {
                return None;
            }
            let ticket = reference.id.to_ascii_uppercase();
            let at = *epochs.tickets.get(&ticket)?;
            if at <= 0 || at > scope.set_at_ms || tickets.insert(ticket, at).is_some() {
                return None;
            }
        }
        (tickets.len() == epochs.tickets.len()).then_some(AssignmentRevision {
            revision: epochs.revision.clone(),
            set_at_ms: epochs.set_at_ms,
            tickets,
        })
    }

    #[implements("FR-057-AC-13")]
    pub(super) fn since(&self, ticket: &str, fallback: i64) -> i64 {
        self.0
            .tickets
            .get(&ticket.to_ascii_uppercase())
            .copied()
            .unwrap_or(fallback)
    }

    #[implements("FR-035-AC-26", "FR-057-AC-13")]
    fn parse(work: &Snapshot, revision: Option<String>, json: Option<String>) -> Option<Self> {
        let Some(json) = json else {
            return Some(Self::default());
        };
        let epochs: AssignmentEpochs = serde_json::from_str(&json).ok()?;
        let scope = work.scope.as_ref()?;
        let mut previous = 0;
        if epochs.revision != revision?
            || epochs.set_at_ms != scope.set_at_ms
            || epochs.tickets.len() != scope.refs.len()
            || !scope.refs.iter().all(|r| {
                epochs
                    .tickets
                    .get(&r.id.to_ascii_uppercase())
                    .is_some_and(|&at| {
                        let ordered = at >= previous && (1..=scope.set_at_ms).contains(&at);
                        previous = at;
                        ordered
                    })
            })
            || previous != scope.set_at_ms
        {
            return None;
        }
        Some(Self(epochs))
    }

    #[implements("FR-057-AC-13")]
    pub(super) fn read(work: &Snapshot) -> Option<Self> {
        let settings = relay_core::config::load_core(Default::default()).ok()?;
        let timeout = Duration::from_millis(300);
        let mut conn = redis::Client::open(settings.url.value.as_str())
            .ok()?
            .get_connection_with_timeout(timeout)
            .ok()?;
        conn.set_read_timeout(Some(timeout)).ok()?;
        conn.set_write_timeout(Some(timeout)).ok()?;
        let key = scope_versions_key(&settings.prefix.value);
        let (revision, json) = read_scope_version(&mut conn, &key, &work.binding.address).ok()?;
        Self::parse(work, revision, json)
    }
}

pub(super) fn scope_versions_key(prefix: &str) -> String {
    format!("{prefix}lane:scope-versions")
}

pub(super) fn read_scope_version(
    conn: &mut redis::Connection,
    key: &str,
    lane: &str,
) -> redis::RedisResult<(Option<String>, Option<String>)> {
    let lane = lane.to_lowercase();
    redis::cmd("HMGET")
        .arg(key)
        .arg(&lane)
        .arg(format!("epoch:{lane}"))
        .query(conn)
}

impl AssignmentRevision {
    #[implements("FR-035-AC-26", "FR-057-AC-23")]
    pub(super) fn matches_scope_version(
        &self,
        version: Option<&str>,
        record: Option<&str>,
    ) -> bool {
        version == Some(self.revision.as_str())
            && record
                .and_then(|record| serde_json::from_str::<AssignmentEpochs>(record).ok())
                .is_some_and(|epochs| {
                    epochs.revision == self.revision
                        && epochs.set_at_ms == self.set_at_ms
                        && epochs.tickets == self.tickets
                })
    }
}

/// Read the current verified per-ticket assignment revision for callers that
/// need to bind a protected declaration to the same scope generation.
pub(crate) fn read_assignment_revision(work: &Snapshot) -> Option<AssignmentRevision> {
    Epochs::read(work)?.assignment_revision(work)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lead::{
        evaluate_with_workers, native, recovery,
        tests::fixture,
        tests::{LANE, NOW},
    };
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-13", "FR-058-AC-1")]
    fn append_keeps_retained_ticket_claim_and_rejects_stale_or_partial_epochs() {
        let (program, mut work, data) = fixture();
        work.scope.as_mut().unwrap().refs.pop();
        let original = evaluate_with_workers(LANE, &program, &work, &data, NOW, None).unwrap();
        let (_, mut appended, _) = fixture();
        appended.scope.as_mut().unwrap().set_at_ms = 1234;
        let mut epochs = serde_json::json!({"revision":"3","set_at_ms":1234,"tickets":{"QSL-1":42,"QSL-3":42,"QSL-2":1234}});
        let parse = |rev: &str, json: &serde_json::Value| {
            Epochs::parse(&appended, Some(rev.into()), Some(json.to_string()))
        };
        let mut sample = native::fixture(&appended, vec![]);
        sample.epochs = parse("3", &epochs).unwrap();
        let retained =
            evaluate_with_workers(LANE, &program, &appended, &data, NOW, Some(&sample)).unwrap();
        let old_bytes = serde_json::to_vec(&(
            "QSL",
            LANE.to_lowercase(),
            ["QSL-1", "QSL-3"],
            42,
            "QSL-3",
            "START",
            Option::<String>::None,
        ))
        .unwrap();
        use sha2::Digest;
        assert_eq!(
            recovery::fingerprint(&retained).unwrap(),
            format!("{:x}", sha2::Sha256::digest(old_bytes))
        );
        assert_eq!(
            recovery::fingerprint(&original).unwrap(),
            recovery::fingerprint(&retained).unwrap()
        );
        assert!(parse("4", &epochs).is_none());
        epochs["tickets"]["QSL-1"] = serde_json::json!(999);
        assert!(parse("3", &epochs).is_none());
        epochs["tickets"]["QSL-1"] = serde_json::json!(42);
        epochs["tickets"].as_object_mut().unwrap().remove("QSL-3");
        assert!(parse("3", &epochs).is_none());
    }
}
