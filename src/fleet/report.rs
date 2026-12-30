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
pub const SCHEMA_VERSION: u32 = 5;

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
    fn covered_hosts_come_from_the_registry() {
        let host = |name: &str, lanes| HostSummary {
            host: name.to_owned(),
            lanes,
            working: 0,
            not_working: lanes,
            evidence_complete: true,
        };
        let mut report = finish(1, Vec::new(), Vec::new());
        report.hosts = vec![host("host-a", 2), host("host-c", 1)];

        assert_eq!(covered_hosts(&report), ["host-a", "host-c"]);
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
            contradictions: Vec::new(),
            state_age_secs: Some(10),
            last_event_ms: Some(990),
            evidence: Vec::new(),
            compile_seconds: None,
            observed: None,
            scope: None,
            pause: None,
            thresholds_defaulted: false,
            evidence_complete: true,
            schema_version: SCHEMA_VERSION,
        }
    }

    fn defect(kind: DefectKind, source: &str, lane: Option<&str>, reason: &str) -> Defect {
        match lane {
            Some(lane) => Defect::for_lane(kind, source, "host-a", lane, reason, 1_000),
            None => Defect::for_host(kind, source, "host-a", reason, 1_000),
        }
    }

    const KINDS: [DefectKind; 20] = [
        DefectKind::NoEvents,
        DefectKind::RelayActivityAbsent,
        DefectKind::LaneRegistryAbsent,
        DefectKind::SeriesAbsent,
        DefectKind::SeriesNamingUnverified,
        DefectKind::HostLaneListAbsent,
        DefectKind::HostHookEventsAbsent,
        DefectKind::StaleSource,
        DefectKind::ClockSkew,
        DefectKind::UnreadableSource,
        DefectKind::RelayMetricsUnavailable,
        DefectKind::StaleRegistration,
        DefectKind::StaleHostRegistry,
        DefectKind::LedgerUnwritable,
        DefectKind::UnknownLane,
        DefectKind::Contradiction,
        DefectKind::ClosedPaneHistory,
        DefectKind::OutOfScope,
        DefectKind::ScopeOverlap,
        DefectKind::CadenceFailed,
    ];

    #[trace("FR-034-AC-51")]
    #[test]
    fn every_unscoped_source_has_a_class_and_round_trips() {
        for source in UnscopedSource::ALL {
            let parsed = UnscopedSource::parse(source.as_str()).unwrap();
            // The clock shares the relay's string and class.
            assert_eq!(parsed.voids_every_lane(), source.voids_every_lane());
            assert_eq!(parsed.as_str(), source.as_str());
        }
        assert_eq!(
            UnscopedSource::parse("tick.need"),
            Some(UnscopedSource::Tick)
        );
        assert_eq!(
            UnscopedSource::parse("cadence:retro"),
            Some(UnscopedSource::Cadence)
        );
        let old = Defect::notice(
            DefectKind::UnreadableSource,
            "relay.future",
            None,
            None,
            "x",
            1,
        );
        assert_eq!(
            old.scope(),
            DefectScope::Fleet,
            "an unlisted source voids every lane"
        );
        let tick = Defect::unscoped_named(
            DefectKind::UnreadableSource,
            UnscopedSource::Tick,
            "need",
            "x",
            1,
        );
        assert_eq!(tick.source, "tick.need");
        assert_eq!(tick.scope(), DefectScope::NotLaneEvidence);
    }

    #[trace("FR-034-AC-51", "FR-038-AC-10")]
    #[test]
    fn lane_evidence_routing_is_unchanged_for_every_kind_and_scope() {
        let lane = "host-a:team:lane";
        for kind in KINDS {
            for defect in [
                Defect::for_lane(kind, "relay", "host-a", lane, "x", 1),
                Defect::for_lane(kind, "relay", "host-a", "host-a:team:other", "x", 1),
                Defect::for_host(kind, "relay", "host-a", "x", 1),
                Defect::unscoped(kind, UnscopedSource::Relay, "x", 1),
            ] {
                let before = kind.is_lane_evidence()
                    && defect
                        .lane
                        .as_deref()
                        .is_some_and(|named| named.eq_ignore_ascii_case(lane));
                assert_eq!(
                    defect.is_lane_evidence_for(lane),
                    before,
                    "{kind:?} {defect:?}"
                );
                assert_eq!(defect.is_lane_evidence_for(&lane.to_uppercase()), before);
            }
        }
    }

    #[trace("FR-034-AC-49", "FR-034-AC-50", "FR-034-AC-51")]
    #[test]
    fn a_defect_voids_only_its_lane_its_host_or_every_lane() {
        let mut report = finish(
            1_000,
            vec![
                lane_row(ClassKind::Idle, None),
                lane_row(ClassKind::Working, None),
            ],
            Vec::new(),
        );
        report.rows[1].lane = "host-b:team:lane".into();
        report.rows[1].host = "host-b".into();
        report.hosts = ["host-a", "host-b"]
            .into_iter()
            .map(|host| HostSummary {
                host: host.into(),
                lanes: 1,
                working: 0,
                not_working: 1,
                evidence_complete: true,
            })
            .collect();
        let flags = |report: &FleetReport| {
            (
                report
                    .rows
                    .iter()
                    .map(|r| r.evidence_complete)
                    .collect::<Vec<_>>(),
                report
                    .hosts
                    .iter()
                    .map(|h| h.evidence_complete)
                    .collect::<Vec<_>>(),
            )
        };
        report.settle_evidence();
        assert_eq!(flags(&report), (vec![true, true], vec![true, true]));
        assert!(report.evidence_complete);

        report.defects = vec![Defect::for_host(
            DefectKind::UnreadableSource,
            "prometheus",
            "host-b",
            "x",
            1,
        )];
        report.settle_evidence();
        assert_eq!(flags(&report), (vec![true, false], vec![true, false]));
        assert!(
            !report.evidence_complete,
            "the report keeps its global meaning"
        );

        report.defects = vec![Defect::for_lane(
            DefectKind::NoEvents,
            "relay.activity",
            "host-a",
            "HOST-A:team:lane",
            "x",
            1,
        )];
        report.settle_evidence();
        assert_eq!(flags(&report), (vec![false, true], vec![true, true]));

        report.defects = vec![Defect::unscoped(
            DefectKind::LedgerUnwritable,
            UnscopedSource::Ledger,
            "x",
            1,
        )];
        report.settle_evidence();
        assert_eq!(flags(&report), (vec![true, true], vec![true, true]));

        report.defects = vec![Defect::unscoped(
            DefectKind::UnreadableSource,
            UnscopedSource::Relay,
            "x",
            1,
        )];
        report.settle_evidence();
        assert_eq!(flags(&report), (vec![false, false], vec![false, false]));

        report.defects.clear();
        report.rows[0].class = ClassKind::Unknown;
        report.settle_evidence();
        assert_eq!(flags(&report), (vec![false, true], vec![true, true]));
    }

    #[trace("FR-034-AC-49", "FR-034-AC-50", "FR-038-AC-22")]
    #[test]
    fn a_defect_added_after_settling_voids_its_rows_and_hosts_and_keeps_earlier_marks() {
        let settled = || {
            let mut report = finish(
                1_000,
                vec![
                    lane_row(ClassKind::Idle, None),
                    lane_row(ClassKind::Working, None),
                    lane_row(ClassKind::Working, None),
                ],
                Vec::new(),
            );
            report.rows[1].lane = "host-b:team:lane".into();
            report.rows[1].host = "host-b".into();
            report.rows[2].lane = "host-b:team:other".into();
            report.rows[2].host = "host-b".into();
            report.hosts = ["host-a", "host-b"]
                .into_iter()
                .map(|host| HostSummary {
                    host: host.into(),
                    lanes: 1,
                    working: 0,
                    not_working: 1,
                    evidence_complete: true,
                })
                .collect();
            report.settle_evidence();
            // A row marked incomplete for a missing tick-written record.
            report.rows[2].evidence_complete = false;
            report
        };
        let flags = |report: &FleetReport| {
            (
                report
                    .rows
                    .iter()
                    .map(|r| r.evidence_complete)
                    .collect::<Vec<_>>(),
                report
                    .hosts
                    .iter()
                    .map(|h| h.evidence_complete)
                    .collect::<Vec<_>>(),
            )
        };

        let mut lane = settled();
        lane.add_unreadable_lane_source("tick.assignment_states", "host-a:team:lane", "x".into());
        assert_eq!(flags(&lane), (vec![false, true, false], vec![true, true]));

        let mut fleet = settled();
        fleet.add_unreadable_source(UnscopedSource::RelayActivityRead, "x".into());
        assert_eq!(
            flags(&fleet),
            (vec![false, false, false], vec![false, false])
        );
        let incomplete_lanes: Vec<_> = fleet
            .rows
            .iter()
            .filter(|row| !row.evidence_complete)
            .map(|row| row.lane.as_str())
            .collect();
        assert_eq!(
            incomplete_lanes.len(),
            3,
            "the tick lists every voided lane"
        );

        let mut ledger = settled();
        ledger.add_ledger_defect("x".into());
        assert_eq!(flags(&ledger), (vec![true, true, false], vec![true, true]));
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
    fn informational_defect_is_a_notice_and_does_not_fail_a_determined_report() {
        let mut report = finish(
            1_000,
            vec![lane_row(
                ClassKind::Idle,
                Some("turn_closed_no_running_tasks"),
            )],
            vec![defect(
                DefectKind::RelayMetricsUnavailable,
                "relay.metrics",
                None,
                "watcher health unreadable",
            )],
        );
        crate::fleet::activity::refresh_state_defects(&mut report);

        assert!(report.evidence_complete);
        assert_eq!(report.coverage(), Coverage::Complete);
        assert!(report.defects.is_empty());
        assert_eq!(report.notices.len(), 1);
        assert_eq!(report.notices[0].kind, DefectKind::RelayMetricsUnavailable);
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

        assert!(!report.evidence_complete);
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
                lane_row(ClassKind::Idle, Some("turn_closed_no_running_tasks")),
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
        assert!(!report.evidence_complete);
    }

    #[trace("FR-034-AC-17", "FR-034-AC-38")]
    #[test]
    fn contradiction_is_a_lane_defect_and_keeps_the_run_incomplete() {
        let mut row = lane_row(ClassKind::Unknown, Some("contradiction"));
        row.contradictions.push(Evidence {
            item: "turn says closed but an owned build is running".to_owned(),
            ts_ms: Some(990),
            source: "owned_build".to_owned(),
        });
        let mut report = finish(1_000, vec![row], Vec::new());
        crate::fleet::activity::refresh_state_defects(&mut report);

        assert!(!report.evidence_complete);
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
    /// Read-only relay queue observations by verified, unambiguous lane address.
    pub relay_inputs: BTreeMap<String, super::signals::RelayInput>,
    /// Fresh watcher-reported metrics publication failures, by host.
    pub metrics_failures: BTreeMap<String, String>,
    /// An unavailable optional watcher-health read is a notice and does not change lane state.
    pub metrics_health_error: Option<String>,
    /// Bounded errors from relay subreads whose failure does not erase the lane registry.
    pub source_errors: BTreeMap<String, String>,
    /// Reads that failed for one lane only, keyed by (lower-case lane address, source).
    pub lane_errors: BTreeMap<(String, String), String>,
    /// Stored events that did not decode, by the lower-case lane each one names. Those naming
    /// no lane are counted in `unreadable_events`.
    pub unreadable_lane_events: BTreeMap<String, usize>,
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
    /// Lane scopes, keyed by lower-case lane address (FR-055).
    pub lane_scopes: BTreeMap<String, crate::work_scope::Scope>,
    /// Hook events with working directory and branch, from the same activity stream read, keyed
    /// by lower-case lane address (FR-037).
    pub observed_events: BTreeMap<String, Vec<super::observed::ObservedEvent>>,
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

impl RelaySnapshot {
    /// Counts a stored event that does not decode, against the lane it names when it names one.
    pub(crate) fn record_unreadable_event(&mut self, lane: Option<String>) {
        match lane {
            Some(lane) => {
                *self
                    .unreadable_lane_events
                    .entry(lane.to_lowercase())
                    .or_default() += 1;
            }
            None => self.unreadable_events += 1,
        }
    }
}

/// One host's watcher series.
#[derive(Clone, Debug, Default)]
pub struct HostSeries {
    /// The watcher-reported busy ratio for the host.
    pub busy_ratio: Option<f64>,
    /// The facts whose query failed while others were answered, by defect source
    /// (`prometheus.<fact>`), with why.
    pub lost: BTreeMap<String, String>,
    /// Why the busy ratio could not be used: its query failed, or its samples are unusable.
    pub busy_ratio_error: Option<String>,
    /// Age of the busy ratio sample, independently of the relay configuration series.
    pub busy_sample_age: Option<Duration>,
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

/// Watcher probe sources (ix-relay FR-070) that describe a host's capacity and builds, which no
/// lane row is classified from.
const CAPACITY_PROBES: [&str; 6] = [
    "cpu",
    "memory",
    "temperature",
    "pressure",
    "capacity",
    "compilers",
];

/// Watcher series by host (Prometheus HTTP API).
pub trait SeriesSource: Send + Sync {
    /// Reads one host's series.
    ///
    /// # Errors
    ///
    /// The reason the host could not be read.
    fn host_series(&self, host: &str) -> Result<HostSeries, SourceError>;
}

/// Every source a report reads.
pub struct Sources {
    /// The relay read, or why it failed.
    pub relay: Result<RelaySnapshot, SourceError>,
    /// Watcher series; `None` when no Prometheus URL is configured.
    pub series: Option<Arc<dyn SeriesSource>>,
}

/// Why a row or source is incomplete.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DefectKind {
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
    /// The lane's observed ticket is outside its lane scope.
    OutOfScope,
    /// Two lanes' scopes share a project or initiative reference.
    ScopeOverlap,
    /// The latest run of a cadence job failed.
    CadenceFailed,
}

impl DefectKind {
    /// Whether a defect of this kind, naming a lane, is missing evidence for that lane: the
    /// lane is investigated and is never pushed work on its account.
    #[must_use]
    #[implements("FR-038-AC-10")]
    pub const fn is_lane_evidence(self) -> bool {
        matches!(
            self,
            Self::NoEvents | Self::StaleSource | Self::UnreadableSource
        )
    }
}

/// A source-defect row.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[expect(
    clippy::manual_non_exhaustive,
    reason = "the private field keeps other modules of this crate on the constructors; non_exhaustive binds only other crates"
)]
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
    /// Defects are built only through the constructors, so a lane-less one always names a
    /// source of the closed [`UnscopedSource`] list.
    #[serde(skip)]
    sealed: (),
}

/// What a defect leaves without evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DefectScope {
    /// The defect is about the report or its writers, not about any lane's evidence.
    NotLaneEvidence,
    /// One lane, in lower case.
    Lane(String),
    /// Every lane of one host.
    Host(String),
    /// Every lane.
    Fleet,
}

/// The closed list of sources a defect may name without a host or lane. Each has a class; a
/// new source without one does not compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnscopedSource {
    /// The relay snapshot read.
    Relay,
    /// The relay activity stream.
    RelayActivity,
    /// The relay activity stream as the tick reads it.
    RelayActivityRead,
    /// The host lane lists.
    RelayRegistry,
    /// The stored lane registrations.
    RelayRegistrations,
    /// The lane turn records.
    RelaySessionTurn,
    /// The action send records.
    RelayActionSends,
    /// Global relay coverage.
    RelayCoverage,
    /// Optional relay watcher health.
    RelayMetricsUnavailable,
    /// The Prometheus series and their naming.
    Prometheus,
    /// The clock comparison with the relay.
    Clock,
    /// The `[fleet_tick]` configuration.
    ConfigFleetTick,
    /// The fleet ledger.
    Ledger,
    /// A tick read, `tick.<read>`.
    Tick,
    /// A cadence job, `cadence:<job>`.
    Cadence,
}

impl UnscopedSource {
    /// Every source; the length is the variant count.
    pub const ALL: [Self; 15] = [
        Self::Relay,
        Self::RelayActivity,
        Self::RelayActivityRead,
        Self::RelayRegistry,
        Self::RelayRegistrations,
        Self::RelaySessionTurn,
        Self::RelayActionSends,
        Self::RelayCoverage,
        Self::RelayMetricsUnavailable,
        Self::Prometheus,
        Self::Clock,
        Self::ConfigFleetTick,
        Self::Ledger,
        Self::Tick,
        Self::Cadence,
    ];

    /// The source string on the wire; for [`Self::Tick`] and [`Self::Cadence`] the prefix of
    /// a named source.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Relay | Self::Clock => "relay",
            Self::RelayActivity => "relay.activity",
            Self::RelayActivityRead => "relay:activity",
            Self::RelayRegistry => "relay.registry",
            Self::RelayRegistrations => "relay.registrations",
            Self::RelaySessionTurn => "relay:session_turn",
            Self::RelayActionSends => "relay:action_sends",
            Self::RelayCoverage => "relay.coverage",
            Self::RelayMetricsUnavailable => "relay.metrics_unavailable",
            Self::Prometheus => "prometheus",
            Self::ConfigFleetTick => "config:fleet_tick",
            Self::Ledger => "ledger",
            Self::Tick => "tick.",
            Self::Cadence => "cadence:",
        }
    }

    /// The source a wire string names, if it is on the list. The clock shares the relay
    /// string and its class.
    #[must_use]
    pub fn parse(source: &str) -> Option<Self> {
        if source.starts_with(Self::Tick.as_str()) {
            return Some(Self::Tick);
        }
        if source.starts_with(Self::Cadence.as_str()) {
            return Some(Self::Cadence);
        }
        Self::ALL
            .into_iter()
            .find(|candidate| candidate.as_str() == source)
    }

    /// Whether a lane-less defect of this source leaves every lane without evidence.
    #[must_use]
    #[implements("FR-034-AC-51")]
    pub const fn voids_every_lane(self) -> bool {
        match self {
            Self::Relay
            | Self::RelayActivity
            | Self::RelayActivityRead
            | Self::RelayRegistry
            | Self::RelayRegistrations
            | Self::RelaySessionTurn
            | Self::RelayCoverage
            | Self::Prometheus
            | Self::Clock
            | Self::ConfigFleetTick => true,
            // Action sends say whether an emitted action was sent; no lane row reads them.
            Self::RelayActionSends
            | Self::RelayMetricsUnavailable
            | Self::Ledger
            | Self::Tick
            | Self::Cadence => false,
        }
    }
}

impl Defect {
    fn new(
        kind: DefectKind,
        source: String,
        host: Option<String>,
        lane: Option<String>,
        reason: String,
        observed_ms: i64,
    ) -> Self {
        Self {
            kind,
            source,
            host,
            lane,
            reason,
            observed_ms,
            first_seen_ms: None,
            sealed: (),
        }
    }

    /// A defect naming one lane of `host`.
    #[must_use]
    pub fn for_lane(
        kind: DefectKind,
        source: impl Into<String>,
        host: &str,
        lane: &str,
        reason: impl Into<String>,
        observed_ms: i64,
    ) -> Self {
        Self::new(
            kind,
            source.into(),
            Some(host.to_owned()),
            Some(lane.to_owned()),
            reason.into(),
            observed_ms,
        )
    }

    /// A defect naming one host.
    #[must_use]
    pub fn for_host(
        kind: DefectKind,
        source: impl Into<String>,
        host: &str,
        reason: impl Into<String>,
        observed_ms: i64,
    ) -> Self {
        Self::new(
            kind,
            source.into(),
            Some(host.to_owned()),
            None,
            reason.into(),
            observed_ms,
        )
    }

    /// A defect naming neither host nor lane, from the closed source list.
    #[must_use]
    #[implements("FR-034-AC-51")]
    pub fn unscoped(
        kind: DefectKind,
        source: UnscopedSource,
        reason: impl Into<String>,
        observed_ms: i64,
    ) -> Self {
        Self::new(
            kind,
            source.as_str().to_owned(),
            None,
            None,
            reason.into(),
            observed_ms,
        )
    }

    /// A lane-less defect of a named tick read or cadence job: `tick.<name>`, `cadence:<name>`.
    #[must_use]
    #[implements("FR-034-AC-51")]
    pub fn unscoped_named(
        kind: DefectKind,
        source: UnscopedSource,
        name: &str,
        reason: impl Into<String>,
        observed_ms: i64,
    ) -> Self {
        Self::new(
            kind,
            format!("{}{name}", source.as_str()),
            None,
            None,
            reason.into(),
            observed_ms,
        )
    }

    /// A notice: it never counts toward completeness, so its host and lane are optional.
    #[must_use]
    pub fn notice(
        kind: DefectKind,
        source: impl Into<String>,
        host: Option<String>,
        lane: Option<String>,
        reason: impl Into<String>,
        observed_ms: i64,
    ) -> Self {
        Self::new(kind, source.into(), host, lane, reason.into(), observed_ms)
    }

    /// Whether no lane row is read from the fact this defect lost: a host fact only capacity
    /// reads (the busy ratio, compile seconds, probe health of a capacity source), a watcher
    /// series that was still read but is old, whose thresholds are configuration constants, or
    /// a lane's inbox depths.
    #[implements("FR-034-AC-51")]
    fn lost_a_fact_no_lane_row_reads(&self) -> bool {
        if self.lane.is_some() {
            return false;
        }
        if self.host.is_none() {
            return self.source == "relay.input";
        }
        match self.source.as_str() {
            "prometheus.host_busy" | "prometheus.compile_seconds" => true,
            source => source
                .strip_prefix("probe:")
                .is_some_and(|probe| CAPACITY_PROBES.contains(&probe)),
        }
    }

    /// Whether only the orchestrator can repair what failed, although one lane lost the
    /// evidence: the lane cannot rewrite its own relay scope record.
    #[must_use]
    #[implements("FR-034-AC-54")]
    pub(crate) fn repaired_by_orchestrator(&self) -> bool {
        self.lane.is_some() && self.source == "relay.lane_scope"
    }

    /// What this defect leaves without evidence. First match wins: a report-level kind or a
    /// fact no lane row reads, then the lane, then the host, then the lane-less source's
    /// class (a source not on the list, as from an older report, voids every lane).
    #[must_use]
    #[implements("FR-034-AC-51")]
    pub fn scope(&self) -> DefectScope {
        if matches!(
            self.kind,
            DefectKind::LedgerUnwritable
                | DefectKind::CadenceFailed
                | DefectKind::ScopeOverlap
                | DefectKind::StaleRegistration
                | DefectKind::RelayMetricsUnavailable
                | DefectKind::ClosedPaneHistory
                | DefectKind::OutOfScope
        ) || self.lost_a_fact_no_lane_row_reads()
        {
            return DefectScope::NotLaneEvidence;
        }
        if let Some(lane) = &self.lane {
            return DefectScope::Lane(lane.to_lowercase());
        }
        if let Some(host) = &self.host {
            return DefectScope::Host(host.to_lowercase());
        }
        match UnscopedSource::parse(&self.source) {
            Some(source) if !source.voids_every_lane() => DefectScope::NotLaneEvidence,
            _ => DefectScope::Fleet,
        }
    }

    /// Whether this is a lane-scoped evidence defect naming `lane` (case-insensitive).
    #[must_use]
    #[implements("FR-038-AC-10")]
    pub fn is_lane_evidence_for(&self, lane: &str) -> bool {
        self.kind.is_lane_evidence() && self.scope() == DefectScope::Lane(lane.to_lowercase())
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
    /// The ticket observed from the lane's hook events (FR-037), when there is one.
    pub observed: Option<String>,
    /// The lane scope held in the relay (FR-055).
    pub scope: Option<crate::work_scope::Scope>,
    /// The operator pause in force, when the row is `PAUSED`.
    pub pause: Option<relay_work_wire::LanePauseRecord>,
    /// The class used the documented relay defaults because the relay thresholds were not read.
    pub thresholds_defaulted: bool,
    /// `false` when the class is UNKNOWN or UNREACHABLE, a defect names the lane or its host,
    /// a defect voids every lane, or a record the row was read from is missing or expired.
    pub evidence_complete: bool,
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
    /// `false` when a defect names the host or voids every lane.
    pub evidence_complete: bool,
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
    pub evidence_complete: bool,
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
    /// The time of the tick-written open-PR record the rows were read with, when one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_prs_observed_ms: Option<i64>,
    /// Usable per-host busy ratios retained from the same bounded read as the status report.
    #[serde(skip)]
    pub host_busy: BTreeMap<String, f64>,
    /// The relay could not be read, so `run_ms` is the host clock, not relay time. Not part of
    /// the wire report.
    #[serde(skip)]
    pub relay_unavailable: bool,
}

impl FleetReport {
    /// Sets every row's, every host's and the report's `evidence_complete` from the classes
    /// and the defects' [`Defect::scope`]. A row is incomplete when its class is UNKNOWN or
    /// UNREACHABLE or a defect names it, its host or every lane; a host when a defect names it
    /// or every lane; the report when any defect or undetermined row exists.
    #[implements("FR-034-AC-49", "FR-034-AC-50", "FR-034-AC-15")]
    pub fn settle_evidence(&mut self) {
        let scopes: Vec<DefectScope> = self.defects.iter().map(Defect::scope).collect();
        let fleet = scopes.contains(&DefectScope::Fleet);
        let host_void =
            |host: &str| fleet || scopes.contains(&DefectScope::Host(host.to_lowercase()));
        for row in &mut self.rows {
            row.evidence_complete =
                !matches!(row.class, ClassKind::Unknown | ClassKind::Unreachable)
                    && !host_void(&row.host)
                    && !scopes.contains(&DefectScope::Lane(row.lane.to_lowercase()));
        }
        for host in &mut self.hosts {
            host.evidence_complete = !host_void(&host.host);
        }
        self.evidence_complete = self.defects.is_empty()
            && self
                .rows
                .iter()
                .all(|row| !matches!(row.class, ClassKind::Unknown | ClassKind::Unreachable));
    }

    /// Clears the `evidence_complete` of every row and host the defects void, after a defect
    /// was added to a settled report. It never sets a flag, so a row already marked incomplete
    /// for another reason, such as a missing tick-written record, stays incomplete.
    #[implements("FR-034-AC-49", "FR-034-AC-50")]
    fn void_by_defects(&mut self) {
        let scopes: Vec<DefectScope> = self.defects.iter().map(Defect::scope).collect();
        let fleet = scopes.contains(&DefectScope::Fleet);
        let host_void =
            |host: &str| fleet || scopes.contains(&DefectScope::Host(host.to_lowercase()));
        for row in &mut self.rows {
            if host_void(&row.host) || scopes.contains(&DefectScope::Lane(row.lane.to_lowercase()))
            {
                row.evidence_complete = false;
            }
        }
        for host in &mut self.hosts {
            if host_void(&host.host) {
                host.evidence_complete = false;
            }
        }
    }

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
        self.notices.push(Defect::notice(
            kind,
            source,
            host,
            lane,
            reason,
            self.run_ms,
        ));
        self.notices.sort();
    }

    /// Records a source defect without misclassifying it as a ledger write failure.
    pub fn add_unreadable_source(&mut self, source: UnscopedSource, reason: String) {
        self.defects.push(Defect::unscoped(
            DefectKind::UnreadableSource,
            source,
            reason,
            self.run_ms,
        ));
        self.defects.sort();
        self.evidence_complete = false;
        self.void_by_defects();
    }

    /// Keep a source failure attributable to its observed lane for scoped consumers.
    #[implements("FR-034-AC-24", "FR-054-AC-2")]
    pub fn add_unreadable_lane_source(&mut self, source: &str, lane: &str, reason: String) {
        self.defects.push(Defect::for_lane(
            DefectKind::UnreadableSource,
            source,
            lane.split(':').next().unwrap_or(lane),
            lane,
            reason,
            self.run_ms,
        ));
        self.defects.sort();
        self.evidence_complete = false;
        self.void_by_defects();
    }

    /// Records a failed cadence job run. It names a broken source of scheduled work, not a lane
    /// reading gap, so the report's completeness is unchanged.
    #[implements("FR-038-AC-28")]
    pub fn add_cadence_failure(&mut self, job: &str, reason: String) {
        self.defects.push(Defect::unscoped_named(
            DefectKind::CadenceFailed,
            UnscopedSource::Cadence,
            job,
            reason,
            self.run_ms,
        ));
        self.defects.sort();
    }

    /// Adds the `ledger_unwritable` defect for a run whose ledger write failed.
    pub fn add_ledger_defect(&mut self, reason: String) {
        self.defects.push(Defect::unscoped(
            DefectKind::LedgerUnwritable,
            UnscopedSource::Ledger,
            reason,
            self.run_ms,
        ));
        self.defects.sort();
        self.evidence_complete = false;
        self.void_by_defects();
    }

    /// The coverage that sets the exit status.
    #[implements("FR-034-AC-17")]
    pub fn coverage(&self) -> Coverage {
        if self.evidence_complete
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

/// The hosts a run covers: every host with an evaluated lane, lower-cased and sorted.
#[must_use]
pub fn covered_hosts(report: &FleetReport) -> Vec<String> {
    let hosts: BTreeSet<String> = report.hosts.iter().map(|h| h.host.to_lowercase()).collect();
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
    fn host(&mut self, kind: DefectKind, source: &str, host: &str, reason: impl Into<String>) {
        self.defects
            .push(Defect::for_host(kind, source, host, reason, self.now_ms));
    }

    fn lane(
        &mut self,
        kind: DefectKind,
        source: &str,
        host: &str,
        lane: &str,
        reason: impl Into<String>,
    ) {
        self.defects.push(Defect::for_lane(
            kind,
            source,
            host,
            lane,
            reason,
            self.now_ms,
        ));
    }

    fn fleet(&mut self, kind: DefectKind, source: UnscopedSource, reason: impl Into<String>) {
        self.defects
            .push(Defect::unscoped(kind, source, reason, self.now_ms));
    }
}

#[implements("FR-034-AC-9")]
fn host_defects(ctx: &mut Ctx<'_>, host: &str, read: &Result<HostSeries, SourceError>) {
    match read {
        Err(error) => ctx.host(
            DefectKind::UnreadableSource,
            "prometheus",
            host,
            error.0.clone(),
        ),
        Ok(series) => {
            let stale_after = host_series_stale_after(ctx.cfg);
            for (fact, reason) in &series.lost {
                if fact != "prometheus.config" {
                    ctx.host(DefectKind::UnreadableSource, fact, host, reason.clone());
                }
            }
            match series.sample_age {
                None if series.lost.contains_key("prometheus.sample_age") => {}
                None => ctx.host(
                    DefectKind::StaleSource,
                    "prometheus",
                    host,
                    "no series pushed within the lookback",
                ),
                Some(sample_age) if sample_age > stale_after => ctx.host(
                    DefectKind::StaleSource,
                    "prometheus",
                    host,
                    format!("newest sample is {}s old", sample_age.as_secs()),
                ),
                Some(_) => {}
            }
            if let Err((kind, reason)) = usable_busy_ratio(series, ctx.cfg) {
                ctx.host(kind, "prometheus.host_busy", host, reason);
            }
            probe_defects(ctx, host, series);
            let c = series.config;
            if c.working_window.is_none()
                || c.max_tool_runtime.is_none()
                || c.no_events_after.is_none()
            {
                let mut reason =
                    "relay thresholds (ix.fleet.config) not reported; documented defaults used"
                        .to_owned();
                if let Some(error) = series.lost.get("prometheus.config") {
                    reason = format!("{reason}: {error}");
                }
                ctx.host(DefectKind::UnreadableSource, "prometheus", host, reason);
            }
        }
    }
}

#[implements("FR-034-AC-9", "FR-034-AC-19")]
fn probe_defects(ctx: &mut Ctx<'_>, host: &str, series: &HostSeries) {
    for probe in series.probes.iter().filter(|probe| !probe.ok) {
        ctx.host(
            DefectKind::UnreadableSource,
            &format!("probe:{}", probe.source),
            host,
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
        ctx.fleet(
            DefectKind::RelayMetricsUnavailable,
            UnscopedSource::RelayMetricsUnavailable,
            reason.clone(),
        );
    }
    // One defect per lost fact, each under its own source, so that what depends on it can be
    // told apart.
    for (source, reason) in &relay.source_errors {
        ctx.defects.push(Defect::new(
            DefectKind::UnreadableSource,
            source.clone(),
            None,
            None,
            reason.clone(),
            ctx.now_ms,
        ));
    }
    for ((lane, source), reason) in &relay.lane_errors {
        ctx.lane(
            DefectKind::UnreadableSource,
            source,
            &host_of(lane),
            lane,
            reason.clone(),
        );
    }
    for (lane, count) in &relay.unreadable_lane_events {
        ctx.lane(
            DefectKind::UnreadableSource,
            "relay.activity",
            &host_of(lane),
            lane,
            format!("{count} stored events of the lane did not parse"),
        );
    }
    if relay.lane_registry_absent {
        ctx.fleet(
            DefectKind::LaneRegistryAbsent,
            UnscopedSource::RelayRegistry,
            "no host lane list exists; no watcher has published its lanes",
        );
    }
    if relay.activity_absent {
        ctx.fleet(
            DefectKind::RelayActivityAbsent,
            UnscopedSource::RelayActivity,
            "the activity stream is absent or empty; no lane has hook evidence",
        );
    }
    for reason in &relay.registration_defects {
        ctx.fleet(
            DefectKind::UnreadableSource,
            UnscopedSource::RelayRegistrations,
            reason.clone(),
        );
    }
    for reason in &relay.stale_registrations {
        ctx.fleet(
            DefectKind::StaleRegistration,
            UnscopedSource::RelayRegistrations,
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
        ctx.fleet(
            DefectKind::SeriesNamingUnverified,
            UnscopedSource::Prometheus,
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
            ctx.fleet(
                DefectKind::SeriesAbsent,
                UnscopedSource::Prometheus,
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

/// Builds the report: one row per evaluated lane (the program's scope lanes, or every registered
/// lane when no program is configured), plus source defects.
#[implements(
    "FR-034-AC-9",
    "FR-034-AC-29",
    "FR-034-AC-47",
    "FR-034-AC-20",
    "FR-034-AC-42",
    "FR-034-AC-43",
    "FR-055-AC-6"
)]
pub fn build_report(cfg: &FleetConfig, sources: &Sources, local_now_ms: i64) -> FleetReport {
    let relay = match &sources.relay {
        Ok(relay) => relay,
        Err(error) => {
            let mut ctx = Ctx {
                now_ms: local_now_ms,
                defects: Vec::new(),
                cfg,
            };
            ctx.fleet(
                DefectKind::UnreadableSource,
                UnscopedSource::Relay,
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
        ctx.fleet(
            DefectKind::ClockSkew,
            UnscopedSource::Clock,
            format!("relay and local clocks differ by {skew}ms"),
        );
    }
    if relay.unreadable_lists > 0 {
        ctx.fleet(
            DefectKind::UnreadableSource,
            UnscopedSource::RelayRegistry,
            format!("{} host lane lists did not decode", relay.unreadable_lists),
        );
    }
    if relay.unreadable_events > 0 {
        ctx.fleet(
            DefectKind::UnreadableSource,
            UnscopedSource::RelayActivity,
            format!("{} stored events did not parse", relay.unreadable_events),
        );
    }
    let registrations: Vec<String> = relay.registrations.iter().map(|r| r.addr.clone()).collect();
    let mut registry = fleet_registry(&relay.lists, &registrations, relay.now_ms);
    // A configured program evaluates only its program's `lanes`; the registry serves
    // discovery and liveness. A scope lane the registry does not hold has no live session.
    let mut unregistered = Vec::new();
    if let Some(scope) = &cfg.scope_lanes {
        registry.retain(|lane| scope.iter().any(|s| s.eq_ignore_ascii_case(&lane.address)));
        unregistered.extend(scope.iter().filter(|s| {
            !registry
                .iter()
                .any(|lane| lane.address.eq_ignore_ascii_case(s))
        }));
    }
    let lane_hosts: BTreeSet<String> = registry.iter().map(|l| host_of(&l.address)).collect();
    let hosts = lane_hosts.clone();
    let mut reads = match &sources.series {
        Some(series) => read_hosts(series, &hosts, cfg.host_timeout),
        None => {
            ctx.fleet(
                DefectKind::UnreadableSource,
                UnscopedSource::Prometheus,
                "set IX_PROMETHEUS_URL or [fleet] prometheus_url; documented relay defaults used",
            );
            HostReads::new()
        }
    };
    for (host, read) in &reads {
        if let Some(reason) = relay.metrics_failures.get(host) {
            ctx.host(
                DefectKind::UnreadableSource,
                "relay.metrics",
                host,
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
        ctx.host(
            DefectKind::HostLaneListAbsent,
            "relay.registry",
            host,
            "the host never published a lane list; registry source unavailable",
        );
    }
    if !relay.activity_absent && !relay.source_errors.contains_key("relay.activity") {
        let hosts_with_events: BTreeSet<String> =
            relay.events.iter().map(|raw| host_of(&raw.addr)).collect();
        for host in lane_hosts.difference(&hosts_with_events) {
            ctx.host(
                DefectKind::HostHookEventsAbsent,
                "relay.activity",
                host,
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
        let input = LaneInput {
            addr: lane.address.clone(),
            stale,
            events: lane_events,
            activity_unavailable: relay.source_errors.get("relay.activity").cloned(),
            registration_unavailable: relay.source_errors.get("relay.registrations").cloned(),
            registered_age: registration.map(|r| age(relay.now_ms, r.last_seen_ms)),
            has_pane: registration.map(|r| r.has_pane),
        };
        let lane_facts = super::state::LaneEvidence::from_relay(
            &input,
            u64::try_from(relay.now_ms.max(0) / 1000).unwrap_or(0),
        );
        let state = super::state::lane_state(&lane_facts, &th, relay.now_ms);
        let evidence = state.evidence.clone();
        let last = input.events.last().copied();
        if lapsed {
            ctx.lane(
                DefectKind::StaleHostRegistry,
                "relay.registry",
                &host,
                &lane.address,
                "host registry lease expired",
            );
        }
        let quiet = last.is_none_or(|e| {
            matches!(
                e.kind,
                HookKind::Stop
                    | HookKind::Question
                    | HookKind::Idle
                    | HookKind::SessionEnd
                    | HookKind::Blocked
            )
        });
        if !stale
            && !quiet
            && th
                .no_events_after
                .is_some_and(|limit| last.is_some_and(|e| age(relay.now_ms, e.server_ms) > limit))
        {
            ctx.lane(
                DefectKind::NoEvents,
                "relay.activity",
                &host,
                &lane.address,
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
            contradictions: state.contradictions,
            state_age_secs: last.map(|e| age(relay.now_ms, e.server_ms).as_secs()),
            last_event_ms: last.map(|e| e.server_ms),
            evidence,
            compile_seconds: series.and_then(|s| s.compile_seconds.get(&key).copied()),
            observed: None,
            scope: relay.lane_scopes.get(&key).cloned(),
            pause: relay.lane_pauses.get(&key).cloned(),
            thresholds_defaulted: defaulted,
            evidence_complete: true,
            schema_version: SCHEMA_VERSION,
        };
        apply_pause(&mut row);
        if let Some(events) = relay.observed_events.get(&key) {
            observed_check(&mut ctx, &mut row, events);
        }
        rows.push(row);
    }
    for lane in unregistered {
        let key = lane.to_lowercase();
        let mut row = LaneRow {
            activity: None,
            lane: lane.clone(),
            session_id: None,
            state_evidence: None,
            host: host_of(lane),
            class: ClassKind::Dead,
            reason: Some("not_registered".to_owned()),
            contradictions: Vec::new(),
            state_age_secs: None,
            last_event_ms: None,
            evidence: vec![Evidence {
                item: "scope lane has no relay registry record".to_owned(),
                ts_ms: None,
                source: "relay.registry".to_owned(),
            }],
            compile_seconds: None,
            observed: None,
            scope: relay.lane_scopes.get(&key).cloned(),
            pause: relay.lane_pauses.get(&key).cloned(),
            thresholds_defaulted: false,
            evidence_complete: true,
            schema_version: SCHEMA_VERSION,
        };
        apply_pause(&mut row);
        rows.push(row);
    }
    overlap_check(&mut ctx, &rows);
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

/// Sets the row's observed ticket to the one ticket its hook events name, else none, and
/// compares it with the lane scope: an observed ticket outside the scope is an `out_of_scope`
/// notice naming both. Beyond its explicit ticket references the scope is decided against the
/// cached Linear snapshot; a ticket the snapshot lacks, or a missing or old snapshot, leaves it
/// unresolved and raises nothing (FR-037-AC-6).
#[implements("FR-037-AC-1", "FR-037-AC-6", "FR-037-AC-9", "FR-055-AC-7")]
fn observed_check(ctx: &mut Ctx<'_>, row: &mut LaneRow, events: &[super::observed::ObservedEvent]) {
    let window_ms = i64::try_from(ctx.cfg.observed_window.as_millis()).unwrap_or(i64::MAX);
    let tickets = row
        .scope
        .as_ref()
        .map(crate::work_scope::Scope::tickets)
        .unwrap_or_default();
    let keys = super::assign::ticket_keys(&ctx.cfg.team_keys, &tickets);
    let derived = super::observed::derive(events, ctx.now_ms, window_ms, None, &keys);
    row.observed = derived.ticket().map(str::to_owned);
    let (Some(scope), Some(observed)) = (&row.scope, derived.ticket()) else {
        return;
    };
    let membership = scope.membership(ctx.cfg.membership.as_deref(), ctx.now_ms, observed);
    if membership == crate::work_scope::Membership::Outside {
        let (host, lane) = (row.host.clone(), row.lane.clone());
        let shown: Vec<String> = scope
            .refs
            .iter()
            .map(crate::work_scope::ScopeRef::key)
            .collect();
        ctx.lane(
            DefectKind::OutOfScope,
            "relay.lane_scope",
            &host,
            &lane,
            format!(
                "out_of_scope: observed ticket {observed} is outside the lane scope {}",
                shown.join(",")
            ),
        );
    }
}

/// One `scope_overlap` notice for each pair of lanes whose scopes share a project or initiative
/// reference, naming both lanes and the shared references.
#[implements("FR-055-AC-7")]
fn overlap_check(ctx: &mut Ctx<'_>, rows: &[LaneRow]) {
    let scoped: Vec<(&LaneRow, &crate::work_scope::Scope)> = rows
        .iter()
        .filter_map(|row| row.scope.as_ref().map(|scope| (row, scope)))
        .collect();
    for (index, (left, left_scope)) in scoped.iter().enumerate() {
        for (right, right_scope) in &scoped[index + 1..] {
            let shared = left_scope.shared_refs(right_scope);
            if shared.is_empty() {
                continue;
            }
            let shown: Vec<String> = shared.iter().map(ToString::to_string).collect();
            ctx.lane(
                DefectKind::ScopeOverlap,
                "relay.lane_scope",
                &left.host,
                &left.lane,
                format!(
                    "scope_overlap: lanes {} and {} share {}",
                    left.lane,
                    right.lane,
                    shown.join("; ")
                ),
            );
        }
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
            evidence_complete: true,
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
                | DefectKind::RelayMetricsUnavailable
                | DefectKind::OutOfScope
                | DefectKind::ScopeOverlap
        );
        if informational {
            notices.push(defect.clone());
        }
        !informational
    });
    defects.sort();
    notices.sort();
    FleetReport {
        open_prs_observed_ms: None,
        schema_version: SCHEMA_VERSION,
        // Classification defects are derived once the host evidence enriches these rows.
        evidence_complete: false,
        run_ms,
        hosts: summarize(&rows),
        rows,
        defects,
        notices,
        host_busy: BTreeMap::new(),
        relay_unavailable: false,
    }
}
