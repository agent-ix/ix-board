// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One bounded, source-validated retained-order snapshot for fleet consumers.

use super::assign::AssignBus;
use ix_trace_rs::implements;

/// Complete retained-window data or an explicit source limitation.
pub(super) struct OrderSnapshot {
    pub(super) available: bool,
    pub(super) unavailable_reason: Option<String>,
    pub(super) oldest_available_at: Option<i64>,
    pub(super) window_since: i64,
    pub(super) window_until: i64,
    pub(super) skipped: usize,
    pub(super) orders: Vec<relay_core::receipts::OrderState>,
}

#[implements("FR-039-AC-12", "FR-034-AC-32")]
pub(super) fn read_order_snapshot(bus: &mut impl AssignBus, now_ms: i64) -> OrderSnapshot {
    let retention_floor = now_ms
        .saturating_sub(relay_core::receipts::ORDER_RETENTION_MS)
        .max(0);
    let confirmed_since = match bus.orders_complete_since() {
        Ok(Some(boundary)) => boundary,
        Ok(None) => {
            return unavailable_order_snapshot(
                retention_floor,
                now_ms,
                "coverage_unconfirmed".to_owned(),
            );
        }
        Err(error) => return unavailable_order_snapshot(retention_floor, now_ms, error),
    };
    read_order_snapshot_since(bus, now_ms, retention_floor.max(confirmed_since), false)
}

#[implements("FR-039-AC-12", "FR-034-AC-32")]
fn read_order_snapshot_since(
    bus: &mut impl AssignBus,
    now_ms: i64,
    since_ms: i64,
    retried_boundary: bool,
) -> OrderSnapshot {
    const PAGE_LIMIT: usize = 500;
    const MAX_PAGES: usize = 1_000;
    let mut cursor: Option<relay_core::receipts::OrderCursor> = None;
    let mut all = Vec::new();
    let mut previous: Option<(i64, String)> = None;
    for _ in 0..MAX_PAGES {
        let request = match relay_core::receipts::OrderListRequest::new(
            since_ms,
            now_ms,
            PAGE_LIMIT,
            cursor.clone(),
        ) {
            Ok(request) => request,
            Err(error) => return unavailable_order_snapshot(since_ms, now_ms, error),
        };
        let page = match bus.orders(&request) {
            Ok(page) => page,
            Err(error) => return unavailable_order_snapshot(since_ms, now_ms, error),
        };
        if page.window.since != since_ms
            || page.window.until != now_ms
            || page.window.filter != "enqueued_at"
            || page.window.order != "newest_first"
            || page.limit != PAGE_LIMIT
        {
            return unavailable_order_snapshot(
                since_ms,
                now_ms,
                "relay order page does not match the requested window contract".to_owned(),
            );
        }
        if !page.complete || page.skipped > 0 || page.incomplete_reason.is_some() {
            if !retried_boundary
                && all.is_empty()
                && cursor.is_none()
                && page.skipped == 0
                && matches!(
                    page.incomplete_reason.as_deref(),
                    Some("before_index_start" | "before_complete_coverage" | "outside_retention")
                )
                && page
                    .oldest_available_at
                    .is_some_and(|oldest| oldest > since_ms)
            {
                return read_order_snapshot_since(
                    bus,
                    now_ms,
                    page.oldest_available_at.expect("checked boundary"),
                    true,
                );
            }
            let reason = page.incomplete_reason.unwrap_or_else(|| {
                if page.skipped > 0 {
                    "unreadable_order_records".to_owned()
                } else {
                    "relay order page is incomplete".to_owned()
                }
            });
            let mut snapshot = unavailable_order_snapshot(since_ms, now_ms, reason);
            snapshot.skipped = page.skipped;
            return snapshot;
        }
        let Some(oldest) = page.oldest_available_at else {
            return unavailable_order_snapshot(
                since_ms,
                now_ms,
                "relay order index has no complete-coverage boundary".to_owned(),
            );
        };
        if oldest > since_ms {
            return unavailable_order_snapshot(
                since_ms,
                now_ms,
                "relay order index does not cover the requested retention window".to_owned(),
            );
        }
        for order in &page.orders {
            let key = (order.enqueued_at_ms, order.order_id.clone());
            if !(since_ms..=now_ms).contains(&order.enqueued_at_ms)
                || previous.as_ref().is_some_and(|prior| key >= *prior)
            {
                return unavailable_order_snapshot(
                    since_ms,
                    now_ms,
                    "relay order page is outside its window or not strictly newest-first"
                        .to_owned(),
                );
            }
            previous = Some(key);
        }
        if page.truncated != page.next_cursor.is_some() {
            return unavailable_order_snapshot(
                since_ms,
                now_ms,
                "relay order page has an invalid cursor/truncated combination".to_owned(),
            );
        }
        if let Some(next) = page.next_cursor {
            let Some(last) = page.orders.last() else {
                return unavailable_order_snapshot(
                    since_ms,
                    now_ms,
                    "relay returned a cursor for an empty order page".to_owned(),
                );
            };
            if next.enqueued_at_ms != last.enqueued_at_ms
                || next.order_id != last.order_id
                || cursor.as_ref().is_some_and(|prior| {
                    (next.enqueued_at_ms, next.order_id.as_str())
                        >= (prior.enqueued_at_ms, prior.order_id.as_str())
                })
            {
                return unavailable_order_snapshot(
                    since_ms,
                    now_ms,
                    "relay order cursor did not advance strictly".to_owned(),
                );
            }
            all.extend(page.orders);
            cursor = Some(next);
        } else {
            all.extend(page.orders);
            return OrderSnapshot {
                available: true,
                unavailable_reason: None,
                oldest_available_at: Some(oldest),
                window_since: since_ms,
                window_until: now_ms,
                skipped: 0,
                orders: all,
            };
        }
    }
    unavailable_order_snapshot(
        since_ms,
        now_ms,
        "relay order pagination exceeded the safety limit".to_owned(),
    )
}

#[implements("FR-039-AC-12", "FR-034-AC-32")]
pub(super) fn unavailable_order_snapshot(
    since_ms: i64,
    now_ms: i64,
    reason: String,
) -> OrderSnapshot {
    OrderSnapshot {
        available: false,
        unavailable_reason: Some(reason),
        oldest_available_at: None,
        window_since: since_ms,
        window_until: now_ms,
        skipped: 0,
        orders: Vec::new(),
    }
}
