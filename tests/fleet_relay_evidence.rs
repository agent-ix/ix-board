// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Stored relay evidence is classified without rewriting historical registrations.

use ix_board::fleet::live::read_relay_on;
use ix_trace_rs::trace;
use redis::Commands;
use relay_core::Relay;
use std::time::Duration;

#[test]
#[trace("FR-035-AC-16")]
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
    assert!(
        !events
            .iter()
            .any(|event| event.outcome == relay_core::receipts::ReceiptOutcome::Acted)
    );
}

#[test]
#[ignore = "read-only live receipt acceptance; requires IX_BOARD_LIVE_RECEIPT_READ=1"]
#[trace("FR-035-AC-16", "FR-034-AC-32")]
fn installed_producer_history_is_readable_with_the_pinned_consumer() {
    assert_eq!(
        std::env::var("IX_BOARD_LIVE_RECEIPT_READ").as_deref(),
        Ok("1")
    );
    let settings = relay_core::config::load_core(relay_core::config::CoreFlags::default()).unwrap();
    let mut relay = Relay::connect(&settings.url.value, Duration::from_secs(5))
        .unwrap()
        .with_prefix(settings.prefix.value);
    let now_ms = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap();
    let report = relay
        .receipt_export(&relay_core::receipts::ReceiptRequest {
            since_ms: now_ms - 60_000,
            until_ms: now_ms,
            now_ms,
            page_size: relay_core::receipts::RECEIPT_PAGE_CAP,
            after: None,
        })
        .unwrap();
    assert!(
        !report
            .reasons
            .contains(&relay_core::receipts::ReceiptCoverageReason::SourceUnavailable),
        "the pinned consumer cannot decode the installed producer history"
    );
    let (snapshot, orders) = read_relay_on(&mut relay, Duration::from_secs(5));
    let snapshot = snapshot.expect("the installed producer snapshot must remain readable");
    assert!(
        snapshot.source_errors.is_empty(),
        "{:?}",
        snapshot.source_errors
    );
    let orders = orders.0.expect("the bounded live order read must succeed");
    assert!(
        orders.unread_coverage_limits.is_empty(),
        "{:?}",
        orders.unread_coverage_limits
    );
    assert!(!orders.truncated);
    assert_eq!(orders.skipped, 0);
    assert!(!orders.index_not_started);
    let coverage = orders
        .retained_order_coverage
        .as_ref()
        .expect("typed retained window");
    assert!(coverage.is_complete());
    assert_eq!(coverage.until_ms, snapshot.now_ms);
    assert!(
        coverage
            .oldest_available_ms
            .is_some_and(|oldest| oldest <= coverage.since_ms)
    );
    assert_eq!(coverage.skipped, 0);
    assert_eq!(
        coverage.historical_gaps,
        [
            ix_board::fleet::RetainedOrderHistoricalGap::BeforeRetainedWindow {
                until_exclusive_ms: coverage.since_ms,
            }
        ]
    );
    println!(
        "read-only retained orders: {}, outstanding coverage limits: {}",
        orders.retained_orders.len(),
        orders.unread_coverage_limits.len()
    );
    println!(
        "read-only receipt source: complete={}, reasons={:?}, events={}, pending={}",
        report.complete,
        report.reasons,
        report.events.len(),
        report.pending_observations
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
    // A wrong-type optional heartbeat must not discard registry or receipt reads.
    let heartbeat_key = format!("{prefix}health:watcher:test-server");
    let _: () = raw.lpush(&heartbeat_key, "wrong-type").unwrap();
    let mut relay = Relay::connect(&url, Duration::from_secs(2))
        .unwrap()
        .with_prefix(prefix);
    let (snapshot, receipts) = read_relay_on(&mut relay, Duration::from_secs(2));
    let snapshot = snapshot.unwrap();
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
    assert!(
        receipts.0.is_ok(),
        "optional metrics health must not skip receipts"
    );
    let after: std::collections::BTreeMap<String, String> = raw.hgetall(&key).unwrap();
    assert_eq!(after, before);
    let _: () = raw.del(key).unwrap();
    let _: () = raw.del(heartbeat_key).unwrap();
}
