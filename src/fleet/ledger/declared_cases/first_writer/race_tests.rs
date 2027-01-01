// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::*;

#[path = "../../../../../tests/support/relay.rs"]
mod relay_fixture;

#[test]
#[trace("FR-057-AC-31")]
fn protected_first_writer_survives_lost_projection_and_refuses_partial_assignment() {
    let relay = relay_fixture::TestRelay::with_programs([]);
    let client = redis::Client::open(relay.url.as_str()).unwrap();
    let mut conn = client.get_connection().unwrap();
    let dir = tempfile::tempdir().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let mut store = crate::fleet::ledger::declared_cases::CaseStore::open(
        &dir.path().join("cases.sqlite3"),
        true,
    )
    .unwrap();
    let original = super::tests::original();
    let tx = store.connection.transaction().unwrap();
    let original_rows = publish_on(
        &tx,
        std::slice::from_ref(&original),
        &relay.prefix,
        &mut conn,
        |_, _| Ok(()),
    )
    .unwrap();
    assert_eq!(original_rows, [original.clone()]);
    tx.rollback().unwrap();

    let mut competitor = original.clone();
    competitor.transition.operation = "assign".into();
    competitor.transition.at_ms = 8;
    let mut sibling = competitor.clone();
    sibling.ticket = "SWM-1390".into();
    sibling.case_id = "sibling".into();
    let tx = store.connection.transaction().unwrap();
    let mut contender = client.get_connection().unwrap();
    assert_eq!(
        publish_on(
            &tx,
            &[sibling.clone(), competitor],
            &relay.prefix,
            &mut contender,
            |_, _| Ok(())
        ),
        Err(CONFLICT),
    );
    assert_eq!(
        read(&mut conn, &relay.prefix, &sibling.program, &sibling.ticket),
        Ok(None)
    );

    let mut exact_retry = original.clone();
    exact_retry.transition.at_ms = 20;
    let retry = publish_on(&tx, &[exact_retry], &relay.prefix, &mut conn, |_, _| Ok(())).unwrap();
    assert_eq!(retry, [original.clone()]);
    project(&tx, &retry[0]).unwrap();
    tx.commit().unwrap();
    let initial: String = store
        .connection
        .query_row(
            "SELECT payload FROM declared_case_event WHERE revision=1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        serde_json::from_str::<CaseRecord>(&initial).unwrap(),
        original
    );
}
