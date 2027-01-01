// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! GitHub projection of already qualified controller and journal receipts.
//! These inputs have no wire decoder. Only the owning authority can supply them.

use super::*;
use crate::factory::event::{RepoGap, SourceResumed};
use crate::factory::model::{Repository, Source, Subject};

use crate::program_store::{RepoFence, RepoStream as Stream};

use crate::factory::ingest::repo::RepoEvents;
use crate::factory::journal_readback::{
    JournalReadback, OriginalSources, PrefixRequest, PublicationFence, StoredValue, StreamCut,
};
use crate::factory::source_cursor::{Facet, ResumeReceipt, WorkCut, WorkRotation, WorkStore};
use crate::program_store::RepoEnrollment;

struct ScopedReceipt {
    stream: Stream,
    request: RepoGap,
    watermark: Timestamp,
    evidence: BTreeMap<Facet, String>,
    receipt: String,
}

impl ScopedReceipt {
    fn from_owner(receipt: &ResumeReceipt, cut: &WorkCut) -> Option<Self> {
        let repair = receipt.repair();
        let issuer = receipt.issuer();
        if repair.program_instance != cut.program_instance
            || repair.request.program != cut.request.program
            || issuer.account() != cut.account
            || issuer.credential_namespace() != cut.credential_namespace
            || repair.model_revision != cut.model_revision
            || !cut.request.repositories.contains(&repair.repository)
        {
            return None;
        }
        Some(Self {
            stream: Stream {
                issuer: issuer.principal().into(),
                namespace: issuer.credential_namespace().into(),
                account: issuer.account().into(),
                repository_id: issuer.repository_id().into(),
                generation: repair.generation,
            },
            request: RepoGap {
                revision: repair.request.scope_revision,
                repositories: repair.request.repositories.clone(),
                since: repair.request.since,
                through: repair.request.through,
            },
            watermark: receipt.watermark(),
            evidence: receipt.facets().clone(),
            receipt: receipt.event_ref().into(),
        })
    }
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
    publication: Option<PublicationFence>,
    relay_domain: String,
    instance: String,
    owner_values: Vec<StoredValue>,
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
    fn load<S: OriginalSources>(
        journal: &JournalReadback<S>,
        cut: &WorkCut,
        domain: &str,
        prefix: Vec<String>,
    ) -> Option<Self> {
        let stream = StreamCut {
            program: cut.request.program.clone(),
            program_instance: cut.program_instance.clone(),
            scope_revision: cut.request.scope_revision,
            stream: cut.stream.clone(),
            generation: cut.generation,
        };
        let request = PrefixRequest {
            stream: &stream,
            original_cut: &cut.original_cut,
            batch_hint: None,
        };
        let fence = journal.publication_fence(&request, domain).ok()?;
        let tail = fence.admitted_tail();
        // The sealed API exposes projected positions separately. Require the
        // same authoritative tail and immutable owner bytes on both sides.
        let durable = journal.durable_prefix(&request).ok()?;
        let after = journal.publication_fence(&request, domain).ok()?;
        if after.admitted_tail() != tail || after.owner_values().ne(fence.owner_values()) {
            return None;
        }
        let mut proof = Self {
            publication: None,
            program: stream.program.clone(),
            relay_domain: fence.relay_domain().into(),
            instance: stream.program_instance.clone(),
            owner_values: fence.owner_values().cloned().collect(),
            batch: tail.end.batch.clone()?,
            cut: tail.original_cut.clone(),
            revision: stream.scope_revision,
            current: BTreeMap::new(),
            repairs: BTreeMap::new(),
            prefix,
            admitted: Vec::new(),
            dispositions: BTreeMap::new(),
        };
        let identities: BTreeSet<_> = fence
            .owner_values()
            .map(|value| value.identity.as_str())
            .collect();
        let mut sequence = tail.prior.sequence;
        for checkpoint in durable.checkpoints() {
            let fact = checkpoint.disposition().original();
            let position = usize::try_from(fact.position).ok()?;
            sequence = sequence.checked_add(1)?;
            if fact.stream != stream
                || fact.sequence != sequence
                || proof.prefix.get(position)?.as_bytes() != fact.line
                || !identities.contains(checkpoint.reference())
            {
                return None;
            }
            proof.admitted.push(position);
            proof.dispositions.insert(
                position,
                Disposition {
                    sequence,
                    line: proof.prefix[position].clone(),
                    checkpoint: checkpoint.reference().into(),
                },
            );
        }
        if sequence != tail.end.sequence
            || *proof.admitted.last()? != usize::try_from(tail.end.position?).ok()?
        {
            return None;
        }
        for scoped in fence.receipts() {
            let key = scoped.receipt.repair();
            let receipt = ScopedReceipt::from_owner(&scoped.receipt, cut)?;
            if proof
                .current
                .insert(key.repository.clone(), receipt.stream.clone())
                .is_some_and(|old| old != receipt.stream)
                || proof
                    .repairs
                    .insert((key.gap.clone(), key.repository.clone()), receipt)
                    .is_some()
            {
                return None;
            }
        }
        proof.publication = Some(fence);
        Some(proof)
    }

    #[implements("FR-088-AC-31")]
    fn receipts(
        &self,
        program: &ProgramId,
        request: &RepoGap,
        now: Timestamp,
    ) -> Option<Vec<String>> {
        if self.relay_domain.trim().is_empty()
            || self.instance.trim().is_empty()
            || self.owner_values.is_empty()
            || &self.program != program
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
    #[implements("FR-088-AC-29", "FR-088-AC-31")]
    pub(in crate::factory) fn prepare_repo(
        &mut self,
        repo: &mut RepoEvents,
    ) -> Result<(), FactoryError> {
        let Some(binding) = self.store.repo_enrollment(self.program.as_str()) else {
            return Ok(());
        };
        self.bind_repo(
            repo,
            binding,
            &mut WorkRotation::default(),
            &JournalReadback::<crate::factory::journal_readback::Unenrolled>::default(),
        )
    }

    fn bind_repo<W: WorkStore, J: OriginalSources>(
        &mut self,
        repo: &mut RepoEvents,
        mut binding: RepoEnrollment,
        rotation: &mut WorkRotation<W>,
        journal: &JournalReadback<J>,
    ) -> Result<(), FactoryError> {
        if binding.cut.request.program != self.program || binding.relay_domain.trim().is_empty() {
            return Err(FactoryError::store("invalid Repo enrollment"));
        }
        self.repo_recovery = None;
        if repo.assign(
            rotation,
            binding.cut.clone(),
            &binding.operation,
            &mut binding.permits,
        ) {
            let prefix = self
                .store
                .event_lines(self.program.as_str())
                .map_err(|e| store_failure(&e))?;
            self.repo_recovery =
                QualifiedRecovery::load(journal, &binding.cut, &binding.relay_domain, prefix);
        }
        Ok(())
    }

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
            instance: proof.instance,
            relay_domain: proof.relay_domain,
            owner_values: proof.owner_values,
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
        let publication = crate::program_store::RepoPublication {
            expected: &fence,
            owner: proof.publication.as_ref(),
        };
        match self
            .store
            .append_repo_recovery(program, &publication, &prefix, &candidate)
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

    #[trace("FR-088-AC-31")]
    #[test]
    fn original_e239_is_scoped_and_never_substitutes_for_a_journal_fence() {
        use crate::factory::source_cursor::{RepairKey, RepoRequest, tests::fixture_receipt};
        let repository = Repository::new("owner/repo").unwrap();
        let mut cut = WorkCut {
            request: RepoRequest {
                program: ProgramId::new("program").unwrap(),
                scope_revision: 7,
                repositories: vec![repository.clone()],
                since: Some(time(100)),
                through: time(200),
            },
            program_instance: "program-incarnation".into(),
            stream: "original-stream".into(),
            generation: 3,
            account: "installation".into(),
            credential_namespace: "provider-domain".into(),
            model_revision: "model".into(),
            original_cut: "before-reads".into(),
        };
        let receipt = fixture_receipt(RepairKey {
            program_instance: cut.program_instance.clone(),
            request: cut.request.clone(),
            gap: EventId::new(Source::Log, "original-gap").unwrap(),
            repository,
            stream: cut.stream.clone(),
            generation: cut.generation,
            model_revision: cut.model_revision.clone(),
            cut: cut.original_cut.clone(),
        });
        let scoped = ScopedReceipt::from_owner(&receipt, &cut).unwrap();
        assert_eq!(scoped.receipt, receipt.event_ref());
        assert_eq!(scoped.evidence.len(), 5);
        assert_eq!(scoped.watermark, cut.request.through);
        let journal: JournalReadback = JournalReadback::default();
        assert!(QualifiedRecovery::load(&journal, &cut, "relay", vec![]).is_none());
        cut.account.push('x');
        assert!(ScopedReceipt::from_owner(&receipt, &cut).is_none());
        cut.account.pop();
        cut.program_instance.push('x');
        assert!(ScopedReceipt::from_owner(&receipt, &cut).is_none());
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
            publication: None,
            instance: "incarnation".into(),
            relay_domain: "relay".into(),
            owner_values: vec![StoredValue {
                identity: "authority".into(),
                bytes: vec![1, 2],
            }],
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
            instance: proof.instance.clone(),
            relay_domain: proof.relay_domain.clone(),
            owner_values: proof.owner_values.clone(),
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
    fn unscoped_legacy_gap_blocks_otherwise_complete_recovery() {
        let (mut store, read, mut proof) = fixture();
        let program = proof.program.clone();
        let legacy = source_changes(&[], &program, time(1), &[Source::Repo], &[], None).unwrap();
        FactoryLog::new(&mut store, &program)
            .append(legacy, time(3))
            .unwrap();
        let original = store.event_lines("p").unwrap();
        proof.prefix.clone_from(&original);
        let mut log = FactoryLog::new(&mut store, &program);
        log.repo_recovery = Some(proof);
        assert!(!log.covers_snapshot(&read.0, time(4)));
        assert!(!log.settle_repo(&read.0, time(4)).unwrap());
        assert_eq!(store.event_lines("p").unwrap(), original);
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
            |f| f.instance.push('x'),
            |f| f.relay_domain.push('x'),
            |f| f.owner_values[0].identity.push('x'),
            |f| f.owner_values[0].bytes[0] += 1,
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
