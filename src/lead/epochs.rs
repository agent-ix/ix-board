// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! An approved append is a new scope revision but not a new assignment for
//! retained tickets. Relay writes the revision and epochs in the same transaction.

use ix_trace_rs::implements;
use relay_work_wire::Snapshot;
use serde::Deserialize;
use std::{collections::BTreeMap, time::Duration};

#[derive(Debug, Default, Clone, Deserialize)]
pub(super) struct Epochs {
    revision: String,
    set_at_ms: i64,
    tickets: BTreeMap<String, i64>,
}

impl Epochs {
    #[implements("FR-057-AC-13")]
    pub(super) fn since(&self, ticket: &str, fallback: i64) -> i64 {
        self.tickets
            .get(&ticket.to_ascii_uppercase())
            .copied()
            .unwrap_or(fallback)
    }

    #[implements("FR-057-AC-13")]
    fn parse(work: &Snapshot, revision: Option<String>, json: Option<String>) -> Option<Self> {
        let Some(json) = json else {
            return Some(Self::default());
        };
        let epochs: Self = serde_json::from_str(&json).ok()?;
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
        Some(epochs)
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
        let lane = work.binding.address.to_lowercase();
        let (revision, json) = redis::cmd("HMGET")
            .arg(format!("{}lane:scope-versions", settings.prefix.value))
            .arg(&lane)
            .arg(format!("epoch:{lane}"))
            .query(&mut conn)
            .ok()?;
        Self::parse(work, revision, json)
    }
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
