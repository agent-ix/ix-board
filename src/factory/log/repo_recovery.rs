// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! GitHub projection of already qualified controller and journal receipts.
//! These inputs have no wire decoder. Only the owning authority can supply them.

use super::*;
use crate::factory::event::{RepoGap, SourceResumed};
use crate::factory::model::{Repository, Source, Subject};

use crate::program_store::{RepoFence, RepoStream as Stream};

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
    sequence: u64,
    line: String,
    checkpoint: String,
}

/// Only qualified M54 and M55 producer output may populate this join. Never
/// construct it from a successful GitHub request, a role name or a log marker.
pub(super) struct QualifiedRecovery {
    program: ProgramId,
    batch: String,
    cut: String,
    revision: u64,
    current: BTreeMap<Repository, Stream>,
    repairs: BTreeMap<(EventId, Repository), ScopedReceipt>,
    /// Whole program log for the atomic compare, including unrelated streams.
    prefix: Vec<String>,
    /// Journal admission sequence mapped to positions in the program log.
    admitted: Vec<usize>,
    dispositions: BTreeMap<usize, Disposition>,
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
        if self.cut.trim().is_empty()
            || self.batch.trim().is_empty()
            || self.admitted.is_empty()
            || self.admitted.len() != self.dispositions.len()
            || self.admitted.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return None;
        }
        let mut previous: Option<u64> = None;
        for position in &self.admitted {
            let record = self.dispositions.get(position)?;
            if previous.is_some_and(|n| n.checked_add(1) != Some(record.sequence)) {
                return None;
            }
            previous = Some(record.sequence);
            if record.checkpoint.trim().is_empty() || self.prefix.get(*position)? != &record.line {
                return None;
            }
        }
        let mut held = parse_log(program.as_str(), &self.prefix).ok()?;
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
                            || stream.namespace.trim().is_empty()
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
    #[implements("FR-088-AC-31")]
    pub(in crate::factory) fn covers_snapshot(&self, request: &RepoGap, now: Timestamp) -> bool {
        self.repo_recovery.as_ref().is_some_and(|proof| {
            proof.receipts(&self.program, request, now).is_some()
                && request.repositories.iter().all(|repo| {
                    proof.repairs.iter().any(|((_, name), receipt)| {
                        name == repo
                            && receipt.request.since <= request.since
                            && receipt.watermark >= request.through
                    })
                })
        })
    }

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
        // The immutable admission manifest and current checkpoint records live
        // on the store side. A projected subset cannot shrink that manifest.
        let fence = RepoFence {
            program: self.program.as_str().into(),
            revision: proof.revision,
            batch: proof.batch,
            cut: proof.cut,
            streams: proof.current,
            admissions: proof
                .dispositions
                .iter()
                .map(|(&position, d)| (d.sequence, position, d.line.clone()))
                .collect(),
            checkpoints: proof
                .dispositions
                .into_values()
                .map(|d| d.checkpoint)
                .collect(),
            receipts: receipts.clone(),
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
        let prefix = proof.prefix;
        let program = self.program.as_str();
        match self
            .store
            .append_repo_recovery(program, &fence, &prefix, &candidate)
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
        fn repo_request(&self, _: Option<Timestamp>, _: Timestamp) -> Option<RepoGap> {
            Some(self.0.clone())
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
        let mut gaps =
            source_changes(&[], &program, time(2), &[Source::Repo], &[], Some(&request)).unwrap();
        let id = gaps[0].id.clone();
        gaps.push(
            NewEvent::exact(
                "o/a#7:pull_closed",
                time(1),
                Subject::PullRequest(crate::factory::model::PullRequestRef {
                    repository: Repository::new("o/a").unwrap(),
                    number: 7,
                }),
                Payload::RepoPullClosed(crate::factory::event::Empty {}),
            )
            .unwrap(),
        );
        FactoryLog::new(&mut store, &program)
            .append(gaps, time(2))
            .unwrap();
        let mut proof = QualifiedRecovery {
            program,
            batch: "batch-1".into(),
            cut: "cut-1".into(),
            revision: 1,
            prefix: store.event_lines("p").unwrap(),
            admitted: vec![0, 1],
            dispositions: store
                .event_lines("p")
                .unwrap()
                .into_iter()
                .enumerate()
                .map(|(position, line)| {
                    (
                        position,
                        Disposition {
                            sequence: u64::try_from(position).unwrap() + 10,
                            line,
                            checkpoint: format!("owner-{position}"),
                        },
                    )
                })
                .collect(),
            current: BTreeMap::new(),
            repairs: BTreeMap::new(),
        };
        for (i, repo) in request.repositories.iter().enumerate() {
            let stream = Stream {
                issuer: "controller".into(),
                account: "tenant-a".into(),
                namespace: "github.com/account".into(),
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
        let original = store.event_lines("p").unwrap();
        store.repo_fence = Some(RepoFence {
            program: "p".into(),
            revision: 1,
            batch: "batch-1".into(),
            cut: "cut-1".into(),
            streams: proof.current.clone(),
            admissions: vec![(10, 0, original[0].clone()), (11, 1, original[1].clone())],
            checkpoints: vec!["owner-0".into(), "owner-1".into()],
            receipts: vec!["receipt-0".into(), "receipt-1".into()],
        });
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
        assert_eq!(events.len(), 3);
        let Payload::LogSourceResumed(marker) = &events[2].payload else {
            panic!("expected resume")
        };
        assert_eq!(marker.receipts, ["receipt-0", "receipt-1"]);
    }

    #[trace("FR-088-AC-31")]
    #[test]
    fn qualified_history_can_settle_a_snapshot_but_never_an_interruption() {
        struct Snapshot(Read, bool);
        impl Adapter for Snapshot {
            fn source(&self) -> Source {
                Source::Repo
            }
            fn repo_request(
                &self,
                since: Option<Timestamp>,
                through: Timestamp,
            ) -> Option<RepoGap> {
                self.0.repo_request(since, through)
            }
            fn read(&self, _: Option<Timestamp>) -> Result<Facts, Unreadable> {
                use crate::factory::ingest::ReadGap;
                Ok(Facts {
                    gap: Some(if self.1 {
                        ReadGap::Interrupted("deadline".into())
                    } else {
                        ReadGap::Snapshot("history".into())
                    }),
                    ..Facts::default()
                })
            }
        }
        for (interrupted, bound) in [(false, 2), (true, 2), (false, 7)] {
            let (mut store, mut read, proof) = fixture();
            read.0.through = time(bound);
            let program = proof.program.clone();
            let mut log = FactoryLog::new(&mut store, &program);
            log.repo_recovery = Some(proof);
            let report = ingest(
                &mut log,
                &program,
                &[&Snapshot(read, interrupted)],
                None,
                time(8),
            )
            .unwrap();
            let events = log.read().unwrap();
            let blocked = interrupted || bound > 3;
            assert_eq!(report.unread.contains(&Source::Repo), blocked);
            if interrupted {
                assert_eq!(events.len(), 2);
            } else if bound > 3 {
                let Payload::LogSourceGap(gap) = &events[2].payload else {
                    panic!("newer interval missing")
                };
                assert_eq!(gap.repo.as_ref().unwrap().through, time(7));
            } else {
                assert!(matches!(events[2].payload, Payload::LogSourceResumed(_)));
            }
        }
    }

    #[trace("FR-088-AC-31")]
    #[test]
    fn unrelated_program_position_needs_no_repo_owner_disposition() {
        let (mut store, read, mut proof) = fixture();
        let program = proof.program.clone();
        let extra = source_changes(&[], &program, time(3), &[Source::Build], &[], None).unwrap();
        FactoryLog::new(&mut store, &program)
            .append(extra, time(3))
            .unwrap();
        proof.prefix = store.event_lines("p").unwrap();
        let mut log = FactoryLog::new(&mut store, &program);
        log.repo_recovery = Some(proof);
        let report = ingest(&mut log, &program, &[&read], None, time(4)).unwrap();
        assert_eq!(report.appended, 1);
        assert!(report.unread.is_empty());
    }

    #[trace("FR-088-AC-31")]
    #[test]
    fn exact_open_request_deduplicates_but_new_interval_is_retained() {
        let (mut store, read, proof) = fixture();
        let program = proof.program.clone();
        let mut log = FactoryLog::new(&mut store, &program);
        let held = log.read().unwrap();
        let derive = |events: &[Event], request: &RepoGap| {
            source_changes(
                events,
                &program,
                request.through,
                &[Source::Repo],
                &[],
                Some(request),
            )
            .unwrap()
        };
        assert!(derive(&held, &read.0).is_empty());
        let later = RepoGap {
            through: time(3),
            ..read.0.clone()
        };
        assert_eq!(derive(&held, &later).len(), 1);
        log.repo_recovery = Some(proof);
        assert!(log.settle_repo(&read.0, time(4)).unwrap());
        assert_eq!(derive(&log.read().unwrap(), &read.0).len(), 1);
    }

    #[trace("FR-088-AC-31")]
    #[test]
    fn repo_repair_holds_on_missing_or_mismatched_original_evidence() {
        let cases: &[fn(&mut QualifiedRecovery)] = &[
            |p| p.dispositions.get_mut(&0).unwrap().checkpoint.clear(),
            |p| p.dispositions.clear(),
            |p| p.admitted.push(1),
            |p| {
                p.admitted.pop();
                p.dispositions.remove(&1);
            },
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
            assert_eq!(log.read().unwrap().len(), 2);
        }
    }

    #[trace("FR-088-AC-31")]
    #[test]
    fn recovery_checks_current_authority_and_manifest_inside_commit() {
        let changes: &[fn(&mut RepoFence)] = &[
            |f| f.streams.values_mut().next().unwrap().generation += 1,
            |f| f.streams.values_mut().next().unwrap().issuer.push('x'),
            |f| f.streams.values_mut().next().unwrap().namespace.push('x'),
            |f| f.cut.push('x'),
            |f| f.batch.push('x'),
            |f| f.checkpoints[1].push('x'),
            |f| f.admissions[1].0 += 1,
        ];
        for change in changes {
            let (mut store, read, proof) = fixture();
            let program = proof.program.clone();
            change(store.repo_fence.as_mut().unwrap());
            let mut log = FactoryLog::new(&mut store, &program);
            log.repo_recovery = Some(proof);
            assert!(!log.settle_repo(&read.0, time(8)).unwrap());
            assert_eq!(log.read().unwrap().len(), 2);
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
                    .all(|e| !matches!(e.payload, Payload::LogSourceResumed(_)))
            );
        }
    }
}
