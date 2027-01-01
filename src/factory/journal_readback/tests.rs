// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::BTreeMap;

use super::*;
use crate::factory::model::Source;

#[derive(Default)]
struct Sources {
    handler: Option<StreamCut>,
    admissions: BTreeMap<u64, FactKey>,
    owners: BTreeMap<String, OwnerRecord>,
    protected: BTreeMap<String, ProtectedRecord>,
    conflicts: BTreeMap<String, ConflictRecord>,
    checkpoints: BTreeMap<u64, CheckpointRecord>,
    prior: Option<AdmissionCursor>,
    manifests: BTreeMap<String, StageAManifest>,
    publication: Option<PublicationRecord>,
}

impl OriginalSources for Sources {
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

    fn publication(&self, _: &StreamCut, _: &str) -> Result<PublicationRecord, Hold> {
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
        batch: "batch",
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
        batch: "batch",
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
    reader.sources.manifests.insert(
        "batch".into(),
        StageAManifest {
            stream: end.stream.clone(),
            previous: reader.sources.prior.clone().unwrap(),
            end: AdmissionCursor {
                batch: Some("batch".into()),
                sequence: end.sequence,
                position: Some(end.position),
            },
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
        batch: "batch",
    };
    assert!(matches!(
        reader.publication_fence(&request, "relay-a"),
        Err(Hold::PublicationUnavailable)
    ));
    let current = StoredValue {
        identity: "control-instance".into(),
        bytes: b"enrollment and checkpoint revision 1".to_vec(),
    };
    reader.sources.publication = Some(PublicationRecord {
        relay_domain: "relay-a".into(),
        batch: "batch".into(),
        stream: fact.stream.clone(),
        current: current.clone(),
        manifests: vec![StoredValue {
            identity: "original-manifest-identity".into(),
            bytes: b"original manifest bytes".to_vec(),
        }],
        checkpoints: vec![reader.sources.checkpoints[&10].value.clone()],
        receipts: vec![StoredValue {
            identity: "original-e239".into(),
            bytes: b"sealed owner receipt bytes".to_vec(),
        }],
    });
    assert!(matches!(
        reader.publication_fence(&request, "relay-b"),
        Err(Hold::PublicationUnavailable)
    ));
    let fence = reader.publication_fence(&request, "relay-a").unwrap();
    assert_eq!(fence.owner_values().count(), 4);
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
