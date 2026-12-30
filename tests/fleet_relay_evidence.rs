// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Stored relay evidence is classified without rewriting historical registrations.

use ix_board::fleet::live::read_relay_on;
use ix_trace_rs::trace;
use redis::Commands;
use relay_core::Relay;
use std::time::Duration;

#[test]
#[trace("FR-039-AC-13")]
fn current_codex_queue_receipts_remain_readable_without_implying_recipient_action() {
    // Sanitized relay 0.6.11 export: queue acceptance is transport evidence only.
    let export: relay_core::receipts::ReceiptExport = serde_json::from_str(include_str!(
        "fixtures/contracts/relay/codex-receipt-export.json"
    ))
    .expect("the current producer receipt contract must decode");
    let (events, gaps) = ix_board::fleet::live::collect_receipts(|_| Ok(export.clone())).unwrap();
    assert!(gaps.is_empty());
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].original_id, "1000-0/1");
    assert_eq!(
        events[0].outcome,
        relay_core::receipts::ReceiptOutcome::Delivered
    );
    assert_eq!(
        serde_json::to_value(events[0].evidence).unwrap(),
        "codex_queued"
    );
}

#[test]
#[trace("FR-034-AC-17", "FR-034-AC-19")]
fn unplaced_and_corrupt_registrations_remain_distinct_and_read_only() {
    let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
        return;
    };
    let prefix = format!("test:{}:fleet-relay-evidence:", std::process::id());
    let mut raw = redis::Client::open(url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let key = format!("{prefix}agents");
    let fixture = r#"{"name":"historical","machine":"test-server","kind":"codex","session_id":"closed-session","herdr_pane":"w1:p1","place":null,"last_seen_ms":1}"#;
    let _: () = raw.hset(&key, "historical", fixture).unwrap();
    let _: () = raw.hset(&key, "corrupt", "{broken-json").unwrap();
    let before: std::collections::BTreeMap<String, String> = raw.hgetall(&key).unwrap();
    // A wrong-type optional heartbeat must not discard registry reads.
    let heartbeat_key = format!("{prefix}health:watcher:test-server");
    let _: () = raw.lpush(&heartbeat_key, "wrong-type").unwrap();
    let mut relay = Relay::connect(&url, Duration::from_secs(2))
        .unwrap()
        .with_prefix(prefix);
    let snapshot = read_relay_on(&mut relay, Duration::from_secs(2)).unwrap();
    assert!(snapshot.registrations.is_empty());
    assert_eq!(snapshot.stale_registrations.len(), 1);
    assert!(snapshot.stale_registrations[0].contains("historical"));
    assert!(snapshot.stale_registrations[0].contains("place=false, pane=true, session=true"));
    assert_eq!(snapshot.registration_defects.len(), 1);
    assert!(snapshot.registration_defects[0].contains("corrupt: record did not decode"));
    assert!(
        snapshot
            .metrics_health_error
            .as_ref()
            .unwrap()
            .contains("watcher metrics health")
    );
    let after: std::collections::BTreeMap<String, String> = raw.hgetall(&key).unwrap();
    assert_eq!(after, before);
    let _: () = raw.del(key).unwrap();
    let _: () = raw.del(heartbeat_key).unwrap();
}

/// One scope record that does not decode costs its own lane's scope, not the other ten.
#[test]
#[trace("FR-034-AC-54")]
fn a_corrupt_lane_scope_leaves_the_other_lanes_scopes_read() {
    let Ok(url) = std::env::var("IX_RELAY_TEST_URL") else {
        return;
    };
    let prefix = format!("test:{}:corrupt-lane-scope:", std::process::id());
    let mut raw = redis::Client::open(url.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let mut relay = Relay::connect(&url, Duration::from_secs(2))
        .unwrap()
        .with_prefix(prefix.clone());
    let lanes: Vec<String> = (1..=11).map(|n| format!("test-host:w:{n}")).collect();
    relay
        .publish_lane_list(&"test-host".parse().unwrap(), &lanes)
        .unwrap();
    let scope = ix_board::work_scope::Scope::default();
    for lane in lanes.iter().filter(|lane| *lane != "test-host:w:3") {
        ix_board::fleet::lane_scope::write(&mut relay, lane, &scope, 0).unwrap();
    }
    let key = format!("{prefix}lane:scope");
    let _: () = raw.hset(&key, "test-host:w:3", "{broken-json").unwrap();
    let snapshot = read_relay_on(&mut relay, Duration::from_secs(2)).unwrap();
    assert_eq!(snapshot.lane_scopes.len(), 10, "{:?}", snapshot.lane_errors);
    let lost: Vec<&(String, String)> = snapshot.lane_errors.keys().collect();
    assert_eq!(
        lost,
        [&("test-host:w:3".to_owned(), "relay.lane_scope".to_owned())]
    );
    let keys: Vec<String> = raw.keys(format!("{prefix}*")).unwrap();
    let _: () = raw.del(keys).unwrap();
}
