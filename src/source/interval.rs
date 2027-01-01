// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M54. A continuation advances an individual read. Only a covered, ordered
//! interval can be proposed to the owner for the ordinary E237 commit.

use crate::Error;
use ix_trace_rs::implements;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const LINEAR_OVERLAP: i64 = 60;

#[implements("FR-088-AC-6")]
pub(crate) fn continuation(
    seen: &mut BTreeSet<String>,
    cursor: Option<String>,
    resource: &str,
) -> Result<String, Error> {
    let cursor = cursor.ok_or(Error::MissingCursor)?;
    if cursor.trim().is_empty() || !seen.insert(cursor.clone()) {
        return Err(Error::InvalidCursor {
            resource: resource.into(),
        });
    }
    Ok(cursor)
}

#[allow(dead_code)] // A protected provider must qualify interval semantics before activation.
mod covered {
    use super::*;
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Stream {
        namespace: String,
        credential: String,
        scope: String,
        revision: u64,
        generation: u64,
    }
    #[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
    struct Key {
        entity: String,
        version: String,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Fact {
        key: Key,
        order: (i64, String),
        payload: Vec<u8>,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
    enum Facet {
        Membership,
        Edit,
        Deletion,
        Closed,
        Merged,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Coverage {
        stream: Stream,
        since: i64,
        through: i64,
        issuer: String,
        original: String,
        facets: BTreeSet<Facet>,
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Gap {
        Identity,
        Order,
        Continuation,
        Overlap,
        Coverage,
        Stale,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Interval {
        stream: Stream,
        previous: i64,
        through: i64,
        required: BTreeSet<Facet>,
        after: Option<String>,
        seen: BTreeSet<String>,
        last: Option<(i64, String)>,
        positives: BTreeMap<Key, Fact>,
        finished: bool,
        gap: Option<Gap>,
    }

    impl Interval {
        #[implements("FR-088-AC-6")]
        fn page(
            &mut self,
            stream: &Stream,
            after: Option<&str>,
            values: &[Fact],
            more: bool,
            next: Option<String>,
        ) -> Result<(), Gap> {
            if let Some(gap) = self.gap {
                return Err(gap);
            }
            if stream != &self.stream || self.finished || self.after.as_deref() != after {
                return Err(Gap::Stale);
            }
            let result = self.attach(values, more, next);
            if let Err(cause) = result {
                self.gap = Some(cause);
                self.after = None;
            }
            result
        }
        fn attach(&mut self, values: &[Fact], more: bool, next: Option<String>) -> Result<(), Gap> {
            for fact in values {
                if fact.key.entity.trim().is_empty()
                    || fact.key.version.trim().is_empty()
                    || fact.order.1.trim().is_empty()
                    || fact.payload.is_empty()
                {
                    return Err(Gap::Identity);
                }
                if let Some(prior) = self.positives.get(&fact.key) {
                    if prior != fact {
                        return Err(Gap::Identity);
                    }
                    continue;
                }
                if self.last.as_ref().is_some_and(|last| last >= &fact.order)
                    || fact.order.0 > self.through
                {
                    return Err(Gap::Order);
                }
                self.last = Some(fact.order.clone());
                self.positives.insert(fact.key.clone(), fact.clone());
            }
            self.after = if more {
                Some(continuation(&mut self.seen, next, "M54").map_err(|_| Gap::Continuation)?)
            } else {
                None
            };
            self.finished = !more;
            Ok(())
        }
        /// T09 alone. A scoped T15 repair requires the sealed SourceCursor and its
        /// original E239. A request sample cannot supply the coverage argument.
        fn validate(
            &self,
            live: &Stream,
            watermark: i64,
            coverage: Option<&Coverage>,
        ) -> Result<i64, Gap> {
            if let Some(gap) = self.gap {
                return Err(gap);
            }
            if live != &self.stream || watermark != self.previous || self.through < watermark {
                return Err(Gap::Stale);
            }
            let proof = coverage.ok_or(Gap::Coverage)?;
            if !self.finished
                || self.after.is_some()
                || proof.stream != self.stream
                || proof.original.trim().is_empty()
                || proof.issuer.trim().is_empty()
                || proof.through != self.through
                || self.required.is_empty()
                || !self.required.is_subset(&proof.facets)
            {
                return Err(Gap::Coverage);
            }
            if proof.since > self.previous.saturating_sub(LINEAR_OVERLAP) {
                return Err(Gap::Overlap);
            }
            Ok(self.through)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use ix_trace_rs::trace;
        #[test]
        #[trace("FR-088-AC-6")]
        fn linear_interval_preserves_versions_and_blocks_unverified_watermarks() {
            let stream = Stream {
                namespace: "linear".into(),
                credential: "c".into(),
                scope: "p".into(),
                revision: 1,
                generation: 2,
            };
            let mut interval = Interval {
                stream: stream.clone(),
                previous: 100,
                through: 120,
                required: [Facet::Membership, Facet::Deletion].into(),
                after: None,
                seen: BTreeSet::new(),
                last: None,
                positives: BTreeMap::new(),
                finished: false,
                gap: None,
            };
            let fact = |at: i64| Fact {
                key: Key {
                    entity: "same".into(),
                    version: at.to_string(),
                },
                order: (at, "ordinal".into()),
                payload: vec![1],
            };
            interval
                .page(&stream, None, &[fact(80)], true, Some("p2".into()))
                .unwrap();
            let mut restarted = interval.clone();
            assert_eq!(interval.validate(&stream, 100, None), Err(Gap::Coverage));
            assert_eq!(
                interval.page(&stream, Some("p2"), &[], true, Some("p2".into())),
                Err(Gap::Continuation)
            );
            assert_eq!(interval.previous, 100);
            assert_eq!(interval.positives.len(), 1);
            let mut conflict = restarted.clone();
            let mut changed = fact(80);
            changed.payload = vec![2];
            assert_eq!(
                conflict.page(&stream, Some("p2"), &[changed], false, None),
                Err(Gap::Identity)
            );
            restarted
                .page(&stream, Some("p2"), &[fact(80), fact(110)], false, None)
                .unwrap();
            assert_eq!(restarted.positives.len(), 2);
            let mut proof = Coverage {
                stream: stream.clone(),
                since: 41,
                through: 120,
                issuer: "owner".into(),
                original: "original".into(),
                facets: restarted.required.clone(),
            };
            let check = |proof: &Coverage| restarted.validate(&stream, 100, Some(proof));
            assert_eq!(check(&proof), Err(Gap::Overlap));
            proof.since = 40;
            assert_eq!(check(&proof), Ok(120));
            proof.facets.remove(&Facet::Deletion);
            assert_eq!(check(&proof), Err(Gap::Coverage));
        }
    }
}
