// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `fleet status`: one class per registered agent lane from fused structured evidence (FR-034).
//!
//! The state machine is pure over typed lane evidence. The report builder reads the relay snapshot, the
//! per-host Prometheus series and the order receipts through the traits below, so every source
//! can be faked. Time is the relay server clock: no host-local timestamp enters an age.

pub mod activity;
pub mod assign;
pub mod capacity;
mod classify;
mod config;
pub mod contract;
pub mod evidence;
pub mod focus;
pub mod ledger;
pub mod live;
mod order_history;
mod render;
mod report;
pub mod saturation;
pub mod settle;
pub mod state;
pub mod tick;

use ix_trace_rs::implements;

pub use classify::{ClassKind, Evidence, HookEvent, HookKind, LaneInput, Thresholds};
pub(crate) use order_history::read_order_snapshot;
pub use order_history::{RetainedOrderCoverage, RetainedOrderHistoricalGap};

pub use config::{
    FleetConfig, RELAY_DEFAULT_MAX_TOOL_RUNTIME, RELAY_DEFAULT_NO_EVENTS_AFTER,
    RELAY_DEFAULT_WORKING_WINDOW,
};
pub use render::render_text;
pub use report::{
    Coverage, Defect, DefectKind, ExpiredOrder, FleetReport, HostSeries, HostSummary, LaneRow,
    OrderReceipts, ProbeReading, RawEvent, ReceiptRead, RegInfo, RelayConfig, RelaySnapshot,
    SCHEMA_VERSION, SeriesSource, Sources, UnresolvedOrder, build_report, covered_hosts,
    parse_event,
};

/// Builds a fleet report and completes the host-evidence classification pass.
///
/// Consumers that need a final lane class or completeness verdict should use this entry point.
#[implements("FR-034-AC-17")]
pub fn status_report(config: &FleetConfig, sources: &Sources<'_>, now_ms: i64) -> FleetReport {
    let mut report = build_report(config, sources, now_ms);
    let observations = activity::collect(config, &report);
    activity::enrich(&mut report, config, observations);
    report
}

use thiserror::Error as ThisError;

/// A fleet-status configuration error.
#[derive(Debug, ThisError)]
pub enum FleetError {
    /// The `[fleet]` configuration was refused.
    #[error("invalid fleet configuration: {0}")]
    Config(String),
    /// The ledger could not be read.
    #[error("fleet ledger: {0}")]
    Ledger(String),
    /// The live relay could not be read.
    #[error("fleet relay: {0}")]
    Relay(String),
    /// The tick could not evaluate the fleet and committed nothing.
    #[error("fleet tick could not evaluate: {0}")]
    Tick(String),
}

/// A source that could not be read; the text is the defect reason.
#[derive(Clone, Debug, Eq, PartialEq, ThisError)]
#[error("{0}")]
pub struct SourceError(pub String);
