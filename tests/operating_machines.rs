// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Installed operating routes cannot turn decoded input or a manifest into authority.
use ix_board::cadence::owner::{model, store::Store};
use ix_factory_contracts::{
    identity::{QualifiedRef, SubjectRevision},
    operations::{Action, Command, Machine, release},
    scope::OriginalEvidence,
};
use ix_trace_rs::trace;

fn id(name: &str) -> QualifiedRef {
    QualifiedRef {
        issuer: "synthetic-owner".into(),
        kind: "fixture".into(),
        issued_id: name.into(),
    }
}

#[test]
#[trace("FR-1693-AC-5", "FR-1695-AC-5", "FR-1628-AC-2")]
fn operating_cli_requires_qualified_sources_before_any_record_or_outbox_is_created() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("original.json");
    let database = dir.path().join("owner.sqlite3");
    let c = Command {
        id: id("input"),
        subject: id("release"),
        revision: 0,
        actor: id("actor"),
        model: model(Machine::Release),
        original: OriginalEvidence {
            source: SubjectRevision {
                subject: id("original"),
                revision: "1".into(),
            },
            bytes: b"synthetic original".to_vec(),
        },
        action: Action::Release(release::Action::ObserveSource.into()),
    };
    std::fs::write(&input, serde_json::to_vec(&c).unwrap()).unwrap();
    assert_cmd::Command::new(assert_cmd::cargo::cargo_bin!("ix-board"))
        .args(["operate", "--input"])
        .arg(&input)
        .arg("--store")
        .arg(&database)
        .assert()
        .failure()
        .stderr(predicates::str::contains(
            "qualified cadence/measurement/release owner interface is unavailable",
        ));
    let store = Store::open(&database).unwrap();
    assert!(store.read(&c.subject).unwrap().is_none());
    assert!(store.outbox().unwrap().is_empty());
    assert!(store.effects().unwrap().is_empty());
}

#[test]
#[trace("FR-1693-AC-5")]
fn operating_legacy_manifest_cannot_launch_a_job_or_write_a_completion_receipt() {
    let manifest = ix_board::cadence::Manifest { jobs: vec![] };
    let result = ix_board::cadence::run_job(
        &manifest,
        std::path::Path::new("synthetic-manifest.json"),
        || panic!("unqualified route must not open the ledger"),
        "job",
        0,
    );
    assert!(matches!(
        result,
        Err(ix_board::cadence::CadenceError::Execute { .. })
    ));
}
