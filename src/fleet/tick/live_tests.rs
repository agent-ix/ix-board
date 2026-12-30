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
    fn assignments(&self) -> Result<super::super::AssignmentRead, Unread> {
        Ok(Default::default())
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
        deadline: Instant::now() + Duration::from_secs(1),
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
        deadline: Instant::now() + Duration::from_secs(1),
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
        deadline: None,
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

    // Sources use the slack a fast engine leaves, not just one host budget.
    assert_eq!(budget.sources(started), Duration::from_secs(25));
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
fn zero_duty_host_is_not_a_ready_buffer_source_gap() {
    use crate::fleet::saturation::Evidence;
    let report = saturation_with(vec![
        saturation_host("terra", Evidence::available(0.0, "watcher", 1.0), false),
        saturation_host("host-a", Evidence::available(0.5, "watcher", 1.0), false),
    ]);
    assert!(report.hosts[0].zero_duty);
    assert!(!report.hosts[0].no_engaged_lanes);
    assert_eq!(
        report.hosts[0].lanes_needed.reason.as_deref(),
        Some("zero_duty")
    );
    assert!(report.complete_apart_from_idle_hosts);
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

#[test]
#[trace("FR-059-AC-1", "FR-059-AC-2", "FR-059-AC-3", "FR-059-AC-4")]
fn fleet_signals_separate_active_turn_from_queued_input_and_quiet_branch() {
    use crate::fleet::activity::{Activity, Branch, Input, Observation, Policy};
    use crate::fleet::contract::Fact;
    use crate::fleet::evidence::TurnFacts;
    use crate::fleet::signals::{self, RelayInput, Signals};
    let mut report = idle_delivery_report();
    report.run_ms = 10_000_000;
    let row = &mut report.rows[0];
    row.session_id = Some("current".into());
    row.class = crate::fleet::ClassKind::Working;
    row.activity = Some(Activity::from_sources(Input {
        turn: Observation::known(TurnFacts {
            session_id: Fact::known("current".into(), 10000),
            turn_open: Fact::known(true, 10000),
            turn_started_at: Fact::known(Some(500), 10000),
            turn_ended_at: Fact::known(None, 10000),
            last_record_at: Fact::known(Some(9999), 10000),
            open_tool_calls: Fact::known(vec![], 10000),
            live_children: Fact::known(vec![], 10000),
        }),
        branch: Observation::known(Branch {
            last_commit: 1000,
            ahead: 1,
            ..Default::default()
        }),
        ..Default::default()
    }));
    let queue = RelayInput {
        queued: 1,
        in_flight: 0,
        oldest_sent_at_ms: Some(9_000_000),
    };
    let mut relay = RelaySnapshot::default();
    relay.relay_inputs.insert(row.lane.to_lowercase(), queue);
    signals::attach(&mut report, Some(&relay), &Policy::default());
    signals::annotate(
        &mut report,
        &crate::program_review::ProgramScope::new("qsl"),
        None,
        Duration::ZERO,
        crate::lead::Freshness::Decision,
    );
    let row = &report.rows[0];
    let info = &row.activity.as_ref().unwrap().signals;
    assert_eq!(row.class, crate::fleet::ClassKind::Working);
    assert_eq!(info.turn_open, Some(true));
    assert_eq!(info.relay_input, Some(queue));
    assert_eq!(info.progress.unwrap().commit_age_secs, 9000);
    assert!(info.progress.unwrap().quiet);
    assert!(!info.ready_for_prompt());
    assert_eq!(info.continuation.as_ref().unwrap().status, "UNKNOWN");
    let evidence: serde_json::Value =
        serde_json::from_str(&signals::ledger_evidence(row, report.run_ms).unwrap()).unwrap();
    let item = evidence.as_array().unwrap().last().unwrap();
    assert_eq!(item["source"], "fleet.signals");
    assert_eq!(
        serde_json::from_str::<Signals>(item["item"].as_str().unwrap()).unwrap(),
        *info
    );
    let text = crate::fleet::render_text(&report);
    assert!(
        text.contains(
            "turn=open relay_queued=1 in_flight=0 branch_commit=9000s(quiet) duty=UNKNOWN"
        )
    );
    report.rows[0].session_id = Some("restarted".into());
    report.run_ms = 900_000;
    signals::attach(&mut report, Some(&relay), &Policy::default());
    let info = &report.rows[0].activity.as_ref().unwrap().signals;
    assert!(info.relay_input.is_none() && info.progress.is_none());
}

#[test]
#[trace("FR-059-AC-5", "FR-038-AC-30")]
fn fleet_signals_tick_respects_selected_duty_and_message_backlog() {
    use super::super::ActionKind;
    use crate::fleet::activity::{Activity, Input};
    use crate::fleet::signals::{Continuation, RelayInput};
    let mut report = idle_delivery_report();
    let mut activity = Activity::from_sources(Input::default());
    activity.signals.turn_open = Some(false);
    activity.signals.continuation = Some(Continuation {
        worker_reconciliation: vec![],
        status: "CONTINUE".into(),
        ticket: Some("QSL-4462".into()),
        action: Some("RESOLVE_FINDINGS".into()),
        subject: Some("5702".into()),
        gaps: vec![],
        ..Default::default()
    });
    let mut facts = TickFacts {
        assignments: Some(BTreeMap::from([(
            "h:w:code".into(),
            vec!["QSL-4428".into(), "QSL-4462".into()],
        )])),
        ..Default::default()
    };
    for (queued, in_flight) in [(1, 0), (0, 1), (0, 0)] {
        activity.signals.relay_input = Some(RelayInput {
            queued,
            in_flight,
            oldest_sent_at_ms: None,
        });
        report.rows[0].activity = Some(activity.clone());
        let states = BTreeMap::from([
            ("QSL-4428".into(), AssignmentState::Actionable),
            ("QSL-4462".into(), AssignmentState::Actionable),
        ]);
        reconcile_assignments(&mut facts, &mut report, Ok(states));
        let actions = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &TickSettings::default(),
            interval_ms: 300_000,
            facts: &facts,
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &[],
        })
        .actions;
        let push = actions
            .iter()
            .find(|p| p.action.kind == ActionKind::PushNextTicket);
        if queued + in_flight == 0 {
            assert_eq!(push.unwrap().action.detail["ticket"], "QSL-4462");
            assert_eq!(
                push.unwrap().action.detail["duty"]["action"],
                "RESOLVE_FINDINGS"
            );
        } else {
            assert!(push.is_none());
        }
    }
}

#[trace("FR-038-AC-34")]
#[test]
fn outside_the_ready_queue_the_need_read_is_complete_and_empty_without_projects() {
    for mode in [
        crate::program_review::AssignmentMode::Blocks,
        crate::program_review::AssignmentMode::Chunks,
    ] {
        let sources = LiveSources {
            timeout: Duration::from_secs(1),
            deadline: Instant::now() + Duration::from_secs(1),
            config: FleetConfig {
                assignment: mode,
                ..FleetConfig::default()
            },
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
        let read = sources.need_ready_tickets().unwrap();
        assert!(read.projects.is_empty());
        assert!(read.complete);
        assert!(read.unavailable.is_empty());
    }
}

#[trace("FR-038-AC-25")]
#[test]
fn stalled_prometheus_fails_every_read_inside_one_shared_deadline() {
    // Accepts connections and never answers.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let held = std::thread::spawn(move || {
        let mut open = Vec::new();
        while let Ok((stream, _)) = listener.accept() {
            open.push(stream);
        }
    });
    let prometheus =
        DeadlinePrometheus::new(&url, Instant::now() + Duration::from_millis(800)).unwrap();
    let started = Instant::now();
    // A host's measurement issues six reads in a row; all fail within the one deadline.
    for _ in 0..6 {
        assert!(prometheus.query("up").is_err());
    }
    assert!(
        started.elapsed() < Duration::from_millis(2_000),
        "reads outlived the shared deadline: {:?}",
        started.elapsed()
    );
    drop(held);
}

#[trace("FR-038-AC-25")]
#[test]
#[should_panic(expected = "host-b reader failed")]
fn a_panicking_host_reader_fails_the_source() {
    let hosts = vec!["host-a".to_owned(), "host-b".to_owned()];
    per_host_concurrently(&hosts, |host| {
        assert!(host != "host-b", "host-b reader failed");
        host.clone()
    });
}

#[trace("FR-038-AC-25")]
#[test]
fn hosts_are_read_concurrently_in_order() {
    let hosts: Vec<String> = ["host-a", "host-b", "host-c"]
        .map(str::to_owned)
        .into_iter()
        .collect();
    let started = Instant::now();
    let read = per_host_concurrently(&hosts, |host| {
        std::thread::sleep(Duration::from_millis(300));
        host.to_uppercase()
    });
    assert_eq!(read, ["HOST-A", "HOST-B", "HOST-C"]);
    assert!(
        started.elapsed() < Duration::from_millis(800),
        "hosts were read one after another: {:?}",
        started.elapsed()
    );
}

/// The report's scope read can succeed and the later assignment read lose a record: the lane's
/// queue is then unknown, not empty.
#[test]
#[trace("FR-034-AC-54", "FR-038-AC-20")]
fn a_scope_lost_only_in_the_assignment_read_routes_no_idle_lane() {
    use super::super::{ActionKind, AssignmentRead};
    let route = |read: AssignmentRead| {
        let mut facts = TickFacts::default();
        facts.take_assignments(read);
        let mut report = idle_delivery_report();
        reconcile_assignments(&mut facts, &mut report, Ok(BTreeMap::new()));
        let routed = plan(&PlanInput {
            report: &report,
            first_seen: &[],
            settings: &TickSettings::default(),
            interval_ms: 300_000,
            facts: &facts,
            capacity: &Capacity::default(),
            orders: &StandingOrders::Missing,
            open: &[],
        })
        .actions
        .into_iter()
        .any(|a| a.action.kind == ActionKind::RouteIdleLane);
        (routed, facts)
    };
    assert!(route(AssignmentRead::default()).0);
    let (routed, facts) = route(AssignmentRead {
        lists: BTreeMap::new(),
        unread: BTreeMap::from([("h:w:code".into(), "did not decode".into())]),
    });
    assert!(!routed);
    assert_eq!(facts.remaining_count("h:w:code"), None);
    assert!(
        facts
            .unavailable
            .iter()
            .any(|u| u.source == "relay.lane_scope")
    );
}
