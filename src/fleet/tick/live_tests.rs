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

#[trace("FR-038-AC-26", "FR-038-AC-30")]
#[test]
fn live_assignment_projection_requires_fresh_members_and_keeps_reservations() {
    use crate::work_scope::{Scope, resolve_refs};
    let mut snapshot = crate::WorkspaceSnapshot {
        fetched_at: 1_000,
        ..Default::default()
    };
    for (id, state) in [
        ("SWM-1", "completed"),
        ("SWM-2", "canceled"),
        ("SWM-3", "duplicate"),
        ("SWM-4", "started"),
        ("SWM-5", "started"),
    ] {
        snapshot.issues.push(
            serde_json::from_value(serde_json::json!({
                "id": id, "identifier": id, "title": id, "state": state, "state_name": state,
                "state_type": state, "team_key": "SWM", "priority": 1, "sort_order": 1,
                "blocked_by": [], "attachment_urls": [], "attachments_complete": true
            }))
            .unwrap(),
        );
    }
    let tickets = vec![
        "SWM-1".into(),
        "SWM-2".into(),
        "SWM-3".into(),
        "SWM-4".into(),
    ];
    let scope = Scope::new(resolve_refs(&snapshot, &tickets).unwrap(), None, "h:w:plan");
    let mut report = idle_delivery_report();
    let mut facts = TickFacts {
        assignments: Some(BTreeMap::from([("h:w:code".into(), tickets.clone())])),
        ..Default::default()
    };
    let fresh = assignment_states(&scope, &snapshot, 1_000_000).unwrap();
    assert!(!fresh.contains_key("SWM-5"));
    reconcile_assignments(&mut facts, &mut report, Ok(fresh.clone()));
    assert_eq!(facts.next_assigned("h:w:code"), Some((3, "SWM-4")));
    assert_eq!(facts.remaining_count("h:w:code"), Some(1));
    assert_eq!(facts.assignments.as_ref().unwrap()["h:w:code"], tickets);
    for now in [999_999, 1_000_001 + crate::CACHE_TTL_SECONDS * 1_000] {
        let states = assignment_states(&scope, &snapshot, now);
        assert!(states.is_err());
        reconcile_assignments(&mut facts, &mut report, states);
        assert_eq!(facts.remaining_count("h:w:code"), None);
    }
    for ticket in ["SWM-5", "SWM-404"] {
        let mut invalid = report.clone();
        invalid.defects.clear();
        facts
            .assignments
            .as_mut()
            .unwrap()
            .insert("h:w:code".into(), vec![ticket.into(), "SWM-4".into()]);
        reconcile_assignments(&mut facts, &mut invalid, Ok(fresh.clone()));
        assert!(invalid.defects[0].is_lane_evidence_for("h:w:code"));
        assert_eq!(facts.next_assigned("h:w:code"), None);
        assert_eq!(facts.remaining_count("h:w:code"), None);
    }
}

fn idle_delivery_report() -> FleetReport {
    let mut report = build_report(
        &FleetConfig::default(),
        &Sources {
            relay: Ok(RelaySnapshot {
                now_ms: 1_000_000,
                registrations: vec![RegInfo {
                    addr: "h:w:code".into(),
                    queue: "h:w:code".into(),
                    session_id: None,
                    last_seen_ms: 1_000_000,
                    has_pane: true,
                }],
                ..RelaySnapshot::default()
            }),
            series: None,
        },
        1_000_000,
    );
    report.rows[0].class = crate::fleet::ClassKind::Idle;
    report.defects.clear();
    report
}

#[test]
#[trace("FR-038-AC-20", "FR-038-AC-26", "FR-038-AC-30")]
fn delivery_tick_waits_for_real_readiness_and_keeps_blocked_reservations() {
    use super::super::ActionKind;
    use crate::work_scope::{Scope, resolve_refs};
    use serde_json::json;
    let project = |id: &str, status: &str| {
        serde_json::from_value(json!({
            "id":id,"name":id,"description":"","status":status,"priority":1,"sort_order":1,
            "team_keys":[],"milestones":[],"initiatives":[]
        }))
        .unwrap()
    };
    let issue = |id: &str, project: &str, state: &str, blocked_by: &[&str]| {
        serde_json::from_value(json!({
            "id":id,"identifier":id,"title":id,"project_id":project,
            "state":state,"state_name":state,"state_type":"unstarted",
            "team_key":"SWM","priority":1,"sort_order":1,"blocked_by":blocked_by,
            "attachment_urls":[],"attachments_complete":true
        }))
        .unwrap()
    };
    let mut snapshot = crate::WorkspaceSnapshot {
        fetched_at: 1_000,
        projects: vec![project("a", "Started"), project("p", "Paused")],
        issues: vec![
            issue("SWM-1", "a", "Backlog", &[]),
            issue("SWM-2", "a", "Specify", &[]),
            issue("SWM-3", "p", "Specced", &[]),
            issue("SWM-4", "a", "Specced", &["missing"]),
            issue("SWM-5", "a", "Specced", &["SWM-7"]),
            issue("SWM-6", "a", "Specced", &["SWM-8"]),
            issue("SWM-7", "a", "Completed", &["SWM-8"]),
            issue("SWM-8", "a", "Specced", &[]),
        ],
    };
    snapshot.issues[6].state_type = crate::WorkflowStateType::Completed;
    let tickets: Vec<String> = snapshot
        .issues
        .iter()
        .take(6)
        .map(|i| i.identifier.clone())
        .collect();
    let scope = Scope::new(resolve_refs(&snapshot, &tickets).unwrap(), None, "h:w:plan");
    let mut facts = TickFacts {
        assignments: Some(BTreeMap::from([("h:w:code".into(), tickets.clone())])),
        ..Default::default()
    };
    let tick = |facts: &mut TickFacts, snapshot: &crate::WorkspaceSnapshot| {
        let mut report = idle_delivery_report();
        report.run_ms = snapshot.fetched_at * 1000;
        let states = assignment_states(&scope, snapshot, report.run_ms);
        reconcile_assignments(facts, &mut report, states);
        plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &TickSettings::default(),
            interval_ms: 300_000,
            facts,
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &[],
        })
        .actions
        .into_iter()
        .filter(|a| {
            matches!(
                a.action.kind,
                ActionKind::PushNextTicket | ActionKind::RouteIdleLane
            )
        })
        .collect::<Vec<_>>()
    };
    assert!(tick(&mut facts, &snapshot).is_empty());
    assert_eq!(facts.remaining_count("h:w:code"), Some(6));
    snapshot.issues[7].state_type = crate::WorkflowStateType::Completed;
    snapshot.fetched_at += 60;
    let actions = tick(&mut facts, &snapshot);
    assert_eq!(actions.len(), 1);
    let pushed = &actions[0].action;
    assert_eq!(pushed.kind, ActionKind::PushNextTicket);
    assert_eq!(pushed.detail["ticket"], "SWM-5");
    assert_eq!(pushed.detail["assignment_list"]["position"], 4);
    assert_eq!(facts.remaining_count("h:w:code"), Some(6));
    assert_eq!(facts.assignments.as_ref().unwrap()["h:w:code"], tickets);
    snapshot.issues.remove(5);
    snapshot.fetched_at += 60;
    assert!(tick(&mut facts, &snapshot).is_empty());
    assert_eq!(facts.remaining_count("h:w:code"), None);
}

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

fn saturation_host(
    host: &str,
    duty: crate::fleet::saturation::Evidence<f64>,
    no_engaged_lanes: bool,
) -> crate::fleet::saturation::HostInput {
    use crate::fleet::saturation::{Evidence, HostInput};
    HostInput {
        host: host.to_owned(),
        sustainable_slots: Evidence::available(2, "config.build_slots", 1.0),
        lane_capacity: Evidence::unavailable("config.lane_capacity", "not_configured", None),
        build_slots_busy: Evidence::unavailable("broker", "missing", None),
        build_slots_configured: Evidence::unavailable("broker", "missing", None),
        duty,
        active_lanes: 2,
        supplied_lanes: 0,
        unsupplied_lanes: 2,
        assignment_evidence_available: true,
        stale_host: false,
        no_engaged_lanes,
    }
}

fn saturation_with(
    hosts: Vec<crate::fleet::saturation::HostInput>,
) -> crate::fleet::saturation::SaturationReport {
    saturation_with_lanes(hosts, 4)
}

fn saturation_with_lanes(
    hosts: Vec<crate::fleet::saturation::HostInput>,
    project_lanes: u32,
) -> crate::fleet::saturation::SaturationReport {
    crate::fleet::saturation::evaluate(crate::fleet::saturation::SaturationInput {
        observed_at_ms: 1_000,
        window_secs: 3_600,
        queue_depth: 2,
        hosts,
        project_ready: Some(BTreeMap::from([("QSL".to_owned(), 0)])),
        queued_behind_first: Some(0),
        planners: BTreeMap::from([("qsl".to_owned(), "host-a:QSL:plan".to_owned())]),
        project_lanes: BTreeMap::from([("QSL".to_owned(), project_lanes)]),
    })
}

#[trace("FR-041-AC-5")]
#[test]
fn all_idle_host_is_not_a_ready_buffer_source_gap() {
    use crate::fleet::saturation::Evidence;
    let report = saturation_with(vec![
        saturation_host(
            "idle-host",
            Evidence::unavailable("watcher", "no_engaged_lane", None),
            true,
        ),
        saturation_host("host-a", Evidence::available(0.5, "watcher", 1.0), false),
    ]);
    assert!(!report.complete, "duty stays unavailable for the idle host");
    assert!(report.hosts[0].no_engaged_lanes);
    assert_eq!(
        report.hosts[0].lanes_needed.reason.as_deref(),
        Some("no_engaged_lane")
    );
    assert!(report.projects.iter().any(|project| project.need > 0));
    assert_eq!(need_ready_unavailable(&report), Vec::<String>::new());
}

#[trace("FR-041-AC-5")]
#[test]
fn invalid_duty_window_is_still_a_ready_buffer_source_gap() {
    use crate::fleet::saturation::Evidence;
    let report = saturation_with(vec![
        saturation_host(
            "host-c",
            Evidence::unavailable("watcher", "invalid_window", None),
            false,
        ),
        saturation_host("host-a", Evidence::available(0.5, "watcher", 1.0), false),
    ]);
    assert!(!report.hosts[0].no_engaged_lanes);
    assert_eq!(
        need_ready_unavailable(&report),
        ["host host-c duty/supply unavailable: invalid_window"]
    );
}

#[trace("FR-041-AC-5")]
#[test]
fn idle_host_without_build_slots_is_still_a_ready_buffer_source_gap() {
    use crate::fleet::saturation::Evidence;
    let mut idle = saturation_host(
        "idle-host",
        Evidence::unavailable("watcher", "no_engaged_lane", None),
        true,
    );
    idle.sustainable_slots =
        Evidence::unavailable("config.build_slots", "build_slots_not_configured", None);
    let report = saturation_with(vec![
        idle,
        saturation_host("host-a", Evidence::available(0.5, "watcher", 1.0), false),
    ]);
    assert!(!report.hosts[0].no_engaged_lanes);
    assert_eq!(
        need_ready_unavailable(&report),
        ["host idle-host duty/supply unavailable: build_slots_not_configured"]
    );
}

#[trace("FR-041-AC-5")]
#[test]
fn idle_host_does_not_hide_another_incomplete_input() {
    use crate::fleet::saturation::Evidence;
    // A positive deficit with no project lanes cannot be shared out to any planner.
    let report = saturation_with_lanes(
        vec![
            saturation_host(
                "idle-host",
                Evidence::unavailable("watcher", "no_engaged_lane", None),
                true,
            ),
            saturation_host("host-a", Evidence::available(0.5, "watcher", 1.0), false),
        ],
        0,
    );
    assert!(report.hosts[0].no_engaged_lanes);
    assert!(!report.complete_apart_from_idle_hosts);
    assert_eq!(
        need_ready_unavailable(&report),
        ["saturation inputs incomplete; known host deficits only"]
    );
}
