// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use relay_work_wire::Binding;

use super::*;
use crate::fleet::ledger::declared_cases::{CaseStore, CaseTransition};

pub(super) fn original() -> CaseRecord {
    CaseRecord {
        schema: 1,
        case_id: "first".into(),
        program: "FACTORY".into(),
        ticket: "SWM-1389".into(),
        lane: "titan:factory:tools".into(),
        scope_revision: "1".into(),
        scope_set_at_ms: 2,
        assignment_epoch_ms: 2,
        binding: Binding {
            address: "titan:factory:tools".into(),
            kind: "codex".into(),
            machine: "titan".into(),
            pane: "w1:p1".into(),
            process_id: 5,
            session: "original-thread".into(),
        },
        revision: 1,
        state: "Assigned".into(),
        dependencies: Vec::new(),
        facts: Default::default(),
        triggers: Default::default(),
        verified_merge: None,
        verified_close: None,
        build_start: None,
        transition: CaseTransition {
            operation: "adopt".into(),
            from: "Assigned".into(),
            to: "Assigned".into(),
            actor: "titan:factory:coordinator".into(),
            evidence: Vec::new(),
            at_ms: 3,
        },
    }
}

#[test]
#[trace("FR-057-AC-31")]
fn protected_first_writer_repairs_current_and_preserves_later_history() {
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let mut store = CaseStore::open(&dir.path().join("cases.sqlite3"), true).unwrap();
    let initial = original();
    let mut later = initial.clone();
    later.revision = 2;
    later.state = "Building".into();
    later.transition.at_ms = 11;
    let tx = store.connection.transaction().unwrap();
    tx.execute(
        "INSERT INTO declared_case_event VALUES(?1,2,?2)",
        params![initial.case_id, serde_json::to_string(&later).unwrap()],
    )
    .unwrap();
    project(&tx, &initial).unwrap();
    tx.commit().unwrap();
    let current: String = store
        .connection
        .query_row("SELECT payload FROM declared_case_current", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(serde_json::from_str::<CaseRecord>(&current).unwrap(), later);
    let first: String = store
        .connection
        .query_row(
            "SELECT payload FROM declared_case_event WHERE revision=1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(serde_json::from_str::<CaseRecord>(&first).unwrap(), initial);
}
