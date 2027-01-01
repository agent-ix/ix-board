// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::factory::model::Source;

fn time(value: i64) -> Timestamp {
    Timestamp::from_millis(value).unwrap()
}

struct Evidence {
    enrollment: Option<QualifiedRepair>,
    reader: Option<NativeRead>,
}

impl ControllerEvidence for Evidence {
    fn current_repair(&self, _: &OriginalResume<'_>) -> Result<QualifiedRepair, Hold> {
        self.enrollment.clone().ok_or(Hold::AuthorityUnavailable)
    }

    fn native_read(&self, _: &OriginalResume<'_>) -> Result<NativeRead, Hold> {
        self.reader.clone().ok_or(Hold::AuthorityUnavailable)
    }
}

fn fixture() -> (SourceCursor<Evidence>, RepairKey) {
    let repository = Repository::new("owner/repo").unwrap();
    let repair = RepairKey {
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
    };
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
        watermark: time(200),
        completed_observation: time(200),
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
