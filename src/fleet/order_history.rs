// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One bounded, source-validated retained-order snapshot for fleet consumers.

use super::assign::AssignBus;
use ix_trace_rs::implements;

/// Source-validated coverage of an inclusive retained enqueue-time window.
/// Historical gaps remain separate; complete retained coverage never proves all-time ownership.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RetainedOrderCoverage {
    /// Whether the reader validated a complete retained-window snapshot.
    pub available: bool,
    /// Inclusive lower enqueue-time bound, in relay Unix milliseconds.
    pub since_ms: i64,
    /// Inclusive upper enqueue-time bound, in relay Unix milliseconds.
    pub until_ms: i64,
    /// Earliest source-confirmed retained boundary, when available.
    pub oldest_available_ms: Option<i64>,
    /// Indexed rows the source could not decode.
    pub skipped: usize,
    /// Human diagnostic when no validated snapshot is available; never a proof discriminator.
    pub unavailable_reason: Option<String>,
    /// Historical uncertainty and exact outstanding identities outside the retained proof.
    pub historical_gaps: Vec<RetainedOrderHistoricalGap>,
}

impl RetainedOrderCoverage {
    /// Whether every page of this retained window passed source and pagination validation.
    /// This deliberately does not resolve historical gaps or establish a current-plan baseline.
    #[must_use]
    #[implements("FR-034-AC-32", "FR-039-AC-12")]
    pub fn is_complete(&self) -> bool {
        self.available
    }
}

/// Historical limits that must not be inferred absent from a complete retained window.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RetainedOrderHistoricalGap {
    /// Ownership before the retained lower bound is not established by this read.
    BeforeRetainedWindow {
        /// Exclusive upper end of the unknown interval starting at Unix epoch zero.
        until_exclusive_ms: i64,
    },
    /// An exact source-reported outstanding order is absent from the retained snapshot.
    OutstandingOrderMissing {
        /// Original typed expiry evidence, including identity, recipient and expected ticket.
        order: relay_core::receipts::ExpiredOrderState,
    },
}

/// Retained rows and their shared coverage contract.
pub(crate) struct OrderSnapshot {
    pub(crate) coverage: RetainedOrderCoverage,
    pub(crate) orders: Vec<relay_core::receipts::OrderState>,
}

#[implements("FR-034-AC-32", "FR-039-AC-12")]
fn historical_gaps_before(since_ms: i64) -> Vec<RetainedOrderHistoricalGap> {
    if since_ms > 0 {
        vec![RetainedOrderHistoricalGap::BeforeRetainedWindow {
            until_exclusive_ms: since_ms,
        }]
    } else {
        Vec::new()
    }
}

#[implements("FR-039-AC-12", "FR-034-AC-32")]
pub(crate) fn read_order_snapshot(bus: &mut impl AssignBus, now_ms: i64) -> OrderSnapshot {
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
    let mut observed_oldest = None;
    let unavailable = |reason, oldest| {
        let mut snapshot = unavailable_order_snapshot(since_ms, now_ms, reason);
        snapshot.coverage.oldest_available_ms = oldest;
        snapshot
    };
    let mut previous: Option<(i64, String)> = None;
    for _ in 0..MAX_PAGES {
        let request = match relay_core::receipts::OrderListRequest::new(
            since_ms,
            now_ms,
            PAGE_LIMIT,
            cursor.clone(),
        ) {
            Ok(request) => request,
            Err(error) => return unavailable(error, observed_oldest),
        };
        let page = match bus.orders(&request) {
            Ok(page) => page,
            Err(error) => return unavailable(error, observed_oldest),
        };
        if page.window.since != since_ms
            || page.window.until != now_ms
            || page.window.filter != "enqueued_at"
            || page.window.order != "newest_first"
            || page.limit != PAGE_LIMIT
        {
            return unavailable(
                "relay order page does not match the requested window contract".to_owned(),
                observed_oldest,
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
                let mut snapshot = read_order_snapshot_since(
                    bus,
                    now_ms,
                    page.oldest_available_at.expect("checked boundary"),
                    true,
                );
                snapshot.coverage.oldest_available_ms = snapshot
                    .coverage
                    .oldest_available_ms
                    .max(page.oldest_available_at);
                return snapshot;
            }
            let reason = page.incomplete_reason.unwrap_or_else(|| {
                if page.skipped > 0 {
                    "unreadable_order_records".to_owned()
                } else {
                    "relay order page is incomplete".to_owned()
                }
            });
            let mut snapshot = unavailable(reason, observed_oldest);
            snapshot.coverage.skipped = page.skipped;
            snapshot.coverage.oldest_available_ms = observed_oldest.max(page.oldest_available_at);
            return snapshot;
        }
        let Some(oldest) = page.oldest_available_at else {
            return unavailable(
                "relay order index has no complete-coverage boundary".to_owned(),
                observed_oldest,
            );
        };
        if oldest > since_ms {
            return unavailable(
                "relay order index does not cover the requested retention window".to_owned(),
                observed_oldest,
            );
        }
        for order in &page.orders {
            let key = (order.enqueued_at_ms, order.order_id.clone());
            if !(since_ms..=now_ms).contains(&order.enqueued_at_ms)
                || previous.as_ref().is_some_and(|prior| key >= *prior)
            {
                return unavailable(
                    "relay order page is outside its window or not strictly newest-first"
                        .to_owned(),
                    observed_oldest,
                );
            }
            previous = Some(key);
        }
        if page.truncated != page.next_cursor.is_some() {
            return unavailable(
                "relay order page has an invalid cursor/truncated combination".to_owned(),
                observed_oldest,
            );
        }
        if let Some(next) = page.next_cursor {
            let Some(last) = page.orders.last() else {
                return unavailable(
                    "relay returned a cursor for an empty order page".to_owned(),
                    observed_oldest,
                );
            };
            if next.enqueued_at_ms != last.enqueued_at_ms
                || next.order_id != last.order_id
                || cursor.as_ref().is_some_and(|prior| {
                    (next.enqueued_at_ms, next.order_id.as_str())
                        >= (prior.enqueued_at_ms, prior.order_id.as_str())
                })
            {
                return unavailable(
                    "relay order cursor did not advance strictly".to_owned(),
                    observed_oldest,
                );
            }
            observed_oldest = observed_oldest.max(Some(oldest));
            all.extend(page.orders);
            cursor = Some(next);
        } else {
            observed_oldest = observed_oldest.max(Some(oldest));
            all.extend(page.orders);
            return OrderSnapshot {
                coverage: RetainedOrderCoverage {
                    available: true,
                    unavailable_reason: None,
                    oldest_available_ms: observed_oldest,
                    since_ms,
                    until_ms: now_ms,
                    skipped: 0,
                    historical_gaps: historical_gaps_before(since_ms),
                },
                orders: all,
            };
        }
    }
    unavailable(
        "relay order pagination exceeded the safety limit".to_owned(),
        observed_oldest,
    )
}

#[implements("FR-039-AC-12", "FR-034-AC-32")]
pub(super) fn unavailable_order_snapshot(
    since_ms: i64,
    now_ms: i64,
    reason: String,
) -> OrderSnapshot {
    OrderSnapshot {
        coverage: RetainedOrderCoverage {
            available: false,
            unavailable_reason: Some(reason),
            oldest_available_ms: None,
            since_ms,
            until_ms: now_ms,
            skipped: 0,
            historical_gaps: historical_gaps_before(since_ms),
        },
        orders: Vec::new(),
    }
}
