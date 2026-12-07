// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use ix_trace_rs::trace;
use relay_core::receipts::OrderState;

#[test]
#[trace("FR-034-AC-32", "FR-054-AC-2", "FR-054-AC-4")]
fn newer_retained_row_cannot_hide_an_older_outstanding_order_for_the_same_lane() {
    let expired = ExpiredOrders {
        orders: vec![relay_core::receipts::ExpiredOrderState {
            original_id: "older".into(),
            recipient: "host-a:team:lane".into(),
            expect_ticket: Some("SWM-1".into()),
            enqueued_at_ms: 10,
            deadline_ms: 20,
            expired_at_ms: 20,
            delivered_before_expiry: true,
            last_state: "delivered".into(),
            escalation: relay_core::receipts::OrderEscalationState::Pending,
        }],
        indexed_since_ms: Some(0),
        ..ExpiredOrders::default()
    };
    let mut snapshot = OrderSnapshot {
        coverage: RetainedOrderCoverage {
            available: true,
            unavailable_reason: None,
            oldest_available_ms: Some(100),
            since_ms: 100,
            until_ms: 200,
            skipped: 0,
            historical_gaps: Vec::new(),
        },
        orders: vec![OrderState {
            order_id: "newer".into(),
            sender: "host-a:team:sender".into(),
            recipient: "host-a:team:lane".into(),
            receipt_target: "fixture-queue".into(),
            expect_ticket: Some("SWM-2".into()),
            ack_ms: 10,
            deadline_at: 120,
            enqueued_at_ms: 110,
            delivered_at_ms: Some(111),
            acted_at_ms: Some(112),
            state: "acted".into(),
            receipt_state: Some("acted".into()),
            expired: false,
        }],
    };
    let mut read = receipt_read_from(&expired, &["host-a:team:lane".into()]);
    assert!(read.retained_order_coverage.is_none());
    append_order_snapshot(&mut read, &snapshot, &expired);
    let coverage = read
        .retained_order_coverage
        .as_ref()
        .expect("typed live coverage");
    assert!(
        coverage.is_complete(),
        "retained completeness is separate from history"
    );
    assert_eq!((coverage.since_ms, coverage.until_ms), (100, 200));
    assert_eq!(coverage.oldest_available_ms, Some(100));
    assert_eq!(coverage.skipped, 0);
    assert_eq!(
        coverage.historical_gaps,
        [RetainedOrderHistoricalGap::OutstandingOrderMissing {
            order: expired.orders[0].clone(),
        }]
    );
    assert_eq!(read.retained_orders.len(), 1);
    assert_eq!(
        read.orders.len(),
        1,
        "outstanding expired evidence survives"
    );
    assert_eq!(
        read.unread_coverage_limits,
        ["outstanding order older for host-a:team:lane is absent from retained window 100..=200"]
    );

    // A source that includes the exact outstanding identity needs no residual gap.
    snapshot.coverage.since_ms = 0;
    snapshot.coverage.oldest_available_ms = Some(0);
    snapshot.orders[0].order_id = "older".into();
    snapshot.orders[0].enqueued_at_ms = 10;
    snapshot.orders[0].deadline_at = 20;
    snapshot.orders[0].expect_ticket = Some("SWM-1".into());
    let mut matched = receipt_read_from(&expired, &["host-a:team:lane".into()]);
    append_order_snapshot(&mut matched, &snapshot, &expired);
    assert!(matched.unread_coverage_limits.is_empty());
    assert!(
        matched
            .retained_order_coverage
            .as_ref()
            .unwrap()
            .historical_gaps
            .is_empty()
    );
}

#[test]
#[trace("FR-034-AC-32", "FR-054-AC-2", "FR-054-AC-4")]
fn unread_order_pages_preserve_coverage_and_skip_terminal_receipt_states() {
    let order = |id: &str, receipt_state: Option<&str>| OrderState {
        receipt_state: receipt_state.map(str::to_owned),
        order_id: id.into(),
        sender: "host-a:team:sender".into(),
        recipient: "host-a:team:lane".into(),
        receipt_target: "fixture-queue".into(),
        expect_ticket: None,
        ack_ms: 10_000,
        deadline_at: 20_000,
        enqueued_at_ms: 10_000,
        delivered_at_ms: None,
        acted_at_ms: None,
        state: "open".into(),
        expired: false,
    };
    for reason in [
        "coverage_unconfirmed",
        "unindexed_open_orders",
        "unreadable_order_records",
    ] {
        let snapshot = OrderSnapshot {
            coverage: RetainedOrderCoverage {
                since_ms: 0,
                until_ms: 100_000,
                oldest_available_ms: Some(10_000),
                available: false,
                unavailable_reason: Some(reason.into()),
                skipped: 2,
                historical_gaps: Vec::new(),
            },
            orders: vec![
                order("dead", Some("dead_lettered")),
                order("removed", Some("removed")),
                order("queued", Some("queued")),
            ],
        };
        let mut read = ReceiptRead::default();
        append_order_snapshot(&mut read, &snapshot, &ExpiredOrders::default());
        assert_eq!(
            read.retained_orders, snapshot.orders,
            "ownership retains acted orders too"
        );
        assert_eq!(
            read.unread_orders
                .iter()
                .map(|order| order.order_id.as_str())
                .collect::<Vec<_>>(),
            ["queued"]
        );
        assert_eq!(read.skipped, 2);
        assert_eq!(
            read.unread_coverage_limits,
            [if reason == "coverage_unconfirmed" {
                format!(
                    "unread order coverage: {reason}; audit retained orders, then confirm their complete-coverage boundary with agent-msg orders coverage"
                )
            } else {
                format!("unread order coverage: {reason}")
            }]
        );
        let empty = OrderSnapshot {
            orders: vec![],
            ..snapshot
        };
        let mut read = ReceiptRead::default();
        append_order_snapshot(&mut read, &empty, &ExpiredOrders::default());
        assert!(read.unread_orders.is_empty());
        assert_eq!(read.unread_coverage_limits.len(), 1);
    }
}
