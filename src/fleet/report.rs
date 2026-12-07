// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Source traits, the report model and the builder that joins the sources on the lane address.

use super::classify::{ClassKind, Evidence, HookEvent, HookKind, LaneInput, Thresholds, age};
use super::config::{
    DEFAULT_CONTRADICTION_WINDOW, RELAY_DEFAULT_MAX_TOOL_RUNTIME, RELAY_DEFAULT_NO_EVENTS_AFTER,
    RELAY_DEFAULT_WORKING_WINDOW,
};
use super::live::series;
use super::{FleetConfig, SourceError};
use ix_trace_rs::implements;
use relay_core::fleet::{HostLaneList, fleet_registry};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

/// Version of the JSON evidence schema.
pub const SCHEMA_VERSION: u32 = 3;

/// One relay registration, reduced to what classification reads.
#[derive(Clone, Debug)]
pub struct RegInfo {
    /// `server:workspace:tab`.
    pub addr: String,
    /// The relay queue identity of the session.
    pub queue: String,
    /// Verified harness session id, when the relay registration includes one.
    pub session_id: Option<String>,
    /// Relay-clock milliseconds the registration was last seen.
    pub last_seen_ms: i64,
    /// Whether a herdr pane hosts it.
    pub has_pane: bool,
}

/// One activity event from the relay stream or last-activity hash.
#[derive(Clone, Debug)]
pub struct RawEvent {
    /// Lane address.
    pub addr: String,
    /// Harness session identifier copied from the relay event's `session` field.
    /// This is the transcript identifier when present; it is never inferred from `addr`.
    pub transcript_id: Option<String>,
    /// Configured role copied from the relay event's `role` field on `session_start` events.
    pub session_role: Option<String>,
    /// Event.
    pub event: HookEvent,
}

/// Parses a stored relay activity event (`addr`, `server_ms`, `kind`); `None` when unreadable.
#[implements("FR-039-AC-14", "FR-053-AC-1", "FR-053-AC-10")]
pub fn parse_event(json: &str) -> Option<RawEvent> {
    super::contract::relay::event(json, 0).ok()
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    #[test]
    fn covered_hosts_come_from_the_registry_with_config_hosts_as_optional_extra() {
        let host = |name: &str, lanes| HostSummary {
            host: name.to_owned(),
            lanes,
            working: 0,
            not_working: lanes,
        };
        let mut report = finish(1, Vec::new(), Vec::new());
        report.hosts = vec![host("host-a", 2), host("host-c", 1)];

        assert_eq!(covered_hosts(&report, &[]), ["host-a", "host-c"]);
        let extra = ["Host-d".to_owned(), "HOST-A".to_owned()];
        assert_eq!(
            covered_hosts(&report, &extra),
            ["host-a", "host-c", "host-d"]
        );
    }

    fn lane_row(class: ClassKind, reason: Option<&str>) -> LaneRow {
        LaneRow {
            activity: None,
            lane: "host-a:team:lane".to_owned(),
            session_id: None,
            state_evidence: None,
            host: "host-a".to_owned(),
            class,
            reason: reason.map(str::to_owned),
            stale_order: false,
            contradictions: Vec::new(),
            state_age_secs: Some(10),
            last_event_ms: Some(990),
            evidence: Vec::new(),
            compile_seconds: None,
            focus: None,
            lane_focus: None,
            pause: None,
            thresholds_defaulted: false,
            schema_version: SCHEMA_VERSION,
        }
    }

    fn defect(kind: DefectKind, source: &str, lane: Option<&str>, reason: &str) -> Defect {
        Defect {
            kind,
            source: source.to_owned(),
            host: Some("host-a".to_owned()),
            lane: lane.map(str::to_owned),
            reason: reason.to_owned(),
            observed_ms: 1_000,
            first_seen_ms: None,
        }
    }

    #[trace("FR-034-AC-37")]
    #[test]
    fn contradiction_window_uses_the_named_default_threshold() {
        let (resolved, _) = thresholds(None, &FleetConfig::default());
        assert_eq!(
            resolved.contradiction_window,
            Some(DEFAULT_CONTRADICTION_WINDOW)
        );
        assert_eq!(DEFAULT_CONTRADICTION_WINDOW, Duration::from_secs(120));
    }

    #[trace("FR-034-AC-17", "FR-034-AC-38")]
    #[test]
    fn informational_history_is_a_notice_and_does_not_fail_a_determined_report() {
        let mut report = finish(
            1_000,
            vec![lane_row(ClassKind::Idle, Some("turn_closed_no_owned_work"))],
            vec![defect(
                DefectKind::PartialHistory,
                "relay.receipts",
                None,
                "history expired before the retention boundary",
            )],
        );
        crate::fleet::activity::refresh_state_defects(&mut report);

        assert!(report.complete);
        assert_eq!(report.coverage(), Coverage::Complete);
        assert!(report.defects.is_empty());
        assert_eq!(report.notices.len(), 1);
        assert_eq!(report.notices[0].kind, DefectKind::PartialHistory);
    }

    #[trace("FR-034-AC-17", "FR-034-AC-38", "FR-034-AC-41")]
    #[test]
    fn unreadable_primary_source_keeps_the_run_incomplete() {
        let mut report = finish(
            1_000,
            vec![lane_row(ClassKind::Unknown, Some("turn"))],
            vec![defect(
                DefectKind::UnreadableSource,
                "ixbuild",
                Some("host-a:team:lane"),
                "contract_violation source=ixbuild rule=ixbuild_owner_shape",
            )],
        );
        crate::fleet::activity::refresh_state_defects(&mut report);

        assert!(!report.complete);
        assert_eq!(report.coverage(), Coverage::Partial);
        assert!(report.defects.iter().any(|item| {
            item.kind == DefectKind::UnreadableSource
                && item.source == "ixbuild"
                && item.reason.contains("ixbuild_owner_shape")
        }));
    }

    #[trace("FR-034-AC-35")]
    #[test]
    fn an_idle_lane_with_an_unread_turn_keeps_an_unknown_lane_defect() {
        let mut report = finish(
            1_000,
            vec![
                lane_row(ClassKind::Idle, Some("turn_unknown_no_owned_work")),
                lane_row(ClassKind::Idle, Some("turn_closed_no_owned_work")),
            ],
            Vec::new(),
        );
        crate::fleet::activity::refresh_state_defects(&mut report);
        assert_eq!(report.defects.len(), 1);
        assert_eq!(report.defects[0].kind, DefectKind::UnknownLane);
        assert!(
            report.defects[0]
                .reason
                .contains("turn_unknown_no_owned_work")
        );
        assert!(!report.complete);
    }

    #[trace("FR-034-AC-17", "FR-034-AC-38")]
    #[test]
    fn contradiction_is_a_lane_defect_and_keeps_the_run_incomplete() {
        let mut row = lane_row(ClassKind::Unknown, Some("contradiction"));
        row.contradictions.push(Evidence {
            item: "turn says closed but pane shows current execution".to_owned(),
            ts_ms: Some(990),
            source: "pane".to_owned(),
        });
        let mut report = finish(1_000, vec![row], Vec::new());
        crate::fleet::activity::refresh_state_defects(&mut report);

        assert!(!report.complete);
        assert_eq!(report.coverage(), Coverage::Partial);
        assert_eq!(report.defects.len(), 1);
        assert_eq!(report.defects[0].kind, DefectKind::Contradiction);
        assert_eq!(report.defects[0].lane.as_deref(), Some("host-a:team:lane"));
    }

    #[trace("FR-039-AC-14")]
    #[test]
    fn parse_event_copies_only_the_authoritative_session_field_as_transcript_id() {
        let event = parse_event(
            r#"{"addr":"test-server:test-workspace:test-minder","server_ms":42,"kind":"prompt","session":"opaque-session-id"}"#,
        )
        .expect("well-formed relay prompt event");

        assert_eq!(event.transcript_id.as_deref(), Some("opaque-session-id"));
        assert_eq!(event.session_role, None);
        assert_eq!(event.addr, "test-server:test-workspace:test-minder");
        assert_eq!(event.event.kind, HookKind::Prompt);
    }

    #[trace("FR-039-AC-14")]
    #[test]
    fn parse_event_copies_configured_role_from_session_start_only() {
        let event = parse_event(
            r#"{"addr":"test-server:test-workspace:test-coder","server_ms":41,"kind":"session_start","session":"opaque-session-id","role":"coder"}"#,
        )
        .expect("well-formed relay session-start event");

        assert_eq!(event.session_role.as_deref(), Some("coder"));
        assert_eq!(event.transcript_id.as_deref(), Some("opaque-session-id"));
    }

    #[trace("FR-039-AC-14")]
    #[test]
    fn parse_event_does_not_infer_transcript_id_from_address() {
        let event = parse_event(
            r#"{"addr":"test-server:test-workspace:test-minder","server_ms":42,"kind":"prompt"}"#,
        )
        .expect("well-formed relay prompt event without a session field");

        assert_eq!(event.transcript_id, None);
    }
}

/// Everything read from the relay in one pass.
#[derive(Clone, Debug, Default)]
pub struct RelaySnapshot {
    /// Fresh watcher-reported metrics publication failures, by host.
    pub metrics_failures: BTreeMap<String, String>,
    /// An unavailable optional watcher-health read is a notice and does not change lane state.
    pub metrics_health_error: Option<String>,
    /// Bounded errors from relay subreads whose failure does not erase the lane registry.
    pub source_errors: BTreeMap<String, String>,
    /// A Redis timeout made the relay connection unsafe to reuse.
    pub connection_untrusted: bool,
    /// Relay server time, Unix milliseconds.
    pub now_ms: i64,
    /// Leased per-host lane lists.
    pub lists: Vec<HostLaneList>,
    /// Lane lists that did not decode.
    pub unreadable_lists: usize,
    /// Relay registrations.
    pub registrations: Vec<RegInfo>,
    /// Activity events, stream and last-activity records.
    pub events: Vec<RawEvent>,
    /// Stored events that did not parse.
    pub unreadable_events: usize,
    /// One reason per registration that could not become a lane address.
    pub registration_defects: Vec<String>,
    /// Decodable historical registrations lacking verified routing evidence.
    pub stale_registrations: Vec<String>,
    /// The activity stream is absent or empty.
    pub activity_absent: bool,
    /// The bounded relay activity read reached its event cap, so history may be incomplete.
    pub activity_stream_capped: bool,
    /// No host lane list exists.
    pub lane_registry_absent: bool,
    /// Operator pauses in force at `now_ms`, keyed by lower-case lane address (FR-076).
    pub lane_pauses: BTreeMap<String, relay_work_wire::LanePauseRecord>,
    /// Lane focus records set by the session now registered at the lane, keyed by lower-case
    /// lane address; the private summary is dropped (FR-057).
    pub lane_focuses: BTreeMap<String, relay_work_wire::LaneFocus>,
    /// Hook events with working directory and branch, from the same activity stream read, keyed
    /// by lower-case lane address (FR-037).
    pub focus_events: BTreeMap<String, Vec<super::focus::FocusEvent>>,
}

/// The relay `ix.fleet.config` values of one host.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RelayConfig {
    /// `working_window`.
    pub working_window: Option<Duration>,
    /// `max_tool_runtime`.
    pub max_tool_runtime: Option<Duration>,
    /// `no_events_after`.
    pub no_events_after: Option<Duration>,
}

/// One `ix_fleet_probe_ok{host,source}` reading.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProbeReading {
    /// Probe source.
    pub source: String,
    /// Whether it read.
    pub ok: bool,
    /// Bounded watcher failure class and safe explanation, when supplied.
    pub failure: Option<String>,
}

/// One host's watcher series.
#[derive(Clone, Debug, Default)]
pub struct HostSeries {
    /// The watcher-reported busy ratio for the host.
    pub busy_ratio: Option<f64>,
    /// Why the busy ratio could not be used even though the series was readable.
    pub busy_ratio_error: Option<String>,
    /// Age of the busy ratio sample, independently of the relay configuration series.
    pub busy_sample_age: Option<Duration>,
    /// Lane (lower case) to relay-resolved blocked reason.
    pub blocked: BTreeMap<String, String>,
    /// Lane (lower case) to the blocked gauge's own sample time.
    pub blocked_observed_at: BTreeMap<String, u64>,
    /// Probe readings.
    pub probes: Vec<ProbeReading>,
    /// Relay thresholds.
    pub config: RelayConfig,
    /// Cumulative compile seconds per lane (lower case).
    pub compile_seconds: BTreeMap<String, f64>,
    /// Age of the newest pushed sample, if any series exists.
    pub sample_age: Option<Duration>,
    /// Series that returned nothing for this host.
    pub absent: Vec<String>,
}

impl HostSeries {
    /// Explains conditional blocked-series absence using the always-published watcher series.
    #[implements("FR-034-AC-20")]
    pub(crate) fn blocked_telemetry(&self, config: &FleetConfig) -> String {
        let watcher =
            if self.probes.is_empty() || self.absent.iter().any(|name| name == series::CONFIG) {
                "unavailable"
            } else if self
                .sample_age
                .is_some_and(|age| age <= config.push_interval.saturating_mul(2))
            {
                "recent"
            } else {
                "stale_or_undated"
            };
        format!(
            "{}: blocked_lanes={}; watcher={watcher}; absence is conclusive only with recent watcher telemetry",
            series::LANE_BLOCKED,
            self.blocked.len()
        )
    }
}

/// An order whose `AckExpired` receipt the relay recorded (FR-067, FR-071). The relay applies the
/// order deadline; ix-board recomputes none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpiredOrder {
    /// Recipient lane address.
    pub addr: String,
    /// Whether a `Delivered` receipt exists; `false` is `timed_out`.
    pub delivered: bool,
    /// The order's original message identity.
    pub order_id: String,
    /// Relay enqueue time, Unix milliseconds.
    pub enqueued_at_ms: i64,
    /// The ticket the order expected its recipient to take up.
    pub expect_ticket: Option<String>,
}

/// An `AckExpired` receipt whose recipient queue has no registered lane address.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnresolvedOrder {
    /// Relay-recorded expiry time.
    pub expired_at_ms: i64,
    /// The order's original message identity.
    pub order_id: String,
    /// The recipient queue identity the receipt names.
    pub target: String,
}

/// What one read of the relay receipt history found.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReceiptRead {
    /// Typed retained-window proof; absent in unread or legacy observations.
    /// Historical gaps are separate from bounded completeness.
    pub retained_order_coverage: Option<super::RetainedOrderCoverage>,
    /// Complete retained typed order rows, including acted transport receipts; activity alone
    /// does not establish expected-ticket uptake or ticket disposition.
    pub retained_orders: Vec<relay_core::receipts::OrderState>,
    /// Named coverage limits from the retained order index.
    pub unread_coverage_limits: Vec<String>,
    /// Retained orders with no recipient activity recorded after delivery.
    pub unread_orders: Vec<relay_core::receipts::OrderState>,
    /// Orders with a recorded `AckExpired` receipt, per lane address.
    pub orders: Vec<ExpiredOrder>,
    /// Expired orders whose recipient has no lane address.
    pub unresolved: Vec<UnresolvedOrder>,
    /// The relay says qualifying expired orders may be missing from `orders` (more exist than it
    /// returned, its scan bound was hit or its index dropped live rows).
    pub truncated: bool,
    /// Rows the relay could not decode; they are not in `orders`.
    pub skipped: u64,
    /// The relay has not run its first expiry scan, so it lists no order yet.
    pub index_not_started: bool,
}

/// Watcher series by host (Prometheus HTTP API).
pub trait SeriesSource: Send + Sync {
    /// Reads one host's series.
    ///
    /// # Errors
    ///
    /// The reason the host could not be read.
    fn host_series(&self, host: &str) -> Result<HostSeries, SourceError>;
}

/// The FR-035 order receipts (`Acted`, `AckExpired`) read from the relay.
pub trait OrderReceipts {
    /// The orders with a recorded `AckExpired` receipt and the limits of the history read.
    ///
    /// # Errors
    ///
    /// The reason the receipts could not be read.
    fn expired_orders(&self) -> Result<ReceiptRead, SourceError>;
}

/// Every source a report reads.
pub struct Sources<'a> {
    /// The relay read, or why it failed.
    pub relay: Result<RelaySnapshot, SourceError>,
    /// Watcher series; `None` when no Prometheus URL is configured.
    pub series: Option<Arc<dyn SeriesSource>>,
    /// Order receipts.
    pub receipts: &'a dyn OrderReceipts,
}

/// Why a row or source is incomplete.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DefectKind {
    /// A configured lane has no registry record.
    MissingLane,
    /// A configured host has no lanes.
    MissingHost,
    /// A registered lane whose last state was not quiet emitted no event for `no_events_after`.
    NoEvents,
    /// The relay has no activity stream, so no lane has hook evidence.
    RelayActivityAbsent,
    /// The relay has no host lane list.
    LaneRegistryAbsent,
    /// A queried Prometheus series returned nothing on any host.
    SeriesAbsent,
    /// Prometheus is readable but the always-present series are absent under the assumed names.
    SeriesNamingUnverified,
    /// A host never published a lane list.
    HostLaneListAbsent,
    /// A host has registered lanes but no hook event from any of them.
    HostHookEventsAbsent,
    /// A source is older than twice its push interval.
    StaleSource,
    /// The relay and ix-board clocks differ by more than `max_clock_skew`.
    ClockSkew,
    /// A source or probe could not be read.
    UnreadableSource,
    /// Optional relay watcher health could not be read; lane state remains usable.
    RelayMetricsUnavailable,
    /// A stored registration cannot establish a verified lane identity.
    StaleRegistration,
    /// An expired order names a destination absent from the verified registry.
    DestinationGone,
    /// Receipt history is readable but has named coverage limitations.
    PartialHistory,
    /// An order has no recipient activity after the configured age.
    UnreadOrder,
    /// A lane's host registry lease expired.
    StaleHostRegistry,
    /// The fleet ledger could not be opened or written; the rest of the report stands.
    LedgerUnwritable,
    /// A lane's primary evidence cannot establish a class.
    UnknownLane,
    /// Conflicting evidence prevents a trusted lane class.
    Contradiction,
    /// A lane is known to have only closed-pane history.
    ClosedPaneHistory,
    /// The lane focus record names one ticket and the lane's branch names another.
    FocusMismatch,
}

impl DefectKind {
    /// Whether a defect of this kind, naming a lane, is missing evidence for that lane: the
    /// lane is investigated and is never pushed work on its account.
    #[must_use]
    #[implements("FR-038-AC-10")]
    pub const fn is_lane_evidence(self) -> bool {
        matches!(
            self,
            Self::NoEvents | Self::MissingLane | Self::StaleSource | Self::UnreadableSource
        )
    }
}

/// A source-defect row.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Defect {
    /// Defect kind.
    pub kind: DefectKind,
    /// Source naming the defect.
    pub source: String,
    /// Host, if the defect is per host.
    pub host: Option<String>,
    /// Lane, if the defect is per lane.
    pub lane: Option<String>,
    /// Why.
    pub reason: String,
    /// Relay server time of the run that observed it.
    pub observed_ms: i64,
    /// Relay server time of the run that first observed it, from the ledger; absent when the
    /// ledger could not be written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_seen_ms: Option<i64>,
}

impl Defect {
    /// Whether this is a lane-scoped evidence defect naming `lane` (case-insensitive).
    #[must_use]
    #[implements("FR-038-AC-10")]
    pub fn is_lane_evidence_for(&self, lane: &str) -> bool {
        self.kind.is_lane_evidence()
            && self
                .lane
                .as_deref()
                .is_some_and(|named| named.eq_ignore_ascii_case(lane))
    }
}

/// One lane row.
#[derive(Clone, Debug, Serialize)]
pub struct LaneRow {
    /// Independently verified activity evidence (absent for legacy library builders).
    pub activity: Option<super::activity::Activity>,
    /// Lane address.
    pub lane: String,
    /// Relay registration session id for probe binding; excluded from the status wire format.
    #[serde(skip)]
    pub session_id: Option<String>,
    /// Relay-side classification inputs retained only until the host evidence is joined.
    #[serde(skip)]
    pub state_evidence: Option<super::state::LaneContext>,
    /// Host.
    pub host: String,
    /// Class.
    pub class: ClassKind,
    /// Class reason, for example `dialog` in `BLOCKED(dialog)`.
    pub reason: Option<String>,
    /// An expired order is a flag and never replaces the lane class.
    pub stale_order: bool,
    /// Contradictions that downgraded IDLE or STUCK.
    pub contradictions: Vec<Evidence>,
    /// Age of the newest event, seconds on the relay clock.
    pub state_age_secs: Option<u64>,
    /// Relay server time of the newest event.
    pub last_event_ms: Option<i64>,
    /// Evidence items used.
    pub evidence: Vec<Evidence>,
    /// Cumulative compile seconds, when the series reported it.
    pub compile_seconds: Option<f64>,
    /// The focus derived from the lane's hook events (FR-037), when the lane has any.
    pub focus: Option<String>,
    /// The relay lane focus record of the session now at the lane, without its summary.
    pub lane_focus: Option<relay_work_wire::LaneFocus>,
    /// The operator pause in force, when the row is `PAUSED`.
    pub pause: Option<relay_work_wire::LanePauseRecord>,
    /// The class used the documented relay defaults because the relay thresholds were not read.
    pub thresholds_defaulted: bool,
    /// Evidence schema version.
    pub schema_version: u32,
}

/// Capacity figures of one host: lanes total, working, and not working (UNREACHABLE counts as
/// not working).
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct HostSummary {
    /// Host.
    pub host: String,
    /// Lanes registered on the host.
    pub lanes: usize,
    /// Lanes classed WORKING.
    pub working: usize,
    /// Every other lane, including UNREACHABLE.
    pub not_working: usize,
}

/// How completely a run read the fleet.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Coverage {
    /// No defect.
    Complete,
    /// Defects, with rows.
    Partial,
    /// Defects and no row.
    Failed,
}

/// The `fleet status` report.
#[derive(Clone, Debug, Serialize)]
pub struct FleetReport {
    /// Evidence schema version.
    pub schema_version: u32,
    /// `true` when every lane has a determined class and no required source failed.
    pub complete: bool,
    /// Relay server time of the run, Unix milliseconds.
    pub run_ms: i64,
    /// One row per registered lane.
    pub rows: Vec<LaneRow>,
    /// Per-host capacity figures.
    pub hosts: Vec<HostSummary>,
    /// Source defects.
    pub defects: Vec<Defect>,
    /// Classified permanent or informational conditions that do not make lane state untrustworthy.
    pub notices: Vec<Defect>,
    /// Usable per-host busy ratios retained from the same bounded read as the status report.
    #[serde(skip)]
    pub host_busy: BTreeMap<String, f64>,
    /// The relay could not be read, so `run_ms` is the host clock, not relay time. Not part of
    /// the wire report.
    #[serde(skip)]
    pub relay_unavailable: bool,
}

impl FleetReport {
    /// Records an informational condition without changing coverage or the exit status.
    #[implements("FR-034-AC-17")]
    pub fn add_notice(
        &mut self,
        kind: DefectKind,
        source: &str,
        host: Option<String>,
        lane: Option<String>,
        reason: String,
    ) {
        self.notices.push(Defect {
            kind,
            source: source.to_owned(),
            host,
            lane,
            reason,
            observed_ms: self.run_ms,
            first_seen_ms: None,
        });
        self.notices.sort();
    }

    /// Records a source defect without misclassifying it as a ledger write failure.
    pub fn add_unreadable_source(&mut self, source: &str, reason: String) {
        self.defects.push(Defect {
            kind: DefectKind::UnreadableSource,
            source: source.to_owned(),
            host: None,
            lane: None,
            reason,
            observed_ms: self.run_ms,
            first_seen_ms: None,
        });
        self.defects.sort();
        self.complete = false;
    }

    /// Keep a source failure attributable to its observed lane for scoped consumers.
    #[implements("FR-034-AC-24", "FR-054-AC-2")]
    pub fn add_unreadable_lane_source(&mut self, source: &str, lane: &str, reason: String) {
        self.defects.push(Defect {
            kind: DefectKind::UnreadableSource,
            source: source.to_owned(),
            host: lane.split(':').next().map(str::to_owned),
            lane: Some(lane.to_owned()),
            reason,
            observed_ms: self.run_ms,
            first_seen_ms: None,
        });
        self.defects.sort();
        self.complete = false;
    }

    /// Adds the `ledger_unwritable` defect for a run whose ledger write failed.
    pub fn add_ledger_defect(&mut self, reason: String) {
        self.defects.push(Defect {
            kind: DefectKind::LedgerUnwritable,
            source: "ledger".to_owned(),
            host: None,
            lane: None,
            reason,
            observed_ms: self.run_ms,
            first_seen_ms: None,
        });
        self.defects.sort();
        self.complete = false;
    }

    /// The coverage that sets the exit status.
    #[implements("FR-034-AC-17")]
    pub fn coverage(&self) -> Coverage {
        if self.complete
            && self.defects.is_empty()
            && self
                .rows
                .iter()
                .all(|row| !matches!(row.class, ClassKind::Unknown | ClassKind::Unreachable))
        {
            Coverage::Complete
        } else if self.rows.is_empty() {
            Coverage::Failed
        } else {
            Coverage::Partial
        }
    }
}

/// The hosts a run covers: every host that has lanes in the relay registry, plus the optional
/// `[fleet] hosts` extras, lower-cased and sorted. `[fleet] hosts` is not required.
#[must_use]
pub fn covered_hosts(report: &FleetReport, extra: &[String]) -> Vec<String> {
    let mut hosts: BTreeSet<String> = report.hosts.iter().map(|h| h.host.to_lowercase()).collect();
    hosts.extend(extra.iter().map(|h| h.to_lowercase()));
    hosts.into_iter().collect()
}

fn host_of(addr: &str) -> String {
    addr.split(':').next().unwrap_or(addr).to_lowercase()
}

type HostReads = BTreeMap<String, Result<HostSeries, SourceError>>;

fn host_series_stale_after(config: &FleetConfig) -> Duration {
    config.push_interval.saturating_mul(2)
}

fn usable_busy_ratio(
    series: &HostSeries,
    config: &FleetConfig,
) -> Result<f64, (DefectKind, String)> {
    if let Some(reason) = &series.busy_ratio_error {
        return Err((DefectKind::UnreadableSource, reason.clone()));
    }
    let Some(ratio) = series.busy_ratio else {
        return Err((
            DefectKind::UnreadableSource,
            "ix_fleet_host_busy_ratio has no sample".to_owned(),
        ));
    };
    let Some(age) = series.busy_sample_age else {
        return Err((
            DefectKind::StaleSource,
            "busy ratio sample age is unavailable".to_owned(),
        ));
    };
    if age > host_series_stale_after(config) {
        return Err((
            DefectKind::StaleSource,
            format!("busy ratio sample is {}s old", age.as_secs()),
        ));
    }
    Ok(ratio)
}

/// Reads every host in parallel, each bounded by `timeout`; a host that misses it is an error.
fn read_hosts(
    series: &Arc<dyn SeriesSource>,
    hosts: &BTreeSet<String>,
    timeout: Duration,
) -> HostReads {
    let (tx, rx) = mpsc::channel();
    for host in hosts {
        let (tx, series, host) = (tx.clone(), Arc::clone(series), host.clone());
        std::thread::spawn(move || {
            let result = series.host_series(&host);
            let _ = tx.send((host, result));
        });
    }
    drop(tx);
    let started = Instant::now();
    let mut reads = HostReads::new();
    while reads.len() < hosts.len() {
        let left = timeout.saturating_sub(started.elapsed());
        match rx.recv_timeout(left) {
            Ok((host, result)) => {
                reads.insert(host, result);
            }
            Err(_) => break,
        }
    }
    for host in hosts {
        reads.entry(host.clone()).or_insert_with(|| {
            Err(SourceError(format!(
                "read exceeded the {}s host bound",
                timeout.as_secs()
            )))
        });
    }
    reads
}

struct Ctx<'a> {
    now_ms: i64,
    defects: Vec<Defect>,
    cfg: &'a FleetConfig,
}

impl Ctx<'_> {
    fn defect(
        &mut self,
        kind: DefectKind,
        source: &str,
        host: Option<&str>,
        lane: Option<&str>,
        reason: impl Into<String>,
    ) {
        self.defects.push(Defect {
            kind,
            source: source.to_owned(),
            host: host.map(str::to_owned),
            lane: lane.map(str::to_owned),
            reason: reason.into(),
            observed_ms: self.now_ms,
            first_seen_ms: None,
        });
    }
}

#[implements("FR-034-AC-9")]
fn host_defects(ctx: &mut Ctx<'_>, host: &str, read: &Result<HostSeries, SourceError>) {
    match read {
        Err(error) => ctx.defect(
            DefectKind::UnreadableSource,
            "prometheus",
            Some(host),
            None,
            error.0.clone(),
        ),
        Ok(series) => {
            let stale_after = host_series_stale_after(ctx.cfg);
            match series.sample_age {
                None => ctx.defect(
                    DefectKind::StaleSource,
                    "prometheus",
                    Some(host),
                    None,
                    "no series pushed within the lookback",
                ),
                Some(sample_age) if sample_age > stale_after => ctx.defect(
                    DefectKind::StaleSource,
                    "prometheus",
                    Some(host),
                    None,
                    format!("newest sample is {}s old", sample_age.as_secs()),
                ),
                Some(_) => {}
            }
            if let Err((kind, reason)) = usable_busy_ratio(series, ctx.cfg) {
                ctx.defect(kind, "prometheus.host_busy", Some(host), None, reason);
            }
            probe_defects(ctx, host, series);
            let c = series.config;
            if c.working_window.is_none()
                || c.max_tool_runtime.is_none()
                || c.no_events_after.is_none()
            {
                ctx.defect(
                    DefectKind::UnreadableSource,
                    "prometheus",
                    Some(host),
                    None,
                    "relay thresholds (ix.fleet.config) not reported; documented defaults used",
                );
            }
        }
    }
}

#[implements("FR-034-AC-9", "FR-034-AC-19")]
fn probe_defects(ctx: &mut Ctx<'_>, host: &str, series: &HostSeries) {
    for probe in series.probes.iter().filter(|probe| !probe.ok) {
        ctx.defect(
            DefectKind::UnreadableSource,
            &format!("probe:{}", probe.source),
            Some(host),
            None,
            probe
                .failure
                .as_deref()
                .unwrap_or("ix_fleet_probe_ok is 0 (watcher supplied no error detail)"),
        );
    }
}

/// Run-level defects for a source that is absent rather than failing.
#[implements("FR-034-AC-17", "FR-034-AC-42", "FR-034-AC-43")]
fn absence_defects(ctx: &mut Ctx<'_>, relay: &RelaySnapshot, reads: &HostReads) {
    if let Some(reason) = &relay.metrics_health_error {
        ctx.defect(
            DefectKind::RelayMetricsUnavailable,
            "relay.metrics_unavailable",
            None,
            None,
            reason.clone(),
        );
    }
    if !relay.source_errors.is_empty() {
        let reason = relay
            .source_errors
            .iter()
            .map(|(source, reason)| format!("{source}: {reason}"))
            .collect::<Vec<_>>()
            .join("; ");
        ctx.defect(DefectKind::UnreadableSource, "relay", None, None, reason);
    }
    if relay.lane_registry_absent {
        ctx.defect(
            DefectKind::LaneRegistryAbsent,
            "relay.registry",
            None,
            None,
            "no host lane list exists; no watcher has published its lanes",
        );
    }
    if relay.activity_absent {
        ctx.defect(
            DefectKind::RelayActivityAbsent,
            "relay.activity",
            None,
            None,
            "the activity stream is absent or empty; no lane has hook evidence",
        );
    }
    for reason in &relay.registration_defects {
        ctx.defect(
            DefectKind::UnreadableSource,
            "relay.registrations",
            None,
            None,
            reason.clone(),
        );
    }
    for reason in &relay.stale_registrations {
        ctx.defect(
            DefectKind::StaleRegistration,
            "relay.registrations",
            None,
            None,
            reason.clone(),
        );
    }
    let read: Vec<&HostSeries> = reads.values().filter_map(|r| r.as_ref().ok()).collect();
    if read.is_empty() {
        return;
    }
    // The always-present series prove the naming scheme: when neither exists on any readable
    // host, the names are suspect, and one defect says so instead of a row per series.
    let always = [series::PROBE_OK, series::CONFIG];
    let missing = |name: &str| read.iter().all(|s| s.absent.iter().any(|a| a == name));
    let naming_unverified = always.iter().all(|name| missing(name));
    if naming_unverified {
        ctx.defect(
            DefectKind::SeriesNamingUnverified,
            "prometheus",
            None,
            None,
            format!(
                "Prometheus is readable but none of {} exists; the assumed OTLP translation of \
                 the series names may be wrong",
                always.join(", ")
            ),
        );
    }
    let mut names: BTreeSet<&String> = BTreeSet::new();
    for series in &read {
        names.extend(series.absent.iter());
    }
    for name in names {
        if naming_unverified && always.contains(&name.as_str()) {
            continue;
        }
        if read.iter().all(|series| series.absent.contains(name)) {
            ctx.defect(
                DefectKind::SeriesAbsent,
                "prometheus",
                None,
                None,
                format!("series {name} returned nothing on any host"),
            );
        }
    }
}

/// Lanes whose host list lease lapsed, whatever a registration says.
fn lease_lapsed(relay: &RelaySnapshot, addr: &str) -> bool {
    let host = host_of(addr);
    let lowered = addr.to_lowercase();
    let listed = |list: &&HostLaneList| list.lanes.iter().any(|l| l.to_lowercase() == lowered);
    let lapsed_host = relay
        .lists
        .iter()
        .any(|l| l.machine.as_str().to_lowercase() == host && l.expired(relay.now_ms));
    lapsed_host
        && !relay
            .lists
            .iter()
            .filter(listed)
            .any(|l| !l.expired(relay.now_ms))
}

/// Resolves each threshold: the relay value, else the documented relay default. The flag is
/// `true` when any default was used.
#[implements("FR-034-AC-9", "FR-034-AC-37")]
fn thresholds(series: Option<&HostSeries>, cfg: &FleetConfig) -> (Thresholds, bool) {
    let relay = series.map(|s| s.config).unwrap_or_default();
    let defaulted = relay.working_window.is_none()
        || relay.max_tool_runtime.is_none()
        || relay.no_events_after.is_none();
    (
        Thresholds {
            working_window: Some(relay.working_window.unwrap_or(RELAY_DEFAULT_WORKING_WINDOW)),
            max_tool_runtime: Some(
                relay
                    .max_tool_runtime
                    .unwrap_or(RELAY_DEFAULT_MAX_TOOL_RUNTIME),
            ),
            no_events_after: Some(
                relay
                    .no_events_after
                    .unwrap_or(RELAY_DEFAULT_NO_EVENTS_AFTER),
            ),
            loop_stops: cfg.loop_stops,
            dead_after: cfg.dead_after,
            stuck_after: Duration::from_secs(cfg.activity.working_without_progress_secs),
            max_clock_skew: cfg.max_clock_skew,
            contradiction_window: Some(DEFAULT_CONTRADICTION_WINDOW),
        },
        defaulted,
    )
}

/// Builds the report: one row per registered lane, plus source defects.
#[implements(
    "FR-034-AC-9",
    "FR-034-AC-29",
    "FR-034-AC-22",
    "FR-034-AC-32",
    "FR-034-AC-20",
    "FR-034-AC-42",
    "FR-034-AC-43"
)]
pub fn build_report(cfg: &FleetConfig, sources: &Sources<'_>, local_now_ms: i64) -> FleetReport {
    let relay = match &sources.relay {
        Ok(relay) => relay,
        Err(error) => {
            let mut ctx = Ctx {
                now_ms: local_now_ms,
                defects: Vec::new(),
                cfg,
            };
            ctx.defect(
                DefectKind::UnreadableSource,
                "relay",
                None,
                None,
                error.0.clone(),
            );
            let mut report = finish(local_now_ms, Vec::new(), ctx.defects);
            report.relay_unavailable = true;
            return report;
        }
    };
    let mut ctx = Ctx {
        now_ms: relay.now_ms,
        defects: Vec::new(),
        cfg,
    };
    let skew = relay.now_ms.abs_diff(local_now_ms);
    if skew > u64::try_from(cfg.max_clock_skew.as_millis()).unwrap_or(u64::MAX) {
        ctx.defect(
            DefectKind::ClockSkew,
            "relay",
            None,
            None,
            format!("relay and local clocks differ by {skew}ms"),
        );
    }
    if relay.unreadable_lists > 0 {
        ctx.defect(
            DefectKind::UnreadableSource,
            "relay.registry",
            None,
            None,
            format!("{} host lane lists did not decode", relay.unreadable_lists),
        );
    }
    if relay.unreadable_events > 0 {
        ctx.defect(
            DefectKind::UnreadableSource,
            "relay.activity",
            None,
            None,
            format!("{} stored events did not parse", relay.unreadable_events),
        );
    }
    let registrations: Vec<String> = relay.registrations.iter().map(|r| r.addr.clone()).collect();
    let registry = fleet_registry(&relay.lists, &registrations, relay.now_ms);
    let lane_hosts: BTreeSet<String> = registry.iter().map(|l| host_of(&l.address)).collect();
    for host in cfg.hosts.iter().map(|h| h.to_lowercase()) {
        if !lane_hosts.contains(&host) {
            ctx.defect(
                DefectKind::MissingHost,
                "relay.registry",
                Some(&host),
                None,
                "configured host has no lanes",
            );
        }
    }
    let registered: BTreeSet<String> = registry.iter().map(|l| l.address.to_lowercase()).collect();
    for lane in &cfg.lanes {
        if !registered.contains(&lane.to_lowercase()) {
            ctx.defect(
                DefectKind::MissingLane,
                "relay.registry",
                Some(&host_of(lane)),
                Some(lane),
                "configured lane has no registry record",
            );
        }
    }
    let mut hosts = lane_hosts.clone();
    hosts.extend(cfg.hosts.iter().map(|h| h.to_lowercase()));
    let mut reads = match &sources.series {
        Some(series) => read_hosts(series, &hosts, cfg.host_timeout),
        None => {
            ctx.defect(
                DefectKind::UnreadableSource,
                "prometheus",
                None,
                None,
                "set IX_PROMETHEUS_URL or [fleet] prometheus_url; documented relay defaults used",
            );
            HostReads::new()
        }
    };
    for (host, read) in &reads {
        if let Some(reason) = relay.metrics_failures.get(host) {
            ctx.defect(
                DefectKind::UnreadableSource,
                "relay.metrics",
                Some(host),
                None,
                reason.clone(),
            );
            match read {
                Ok(series) => probe_defects(&mut ctx, host, series),
                Err(_) => host_defects(&mut ctx, host, read),
            }
        } else {
            host_defects(&mut ctx, host, read);
        }
    }
    // A known publisher failure explains its missing/stale dependent series.
    // Keep defaults and row evidence while avoiding additional derivative defects.
    let failed_reads: HostReads = reads
        .iter()
        .filter(|(host, _)| relay.metrics_failures.contains_key(*host))
        .map(|(host, read)| (host.clone(), read.clone()))
        .collect();
    reads.retain(|host, _| !relay.metrics_failures.contains_key(host));
    absence_defects(&mut ctx, relay, &reads);
    reads.extend(failed_reads);
    let read = match sources.receipts.expired_orders() {
        Ok(read) => read,
        Err(error) => {
            ctx.defect(
                DefectKind::UnreadableSource,
                "relay.receipts",
                None,
                None,
                error.0,
            );
            ReceiptRead::default()
        }
    };
    let orders = &read.orders;
    for limitation in &read.unread_coverage_limits {
        ctx.defect(
            DefectKind::PartialHistory,
            "relay.receipts",
            None,
            None,
            limitation.clone(),
        );
    }
    for order in &read.unread_orders {
        let age_ms = relay.now_ms.saturating_sub(order.enqueued_at_ms).max(0);
        if age_ms >= i64::try_from(cfg.unread_order_age.as_millis()).unwrap_or(i64::MAX) {
            ctx.defect(
                DefectKind::UnreadOrder,
                "relay.receipts",
                None,
                Some(&order.recipient),
                format!(
                    "order {} unread for {}s; transport={}; recipient activity is not recorded",
                    order.order_id,
                    age_ms / 1000,
                    if order.delivered_at_ms.is_some() {
                        "delivered"
                    } else {
                        "queued"
                    }
                ),
            );
        }
    }
    if read.index_not_started {
        ctx.defect(
            DefectKind::PartialHistory,
            "relay.receipts",
            None,
            None,
            "the relay has not indexed expired orders yet; a STALE-ORDER lane may be missing"
                .to_owned(),
        );
    }
    if read.truncated {
        ctx.defect(
            DefectKind::PartialHistory,
            "relay.receipts",
            None,
            None,
            "the relay's expired-order list is truncated; a STALE-ORDER lane may be missing"
                .to_owned(),
        );
    }
    if read.skipped > 0 {
        ctx.defect(
            DefectKind::PartialHistory,
            "relay.receipts",
            None,
            None,
            format!(
                "{} expired-order rows could not be decoded by the relay; a STALE-ORDER lane may be missing",
                read.skipped
            ),
        );
    }
    let mut unresolved: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for order in &read.unresolved {
        if cfg
            .acknowledged_gone_orders
            .get(&order.order_id)
            .is_some_and(|recipient| recipient.eq_ignore_ascii_case(&order.target))
            && relay.now_ms.saturating_sub(order.expired_at_ms)
                >= i64::try_from(cfg.destination_gone_retention.as_millis()).unwrap_or(i64::MAX)
        {
            continue;
        }
        unresolved
            .entry(order.target.as_str())
            .or_default()
            .push(order.order_id.as_str());
    }
    for (target, ids) in &unresolved {
        ctx.defect(
            DefectKind::DestinationGone,
            "relay.receipts",
            None,
            Some(*target),
            format!(
                "destination_gone: {} AckExpired orders {} to {target}; destination is absent from the verified registry; inspect its session lifecycle before sending new orders",
                ids.len(),
                ids.join(", ")
            ),
        );
    }
    let mut events: BTreeMap<String, Vec<HookEvent>> = BTreeMap::new();
    for raw in &relay.events {
        events
            .entry(raw.addr.to_lowercase())
            .or_default()
            .push(raw.event);
    }
    let published: BTreeSet<String> = relay
        .lists
        .iter()
        .map(|l| l.machine.as_str().to_lowercase())
        .collect();
    let no_list_hosts: BTreeSet<String> = lane_hosts.difference(&published).cloned().collect();
    for host in &no_list_hosts {
        ctx.defect(
            DefectKind::HostLaneListAbsent,
            "relay.registry",
            Some(host),
            None,
            "the host never published a lane list; registry source unavailable",
        );
    }
    if !relay.activity_absent && !relay.source_errors.contains_key("relay.activity") {
        let hosts_with_events: BTreeSet<String> =
            relay.events.iter().map(|raw| host_of(&raw.addr)).collect();
        for host in lane_hosts.difference(&hosts_with_events) {
            ctx.defect(
                DefectKind::HostHookEventsAbsent,
                "relay.activity",
                Some(host),
                None,
                "no hook event from any lane of the host; hooks are not installed or failing",
            );
        }
    }
    let mut rows = Vec::new();
    for lane in &registry {
        let key = lane.address.to_lowercase();
        let host = host_of(&lane.address);
        let lapsed = lane.stale || lease_lapsed(relay, &lane.address);
        let stale = lapsed || no_list_hosts.contains(&host);
        let mut lane_events = events.remove(&key).unwrap_or_default();
        lane_events.sort();
        lane_events.dedup();
        let series = reads.get(&host).and_then(|read| read.as_ref().ok());
        let (th, defaulted) = thresholds(series, cfg);
        let registration = relay
            .registrations
            .iter()
            .find(|r| r.addr.to_lowercase() == key);
        let blocked = series.and_then(|s| s.blocked.get(&key).cloned());
        let blocked_unavailable = reads
            .get(&host)
            .and_then(|read| read.as_ref().err())
            .map(|error| format!("blocked gauge unavailable: {}", error.0))
            .or_else(|| {
                (!reads.contains_key(&host))
                    .then(|| "blocked gauge unavailable: host series was not read".to_owned())
            });
        let input = LaneInput {
            addr: lane.address.clone(),
            stale,
            events: lane_events,
            activity_unavailable: relay.source_errors.get("relay.activity").cloned(),
            registration_unavailable: relay.source_errors.get("relay.registrations").cloned(),
            blocked_unavailable,
            registered_age: registration.map(|r| age(relay.now_ms, r.last_seen_ms)),
            has_pane: registration.map(|r| r.has_pane),
            blocked_reason: blocked.clone(),
            blocked_observed_at: series.and_then(|s| s.blocked_observed_at.get(&key).copied()),
            expired_order: orders
                .iter()
                .filter(|o| o.addr.to_lowercase() == key)
                .map(|o| o.delivered)
                .next(),
        };
        let lane_facts = super::state::LaneEvidence::from_relay(
            &input,
            u64::try_from(relay.now_ms.max(0) / 1000).unwrap_or(0),
        );
        let state = super::state::lane_state(&lane_facts, &th, relay.now_ms);
        let mut evidence = state.evidence.clone();
        evidence.push(Evidence {
            item: series.map_or_else(
                || {
                    format!(
                        "{}: blocked_lanes=unknown; watcher=unavailable",
                        super::live::series::LANE_BLOCKED
                    )
                },
                |series| series.blocked_telemetry(cfg),
            ),
            ts_ms: None,
            source: "prometheus.blocked".into(),
        });
        let last = input.events.last().copied();
        if lapsed {
            ctx.defect(
                DefectKind::StaleHostRegistry,
                "relay.registry",
                Some(&host),
                Some(&lane.address),
                "host registry lease expired",
            );
        }
        if let Some(reason) = blocked.as_deref()
            && reason != "wait_loop"
            && super::classify::blocked_class(reason).is_none()
        {
            ctx.defect(
                DefectKind::UnreadableSource,
                "prometheus",
                Some(&host),
                Some(&lane.address),
                format!("unmapped blocked reason {reason}"),
            );
        }
        let quiet = last.is_none_or(|e| {
            matches!(
                e.kind,
                HookKind::Stop | HookKind::Idle | HookKind::SessionEnd | HookKind::Blocked
            )
        });
        if !stale
            && !quiet
            && th
                .no_events_after
                .is_some_and(|limit| last.is_some_and(|e| age(relay.now_ms, e.server_ms) > limit))
        {
            ctx.defect(
                DefectKind::NoEvents,
                "relay.activity",
                Some(&host),
                Some(&lane.address),
                format!(
                    "lane={}; last_event_ms={}; hook_silence_secs={}; no_events_after_secs={}; last state was not quiet",
                    lane.address,
                    last.map_or(0, |event| event.server_ms),
                    last.map_or(0, |event| age(relay.now_ms, event.server_ms).as_secs()),
                    th.no_events_after.map_or(0, |limit| limit.as_secs())
                ),
            );
        }
        let mut row = LaneRow {
            activity: None,
            lane: lane.address.clone(),
            session_id: relay
                .registrations
                .iter()
                .find(|registration| registration.addr.eq_ignore_ascii_case(&lane.address))
                .and_then(|registration| registration.session_id.clone()),
            state_evidence: Some(super::state::LaneContext {
                relay: input.clone(),
                thresholds: th,
            }),
            host,
            class: state.class,
            reason: state.reason,
            stale_order: state.stale_order,
            contradictions: state.contradictions,
            state_age_secs: last.map(|e| age(relay.now_ms, e.server_ms).as_secs()),
            last_event_ms: last.map(|e| e.server_ms),
            evidence,
            compile_seconds: series.and_then(|s| s.compile_seconds.get(&key).copied()),
            focus: None,
            lane_focus: relay.lane_focuses.get(&key).cloned(),
            pause: relay.lane_pauses.get(&key).cloned(),
            thresholds_defaulted: defaulted,
            schema_version: SCHEMA_VERSION,
        };
        apply_pause(&mut row);
        if let Some(events) = relay.focus_events.get(&key) {
            lane_focus_check(&mut ctx, &mut row, events);
        }
        rows.push(row);
    }
    let mut report = finish(relay.now_ms, rows, ctx.defects);
    for (host, reading) in &reads {
        if let Ok(reading) = reading
            && let Ok(ratio) = usable_busy_ratio(reading, cfg)
        {
            report.host_busy.insert(host.to_lowercase(), ratio);
        }
    }
    report
}

/// Classes a row with an operator pause in force `PAUSED`. The class the evidence gave stays in
/// the evidence list; the pause decides the class whatever that evidence says.
#[implements("FR-034-AC-45")]
pub(crate) fn apply_pause(row: &mut LaneRow) {
    let Some(pause) = &row.pause else {
        return;
    };
    let evidence_class = match serde_json::to_value(row.class) {
        Ok(serde_json::Value::String(name)) => name,
        _ => format!("{:?}", row.class),
    };
    row.evidence.push(Evidence {
        item: format!(
            "operator pause until_ms={} by={} reason={}; evidence class {evidence_class}{}",
            pause
                .until_ms
                .map_or_else(|| "-".to_owned(), |until| until.to_string()),
            pause.by,
            pause.reason.as_deref().unwrap_or("-"),
            row.reason
                .as_deref()
                .map_or_else(String::new, |reason| format!("({reason})")),
        ),
        ts_ms: Some(pause.at_ms),
        source: "relay.lane_pause".into(),
    });
    row.class = ClassKind::Paused;
    row.reason = None;
}

/// Sets the row's focus to the one ticket its hook events name, else none, and compares
/// it with the relay lane focus.
/// When the focus record names a ticket and the branch names another, the row gets a
/// `focus_mismatch` notice naming both; neither one is chosen over the other.
#[implements("FR-037-AC-1", "FR-037-AC-9")]
fn lane_focus_check(ctx: &mut Ctx<'_>, row: &mut LaneRow, events: &[super::focus::FocusEvent]) {
    let window_ms = i64::try_from(ctx.cfg.focus_window.as_millis()).unwrap_or(i64::MAX);
    let target = row
        .lane_focus
        .as_ref()
        .filter(|focus| focus.target.kind == relay_work_wire::FocusTargetKind::Ticket)
        .map(|focus| focus.target.id.clone());
    let keys = super::assign::focus_keys(&ctx.cfg.team_keys, target.as_slice());
    let derived = super::focus::derive(events, ctx.now_ms, window_ms, None, &keys);
    row.focus = derived.ticket().map(str::to_owned);
    if let (Some(target), Some(branch)) = (target, derived.ticket())
        && !branch.eq_ignore_ascii_case(&target)
    {
        let (host, lane) = (row.host.clone(), row.lane.clone());
        ctx.defect(
            DefectKind::FocusMismatch,
            "relay.lane_focus",
            Some(&host),
            Some(&lane),
            format!("focus_mismatch: lane focus record names {target}; branch names {branch}"),
        );
    }
}

fn summarize(rows: &[LaneRow]) -> Vec<HostSummary> {
    let mut by_host: BTreeMap<&str, HostSummary> = BTreeMap::new();
    for row in rows {
        let entry = by_host.entry(&row.host).or_insert_with(|| HostSummary {
            host: row.host.clone(),
            lanes: 0,
            working: 0,
            not_working: 0,
        });
        entry.lanes += 1;
        if row.class == ClassKind::Working {
            entry.working += 1;
        } else {
            entry.not_working += 1;
        }
    }
    by_host.into_values().collect()
}

#[implements("FR-034-AC-17", "FR-034-AC-42")]
fn finish(run_ms: i64, mut rows: Vec<LaneRow>, mut defects: Vec<Defect>) -> FleetReport {
    rows.sort_by(|a, b| a.lane.cmp(&b.lane));
    let mut notices = Vec::new();
    defects.retain(|defect| {
        let informational = matches!(
            defect.kind,
            DefectKind::StaleRegistration
                | DefectKind::DestinationGone
                | DefectKind::PartialHistory
                | DefectKind::RelayMetricsUnavailable
                | DefectKind::FocusMismatch
        );
        if informational {
            notices.push(defect.clone());
        }
        !informational
    });
    defects.sort();
    notices.sort();
    FleetReport {
        schema_version: SCHEMA_VERSION,
        // Classification defects are derived once the host evidence enriches these rows.
        complete: false,
        run_ms,
        hosts: summarize(&rows),
        rows,
        defects,
        notices,
        host_busy: BTreeMap::new(),
        relay_unavailable: false,
    }
}
