// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::factory::model::Source;

fn time(value: i64) -> Timestamp {
    Timestamp::from_millis(value).unwrap()
}

#[test]
fn ordinary_observation_cursor_keeps_verified_page_and_continuation_together() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite");
    let repository = Repository::new("owner/repo").unwrap();
    let mut store = ObservationCursorStore::open(&path).unwrap();
    let pending = ObservationCursor {
        scope: "repo/7/100/200".into(),
        generation: "observation-a".into(),
        repository: repository.clone(),
        scope_revision: 7,
        since: Some(time(100)),
        observation_bound: time(200),
        continuation: Some("opaque-page-2".into()),
        version_cut: "provider-cut-200".into(),
        pages: 1,
        complete: false,
        restart_keys: BTreeSet::new(),
        restart_mode: false,
        last_updated: None,
        facet_evidence: BTreeMap::new(),
        committed_watermark: None,
        verified_page: b"canonical page facts".to_vec(),
    };
    store.checkpoint(&pending, None).unwrap();
    assert_eq!(store.load(&pending.scope).unwrap(), Some(pending.clone()));
    assert_eq!(
        store.verified_pages(&pending.scope).unwrap(),
        vec![b"canonical page facts".to_vec()]
    );

    store
        .settle(
            &pending.scope,
            (
                pending.generation.clone(),
                pending.observation_bound.millis(),
                pending.version_cut.clone(),
                pending.pages,
                pending.complete,
            ),
        )
        .unwrap();
    let retained = store.load(&pending.scope).unwrap().unwrap();
    assert_eq!(retained.continuation.as_deref(), Some("opaque-page-2"));
    assert!(store.verified_pages(&pending.scope).unwrap().is_empty());

    let complete = ObservationCursor {
        continuation: None,
        pages: 2,
        complete: true,
        verified_page: b"final page facts".to_vec(),
        ..pending
    };
    store.checkpoint(&complete, Some(&retained)).unwrap();
    store
        .settle(
            &complete.scope,
            (
                complete.generation.clone(),
                complete.observation_bound.millis(),
                complete.version_cut.clone(),
                complete.pages,
                complete.complete,
            ),
        )
        .unwrap();
    assert_eq!(store.load(&complete.scope).unwrap(), None);
    assert!(store.verified_pages("repo/7/100/200").unwrap().is_empty());
}

#[test]
fn ordinary_observation_checkpoint_and_settlement_reject_stale_writers() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite");
    let mut store = ObservationCursorStore::open(&path).unwrap();
    let base = ObservationCursor {
        scope: "repo/7/100/200".into(),
        generation: "observation-b".into(),
        repository: Repository::new("owner/repo").unwrap(),
        scope_revision: 7,
        since: Some(time(100)),
        observation_bound: time(200),
        continuation: Some("page-2".into()),
        version_cut: "provider-cut-200".into(),
        pages: 1,
        complete: false,
        restart_keys: BTreeSet::new(),
        restart_mode: false,
        last_updated: None,
        facet_evidence: BTreeMap::new(),
        committed_watermark: None,
        verified_page: b"page-1".to_vec(),
    };
    store.checkpoint(&base, None).unwrap();
    let advanced = ObservationCursor {
        pages: 2,
        verified_page: b"page-2".to_vec(),
        ..base.clone()
    };
    store.checkpoint(&advanced, Some(&base)).unwrap();
    let stale = ObservationCursor {
        pages: 2,
        verified_page: b"stale-page-2".to_vec(),
        ..base.clone()
    };
    assert!(store.checkpoint(&stale, Some(&base)).is_err());
    assert!(
        store
            .settle(
                &base.scope,
                (
                    base.generation.clone(),
                    base.observation_bound.millis(),
                    base.version_cut.clone(),
                    base.pages,
                    base.complete
                ),
            )
            .is_err()
    );
    assert_eq!(store.load(&base.scope).unwrap(), Some(advanced));
}

#[test]
fn ordinary_observation_settlement_rejects_same_shape_replacement_generation() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite");
    let mut store = ObservationCursorStore::open(&path).unwrap();
    let base = ObservationCursor {
        scope: "repo/7/100/200".into(),
        generation: "observation-old".into(),
        repository: Repository::new("owner/repo").unwrap(),
        scope_revision: 7,
        since: Some(time(100)),
        observation_bound: time(200),
        continuation: None,
        version_cut: "provider-cut-200".into(),
        pages: 2,
        complete: true,
        restart_keys: BTreeSet::new(),
        restart_mode: false,
        last_updated: None,
        facet_evidence: BTreeMap::new(),
        committed_watermark: None,
        verified_page: b"old completion".to_vec(),
    };
    store.checkpoint(&base, None).unwrap();
    let replacement = ObservationCursor {
        generation: "observation-new".into(),
        verified_page: b"replacement completion".to_vec(),
        ..base.clone()
    };
    // Simulate a fresh same-shaped observation replacing the row after the old
    // owner's read but before it attempts settlement.
    store
        .connection
        .execute(
            "UPDATE m54_observation_cursor SET generation=?2, verified_page=?3 WHERE scope=?1",
            rusqlite::params![
                replacement.scope,
                replacement.generation,
                replacement.verified_page,
            ],
        )
        .unwrap();
    assert!(
        store
            .settle(
                &base.scope,
                (
                    base.generation.clone(),
                    base.observation_bound.millis(),
                    base.version_cut.clone(),
                    base.pages,
                    base.complete,
                ),
            )
            .is_err()
    );
    assert_eq!(store.load(&base.scope).unwrap(), Some(replacement));
}

#[test]
fn stale_detail_restart_keeps_prior_verified_pages_and_drops_only_stale_suffix() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.sqlite");
    let mut store = ObservationCursorStore::open(&path).unwrap();
    let page_one = ObservationCursor {
        scope: "repo/7/100/200".into(),
        generation: "observation-before-stale".into(),
        repository: Repository::new("owner/repo").unwrap(),
        scope_revision: 7,
        since: Some(time(100)),
        observation_bound: time(200),
        continuation: Some("page-2".into()),
        version_cut: "provider-cut-200".into(),
        pages: 1,
        complete: false,
        restart_keys: BTreeSet::from(["42".into()]),
        restart_mode: true,
        last_updated: None,
        facet_evidence: BTreeMap::new(),
        committed_watermark: None,
        verified_page: b"verified page one".to_vec(),
    };
    store.checkpoint(&page_one, None).unwrap();
    let page_two = ObservationCursor {
        continuation: Some("page-3".into()),
        pages: 2,
        verified_page: b"page two before stale detail".to_vec(),
        ..page_one.clone()
    };
    store.checkpoint(&page_two, Some(&page_one)).unwrap();

    let restarted = store
        .restart_after_stale_detail(
            &page_two,
            2,
            b"verified prefix of page two".to_vec(),
            page_one.restart_keys.clone(),
        )
        .unwrap();
    assert_ne!(restarted.generation, page_two.generation);
    assert_eq!(restarted.continuation, None);
    assert!(!restarted.complete);
    assert_eq!(restarted.restart_keys, page_one.restart_keys);
    assert_eq!(
        store.verified_page_records(&page_two.scope).unwrap(),
        vec![
            (1, b"verified page one".to_vec()),
            (2, b"verified prefix of page two".to_vec()),
        ]
    );

    // A fresh provider page one is an extension of the retained replay log. The restart marker
    // and outstanding pull identity must survive both that checkpoint and a process wake before
    // page two can seal the cut.
    let fresh_page_one = ObservationCursor {
        continuation: Some("fresh-page-2".into()),
        pages: 3,
        last_updated: Some(190),
        verified_page: b"fresh provider page one".to_vec(),
        ..restarted.clone()
    };
    store
        .checkpoint(&fresh_page_one, Some(&restarted))
        .unwrap();
    let after_wake = store.load(&fresh_page_one.scope).unwrap().unwrap();
    assert!(after_wake.restart_mode);
    assert_eq!(after_wake.restart_keys, page_one.restart_keys);
    assert_eq!(after_wake.last_updated, Some(190));

    let fresh_page_two = ObservationCursor {
        continuation: None,
        pages: 4,
        complete: true,
        restart_keys: BTreeSet::new(),
        restart_mode: false,
        last_updated: Some(180),
        verified_page: b"fresh provider page two reconciled retained pulls".to_vec(),
        ..after_wake.clone()
    };
    store
        .checkpoint(&fresh_page_two, Some(&after_wake))
        .unwrap();
    let settled = store.load(&fresh_page_two.scope).unwrap().unwrap();
    assert!(settled.complete);
    assert!(!settled.restart_mode);
    assert!(settled.restart_keys.is_empty());
}

struct Evidence {
    enrollment: Option<QualifiedRepair>,
    reader: Option<NativeRead>,
}

impl owner::Sealed for Evidence {}

impl ControllerEvidence for Evidence {
    fn current_repair(&self, _: &OriginalResume<'_>) -> Result<QualifiedRepair, Hold> {
        self.enrollment.clone().ok_or(Hold::AuthorityUnavailable)
    }

    fn native_read(&self, _: &OriginalResume<'_>) -> Result<NativeRead, Hold> {
        self.reader.clone().ok_or(Hold::AuthorityUnavailable)
    }
}

fn fixture() -> (SourceCursor<Evidence>, RepairKey) {
    fixture_for(None)
}

fn fixture_for(original: Option<RepairKey>) -> (SourceCursor<Evidence>, RepairKey) {
    let repository = Repository::new("owner/repo").unwrap();
    let repair = original.unwrap_or_else(|| RepairKey {
        program_instance: "program-incarnation".into(),
        request: RepoRequest {
            program: ProgramId::new("program").unwrap(),
            scope_revision: 7,
            repositories: vec![repository.clone()],
            since: Some(time(100)),
            through: time(200),
        },
        repository,
        gap: EventId::new(Source::Log, "original-gap").unwrap(),
        stream: "original-stream".into(),
        generation: 3,
        model_revision: "model".into(),
        cut: "before-reads".into(),
    });
    let enrolled = Issuer {
        principal: "owner-enrollment".into(),
        account: "installation".into(),
        credential_namespace: "provider-domain".into(),
        repository_id: "immutable-repository".into(),
        grant_revision: "grant-7".into(),
    };
    let expected = Cursor {
        repair: repair.clone(),
        revision: 1,
        watermark: Some(time(100)),
        repairing: true,
        enrolled: enrolled.clone(),
    };
    let ledger = Connection::open_in_memory().unwrap();
    ledger
        .execute_batch(
            "CREATE TABLE m54_cursor(stream TEXT PRIMARY KEY, body BLOB NOT NULL);
         CREATE TABLE m54_outbox(
           operation TEXT PRIMARY KEY, event_ref TEXT NOT NULL UNIQUE, receipt BLOB NOT NULL
         );",
        )
        .unwrap();
    ledger
        .execute(
            "INSERT INTO m54_cursor(stream, body) VALUES (?1, ?2)",
            params![repair.stream, serde_json::to_vec(&expected).unwrap()],
        )
        .unwrap();
    let receipt = StoredReceipt {
        operation: "original-operation".into(),
        repair: repair.clone(),
        issuer: enrolled.clone(),
        event_ref: "original-issuer:event".into(),
        watermark: repair.request.through,
        completed_observation: repair.request.through,
        page_record: "original-page".into(),
        coverage_seal: "qualified-coverage-seal".into(),
        pulls: vec![PullCut {
            provider_id: "immutable-pull".into(),
            revisions: None,
        }],
        facets: FACETS
            .into_iter()
            .map(|facet| (facet, format!("original:{facet:?}")))
            .collect(),
        canonical: b"fixture opaque event bytes".to_vec(),
    };
    (
        SourceCursor::bind(
            ledger,
            Evidence {
                enrollment: Some(QualifiedRepair { expected, receipt }),
                reader: Some(NativeRead {
                    repair: repair.clone(),
                    issuer: enrolled,
                }),
            },
        ),
        repair,
    )
}

pub(in crate::factory) fn fixture_receipt(repair: RepairKey) -> ResumeReceipt {
    let (mut cursor, repair) = fixture_for(Some(repair));
    cursor
        .finish_repair(&OriginalResume {
            operation: "original-operation",
            repair: &repair,
        })
        .unwrap()
}

fn state(cursor: &SourceCursor<Evidence>, repair: &RepairKey) -> (Cursor, u32) {
    let ledger = cursor.ledger.as_ref().unwrap();
    let body: Vec<u8> = ledger
        .query_row(
            "SELECT body FROM m54_cursor WHERE stream = ?1",
            [&repair.stream],
            |row| row.get(0),
        )
        .unwrap();
    let count = ledger
        .query_row("SELECT COUNT(*) FROM m54_outbox", [], |row| row.get(0))
        .unwrap();
    (serde_json::from_slice(&body).unwrap(), count)
}

#[test]
// Pinned transition rows: "M54-T15".
fn source_cursor_t15_commits_once_and_recovers_original_without_fresh_grant() {
    let (mut cursor, repair) = fixture();
    let request = OriginalResume {
        operation: "original-operation",
        repair: &repair,
    };
    assert_eq!(
        cursor.original_resume(&request),
        Err(Hold::ReceiptUnavailable)
    );
    let original = cursor.finish_repair(&request).unwrap();
    assert_eq!(cursor.finish_repair(&request).unwrap(), original);
    let (state, events) = state(&cursor, &repair);
    assert_eq!(events, 1);
    assert_eq!(state.revision, 2);
    assert_eq!(state.watermark, Some(repair.request.through));
    assert!(!state.repairing);

    cursor.evidence.enrollment = None;
    assert_eq!(
        cursor.finish_repair(&request),
        Err(Hold::AuthorityUnavailable)
    );
    assert_eq!(cursor.original_resume(&request).unwrap(), original);
    cursor.evidence.reader = None;
    assert_eq!(
        cursor.original_resume(&request),
        Err(Hold::AuthorityUnavailable)
    );
}

#[test]
// Pinned transition rows: "M54-T15".
fn source_cursor_holds_missing_enrollment_incomplete_coverage_and_wrong_kernel() {
    let (mut cursor, repair) = fixture();
    let request = OriginalResume {
        operation: "original-operation",
        repair: &repair,
    };
    assert_eq!(
        SourceCursor::default().finish_repair(&request),
        Err(Hold::AuthorityUnavailable)
    );
    let mut foreign = repair.clone();
    foreign.generation += 1;
    assert_eq!(
        cursor.finish_repair(&OriginalResume {
            operation: request.operation,
            repair: &foreign
        }),
        Err(Hold::Stale),
    );
    cursor
        .evidence
        .enrollment
        .as_mut()
        .unwrap()
        .receipt
        .facets
        .remove(&Facet::Status);
    assert_eq!(
        cursor.finish_repair(&request),
        Err(Hold::CoverageUnavailable)
    );
    let (state, events) = state(&cursor, &repair);
    assert_eq!(events, 0);
    assert_eq!(state.watermark, Some(time(100)));
}

#[test]
// Pinned transition rows: "M54-T15".
fn source_cursor_refuses_conflicting_identity_and_stale_commit() {
    let (mut cursor, repair) = fixture();
    let request = OriginalResume {
        operation: "original-operation",
        repair: &repair,
    };
    cursor.finish_repair(&request).unwrap();
    let qualified = cursor.evidence.enrollment.as_mut().unwrap();
    qualified.receipt.canonical.push(1);
    assert_eq!(cursor.finish_repair(&request), Err(Hold::Conflict));
    cursor
        .evidence
        .enrollment
        .as_mut()
        .unwrap()
        .receipt
        .event_ref = "another-event".into();
    cursor
        .evidence
        .enrollment
        .as_mut()
        .unwrap()
        .receipt
        .operation = "different-operation".into();
    assert_eq!(
        cursor.finish_repair(&OriginalResume {
            operation: "different-operation",
            repair: &repair
        }),
        Err(Hold::Stale),
    );
    assert_eq!(state(&cursor, &repair).1, 1);
}

#[test]
// Pinned transition rows: "M54-T15".
fn source_cursor_outbox_failure_rolls_back_watermark_and_retry_commits() {
    let (mut cursor, repair) = fixture();
    let request = OriginalResume {
        operation: "original-operation",
        repair: &repair,
    };
    cursor
        .ledger
        .as_ref()
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER reject_outbox BEFORE INSERT ON m54_outbox
         BEGIN SELECT RAISE(ABORT, 'injected failure'); END;",
        )
        .unwrap();
    assert_eq!(cursor.finish_repair(&request), Err(Hold::StoreUnavailable));
    let (prior, events) = state(&cursor, &repair);
    assert_eq!(prior.watermark, Some(time(100)));
    assert_eq!(events, 0);
    cursor
        .ledger
        .as_ref()
        .unwrap()
        .execute_batch("DROP TRIGGER reject_outbox")
        .unwrap();
    assert_eq!(
        cursor.finish_repair(&request).unwrap().watermark(),
        time(200)
    );
}

#[test]
// Pinned transition rows: "M54-T15".
fn source_cursor_confirm_preserves_a_watermark_beyond_the_repaired_interval() {
    let (mut cursor, repair) = fixture();
    let qualification = cursor.evidence.enrollment.as_mut().unwrap();
    qualification.expected.watermark = Some(time(300));
    qualification.receipt.watermark = time(300);
    cursor
        .ledger
        .as_ref()
        .unwrap()
        .execute(
            "UPDATE m54_cursor SET body = ?1 WHERE stream = ?2",
            params![
                serde_json::to_vec(&qualification.expected).unwrap(),
                repair.stream
            ],
        )
        .unwrap();
    let request = OriginalResume {
        operation: "original-operation",
        repair: &repair,
    };
    let receipt = cursor.finish_repair(&request).unwrap();
    assert_eq!(receipt.watermark(), time(300));
    assert_eq!(receipt.repair().request.through, time(200));
    assert_eq!(state(&cursor, &repair).0.watermark, Some(time(300)));
}

struct WorkFixture {
    plan: WorkPlan,
    claims: BTreeMap<u64, Claim>,
    reject_compare: bool,
}

impl owner::Sealed for WorkFixture {}

impl WorkStore for WorkFixture {
    fn plan(&self, _: &WorkCut) -> Result<WorkPlan, Hold> {
        Ok(self.plan.clone())
    }

    fn compare(
        &mut self,
        prior: &WorkPlan,
        next: &WorkPlan,
        claim: Option<&Claim>,
    ) -> Result<(), Hold> {
        if self.reject_compare || self.plan != *prior {
            return Err(Hold::Stale);
        }
        if let Some(claim) = claim {
            assert!(!self.claims.contains_key(&claim.revision));
            self.claims.insert(claim.revision, claim.clone());
        }
        self.plan = next.clone();
        Ok(())
    }

    fn original_claim(&self, _: &WorkCut, revision: u64) -> Result<Claim, Hold> {
        self.claims
            .get(&revision)
            .cloned()
            .ok_or(Hold::WorkUnavailable)
    }

    fn claim_for_operation(&self, _: &WorkCut, operation: &str) -> Result<Option<Claim>, Hold> {
        Ok(self
            .claims
            .values()
            .find(|claim| claim.operation == operation)
            .cloned())
    }

    fn checked_progress(&self, claim: &Claim, original_result: &str) -> Result<WorkProgress, Hold> {
        match original_result {
            "partial" => Ok(WorkProgress {
                claim: claim.clone(),
                details: BTreeSet::from(["verified detail".into()]),
                continuation: Some("qualified source continuation".into()),
                seal: None,
            }),
            "complete" => Ok(WorkProgress {
                claim: claim.clone(),
                details: BTreeSet::new(),
                continuation: None,
                seal: Some("sealed exact interval".into()),
            }),
            _ => Err(Hold::CoverageUnavailable),
        }
    }

    fn authorize_release(&self, _: &Claim) -> Result<(), Hold> {
        Ok(())
    }
}

#[test]
// Pinned transition rows: M54-T04, M54-T07, M54-T13, M54-T16 and M54-T17.
fn source_cursor_rotates_across_wakes_preserving_claim_cut_and_completed_detail() {
    let (_, repair) = fixture();
    let later = Repository::new("owner/second").unwrap();
    let cut = WorkCut {
        request: RepoRequest {
            repositories: vec![repair.repository.clone(), later.clone()],
            ..repair.request
        },
        program_instance: "program-incarnation".into(),
        stream: repair.stream,
        generation: repair.generation,
        account: "account".into(),
        credential_namespace: "namespace".into(),
        model_revision: repair.model_revision,
        original_cut: repair.cut,
    };
    let entries = cut
        .request
        .repositories
        .iter()
        .map(|repository| WorkEntry {
            item: WorkItem {
                repository: repository.clone(),
                immutable_repository: format!("immutable-{repository}"),
                facet: Facet::Membership,
                partition: "original partition".into(),
                pull: None,
            },
            active: None,
            details: BTreeSet::new(),
            continuation: None,
            seal: None,
        })
        .collect();
    let mut owner = WorkRotation::bind(WorkFixture {
        plan: WorkPlan {
            cut: cut.clone(),
            revision: 0,
            next: 0,
            entries,
        },
        claims: BTreeMap::new(),
        reject_compare: true,
    });
    assert!(matches!(
        owner.claim(&cut, "first", &mut 1),
        Err(Hold::Stale)
    ));
    assert!(owner.0.claims.is_empty());
    owner.0.reject_compare = false;
    let mut first_budget = 1;
    let first = run(owner.claim(&cut, "first", &mut first_budget).unwrap());
    assert_eq!(first_budget, 0);
    let mut active_replay_budget = 3;
    assert!(
        matches!(owner.claim(&cut, "first", &mut active_replay_budget).unwrap(), ClaimOutcome::Recorded(original) if original == first)
    );
    assert_eq!(active_replay_budget, 3);
    assert_eq!(first.item.repository, cut.request.repositories[0]);
    assert!(matches!(
        owner.claim(&cut, "no-budget", &mut first_budget).unwrap(),
        ClaimOutcome::NoWork
    ));

    // The first repository stalled. On the next wake the persisted rotation
    // reaches the second without claiming the first again or redating the cut.
    let mut restarted = WorkRotation::bind(owner.0);
    let second = run(restarted.claim(&cut, "second", &mut 1).unwrap());
    assert_eq!(second.item.repository, later);
    assert_eq!(second.cut.request.through, time(200));
    assert_eq!(restarted.original(&cut, first.revision).unwrap(), first);
    let mut different_facet = first.clone();
    different_facet.item.facet = Facet::Status;
    assert_eq!(
        restarted.record(&different_facet, "partial"),
        Err(Hold::Conflict)
    );
    assert!(
        matches!(restarted.claim(&cut, "first", &mut 0).unwrap(), ClaimOutcome::Recorded(original) if original == first)
    );
    restarted.record(&second, "complete").unwrap();
    restarted.record(&first, "partial").unwrap();
    let mut settled_replay_budget = 2;
    assert!(
        matches!(restarted.claim(&cut, "first", &mut settled_replay_budget).unwrap(), ClaimOutcome::Recorded(original) if original == first)
    );
    assert_eq!(settled_replay_budget, 2);
    let next = run(restarted.claim(&cut, "third", &mut 1).unwrap());
    assert_eq!(next.item.repository, first.item.repository);
    assert!(next.details.contains("verified detail"));
    assert_eq!(
        next.continuation.as_deref(),
        Some("qualified source continuation")
    );
    assert_eq!(restarted.record(&first, "complete"), Err(Hold::Stale));
    assert_eq!(
        restarted.record(&next, "mutable page only"),
        Err(Hold::CoverageUnavailable)
    );
    restarted.release(&next).unwrap();
    let mut invalidated = cut.clone();
    invalidated.generation += 1;
    assert!(matches!(
        restarted.claim(&invalidated, "invalidated", &mut 1),
        Err(Hold::Stale)
    ));
    assert_eq!(
        run(restarted.claim(&cut, "fourth", &mut 1).unwrap()).details,
        next.details
    );
}

fn run(outcome: ClaimOutcome) -> Claim {
    let ClaimOutcome::Admitted(permit) = outcome else {
        panic!("expected a fresh runnable claim");
    };
    permit.run(Clone::clone)
}
