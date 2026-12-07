// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::super::LanePrRead;
use super::*;
use crate::fleet::live::{PromQuery, PrometheusSeries};
use crate::fleet::report::{RegInfo, Sources};
use crate::fleet::tick::plan::{Capacity, PlanInput, plan};
use crate::fleet::{RelaySnapshot, SourceError, build_report};
use ix_trace_rs::trace;
use relay_core::fleet::HostLaneList;
use std::collections::BTreeSet;

struct CannedProm;

impl PromQuery for CannedProm {
    fn query(&self, expr: &str) -> Result<String, SourceError> {
        let result = if expr.starts_with("ix_fleet_host_busy_ratio{host=\"host-a\"}") {
            r#"[{"metric":{"host":"host-a"},"value":[1,"0.2"]}]"#
        } else if expr.starts_with("time() - timestamp(ix_fleet_host_busy_ratio") {
            r#"[{"metric":{"host":"host-a"},"value":[1,"1"]}]"#
        } else {
            "[]"
        };
        Ok(format!(
            r#"{{"status":"success","data":{{"resultType":"vector","result":{result}}}}}"#
        ))
    }
}

struct TickSourcesWithReady<'a>(&'a LiveSources);

impl TickSources for TickSourcesWithReady<'_> {
    fn assignments(&self) -> Result<BTreeMap<String, Vec<String>>, Unread> {
        Ok(BTreeMap::new())
    }

    fn host_busy(&self) -> Result<BTreeMap<String, f64>, Unread> {
        self.0.host_busy()
    }

    fn lane_prs(&self) -> Result<LanePrRead, Unread> {
        Err(Unread::Unwired("test"))
    }

    fn ready_work(&self) -> Result<ReadyWork, Unread> {
        Ok(ReadyWork {
            unassigned: 1,
            lanes: BTreeSet::new(),
        })
    }
}

#[test]
fn live_ready_buffer_requires_configured_projects() {
    let sources = LiveSources {
        timeout: Duration::from_secs(1),
        config: FleetConfig::default(),
        report: Arc::new(empty_report()),
        leases: None,
        settings: TickSettings::default(),
        host_busy: BTreeMap::new(),
        lanes: Vec::new(),
        classes: BTreeMap::new(),
        host_lane_counts: BTreeMap::new(),
        github: Arc::new(crate::fleet::github::PullRequestReads::new(
            "http://127.0.0.1:9/graphql",
            None,
            Duration::from_secs(1),
        )),
    };
    let error = sources.need_ready_tickets().unwrap_err();
    assert!(matches!(error, Unread::Failed(_)));
}

#[trace("FR-038-AC-6", "FR-038-AC-23")]
#[test]
fn live_busy_ratio_read_emits_add_lane_without_discarding_other_hosts() {
    let prometheus: Arc<dyn SeriesSource> = Arc::new(PrometheusSeries { query: CannedProm });
    let config = FleetConfig {
        push_interval: Duration::from_secs(30),
        ..FleetConfig::default()
    };
    let report = build_report(
        &config,
        &Sources {
            relay: Ok(RelaySnapshot {
                now_ms: 1_000,
                lists: vec![
                    HostLaneList {
                        machine: "host-a".parse().unwrap(),
                        refreshed_ms: 1_000,
                        lanes: vec!["host-a:w:1".to_owned()],
                    },
                    HostLaneList {
                        machine: "host-b".parse().unwrap(),
                        refreshed_ms: 1_000,
                        lanes: vec!["host-b:w:1".to_owned()],
                    },
                ],
                registrations: ["host-a:w:1", "host-b:w:1"]
                    .into_iter()
                    .map(|addr| RegInfo {
                        addr: addr.to_owned(),
                        queue: addr.to_owned(),
                        session_id: None,
                        last_seen_ms: 1_000,
                        has_pane: true,
                    })
                    .collect(),
                ..RelaySnapshot::default()
            }),
            series: Some(prometheus),
        },
        1_000,
    );
    let mut settings = TickSettings::default();
    settings.lane_capacity.insert("host-a".to_owned(), 2);
    settings.lane_capacity.insert("host-b".to_owned(), 2);
    let facts = TickFacts::read(
        &TickSourcesWithReady(&live_sources(&report, None, &config, &settings)),
        report.run_ms,
        config.tick_interval.as_secs(),
    );
    let capacity = Capacity {
        open_runs: BTreeSet::new(),
        levels: BTreeMap::from([("host-a".to_owned(), 2)]),
        cool_off_until: BTreeMap::new(),
        draining: BTreeMap::new(),
    };
    let plan = plan(&PlanInput {
        report: &report,
        first_seen: &[],
        settings: &settings,
        interval_ms: 300_000,
        facts: &facts,
        capacity: &capacity,
        orders: &StandingOrders::Missing,
        open: &[],
    });

    assert_eq!(
        facts.host_busy,
        Some(BTreeMap::from([("host-a".to_owned(), 0.2)]))
    );
    let add_lanes: Vec<_> = plan
        .actions
        .iter()
        .filter(|action| action.action.kind == super::super::ActionKind::AddLane)
        .collect();
    assert_eq!(add_lanes.len(), 1);
    assert_eq!(add_lanes[0].action.subject, "host-a");
}

#[trace("FR-041-AC-16")]
#[test]
fn live_tick_hosts_come_from_registry_lanes_without_fleet_hosts() {
    let sources = LiveSources {
        timeout: Duration::from_secs(1),
        config: FleetConfig::default(),
        report: Arc::new(empty_report()),
        leases: None,
        settings: TickSettings::default(),
        host_busy: BTreeMap::new(),
        lanes: Vec::new(),
        classes: BTreeMap::new(),
        host_lane_counts: BTreeMap::from([("host-a".to_owned(), 2), ("host-c".to_owned(), 1)]),
        github: Arc::new(crate::fleet::github::PullRequestReads::new(
            "http://127.0.0.1:9/graphql",
            None,
            Duration::from_secs(1),
        )),
    };
    assert_eq!(sources.hosts(), ["host-a", "host-c"]);
}

fn empty_report() -> crate::fleet::FleetReport {
    build_report(
        &FleetConfig::default(),
        &Sources {
            relay: Ok(RelaySnapshot::default()),
            series: None,
        },
        1_000,
    )
}

/// Answers memory and temperature reads for `host-a` and records every query.
struct HeadroomProm(std::sync::Mutex<Vec<String>>);

impl PromQuery for HeadroomProm {
    fn query(&self, expr: &str) -> Result<String, SourceError> {
        self.0.lock().unwrap().push(expr.to_owned());
        let value = if expr.starts_with("count_over_time") {
            "1"
        } else if expr.contains("node_memory_MemAvailable_bytes") {
            "500"
        } else if expr.contains("node_thermal_temperature_celsius") {
            "60"
        } else {
            return Ok(r#"{"status":"success","data":{"resultType":"vector","result":[]}}"#.into());
        };
        Ok(format!(
            r#"{{"status":"success","data":{{"resultType":"vector","result":[{{"value":[1,"{value}"]}}]}}}}"#
        ))
    }

    fn query_at(&self, expr: &str, _timestamp_ms: i64) -> Result<String, SourceError> {
        self.query(expr)
    }
}

#[trace("FR-041-AC-16")]
#[test]
fn overload_events_read_only_headroom_series() {
    let mut config = FleetConfig {
        push_interval: Duration::from_secs(30),
        ..FleetConfig::default()
    };
    config.capacity_limits.insert(
        "host-a".to_owned(),
        crate::fleet::config::HostCapacityLimits {
            build_slots: None,
            lane_capacity: None,
            memory_reserve_bytes: Some(1_000),
            thermal_limit_celsius: Some(85.0),
            temperature_selector: None,
        },
    );
    let prometheus = HeadroomProm(std::sync::Mutex::new(Vec::new()));
    let source = crate::fleet::capacity::LiveMeasurementSource {
        config: &config,
        github: None,
        prometheus: Some(&prometheus),
    };
    let at_ms = host_now_ms();
    let events = overload_samples(&source, &["HOST-A".to_owned()], at_ms);

    assert_eq!(
        events
            .iter()
            .map(|event| (event.host.as_str(), event.cause.as_str(), event.active))
            .collect::<Vec<_>>(),
        [
            ("host-a", "memory_below_reserve", true),
            ("host-a", "thermal_limit_breach", false),
        ]
    );
    let queries = prometheus.0.into_inner().unwrap();
    assert!(!queries.is_empty());
    assert!(
        queries
            .iter()
            .all(|query| query.contains("memory")
                || query.contains("node_thermal_temperature_celsius")),
        "{queries:?}"
    );
}

#[trace("FR-038-AC-25")]
#[test]
fn engine_keeps_configured_host_budget_and_sources_fit_the_deadline() {
    let started = Instant::now();
    let budget = TickBudget {
        started,
        timeout: Duration::from_secs(30),
        host_timeout: Duration::from_secs(20),
    };
    // The engine is not clamped to a share of the command deadline.
    assert_eq!(budget.engine(), Duration::from_secs(20));

    let after_engine = started + Duration::from_secs(10);
    let sources = budget.sources(after_engine);
    assert_eq!(sources, Duration::from_secs(15));
    let commit_start = after_engine + sources;
    assert_eq!(budget.commit(commit_start), Duration::from_secs(5));
    assert!(Duration::from_secs(10) + sources + budget.commit(commit_start) <= budget.timeout);

    // Early in a long deadline the sources are capped at the host budget.
    assert_eq!(budget.sources(started), Duration::from_secs(20));
    // Past the deadline every phase gets the minimum, not a panic or an overflow.
    let late = started + Duration::from_secs(40);
    assert_eq!(budget.sources(late), Duration::from_millis(1));
    assert_eq!(budget.commit(late), Duration::from_millis(1));
}
