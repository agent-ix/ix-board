// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! GitHub projection of already qualified controller and journal receipts.
//! These inputs have no wire decoder. Only the owning authority can supply them.

use super::*;
use crate::factory::event::{RepoBaseline, RepoGap, SourceResumed};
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

/// Read-only projection of an original M54-T09 E237 and its independent
/// journal admission and disposition. No production issuer or reader is
/// enrolled. A scoped E239 must never populate this input.
struct OriginalCommit {
    program: ProgramId,
    revision: u64,
    streams: BTreeMap<Repository, Stream>,
    boundary: RepoBaseline,
    canonical: StoredValue,
    admitted: StoredValue,
    checkpoint: StoredValue,
    // Exact original marker and disposition bytes that the owner bound.
    originals: BTreeMap<EventId, String>,
}

impl OriginalCommit {
    fn matches(&self, proof: &QualifiedRecovery, boundary: &RepoBaseline) -> bool {
        self.program == proof.program
            && self.revision == proof.revision
            && self.streams == proof.current
            && &self.boundary == boundary
            && self.canonical.identity == boundary.seal
            && self.canonical.bytes == self.admitted.bytes
            && [&self.canonical, &self.admitted, &self.checkpoint]
                .iter()
                .all(|v| {
                    !v.identity.trim().is_empty()
                        && !v.bytes.is_empty()
                        && proof.owner_values.contains(v)
                })
            && [&self.canonical, &self.admitted, &self.checkpoint]
                .iter()
                .map(|v| &v.identity)
                .collect::<BTreeSet<_>>()
                .len()
                == 3
    }
}

/// Only qualified M54 and M55 producer output may populate this join. Never
/// construct it from a successful GitHub request, a role name or a log marker.
pub(super) struct QualifiedRecovery {
    publication: Option<PublicationFence>,
    // Only a separately enrolled prospective M54/M55 proof may populate this.
    prospective: Option<RepoBaseline>,
    committed: Option<OriginalCommit>,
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
        let mut proof = Self {
            publication: None,
            prospective: None,
            committed: None,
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
        for checkpoint in fence.checkpoints() {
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
        if let Some((original, admitted, checkpoint)) = fence.committed() {
            if &original.work != cut {
                return None;
            }
            proof.current = original.streams.clone();
            proof.prospective = Some(original.boundary.clone());
            proof.committed = Some(OriginalCommit {
                program: original.work.request.program.clone(),
                revision: original.work.request.scope_revision,
                streams: original.streams.clone(),
                boundary: original.boundary.clone(),
                canonical: original.canonical.clone(),
                admitted: admitted.clone(),
                checkpoint: checkpoint.clone(),
                originals: original.originals.clone(),
            });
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
        let history = super::super::fold::RepoHistory::read(&held);
        let mut references = BTreeSet::new();
        let mut legacy = BTreeMap::new();
        let mut actions = BTreeMap::new();
        for event in held.iter().rev() {
            match &event.payload {
                Payload::LogSourceResumed(marker) if marker.source == Source::Repo => {
                    if history.accepted.contains(&event.id) {
                        break;
                    }
                    return None;
                }
                Payload::LogRepoDisposition(action) => {
                    if event.subject != Subject::Program(program.clone())
                        || event.event_time != Some(action.at)
                        || action.instance != self.instance
                        || !self
                            .owner_values
                            .iter()
                            .any(|v| v.identity == action.grant && !v.bytes.is_empty())
                        || action.at > event.observed_time
                        || [&action.grant, &action.actor, &action.reason]
                            .iter()
                            .any(|s| s.trim().is_empty())
                        || actions.insert(action.marker.clone(), event).is_some()
                    {
                        return None;
                    }
                }
                Payload::LogSourceGap(gap) if gap.source == Source::Repo => {
                    let Some(original) = gap.repo.as_ref() else {
                        if event.subject != Subject::Program(program.clone())
                            || legacy.insert(event.id.clone(), event).is_some()
                        {
                            return None;
                        }
                        continue;
                    };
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
        if let Some(boundary) = &self.prospective {
            let commit = self.committed.as_ref()?;
            if !commit.matches(self, boundary)
                || commit.originals.len() != legacy.len() * 2
                || legacy.is_empty()
                || actions.len() != legacy.len()
                || boundary.instance != self.instance
                || boundary.cut != self.cut
                || boundary.taken > boundary.start
                || boundary.start > boundary.through
                || boundary.through > now
                || boundary.seal.trim().is_empty()
                || boundary.dispositions.len() != legacy.len()
                || !self
                    .owner_values
                    .iter()
                    .any(|v| v.identity == boundary.seal && !v.bytes.is_empty())
            {
                return None;
            }
            let mut expected = BTreeSet::new();
            for (id, marker) in legacy {
                let record = actions.get(&id)?;
                if commit.originals.get(&marker.id)? != &marker.line().ok()?
                    || commit.originals.get(&record.id)? != &record.line().ok()?
                    || marker.event_time? >= record.event_time?
                    || marker.observed_time >= record.event_time?
                    || record.observed_time >= boundary.taken
                    || !expected.insert(record.id.clone())
                {
                    return None;
                }
            }
            if expected.iter().ne(boundary.dispositions.iter()) {
                return None;
            }
        } else if !legacy.is_empty() || !actions.is_empty() {
            return None;
        }
        ((!references.is_empty() || self.prospective.is_some())
            && references.len() == self.repairs.len())
        .then(|| references.into_iter().collect())
    }
}

impl FactoryLog<'_> {
    /// Consume only a previously authorized original operator operation.
    #[implements("FR-088-AC-32")]
    pub(crate) fn record_repo_disposition(
        &mut self,
        input: &crate::program_store::RepoAction,
    ) -> Result<EventId, FactoryError> {
        let refused =
            || FactoryError::store("protected original Repo disposition is unavailable or changed");
        let action = &input.action;
        let program = self.program.as_str();
        if input.program != program
            || input.revision == 0
            || action.grant != input.grant.identity
            || input.grant.bytes.is_empty()
            || [
                &action.actor,
                &action.reason,
                &action.instance,
                &action.grant,
            ]
            .iter()
            .any(|s| s.trim().is_empty())
            || input.observed < action.at
        {
            return Err(refused());
        }
        let prefix = self
            .store
            .event_lines(program)
            .map_err(|e| store_failure(&e))?;
        let events = parse_log(program, &prefix)?;
        let mut fact = super::super::ingest::log_event(
            &self.program,
            action.at,
            Source::Repo,
            "repo_disposition",
            Payload::LogRepoDisposition(action.clone()),
        )?;
        fact.id = EventId::new(
            Source::Log,
            &format!(
                "repo:disposition:{}:{}:{}",
                action.instance.len(),
                action.instance,
                action.marker.as_str()
            ),
        )?;
        let record = candidate(&fact, input.observed)?;
        let mut original = false;
        for (event, line) in events.iter().zip(&prefix) {
            if event.id == action.marker {
                if original
                    || line != &input.original_line
                    || event.subject != Subject::Program(self.program.clone())
                    || !matches!(&event.payload,Payload::LogSourceGap(g) if g.source==Source::Repo && g.repo.is_none() && g.since<action.at)
                    || event.observed_time >= action.at
                {
                    return Err(refused());
                }
                original = true;
            }
            if event.id == fact.id {
                return if original && line == &record.line {
                    Ok(fact.id)
                } else {
                    Err(refused())
                };
            }
        }
        let history = super::super::fold::RepoHistory::read(&events);
        if !original
            || !history
                .open()
                .any(|e| e.id == action.marker && e.event_time.is_some_and(|at| at < action.at))
        {
            return Err(refused());
        }
        match self.store.append_repo_disposition(input, &prefix, &record) {
            Ok(()) | Err(StoreError::Relay(_)) => {
                let actual = self
                    .store
                    .event_lines(program)
                    .map_err(|e| store_failure(&e))?;
                if actual
                    .strip_prefix(prefix.as_slice())
                    .and_then(|rest| rest.first())
                    != Some(&record.line)
                {
                    return Err(refused());
                }
                Ok(fact.id)
            }
            Err(e) => Err(store_failure(&e)),
        }
    }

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
            WorkRotation::default(),
            None,
            &JournalReadback::<crate::factory::journal_readback::Unenrolled>::default(),
        )
    }

    fn bind_repo<W: WorkStore + 'static, J: OriginalSources>(
        &mut self,
        repo: &mut RepoEvents,
        mut binding: RepoEnrollment,
        mut rotation: WorkRotation<W>,
        owner: Option<std::rc::Rc<dyn crate::factory::ingest::repo::GitHubOwner>>,
        journal: &JournalReadback<J>,
    ) -> Result<(), FactoryError> {
        if binding.cut.request.program != self.program || binding.relay_domain.trim().is_empty() {
            return Err(FactoryError::store("invalid Repo enrollment"));
        }
        self.repo_recovery = None;
        self.repo_completion = None;
        if repo.assign(
            &mut rotation,
            binding.cut.clone(),
            &binding.operation,
            &mut binding.permits,
        ) {
            self.repo_completion = owner.and_then(|owner| repo.completion(rotation, owner));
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
                    proof.prospective.as_ref().is_some_and(|b| {
                        request.since.is_some_and(|start| start >= b.start)
                            && request.through <= b.through
                    }) || proof.repairs.iter().any(|((_, name), receipt)| {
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
            prospective: proof.prospective.clone(),
        };
        let marker = super::super::ingest::log_event(
            &self.program,
            now,
            Source::Repo,
            "source_resumed",
            Payload::LogSourceResumed(SourceResumed {
                source: Source::Repo,
                prospective: proof.prospective,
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
            prospective: None,
            committed: None,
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
            prospective: None,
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

    fn legacy_action(
        store: &mut MemoryStore,
        program: &ProgramId,
    ) -> crate::program_store::RepoAction {
        let legacy = source_changes(&[], program, time(1), &[Source::Repo], &[], None).unwrap();
        let marker = legacy[0].id.clone();
        FactoryLog::new(store, program)
            .append(legacy, time(3))
            .unwrap();
        crate::program_store::RepoAction {
            program: program.as_str().into(),
            revision: 1,
            observed: time(5),
            original_line: store.event_lines("p").unwrap().last().unwrap().clone(),
            action: crate::factory::event::RepoDisposition {
                marker,
                instance: "incarnation".into(),
                actor: "operator".into(),
                grant: "grant-1".into(),
                at: time(4),
                reason: "missing original scope".into(),
            },
            grant: StoredValue {
                identity: "grant-1".into(),
                bytes: vec![3],
            },
        }
    }

    #[test]
    #[trace("FR-088-AC-32")]
    fn disposition_is_protected_exact_and_inert_even_after_lost_reply() {
        let (mut store, _, proof) = fixture();
        let p = &proof.program;
        let input = legacy_action(&mut store, p);
        let raw = crate::factory::ingest::log_event(
            p,
            time(4),
            Source::Repo,
            "repo_disposition",
            Payload::LogRepoDisposition(input.action.clone()),
        )
        .unwrap();
        let mut log = FactoryLog::new(&mut store, p);
        assert_eq!(
            log.append_lines(&[&raw.line().unwrap()], time(5))
                .unwrap()
                .refused
                .len(),
            1
        );
        assert!(log.record_repo_disposition(&input).is_err());
        let mut stale = input.clone();
        stale.grant.bytes.push(0);
        store.repo_action = Some(stale);
        assert!(
            FactoryLog::new(&mut store, p)
                .record_repo_disposition(&input)
                .is_err()
        );
        store.repo_action = Some(input.clone());
        store.lose_next_append_reply();
        let mut log = FactoryLog::new(&mut store, p);
        let id = log.record_repo_disposition(&input).unwrap();
        assert_eq!(id, log.record_repo_disposition(&input).unwrap());
        let mut conflict = input.clone();
        conflict.action.reason.push('!');
        assert!(log.record_repo_disposition(&conflict).is_err());
        let events = log.read().unwrap();
        assert_eq!(events.len(), 4);
        assert_eq!(events[2].line().unwrap(), input.original_line);
        assert!(crate::factory::ingest::gap_open(&events, Source::Repo));
    }

    fn projected_commit(proof: &mut QualifiedRecovery) {
        let boundary = proof.prospective.clone().unwrap();
        let canonical = proof
            .owner_values
            .iter()
            .find(|v| v.identity == boundary.seal)
            .unwrap()
            .clone();
        let admitted = StoredValue {
            identity: "journal-admission".into(),
            bytes: canonical.bytes.clone(),
        };
        let checkpoint = StoredValue {
            identity: "journal-checkpoint".into(),
            bytes: vec![6],
        };
        let originals = parse_log("p", &proof.prefix)
            .unwrap()
            .into_iter()
            .filter(|event| {
                matches!(&event.payload,Payload::LogSourceGap(g) if g.repo.is_none())
                    || matches!(event.payload, Payload::LogRepoDisposition(_))
            })
            .map(|event| (event.id.clone(), event.line().unwrap()))
            .collect();
        proof
            .owner_values
            .extend([admitted.clone(), checkpoint.clone()]);
        proof.committed = Some(OriginalCommit {
            program: proof.program.clone(),
            revision: proof.revision,
            streams: proof.current.clone(),
            boundary,
            canonical,
            admitted,
            checkpoint,
            originals,
        });
    }

    #[test]
    #[trace("FR-088-AC-32")]
    fn prospective_cut_postdates_exact_action_and_keeps_scoped_debt() {
        let (mut store, read, mut proof) = fixture();
        let p = proof.program.clone();
        let input = legacy_action(&mut store, &p);
        store.repo_action = Some(input.clone());
        let id = FactoryLog::new(&mut store, &p)
            .record_repo_disposition(&input)
            .unwrap();
        proof.prefix = store.event_lines("p").unwrap();
        assert!(proof.receipts(&p, &read.0, time(9)).is_none());
        let seal = StoredValue {
            identity: "seal".into(),
            bytes: vec![4],
        };
        proof.owner_values.push(input.grant.clone());
        proof.owner_values.push(seal);
        let boundary = RepoBaseline {
            instance: proof.instance.clone(),
            cut: "fresh-cut".into(),
            taken: time(6),
            start: time(6),
            through: time(7),
            seal: "seal".into(),
            dispositions: vec![id],
        };
        proof.cut = boundary.cut.clone();
        proof.prospective = Some(boundary.clone());
        assert!(proof.receipts(&p, &read.0, time(9)).is_none());
        projected_commit(&mut proof);
        assert!(proof.receipts(&p, &read.0, time(9)).is_some());
        let held = proof.repairs.pop_first().unwrap();
        assert!(proof.receipts(&p, &read.0, time(9)).is_none());
        proof.repairs.insert(held.0, held.1);
        for change in [0, 1, 2, 3] {
            let mut invalid = boundary.clone();
            match change {
                0 => invalid.taken = time(4),
                1 => invalid.taken = time(5),
                2 => invalid.dispositions[0] = input.action.marker.clone(),
                _ => invalid.instance.push('x'),
            }
            proof.prospective = Some(invalid);
            assert!(proof.receipts(&p, &read.0, time(9)).is_none());
        }
        proof.prospective = Some(boundary.clone());
        let fence = store.repo_fence.as_mut().unwrap();
        fence.cut = boundary.cut.clone();
        fence.prospective = Some(boundary.clone());
        fence.owner_values.clone_from(&proof.owner_values);
        let mut log = FactoryLog::new(&mut store, &p);
        log.repo_recovery = Some(proof);
        assert!(log.settle_repo(&read.0, time(9)).unwrap());
        let events = log.read().unwrap();
        assert_eq!(events.len(), 5);
        assert_eq!(events[2].line().unwrap(), input.original_line);
        let Payload::LogSourceResumed(marker) = &events[4].payload else {
            panic!("missing aggregate")
        };
        assert_eq!(marker.prospective.as_ref(), Some(&boundary));
        assert_eq!(marker.receipts.len(), 2);
        assert_eq!(
            log.append_lines(&[&events[4].fact.line().unwrap()], time(10))
                .unwrap()
                .refused
                .len(),
            1
        );
        assert!(!crate::factory::ingest::gap_open(&events, Source::Repo));
        assert!(crate::factory::ingest::gap_open(&events[..4], Source::Repo));
    }

    #[test]
    #[trace("FR-088-AC-32")]
    fn original_controller_cut_requires_independent_admission_and_matching_scope() {
        use crate::factory::{
            journal_readback::tests::controller_journal,
            source_cursor::{CommittedCut, RepoRequest},
        };
        let (_, _, proof) = fixture();
        let program = proof.program.clone();
        let mut store = MemoryStore::default();
        store
            .put("p", None, &serde_json::json!({}), "fixture")
            .unwrap();
        let legacy = legacy_action(&mut store, &program);
        store.repo_action = Some(legacy.clone());
        let disposition = FactoryLog::new(&mut store, &program)
            .record_repo_disposition(&legacy)
            .unwrap();
        let observation = NewEvent::exact(
            "o/a#8:pull_closed",
            time(7),
            Subject::PullRequest(crate::factory::model::PullRequestRef {
                repository: Repository::new("o/a").unwrap(),
                number: 8,
            }),
            Payload::RepoPullClosed(crate::factory::event::Empty {}),
        )
        .unwrap();
        FactoryLog::new(&mut store, &program)
            .append(vec![observation], time(7))
            .unwrap();
        let prefix = store.event_lines("p").unwrap();
        let events = parse_log("p", &prefix).unwrap();
        let work = WorkCut {
            request: RepoRequest {
                program: program.clone(),
                scope_revision: 1,
                repositories: proof.current.keys().cloned().collect(),
                since: Some(time(6)),
                through: time(7),
            },
            program_instance: proof.instance.clone(),
            stream: "repo".into(),
            generation: 1,
            account: "tenant-a".into(),
            credential_namespace: "github.com/account".into(),
            model_revision: "model".into(),
            original_cut: "cut-2".into(),
        };
        let committed = CommittedCut {
            work: work.clone(),
            boundary: RepoBaseline {
                instance: proof.instance,
                cut: "cut-2".into(),
                taken: time(6),
                start: time(6),
                through: time(7),
                seal: "E237-seal".into(),
                dispositions: vec![disposition],
            },
            streams: proof.current,
            originals: events[..2]
                .iter()
                .map(|e| (e.id.clone(), e.line().unwrap()))
                .collect(),
            grants: vec![legacy.grant],
            canonical: StoredValue {
                identity: "E237-seal".into(),
                bytes: vec![5],
            },
        };
        let load = |cut: &WorkCut, bytes| {
            let journal = controller_journal(
                committed.clone(),
                2,
                events[2].id.clone(),
                prefix[2].as_bytes().to_vec(),
                StoredValue {
                    identity: "independent-admission".into(),
                    bytes,
                },
            );
            QualifiedRecovery::load(&journal, cut, "relay", prefix.clone())
        };
        assert!(load(&work, vec![6]).is_none());
        let mut other = work.clone();
        other.account.push('x');
        assert!(load(&other, vec![5]).is_none());
        let projection = load(&work, vec![5]).unwrap();
        assert!(projection.repairs.is_empty());
        let request = RepoGap {
            revision: 1,
            repositories: work.request.repositories.clone(),
            since: work.request.since,
            through: work.request.through,
        };
        assert_eq!(
            projection.receipts(&program, &request, time(8)),
            Some(vec![])
        );
        assert!(
            projection
                .committed
                .as_ref()
                .unwrap()
                .matches(&projection, &committed.boundary)
        );
        assert!(projection.publication.unwrap().receipts().is_empty());
    }

    #[test]
    #[trace("FR-088-AC-32")]
    fn legacy_only_requires_independent_new_cut_never_a_fabricated_e239() {
        let (template, _, mut proof) = fixture();
        let p = proof.program.clone();
        let mut store = MemoryStore::default();
        store
            .put("p", None, &serde_json::json!({}), "fixture")
            .unwrap();
        let input = legacy_action(&mut store, &p);
        store.repo_action = Some(input.clone());
        let id = FactoryLog::new(&mut store, &p)
            .record_repo_disposition(&input)
            .unwrap();
        let boundary = RepoBaseline {
            instance: proof.instance.clone(),
            cut: "cut-2".into(),
            taken: time(6),
            start: time(6),
            through: time(7),
            seal: "seal".into(),
            dispositions: vec![id],
        };
        let request = RepoGap {
            revision: 1,
            repositories: proof.current.keys().cloned().collect(),
            since: Some(time(6)),
            through: time(7),
        };
        proof.prefix = store.event_lines("p").unwrap();
        proof.repairs.clear();
        proof.cut = boundary.cut.clone();
        proof.prospective = Some(boundary.clone());
        proof.owner_values.push(input.grant.clone());
        proof.owner_values.push(StoredValue {
            identity: "seal".into(),
            bytes: vec![5],
        });
        assert!(proof.receipts(&p, &request, time(8)).is_none());
        projected_commit(&mut proof);
        proof.committed.as_mut().unwrap().admitted.bytes.push(0);
        assert!(proof.receipts(&p, &request, time(8)).is_none());
        proof.committed.as_mut().unwrap().admitted.bytes.pop();
        let mut fence = template.repo_fence.unwrap();
        for (position, record) in &mut proof.dispositions {
            record.line.clone_from(&proof.prefix[*position]);
            fence.admissions[*position].2.clone_from(&record.line);
        }
        fence.receipts.clear();
        fence.cut = boundary.cut.clone();
        fence.prospective = Some(boundary);
        fence.owner_values.clone_from(&proof.owner_values);
        store.repo_fence = Some(fence);
        let mut log = FactoryLog::new(&mut store, &p);
        log.repo_recovery = Some(proof);
        assert!(log.covers_snapshot(&request, time(8)));
        assert!(log.settle_repo(&request, time(8)).unwrap());
        let events = log.read().unwrap();
        assert_eq!(events.len(), 3);
        assert!(
            matches!(&events[2].payload,Payload::LogSourceResumed(r) if r.receipts.is_empty() && r.prospective.is_some())
        );
    }

    #[test]
    #[trace("FR-088-AC-32")]
    fn eligibility_uses_replay_order_but_idempotence_uses_physical_bytes() {
        for earlier in [true, false] {
            let (mut store, _, proof) = fixture();
            let p = &proof.program;
            let mut resume = crate::factory::ingest::log_event(
                p,
                time(if earlier { 0 } else { 2 }),
                Source::Repo,
                "source_resumed",
                Payload::LogSourceResumed(SourceResumed {
                    source: Source::Repo,
                    receipts: vec![],
                    prospective: None,
                }),
            )
            .unwrap();
            resume.id = EventId::new(Source::Log, "historical").unwrap();
            let marker = candidate(&resume, time(2)).unwrap();
            if !earlier {
                store
                    .append_events("p", std::slice::from_ref(&marker), None)
                    .unwrap();
            }
            let input = legacy_action(&mut store, p);
            if earlier {
                store.append_events("p", &[marker], None).unwrap();
            }
            store.repo_action = Some(input.clone());
            let mut log = FactoryLog::new(&mut store, p);
            let response = log.record_repo_disposition(&input);
            assert_eq!(response.is_ok(), earlier);
            if earlier {
                assert_eq!(
                    log.record_repo_disposition(&input).unwrap(),
                    response.unwrap()
                );
            }
        }
    }

    #[test]
    #[trace("FR-088-AC-29", "FR-088-AC-30")]
    fn sealed_rotation_resumes_pinned_work_after_lost_reply_without_redispatch() {
        use crate::factory::ingest::repo::{
            DetailKey, GitHubOwner, Partition, Readback, VerifiedResult,
        };
        use crate::factory::source_cursor::{
            Claim, RepoRequest, WorkItem, WorkProgress, rotation_fixture::Fixture,
        };
        use crate::program_store::SharedMemoryStore;
        use std::{cell::RefCell, rc::Rc};
        struct Owner {
            plan: Fixture,
            store: SharedMemoryStore,
        }
        impl GitHubOwner for Owner {
            fn resolve(&self, claim: &Claim) -> Option<Partition> {
                let pin = |n| DetailKey {
                    repository_id: "R".into(),
                    pull_id: format!("P{n}"),
                    head: "head".into(),
                    base: "base".into(),
                };
                let (pulls, completed) = match claim.continuation.as_deref() {
                    None if claim.details.is_empty() => {
                        (BTreeMap::from([(7, pin(7))]), BTreeMap::new())
                    }
                    Some("next") if claim.details == BTreeSet::from(["done".into()]) => (
                        BTreeMap::from([(7, pin(7)), (237, pin(237))]),
                        BTreeMap::from([("done".into(), pin(7))]),
                    ),
                    _ => return None,
                };
                Some(Partition {
                    claim: claim.clone(),
                    pulls,
                    completed,
                })
            }
            fn verified_result(
                &self,
                work: &Partition,
                receipt: &Readback<'_>,
            ) -> Option<VerifiedResult> {
                let claim = &work.claim;
                let lines = self.store.clone().event_lines("p").unwrap();
                let (reference, range) = match claim.operation.as_str() {
                    "first" => ("original-result-a", 0..2),
                    "second" => ("original-result-b", 2..3),
                    _ => return None,
                };
                let positions: BTreeMap<_, _> = range.map(|n| (n, lines[n].clone())).collect();
                assert_eq!(
                    receipt.positions,
                    positions.iter().map(|(n, s)| (*n, s.as_str())).collect()
                );
                self.plan.admit(
                    reference.into(),
                    WorkProgress {
                        claim: claim.clone(),
                        details: BTreeSet::from(["done".into()]),
                        continuation: Some("next".into()),
                        seal: None,
                    },
                );
                Some(VerifiedResult {
                    claim: claim.clone(),
                    positions,
                    reference: reference.into(),
                })
            }
        }
        let mut store = SharedMemoryStore::default();
        let repo = Repository::new("o/r").unwrap();
        let program = ProgramId::new("p").unwrap();
        let cut = WorkCut {
            request: RepoRequest {
                program: program.clone(),
                scope_revision: 1,
                repositories: vec![repo.clone()],
                since: None,
                through: Timestamp::parse("2026-02-01T00:00:00Z").unwrap(),
            },
            program_instance: "instance".into(),
            stream: "stream".into(),
            generation: 1,
            account: "account".into(),
            credential_namespace: "namespace".into(),
            model_revision: "model".into(),
            original_cut: "cut".into(),
        };
        let plan = Fixture::new(
            cut.clone(),
            WorkItem {
                repository: repo.clone(),
                immutable_repository: "R".into(),
                facet: Facet::Membership,
                partition: "owner".into(),
                pull: None,
            },
        );
        let calls = Rc::new(RefCell::new(Vec::new()));
        store.lose_next_append_reply();
        for (operation, count) in [("first", 1), ("first", 1), ("second", 2), ("second", 2)] {
            let seen = calls.clone();
            let mut adapter=RepoEvents::new(vec![repo.clone()],vec![]).at_revision(1).with_fixture(move |args,_|{
                let endpoint=args.last().unwrap();
                seen.borrow_mut().push(endpoint.clone());
                let n=match endpoint.as_str() {"repos/o/r/pulls/7"=>7,"repos/o/r/pulls/237"=>237,_=>panic!("unexpected request {endpoint}")};
                Ok(serde_json::json!({
                    "repository_id":"R","pull_id":format!("P{n}"),"number":n,"base_sha":"base",
                    "state":"closed","draft":false,"title":"work","head":{"sha":"head","ref":"branch","repo":null},
                    "created_at":"2025-12-01T00:00:00Z","updated_at":"2026-01-01T00:00:00Z","closed_at":"2026-01-01T00:00:00Z"
                }).to_string().into_bytes())
            });
            let owner = Rc::new(Owner {
                store: store.clone(),
                plan: plan.clone(),
            });
            let mut log = FactoryLog::new(&mut store, &program);
            let journal: JournalReadback = JournalReadback::default();
            log.bind_repo(
                &mut adapter,
                RepoEnrollment {
                    cut: cut.clone(),
                    operation: operation.into(),
                    permits: 1,
                    relay_domain: "fixture".into(),
                },
                plan.restart(),
                Some(owner),
                &journal,
            )
            .unwrap();
            let report =
                ingest(&mut log, &program, &[&adapter], None, cut.request.through).unwrap();
            assert_eq!(report.unread, [Source::Repo]);
            assert_eq!(calls.borrow().len(), count);
        }
        assert_eq!(
            calls.borrow().as_slice(),
            ["repos/o/r/pulls/7", "repos/o/r/pulls/237"]
        );
        let next = plan.restart().original(&cut, 3).unwrap();
        assert_eq!(next.continuation.as_deref(), Some("next"));
        assert!(next.details.contains("done"));
        assert_eq!(store.event_lines("p").unwrap().len(), 3);
    }
}
