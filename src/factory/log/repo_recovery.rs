// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! GitHub projection of already qualified controller and journal receipts.
//! These inputs have no wire decoder. Only the owning authority can supply them.

use super::*;
use crate::factory::event::{RepoGap, SourceResumed};
use crate::factory::model::{Repository, Source, Subject};

#[derive(Clone, Eq, PartialEq)]
struct Stream {
    issuer: String,
    account: String,
    repository_id: String,
    generation: u64,
}

#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Facet {
    Membership,
    Timeline,
    Push,
    Status,
    Mergeability,
}

struct ScopedReceipt {
    stream: Stream,
    request: RepoGap,
    watermark: Timestamp,
    evidence: BTreeMap<Facet, String>,
    receipt: String,
}

/// Immutable readback of a completed stage B at the original cut, in stream order.
struct Disposition {
    line: String,
    checkpoint: String,
}

/// Only qualified M54 and M55 producer output may populate this join. Never
/// construct it from a successful GitHub request, a role name or a log marker.
pub(super) struct QualifiedRecovery {
    program: ProgramId,
    revision: u64,
    current: BTreeMap<Repository, Stream>,
    repairs: BTreeMap<(EventId, Repository), ScopedReceipt>,
    prefix: Vec<Disposition>,
}

impl QualifiedRecovery {
    #[implements("FR-088-AC-31")]
    fn receipts(
        &self,
        program: &ProgramId,
        request: &RepoGap,
        now: Timestamp,
    ) -> Option<Vec<String>> {
        if &self.program != program
            || self.revision != request.revision
            || self.revision == 0
            || self.current.keys().ne(request.repositories.iter())
            || self.current.is_empty()
        {
            return None;
        }
        let mut held = self
            .prefix
            .iter()
            .map(|record| {
                if record.checkpoint.trim().is_empty() {
                    return None;
                }
                Event::parse(&record.line).ok()
            })
            .collect::<Option<Vec<_>>>()?;
        held.sort_by(|a, b| super::super::fold::sort_key(a).cmp(&super::super::fold::sort_key(b)));
        let mut references = BTreeSet::new();
        for event in held.iter().rev() {
            match &event.payload {
                Payload::LogSourceResumed(marker) if marker.source == Source::Repo => break,
                Payload::LogSourceGap(gap) if gap.source == Source::Repo => {
                    let original = gap.repo.as_ref()?;
                    if event.subject != Subject::Program(program.clone())
                        || event.event_time? >= now
                        || original.through != gap.since
                        || original.since.is_some_and(|start| start > original.through)
                        || original.repositories.is_empty()
                    {
                        return None;
                    }
                    for repository in &original.repositories {
                        let receipt = self.repairs.get(&(event.id.clone(), repository.clone()))?;
                        let stream = self.current.get(repository)?;
                        if &receipt.request != original
                            || &receipt.stream != stream
                            || stream.account.trim().is_empty()
                            || stream.issuer.trim().is_empty()
                            || stream.repository_id.trim().is_empty()
                            || stream.generation == 0
                            || receipt.watermark < original.through
                            || receipt.watermark > now
                            || receipt.receipt.trim().is_empty()
                            || !references.insert(receipt.receipt.clone())
                        {
                            return None;
                        }
                        for facet in [
                            Facet::Membership,
                            Facet::Timeline,
                            Facet::Push,
                            Facet::Status,
                            Facet::Mergeability,
                        ] {
                            if receipt.evidence.get(&facet)?.trim().is_empty() {
                                return None;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        (!references.is_empty() && references.len() == self.repairs.len())
            .then(|| references.into_iter().collect())
    }
}

impl FactoryLog<'_> {
    /// The stream comparison includes every disposed record and every open
    /// gap. A concurrent writer invalidates this admission, even at equal length.
    #[implements("FR-088-AC-30", "FR-088-AC-31")]
    pub(in crate::factory) fn settle_repo(
        &mut self,
        request: &RepoGap,
        now: Timestamp,
    ) -> Result<bool, FactoryError> {
        let Some(proof) = self.repo_recovery.take() else {
            return Ok(false);
        };
        let Some(receipts) = proof.receipts(&self.program, request, now) else {
            return Ok(false);
        };
        let marker = super::super::ingest::log_event(
            &self.program,
            now,
            Source::Repo,
            "source_resumed",
            Payload::LogSourceResumed(SourceResumed {
                source: Source::Repo,
                receipts,
            }),
        )?;
        let candidate = candidate(&marker, now)?;
        let prefix: Vec<_> = proof.prefix.into_iter().map(|record| record.line).collect();
        let program = self.program.as_str();
        match self
            .store
            .append_repo_recovery(program, proof.revision, &prefix, &candidate)
        {
            Ok(()) => self
                .store
                .verify_event_positions(program, prefix.len(), &[candidate.line])
                .map_err(|e| store_failure(&e))?,
            Err(StoreError::Changed | StoreError::StreamChanged) => return Ok(false),
            Err(StoreError::Relay(_)) => {
                let actual = self
                    .store
                    .event_lines(program)
                    .map_err(|e| store_failure(&e))?;
                if actual
                    .strip_prefix(prefix.as_slice())
                    .and_then(|tail| tail.first())
                    != Some(&candidate.line)
                {
                    return Err(FactoryError::store(
                        "Repo recovery readback differs from admission",
                    ));
                }
            }
            Err(error) => return Err(store_failure(&error)),
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory::ingest::{Adapter, Facts, Unreadable, ingest, source_changes};
    use crate::program_store::MemoryStore;
    use ix_trace_rs::trace;

    struct Read(RepoGap);

    impl Adapter for Read {
        fn source(&self) -> Source {
            Source::Repo
        }
        fn repo_request(&self, _: Option<Timestamp>, through: Timestamp) -> Option<RepoGap> {
            Some(RepoGap {
                through,
                ..self.0.clone()
            })
        }
        fn read(&self, _: Option<Timestamp>) -> Result<Facts, Unreadable> {
            Ok(Facts::default())
        }
    }

    fn time(n: i64) -> Timestamp {
        Timestamp::from_millis(n).unwrap()
    }

    fn fixture() -> (MemoryStore, Read, QualifiedRecovery) {
        let program = ProgramId::new("p").unwrap();
        let mut store = MemoryStore::default();
        store
            .put("p", None, &serde_json::json!({}), "fixture")
            .unwrap();
        let request = RepoGap {
            revision: 1,
            repositories: vec![
                Repository::new("o/a").unwrap(),
                Repository::new("o/b").unwrap(),
            ],
            since: Some(time(1)),
            through: time(2),
        };
        let gaps =
            source_changes(&[], &program, time(2), &[Source::Repo], &[], Some(&request)).unwrap();
        let id = gaps[0].id.clone();
        FactoryLog::new(&mut store, &program)
            .append(gaps, time(2))
            .unwrap();
        let mut proof = QualifiedRecovery {
            program,
            revision: 1,
            prefix: store
                .event_lines("p")
                .unwrap()
                .into_iter()
                .map(|line| Disposition {
                    line,
                    checkpoint: "owner-1".into(),
                })
                .collect(),
            current: BTreeMap::new(),
            repairs: BTreeMap::new(),
        };
        for (i, repo) in request.repositories.iter().enumerate() {
            let stream = Stream {
                issuer: "controller".into(),
                account: "tenant-a".into(),
                repository_id: format!("node-{i}"),
                generation: 1,
            };
            proof.current.insert(repo.clone(), stream.clone());
            proof.repairs.insert(
                (id.clone(), repo.clone()),
                ScopedReceipt {
                    stream,
                    request: request.clone(),
                    watermark: time(3),
                    evidence: [
                        Facet::Membership,
                        Facet::Timeline,
                        Facet::Push,
                        Facet::Status,
                        Facet::Mergeability,
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(n, f)| (f, format!("history-{i}-{n}")))
                    .collect(),
                    receipt: format!("receipt-{i}"),
                },
            );
        }
        (store, Read(request), proof)
    }

    #[trace("FR-088-AC-31")]
    #[test]
    fn admitted_repo_cut_consumes_all_scoped_receipts_once() {
        let (mut store, read, proof) = fixture();
        let program = proof.program.clone();
        let mut log = FactoryLog::new(&mut store, &program);
        log.repo_recovery = Some(proof);
        for expected in [1, 0] {
            let result = ingest(&mut log, &program, &[&read], None, time(4)).unwrap();
            assert_eq!(result.appended, expected);
            assert!(result.unread.is_empty());
        }
        let events = log.read().unwrap();
        assert_eq!(events.len(), 2);
        let Payload::LogSourceResumed(marker) = &events[1].payload else {
            panic!("expected resume")
        };
        assert_eq!(marker.receipts, ["receipt-0", "receipt-1"]);
    }

    #[trace("FR-088-AC-31")]
    #[test]
    fn repo_repair_holds_on_missing_or_mismatched_original_evidence() {
        let cases: &[fn(&mut QualifiedRecovery)] = &[
            |p| p.prefix[0].checkpoint.clear(),
            |p| p.prefix.clear(),
            |p| p.current.values_mut().next().unwrap().account.push('x'),
            |p| {
                p.current
                    .values_mut()
                    .next()
                    .unwrap()
                    .repository_id
                    .push('x')
            },
            |p| p.current.values_mut().next().unwrap().issuer.push('x'),
            |p| p.revision += 1,
            |p| p.repairs.values_mut().next().unwrap().request.since = None,
            |p| p.repairs.values_mut().next().unwrap().watermark = time(1),
            |p| {
                p.repairs
                    .values_mut()
                    .next()
                    .unwrap()
                    .evidence
                    .remove(&Facet::Push);
            },
            |p| {
                p.repairs.pop_first();
            },
        ];
        for change in cases {
            let (mut store, read, mut proof) = fixture();
            let program = proof.program.clone();
            change(&mut proof);
            let mut log = FactoryLog::new(&mut store, &program);
            log.repo_recovery = Some(proof);
            let report = ingest(&mut log, &program, &[&read], None, time(4)).unwrap();
            assert_eq!(report.unread, [Source::Repo]);
            assert_eq!(log.read().unwrap().len(), 1);
        }
    }

    #[trace("FR-088-AC-31", "FR-088-AC-13")]
    #[test]
    fn concurrent_repo_gap_or_revision_invalidates_admitted_recovery() {
        for revision_changed in [false, true] {
            let (mut store, read, proof) = fixture();
            let program = proof.program.clone();
            if revision_changed {
                store
                    .put("p", Some(1), &serde_json::json!({}), "other")
                    .unwrap();
            } else {
                let gaps =
                    source_changes(&[], &program, time(3), &[Source::Repo], &[], None).unwrap();
                FactoryLog::new(&mut store, &program)
                    .append(gaps, time(3))
                    .unwrap();
            }
            let mut log = FactoryLog::new(&mut store, &program);
            log.repo_recovery = Some(proof);
            let report = ingest(&mut log, &program, &[&read], None, time(4)).unwrap();
            assert_eq!(report.unread, [Source::Repo]);
            assert!(
                log.read()
                    .unwrap()
                    .iter()
                    .all(|e| matches!(e.payload, Payload::LogSourceGap(_)))
            );
        }
    }
}
