// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `fleet status`: one class per registered agent lane from fused structured evidence (FR-034).
//!
//! The state machine is pure over typed lane evidence. The report builder reads the relay snapshot, the
//! per-host Prometheus series and the host series through the traits below, so every source
//! can be faked. Time is the relay server clock: no host-local timestamp enters an age.

pub mod activity;
pub mod assign;
pub mod capacity;
mod classify;
mod config;
pub mod contract;
pub mod evidence;
pub mod github;
pub mod lane_scope;
pub mod ledger;
pub mod live;
pub mod observed;
pub mod open_prs;
pub mod pr_identity;
mod render;
mod report;
pub mod saturation;
pub mod signals;
pub mod state;
pub mod tick;

use ix_trace_rs::implements;

pub use classify::{ClassKind, Evidence, HookEvent, HookKind, LaneInput, Thresholds};

pub use config::{
    FleetConfig, RELAY_DEFAULT_MAX_TOOL_RUNTIME, RELAY_DEFAULT_NO_EVENTS_AFTER,
    RELAY_DEFAULT_WORKING_WINDOW, WhenRelayUnreachable, programs_for,
};
pub use render::render_text;
pub use report::{
    Coverage, Defect, DefectKind, DefectScope, FleetReport, HostSeries, HostSummary, LaneRow,
    ProbeReading, RawEvent, RegInfo, RelayConfig, RelaySnapshot, SCHEMA_VERSION, SeriesSource,
    Sources, UnscopedSource, build_report, covered_hosts, parse_event,
};

/// Builds a fleet report and completes the host-evidence classification pass.
///
/// Consumers that need a final lane class or completeness verdict should use this entry point.
#[implements("FR-034-AC-17", "FR-059-AC-1", "FR-059-AC-2")]
pub fn status_report(config: &FleetConfig, sources: &Sources, now_ms: i64) -> FleetReport {
    status_for(config, sources, now_ms, None, false)
}

#[implements("FR-058-AC-4", "FR-059-AC-1")]
fn status_for(
    config: &FleetConfig,
    sources: &Sources,
    now_ms: i64,
    exact_lane: Option<&str>,
    cache_only_activity: bool,
) -> FleetReport {
    let mut report = build_report(config, sources, now_ms);
    let observations = if cache_only_activity {
        activity::collect_cached(config, &report)
    } else {
        match exact_lane {
            Some(lane) => activity::collect_exact_lane(config, &report, lane),
            None => activity::collect(config, &report),
        }
    };
    activity::enrich(&mut report, config, observations);
    signals::attach(&mut report, sources.relay.as_ref().ok(), &config.activity);
    report
}

/// Where the tick-written open-PR record of a program is read from.
pub trait OpenPrRecords {
    /// The program's record, `None` when there is none.
    ///
    /// # Errors
    ///
    /// The store could not be read.
    fn read(&self, program: &str) -> Result<Option<open_prs::OpenPrRecord>, String>;
}

/// The record in the relay's Redis.
pub struct RelayOpenPrRecords;

impl OpenPrRecords for RelayOpenPrRecords {
    fn read(&self, program: &str) -> Result<Option<open_prs::OpenPrRecord>, String> {
        open_prs::read(program)
    }
}

/// The status report of `fleet status`: [`status_report`], then, for a selected program, the
/// open-PR fact from the tick-written record and the cached tracker snapshot. It holds no
/// GitHub reader; an unreadable record counts as absent.
#[implements("FR-034-AC-52", "FR-034-AC-53")]
pub fn program_status_report(
    config: &FleetConfig,
    sources: &Sources,
    now_ms: i64,
    records: &dyn OpenPrRecords,
) -> FleetReport {
    let mut report = status_report(config, sources, now_ms);
    apply_program_facts(&mut report, config, records);
    report
}

/// The facts of a selected program on a built report: the open-PR fact from the tick-written
/// record, the cached tracker snapshot in `config.membership` and the roster's requested PRs.
#[implements("FR-034-AC-52", "FR-034-AC-53")]
pub fn apply_program_facts(
    report: &mut FleetReport,
    config: &FleetConfig,
    records: &dyn OpenPrRecords,
) {
    if let Some(program) = config.program.as_deref() {
        let record = records.read(program).ok().flatten();
        let bound_ms =
            i64::try_from(open_prs::record_bound(config).as_millis()).unwrap_or(i64::MAX);
        let run_ms = report.run_ms;
        open_prs::apply_open_pr_fact(
            report,
            record.as_ref(),
            config.membership.as_deref(),
            &config.requested_prs,
            run_ms,
            bound_ms,
        );
    }
}

/// Runs the engine once against the live relay and the Prometheus series `config` names, at the
/// local clock.
#[implements("FR-034-AC-17")]
pub fn live_status_report(config: &FleetConfig) -> FleetReport {
    live_status(config, None, None, false)
}

/// Event recovery retains the full identity registry but reads queues and
/// host activity only for the selected roster. The periodic pass stays full.
#[implements("FR-058-AC-4")]
pub(crate) fn event_status_report(config: &FleetConfig) -> FleetReport {
    live_status(config, config.scope_lanes.as_deref(), None, true)
}

/// One lead-observer sample. Missing configured Linear commentary stays unknown.
#[implements("FR-058-AC-2", "FR-062-AC-3")]
pub(crate) fn observer_status_report(config: &FleetConfig) -> FleetReport {
    live_status(config, None, None, true)
}

#[implements("FR-058-AC-2", "FR-058-AC-4")]
pub(crate) fn exact_lane_status_report(config: &FleetConfig, lane: &str) -> FleetReport {
    live_status(config, Some(&[lane.to_owned()]), Some(lane), false)
}

#[implements("FR-034-AC-17", "FR-058-AC-4")]
fn live_status(
    config: &FleetConfig,
    selected: Option<&[String]>,
    exact_lane: Option<&str>,
    cache_only_activity: bool,
) -> FleetReport {
    let series: Option<std::sync::Arc<dyn SeriesSource>> =
        config.prometheus_url.as_ref().map(|url| {
            match live::PromHttp::new(url, config.host_timeout) {
                Ok(query) => std::sync::Arc::new(live::PrometheusSeries { query })
                    as std::sync::Arc<dyn SeriesSource>,
                Err(error) => std::sync::Arc::new(live::UnavailablePrometheus(error.to_string())),
            }
        });
    let relay = live::read_selected(config.host_timeout, selected);
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        });
    let mut report = status_for(
        config,
        &Sources { relay, series },
        now_ms,
        exact_lane,
        cache_only_activity,
    );
    apply_program_facts(&mut report, config, &RelayOpenPrRecords);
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
    /// A verified caller that is not the program's minder (its coordinator) ran `fleet tick`; no
    /// source was read and the ledger was not opened.
    #[error("not_coordinator: {0}")]
    NotCoordinator(String),
    /// `fleet tick` could not verify its caller, or a caller with no session named no
    /// `fleet_tick` cadence job with `--scheduled-job`; no source was read and the ledger was not
    /// opened.
    #[error("caller_unresolved: {0}")]
    CallerUnresolved(String),
    /// No registered program uses the caller's Herdr workspace, and none was named.
    #[error("{message}")]
    NoProgram {
        /// The caller's Herdr workspace.
        workspace: String,
        /// The full diagnostic.
        message: String,
    },
}

/// A source that could not be read; the text is the defect reason.
#[derive(Clone, Debug, Eq, PartialEq, ThisError)]
#[error("{0}")]
pub struct SourceError(pub String);
