// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;

use super::*;
use crate::factory::model::Source;

#[derive(Default)]
pub(in crate::factory) struct Sources {
    committed: Option<CommittedCut>,
    handler: Option<StreamCut>,
    admissions: BTreeMap<u64, FactKey>,
    owners: BTreeMap<String, OwnerRecord>,
    protected: BTreeMap<String, ProtectedRecord>,
    conflicts: BTreeMap<String, ConflictRecord>,
    checkpoints: BTreeMap<u64, CheckpointRecord>,
    prior: Option<AdmissionCursor>,
    manifests: BTreeMap<String, StageAManifest>,
    publication: Option<PublicationRecord>,
    tail: Option<AdmissionTail>,
}

impl owner::Sealed for Sources {}

impl OriginalSources for Sources {
    fn committed(&self, _: &AdmissionTail) -> Result<CommittedCut, Hold> {
        self.committed.clone().ok_or(Hold::OwnerUnavailable)
    }
    fn authorize_reader(&self, stream: &StreamCut) -> Result<(), Hold> {
        if self.handler.as_ref() == Some(stream) {
            Ok(())
        } else {
            Err(Hold::HandlerUnavailable)
        }
    }

    fn admitted(&self, _: &StreamCut, position: u64) -> Result<FactKey, Hold> {
        self.admissions
            .get(&position)
            .cloned()
            .ok_or(Hold::AdmissionUnavailable)
    }

    fn owner(&self, original: &FactKey) -> Result<OwnerRecord, Hold> {
        self.owners
            .get(&original.owner_operation)
            .cloned()
            .ok_or(Hold::OwnerUnavailable)
    }

    fn m31(&self, _: &FactKey, key: &ProtectedKey) -> Result<ProtectedRecord, Hold> {
        self.protected
            .get(&key.commit)
            .cloned()
            .ok_or(Hold::ProtectedUnavailable)
    }

    fn m32(&self, _: &FactKey, observation: &str) -> Result<ConflictRecord, Hold> {
        self.conflicts
            .get(observation)
            .cloned()
            .ok_or(Hold::DivergenceUnavailable)
    }

    fn checkpoint(&self, original: &FactKey) -> Result<CheckpointRecord, Hold> {
        self.checkpoints
            .get(&original.position)
            .cloned()
            .ok_or(Hold::CheckpointUnavailable)
    }

    fn prior_cursor(&self, _: &StreamCut) -> Result<AdmissionCursor, Hold> {
        self.prior.clone().ok_or(Hold::CheckpointUnavailable)
    }

    fn manifest(&self, _: &StreamCut, batch: &str) -> Result<StageAManifest, Hold> {
        self.manifests
            .get(batch)
            .cloned()
            .ok_or(Hold::ManifestUnavailable)
    }

    fn admitted_tail(&self, _: &StreamCut, _: &str) -> Result<AdmissionTail, Hold> {
        self.tail.clone().ok_or(Hold::ManifestUnavailable)
    }

    fn publication(&self, _: &AdmissionTail) -> Result<PublicationRecord, Hold> {
        self.publication.clone().ok_or(Hold::PublicationUnavailable)
    }
}

fn fact(sequence: u64, position: u64) -> FactKey {
    FactKey {
        stream: StreamCut {
            program: ProgramId::new("program").unwrap(),
            program_instance: "original-program-instance".into(),
            scope_revision: 2,
            stream: "source-stream".into(),
            generation: 3,
        },
        sequence,
        position,
        fact: EventId::new(Source::Repo, &format!("fact-{sequence}")).unwrap(),
        source_issuer: "original-issuer".into(),
        line: format!("original bytes {sequence}").into_bytes(),
        source_record: format!("original record {sequence}"),
        source_revision: "source revision".into(),
        model_revision: "model".into(),
        evidence_cut: "original cut".into(),
        decision_inputs: vec!["original input".into()],
        owner_operation: format!("operation-{sequence}"),
        case: None,
    }
}

fn admit(reader: &mut JournalReadback<Sources>, fact: &FactKey, outcome: OwnerResult) {
    reader.sources.handler = Some(fact.stream.clone());
    reader
        .sources
        .admissions
        .insert(fact.position, fact.clone());
    reader.sources.owners.insert(
        fact.owner_operation.clone(),
        OwnerRecord {
            original: fact.clone(),
            receipt: format!("receipt-{}", fact.sequence),
            outcome,
        },
    );
}

fn checkpoint(reader: &mut JournalReadback<Sources>, fact: &FactKey) {
    let disposition = reader.original(fact).unwrap();
    reader.sources.checkpoints.insert(
        fact.position,
        CheckpointRecord {
            owner: disposition.owner,
            protected: disposition.protected,
            divergence: disposition.divergence,
            value: StoredValue {
                identity: format!("checkpoint-{}", fact.sequence),
                bytes: format!("checkpoint exact bytes {}", fact.sequence).into_bytes(),
            },
        },
    );
}

#[test]
// Pinned transition rows: "M55-T12", "M55-T24".
fn journal_readback_known_original_unknown_is_distinct_from_lookup_and_checkpoint_misses() {
    let fact = fact(1, 10);
    let outcome = OwnerResult::Nonacceptance {
        kind: Nonacceptance::KnownUnknown,
        reason: "owner's original missing evidence".into(),
    };
    let mut reader = JournalReadback::bind(Sources {
        prior: Some(AdmissionCursor {
            batch: None,
            sequence: 0,
            position: None,
        }),
        ..Sources::default()
    });
    assert_eq!(
        JournalReadback::<Unenrolled>::default().original(&fact),
        Err(Hold::HandlerUnavailable)
    );
    admit(&mut reader, &fact, outcome);
    let owner = reader.sources.owners.remove(&fact.owner_operation).unwrap();
    assert_eq!(reader.original(&fact), Err(Hold::OwnerUnavailable));
    reader
        .sources
        .owners
        .insert(fact.owner_operation.clone(), owner);
    let disposition = reader.original(&fact).unwrap();
    assert_eq!(
        disposition.nonacceptance(),
        Some((
            Nonacceptance::KnownUnknown,
            "owner's original missing evidence"
        ))
    );
    assert!(disposition.case_move().is_none());
    assert!(disposition.divergence().is_none());
    manifest(&mut reader, std::slice::from_ref(&fact));
    let request = PrefixRequest {
        stream: &fact.stream,
        original_cut: "original recovery cut",
        batch_hint: Some("batch"),
    };
    assert_eq!(
        reader.durable_prefix(&request).unwrap_err(),
        Hold::CheckpointUnavailable
    );
    checkpoint(&mut reader, &fact);
    assert_eq!(
        reader.durable_prefix(&request).unwrap().checkpoints()[0].disposition(),
        &disposition
    );
}

#[test]
// Pinned transition rows: "M55-T13", "M55-T26".
fn journal_readback_rejects_missing_sequence_changed_bytes_and_later_cut() {
    let first = fact(2, 10);
    let second = fact(3, 14);
    let mut reader = JournalReadback::bind(Sources {
        prior: Some(AdmissionCursor {
            batch: Some("previous".into()),
            sequence: 1,
            position: Some(5),
        }),
        ..Sources::default()
    });
    manifest(&mut reader, &[first.clone(), second.clone()]);
    admit(&mut reader, &first, OwnerResult::Observed);
    checkpoint(&mut reader, &first);
    let request = PrefixRequest {
        stream: &first.stream,
        original_cut: "original recovery cut",
        batch_hint: Some("batch"),
    };
    // A relevant fact dropped from both mutable lookup sets cannot escape the independent manifest.
    assert_eq!(
        reader.durable_prefix(&request).unwrap_err(),
        Hold::AdmissionUnavailable
    );
    admit(&mut reader, &second, OwnerResult::Observed);
    assert_eq!(
        reader.durable_prefix(&request).unwrap_err(),
        Hold::CheckpointUnavailable
    );
    checkpoint(&mut reader, &second);
    // Positions 11–13 are unrelated raw program records and need no scoped checkpoint.
    assert_eq!(
        reader.durable_prefix(&request).unwrap().checkpoints().len(),
        2
    );
    reader
        .sources
        .admissions
        .get_mut(&14)
        .unwrap()
        .line
        .push(b'!');
    assert_eq!(reader.durable_prefix(&request).unwrap_err(), Hold::Mismatch);
    reader.sources.admissions.insert(14, second);
    reader.sources.admissions.get_mut(&14).unwrap().evidence_cut = "later cut".into();
    assert_eq!(reader.durable_prefix(&request).unwrap_err(), Hold::Mismatch);
}

#[test]
// Pinned transition rows: "M55-T11".
fn journal_readback_uses_m31_only_for_an_original_protected_move() {
    let mut fact = fact(1, 1);
    fact.case = Some(CaseCut {
        kind: "case-kind".into(),
        id: "case-1".into(),
        revision: 7,
        role_definition: "role".into(),
        role_revision: "role-rev".into(),
        task_definition: "task".into(),
        task_revision: "task-rev".into(),
        assignment_epoch: Some(8),
    });
    let movement = CaseMove {
        commit: "original-board-commit".into(),
        transition: "original-transition".into(),
        post_state: "done".into(),
        post_revision: 8,
        e161: "original-E161".into(),
        outbox: "original-outbox".into(),
    };
    let key = ProtectedKey {
        commit: "original-protected-commit".into(),
        e160: "original-E160".into(),
        intent: "original-intent".into(),
        reservation: "original-reservation".into(),
        claim: "original-claim".into(),
    };
    let mut reader = JournalReadback::bind(Sources::default());
    admit(
        &mut reader,
        &fact,
        OwnerResult::CaseAccepted {
            movement: movement.clone(),
            protected: None,
        },
    );
    assert_eq!(reader.original(&fact).unwrap().case_move(), Some(&movement));
    admit(
        &mut reader,
        &fact,
        OwnerResult::CaseAccepted {
            movement: movement.clone(),
            protected: Some(key.clone()),
        },
    );
    assert_eq!(reader.original(&fact), Err(Hold::ProtectedUnavailable));
    let mut proof = ProtectedRecord {
        original: fact.clone(),
        key: key.clone(),
        movement: movement.clone(),
        provider_receipts: vec!["original-provider-receipt".into()],
    };
    proof.movement.outbox = "wrong-outbox".into();
    reader
        .sources
        .protected
        .insert(key.commit.clone(), proof.clone());
    assert_eq!(reader.original(&fact), Err(Hold::Mismatch));
    proof.movement = movement;
    reader.sources.protected.insert(key.commit, proof);
    assert_eq!(
        reader.original(&fact).unwrap().provider_receipts().unwrap()[0],
        "original-provider-receipt"
    );
}

#[test]
// Pinned transition rows: "M55-T06", "M55-T18".
fn journal_readback_waits_for_original_m32_conflict_and_keeps_its_occurrence() {
    let fact = fact(1, 7);
    let observation = "original-conflict".to_owned();
    let competing_records = ["record-a".into(), "record-b".into()];
    let mut reader = JournalReadback::bind(Sources::default());
    admit(
        &mut reader,
        &fact,
        OwnerResult::Conflict {
            observation: observation.clone(),
            competing_records: competing_records.clone(),
        },
    );
    assert_eq!(reader.original(&fact), Err(Hold::DivergenceUnavailable));
    let mut result = Divergence {
        observation: "later-conflict".into(),
        competing_records,
        classification: "original-classification".into(),
        e211_outbox: Some(("original-E211".into(), "original-M32-outbox".into())),
    };
    reader.sources.conflicts.insert(
        observation.clone(),
        ConflictRecord {
            original: fact.clone(),
            result: result.clone(),
        },
    );
    assert_eq!(reader.original(&fact), Err(Hold::Mismatch));
    result.observation.clone_from(&observation);
    reader.sources.conflicts.insert(
        observation,
        ConflictRecord {
            original: fact.clone(),
            result: result.clone(),
        },
    );
    assert_eq!(reader.original(&fact).unwrap().divergence(), Some(&result));
}

fn manifest(reader: &mut JournalReadback<Sources>, facts: &[FactKey]) {
    let end = facts.last().unwrap();
    let scoped = scoped_receipt(end);
    let cursor = AdmissionCursor {
        batch: Some("batch".into()),
        sequence: end.sequence,
        position: Some(end.position),
    };
    reader.sources.tail = Some(AdmissionTail {
        stream: end.stream.clone(),
        original_cut: "original recovery cut".into(),
        prior: reader.sources.prior.clone().unwrap(),
        end: cursor.clone(),
        required_repairs: vec![RequiredRepair {
            repair: scoped.receipt.repair().clone(),
            issuer: scoped.receipt.issuer().clone(),
            event_ref: scoped.receipt.event_ref().into(),
        }],
        required_commit: None,
        current: StoredValue {
            identity: "control-instance".into(),
            bytes: b"enrollment and checkpoint revision 1".to_vec(),
        },
    });
    reader.sources.manifests.insert(
        "batch".into(),
        StageAManifest {
            stream: end.stream.clone(),
            previous: reader.sources.prior.clone().unwrap(),
            end: cursor,
            identity: "original-manifest-identity".into(),
            canonical: b"original manifest bytes".to_vec(),
            facts: facts.to_vec(),
        },
    );
}

#[test]
// Pinned transition rows: M55-T13, M55-T16 and M55-T26.
fn journal_readback_publication_requires_exact_current_owner_in_the_same_domain() {
    let fact = fact(1, 10);
    let mut reader = JournalReadback::bind(Sources {
        prior: Some(AdmissionCursor {
            batch: None,
            sequence: 0,
            position: None,
        }),
        ..Sources::default()
    });
    manifest(&mut reader, std::slice::from_ref(&fact));
    admit(&mut reader, &fact, OwnerResult::Observed);
    checkpoint(&mut reader, &fact);
    let request = PrefixRequest {
        stream: &fact.stream,
        original_cut: "original recovery cut",
        batch_hint: Some("batch"),
    };
    assert!(matches!(
        reader.publication_fence(&request, "relay-a"),
        Err(Hold::PublicationUnavailable)
    ));
    let tail = reader.sources.tail.clone().unwrap();
    let current = tail.current.clone();
    reader.sources.publication = Some(PublicationRecord {
        relay_domain: "relay-a".into(),
        tail,
        manifests: vec![StoredValue {
            identity: "original-manifest-identity".into(),
            bytes: b"original manifest bytes".to_vec(),
        }],
        checkpoints: vec![reader.sources.checkpoints[&10].value.clone()],
        receipts: vec![scoped_receipt(&fact)],
        admitted_commit: None,
    });
    assert!(matches!(
        reader.publication_fence(&request, "relay-b"),
        Err(Hold::PublicationUnavailable)
    ));
    let fence = reader.publication_fence(&request, "relay-a").unwrap();
    assert_eq!(fence.owner_values().count(), 4);
    assert_eq!(
        fence.receipts()[0].receipt.repair().program_instance,
        fact.stream.program_instance
    );
    let original = reader.sources.publication.clone().unwrap();
    reader
        .sources
        .publication
        .as_mut()
        .unwrap()
        .receipts
        .clear();
    assert!(matches!(
        reader.publication_fence(&request, "relay-a"),
        Err(Hold::PublicationUnavailable)
    ));
    reader.sources.publication = Some(original.clone());
    reader.sources.publication.as_mut().unwrap().receipts[0]
        .value
        .bytes
        .push(0);
    assert!(matches!(
        reader.publication_fence(&request, "relay-a"),
        Err(Hold::PublicationUnavailable)
    ));
    reader.sources.publication = Some(original.clone());
    let mut other_instance = fact.clone();
    other_instance.stream.program_instance = "recreated-program".into();
    reader.sources.publication.as_mut().unwrap().receipts[0] = scoped_receipt(&other_instance);
    assert!(matches!(
        reader.publication_fence(&request, "relay-a"),
        Err(Hold::PublicationUnavailable)
    ));
    reader.sources.publication = Some(original);
    assert_eq!(fence.check_current("relay-a", &current), Ok(()));
    let changed = StoredValue {
        bytes: b"enrollment and checkpoint revision 2".to_vec(),
        ..current
    };
    // No raw journal append or program revision change accompanies this owner change.
    assert_eq!(
        fence.check_current("relay-a", &changed),
        Err(Hold::PublicationUnavailable)
    );
    assert_eq!(
        reader.durable_prefix(&request).unwrap().checkpoints().len(),
        1
    );
}

#[test]
// M55-T13/T16 require the authoritative admitted tail, including later batch B.
fn journal_readback_cannot_choose_completed_batch_a_to_hide_pending_batch_b() {
    let first = fact(1, 10);
    let second = fact(2, 13);
    let raw_stream = BTreeMap::from([
        (first.position, first.line.clone()),
        (11, b"unrelated program record".to_vec()),
        (second.position, second.line.clone()),
    ]);
    let mut reader = JournalReadback::bind(Sources {
        prior: Some(AdmissionCursor {
            batch: None,
            sequence: 0,
            position: None,
        }),
        ..Sources::default()
    });
    manifest(&mut reader, std::slice::from_ref(&first));
    admit(&mut reader, &first, OwnerResult::Observed);
    checkpoint(&mut reader, &first);
    let hint_a = PrefixRequest {
        stream: &first.stream,
        original_cut: "original recovery cut",
        batch_hint: Some("batch"),
    };
    let original_tail = reader.sources.tail.clone().unwrap();
    let prefix_a = reader.durable_prefix(&hint_a).unwrap();
    reader.sources.publication = Some(PublicationRecord {
        relay_domain: "actual-relay".into(),
        tail: original_tail.clone(),
        manifests: prefix_a.manifests,
        checkpoints: vec![reader.sources.checkpoints[&10].value.clone()],
        receipts: vec![scoped_receipt(&first)],
        admitted_commit: None,
    });
    let old_fence = reader.publication_fence(&hint_a, "actual-relay").unwrap();

    let end_b = AdmissionCursor {
        batch: Some("batch-b".into()),
        sequence: 2,
        position: Some(13),
    };
    reader.sources.manifests.insert(
        "batch-b".into(),
        StageAManifest {
            stream: first.stream.clone(),
            previous: original_tail.end.clone(),
            end: end_b.clone(),
            identity: "manifest-b".into(),
            canonical: b"original manifest B bytes".to_vec(),
            facts: vec![second.clone()],
        },
    );
    admit(&mut reader, &second, OwnerResult::Observed);
    let tail = reader.sources.tail.as_mut().unwrap();
    tail.end = end_b;
    tail.current.bytes = b"new admitted tail; same raw stream".to_vec();
    assert_eq!(raw_stream[&13], reader.sources.admissions[&13].line);
    assert_eq!(
        old_fence.check_current("actual-relay", &tail.current),
        Err(Hold::PublicationUnavailable)
    );
    assert!(matches!(
        reader.publication_fence(&hint_a, "actual-relay"),
        Err(Hold::Prefix)
    ));
    let through_tail = PrefixRequest {
        batch_hint: None,
        ..hint_a
    };
    assert!(matches!(
        reader.publication_fence(&through_tail, "actual-relay"),
        Err(Hold::CheckpointUnavailable)
    ));
    checkpoint(&mut reader, &second);
    assert_eq!(
        reader
            .durable_prefix(&through_tail)
            .unwrap()
            .checkpoints()
            .len(),
        2
    );
    // A stale publication adapter still returning the batch A owner values cannot qualify.
    assert!(matches!(
        reader.publication_fence(&through_tail, "actual-relay"),
        Err(Hold::PublicationUnavailable)
    ));

    let mut repeated = second;
    repeated.fact = first.fact.clone();
    reader.sources.manifests.get_mut("batch-b").unwrap().facts = vec![repeated.clone()];
    admit(&mut reader, &repeated, OwnerResult::Observed);
    checkpoint(&mut reader, &repeated);
    assert!(matches!(
        reader.durable_prefix(&through_tail),
        Err(Hold::Mismatch)
    ));
}

fn scoped_receipt(fact: &FactKey) -> ScopedReceipt {
    use crate::factory::{
        model::{Repository, Timestamp},
        source_cursor::{RepoRequest, tests::fixture_receipt},
    };

    let repository = Repository::new("owner/repo").unwrap();
    let repair = RepairKey {
        program_instance: fact.stream.program_instance.clone(),
        request: RepoRequest {
            program: fact.stream.program.clone(),
            scope_revision: fact.stream.scope_revision,
            repositories: vec![repository.clone()],
            since: None,
            through: Timestamp::from_millis(200).unwrap(),
        },
        repository,
        gap: fact.fact.clone(),
        stream: fact.stream.stream.clone(),
        generation: fact.stream.generation,
        model_revision: fact.model_revision.clone(),
        cut: "original recovery cut".into(),
    };
    let receipt = fixture_receipt(repair);
    ScopedReceipt {
        value: StoredValue {
            identity: "protected-E239-outbox-key".into(),
            bytes: receipt.canonical_bytes().to_vec(),
        },
        receipt,
    }
}

/// Separate controller, admission and Stage B records for a prospective cut.
pub(in crate::factory) fn controller_journal(
    commit: CommittedCut,
    position: u64,
    event: EventId,
    line: Vec<u8>,
    admitted: StoredValue,
) -> JournalReadback<Sources> {
    let work = &commit.work;
    let mut original = fact(1, position);
    original.stream = StreamCut {
        program: work.request.program.clone(),
        program_instance: work.program_instance.clone(),
        scope_revision: work.request.scope_revision,
        stream: work.stream.clone(),
        generation: work.generation,
    };
    original.fact = event;
    original.line = line;
    original.source_record.clone_from(&commit.boundary.seal);
    original.evidence_cut.clone_from(&work.original_cut);
    original.model_revision.clone_from(&work.model_revision);
    let mut reader = JournalReadback::bind(Sources {
        prior: Some(AdmissionCursor {
            batch: None,
            sequence: 0,
            position: None,
        }),
        ..Sources::default()
    });
    manifest(&mut reader, std::slice::from_ref(&original));
    admit(&mut reader, &original, OwnerResult::Observed);
    checkpoint(&mut reader, &original);
    let tail = reader.sources.tail.as_mut().unwrap();
    tail.required_repairs.clear();
    tail.required_commit = Some(commit.boundary.seal.clone());
    tail.original_cut.clone_from(&work.original_cut);
    let manifest = &reader.sources.manifests["batch"];
    reader.sources.publication = Some(PublicationRecord {
        relay_domain: "relay".into(),
        tail: tail.clone(),
        manifests: vec![StoredValue {
            identity: manifest.identity.clone(),
            bytes: manifest.canonical.clone(),
        }],
        checkpoints: vec![reader.sources.checkpoints[&position].value.clone()],
        receipts: vec![],
        admitted_commit: Some(CommitAdmission {
            original,
            value: admitted,
        }),
    });
    reader.sources.committed = Some(commit);
    reader
}
