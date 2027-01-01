// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Fleet lane status acceptance tests over fake relay data and fake Prometheus responses.

use ix_board::fleet::activity::{Input as ActivityInput, Observation as ActivityObservation};
use ix_board::fleet::live::{self, PromQuery, PrometheusSeries};
use ix_board::fleet::*;
use ix_board::work_scope::{Scope, ScopeRef, ScopeRefKind};
use ix_trace_rs::trace;
use relay_core::fleet::HostLaneList;
use relay_core::receipts::{
    OrderedReceipt, ReceiptCoverageReason, ReceiptEvent, ReceiptExport, ReceiptOutcome,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

const NOW: i64 = 1_000_000_000;
const WINDOW: u64 = 600;
const TOOL: u64 = 7200;
const NO_EVENTS: u64 = 1800;

fn ms_ago(secs: u64) -> i64 {
    NOW - i64::try_from(secs).unwrap() * 1000
}

fn ev(kind: HookKind, secs_ago: u64) -> HookEvent {
    HookEvent {
        server_ms: ms_ago(secs_ago),
        kind,
    }
}

fn raw(addr: &str, kind: HookKind, secs_ago: u64) -> RawEvent {
    RawEvent {
        addr: addr.to_owned(),
        transcript_id: None,
        session_role: None,
        event: ev(kind, secs_ago),
    }
}

fn list(machine: &str, lanes: &[&str]) -> HostLaneList {
    HostLaneList {
        machine: machine.parse().unwrap(),
        refreshed_ms: NOW,
        lanes: lanes.iter().map(|l| (*l).to_owned()).collect(),
    }
}

fn series(window: u64) -> HostSeries {
    HostSeries {
        lost: BTreeMap::new(),
        busy_ratio: None,
        busy_ratio_error: None,
        busy_sample_age: None,
        probes: vec![ProbeReading {
            source: "cpu".to_owned(),
            ok: true,
            failure: None,
        }],
        config: RelayConfig {
            working_window: Some(Duration::from_secs(window)),
            max_tool_runtime: Some(Duration::from_secs(TOOL)),
            no_events_after: Some(Duration::from_secs(NO_EVENTS)),
        },
        compile_seconds: BTreeMap::new(),
        sample_age: Some(Duration::from_secs(10)),
        absent: Vec::new(),
    }
}

#[trace("FR-034-AC-17")]
#[test]
fn final_status_entry_point_enriches_before_reporting_completeness() {
    let fake_series = FakeSeries {
        hosts: BTreeMap::new(),
        slow: None,
    };
    let sources = Sources {
        relay: Ok(RelaySnapshot {
            now_ms: NOW,
            ..RelaySnapshot::default()
        }),
        series: Some(Arc::new(fake_series)),
    };
    let config = FleetConfig {
        prometheus_url: Some("http://prometheus.test".into()),
        ..FleetConfig::default()
    };

    let relay_only = build_report(&config, &sources, NOW);
    assert!(!relay_only.evidence_complete);

    let final_report = status_report(&config, &sources, NOW);
    assert!(final_report.evidence_complete, "{:?}", final_report.defects);
}

#[trace("FR-034-AC-43")]
#[test]
fn relay_timeout_preserves_turn_classes_and_marks_missing_hook_corroboration() {
    let hosts = BTreeMap::from([(
        "h".to_owned(),
        Err(SourceError("host series timed out".into())),
    )]);
    let sources = Sources {
        relay: Ok(RelaySnapshot {
            now_ms: NOW,
            lists: vec![list("h", &["h:w:open", "h:w:closed"])],
            source_errors: BTreeMap::from([
                ("relay.activity".into(), "read timed out".into()),
                ("relay.registrations".into(), "read timed out".into()),
            ]),
            ..RelaySnapshot::default()
        }),
        series: Some(Arc::new(FakeSeries { hosts, slow: None })),
    };
    let mut report = build_report(&FleetConfig::default(), &sources, NOW);
    let known = |open, last_record, ended| {
        let mut input = ActivityInput::default();
        input.host_probe = ActivityObservation {
            value: Some(true),
            unknown: None,
        };
        input.workers = ActivityObservation {
            value: Some(Vec::new()),
            unknown: None,
        };
        input.turn = ActivityObservation {
            value: Some(ix_board::fleet::evidence::TurnFacts {
                session_id: ix_board::fleet::contract::Fact::known("session".into(), 1_000_000),
                turn_open: ix_board::fleet::contract::Fact::known(open, 1_000_000),
                turn_started_at: ix_board::fleet::contract::Fact::known(Some(999_000), 1_000_000),
                turn_ended_at: ix_board::fleet::contract::Fact::known(ended, 1_000_000),
                last_record_at: ix_board::fleet::contract::Fact::known(
                    Some(last_record),
                    1_000_000,
                ),
                open_tool_calls: ix_board::fleet::contract::Fact::known(Vec::new(), 1_000_000),
                live_children: ix_board::fleet::contract::Fact::known(Vec::new(), 1_000_000),
            }),
            unknown: None,
        };
        input.builds = ActivityObservation {
            value: Some(ix_board::fleet::activity::Builds::default()),
            unknown: None,
        };
        input
    };
    let inputs = BTreeMap::from([
        ("h:w:open".to_owned(), known(true, 999_995, None)),
        (
            "h:w:closed".to_owned(),
            known(false, 999_000, Some(999_000)),
        ),
    ]);
    ix_board::fleet::activity::enrich(&mut report, &FleetConfig::default(), inputs);

    assert_eq!(class_of(&report, "h:w:open").0, ClassKind::Working);
    assert_eq!(class_of(&report, "h:w:closed").0, ClassKind::Idle);
    assert!(!report.evidence_complete);
    assert_eq!(
        report
            .defects
            .iter()
            .filter(|defect| defect.source.starts_with("relay."))
            .count(),
        2
    );
    assert!(
        !report.defects.iter().any(|defect| {
            defect.source == "lane_state" && defect.kind == DefectKind::UnknownLane
        })
    );
    let idle = report
        .rows
        .iter()
        .find(|row| row.lane == "h:w:closed")
        .unwrap();
    assert!(idle.evidence.iter().any(|item| {
        item.source == "relay.activity" && item.item == "hook_corroboration_unavailable"
    }));
}

#[trace("FR-034-AC-19", "FR-034-AC-42")]
#[test]
fn unavailable_metrics_health_is_a_notice_not_a_lane_defect() {
    let sources = Sources {
        relay: Ok(RelaySnapshot {
            now_ms: NOW,
            metrics_health_error: Some("heartbeat scan truncated".into()),
            ..RelaySnapshot::default()
        }),
        series: Some(Arc::new(FakeSeries {
            hosts: BTreeMap::new(),
            slow: None,
        })),
    };
    let report = status_report(&FleetConfig::default(), &sources, NOW);
    assert!(report.evidence_complete, "{:?}", report.defects);
    assert!(report.defects.is_empty());
    assert_eq!(report.notices.len(), 1);
    assert_eq!(report.notices[0].kind, DefectKind::RelayMetricsUnavailable);
    assert_eq!(report.notices[0].source, "relay.metrics_unavailable");
    assert!(report.notices[0].reason.contains("truncated"));
}

#[derive(Clone)]
struct FakeSeries {
    hosts: BTreeMap<String, Result<HostSeries, SourceError>>,
    slow: Option<(String, Duration)>,
}

impl SeriesSource for FakeSeries {
    fn host_series(&self, host: &str) -> Result<HostSeries, SourceError> {
        if let Some((slow, delay)) = &self.slow
            && slow == host
        {
            std::thread::sleep(*delay);
        }
        self.hosts
            .get(host)
            .cloned()
            .unwrap_or_else(|| Err(SourceError("host not faked".to_owned())))
    }
}

struct World {
    relay: RelaySnapshot,
    series: FakeSeries,
    cfg: FleetConfig,
}

impl World {
    /// One host `h` with the given lanes, healthy series and the given blocked reasons.
    fn one_host(lanes: &[&str], events: Vec<RawEvent>) -> Self {
        let mut hosts = BTreeMap::new();
        hosts.insert("h".to_owned(), Ok(series(WINDOW)));
        Self {
            relay: RelaySnapshot {
                now_ms: NOW,
                lists: vec![list("h", lanes)],
                events,
                ..RelaySnapshot::default()
            },
            series: FakeSeries { hosts, slow: None },
            cfg: FleetConfig::default(),
        }
    }

    fn run(&self) -> FleetReport {
        self.run_at(NOW)
    }

    fn run_at(&self, local_now_ms: i64) -> FleetReport {
        let sources = Sources {
            relay: Ok(self.relay.clone()),
            series: Some(Arc::new(self.series.clone())),
        };
        build_report(&self.cfg, &sources, local_now_ms)
    }

    /// The report as `fleet status` finishes it: completeness is settled when host evidence
    /// enriches the rows. No host observation is collected here, so the relay evidence stands.
    fn run_final(&self) -> FleetReport {
        let mut report = self.run();
        ix_board::fleet::activity::enrich(&mut report, &self.cfg, BTreeMap::new());
        report
    }
}

fn class_of(report: &FleetReport, lane: &str) -> (ClassKind, Option<String>) {
    let row = report
        .rows
        .iter()
        .find(|r| r.lane == lane)
        .unwrap_or_else(|| panic!("no row for {lane}"));
    (row.class, row.reason.clone())
}

fn has_defect(report: &FleetReport, kind: DefectKind) -> bool {
    report.defects.iter().any(|d| d.kind == kind)
}

#[trace("FR-034-AC-1")]
#[test]
fn n_registered_lanes_across_hosts_give_n_rows_with_a_defined_class() {
    let mut hosts = BTreeMap::new();
    for host in ["a", "b", "c"] {
        hosts.insert(host.to_owned(), Ok(series(WINDOW)));
    }
    let world = World {
        relay: RelaySnapshot {
            now_ms: NOW,
            lists: vec![
                list("a", &["a:w:1", "a:w:2"]),
                list("b", &["b:w:1", "b:w:2"]),
                list("c", &["c:w:1"]),
            ],
            events: vec![
                raw("a:w:1", HookKind::PostTool, 5),
                raw("b:w:1", HookKind::SessionEnd, 5),
                raw("c:w:1", HookKind::Stop, 5),
            ],
            ..RelaySnapshot::default()
        },
        series: FakeSeries { hosts, slow: None },
        cfg: FleetConfig::default(),
    };
    let report = world.run();
    assert_eq!(report.rows.len(), 5);
    assert_eq!(class_of(&report, "a:w:1").0, ClassKind::Working);
    assert_eq!(class_of(&report, "b:w:1").0, ClassKind::Dead);
    assert_eq!(class_of(&report, "b:w:2").0, ClassKind::Unknown);
    let json = serde_json::to_string(&report).unwrap();
    assert!(
        json.contains("UNKNOWN"),
        "lanes without turn facts stay unknown"
    );
}

#[trace("FR-034-AC-2", "FR-034-AC-12")]
#[test]
fn hook_evidence_alone_is_working_inside_the_window_and_unknown_one_second_beyond() {
    for kind in [HookKind::Prompt, HookKind::PreTool, HookKind::PostTool] {
        let at = |secs| {
            let mut events = vec![raw("h:w:1", kind, secs)];
            if kind == HookKind::PreTool {
                events.push(raw("h:w:1", HookKind::PostTool, secs));
            }
            World::one_host(&["h:w:1"], events).run()
        };
        assert_eq!(
            class_of(&at(WINDOW), "h:w:1").0,
            ClassKind::Working,
            "{kind:?}"
        );
        assert_eq!(
            class_of(&at(WINDOW + 1), "h:w:1").0,
            if kind == HookKind::PreTool {
                ClassKind::Working
            } else {
                ClassKind::Unknown
            },
            "{kind:?}"
        );
    }
    let report = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)]).run();
    assert!(report.rows[0].evidence.iter().all(|e| e.source != "herdr"));
}

#[trace("FR-034-AC-4", "FR-034-AC-12")]
#[test]
fn an_open_pre_tool_is_working_until_max_tool_runtime_then_unknown_without_turn_facts() {
    let run = |events| class_of(&World::one_host(&["h:w:1"], events).run(), "h:w:1").0;
    assert_eq!(
        run(vec![raw("h:w:1", HookKind::PreTool, TOOL)]),
        ClassKind::Working
    );
    assert_eq!(
        run(vec![raw("h:w:1", HookKind::PreTool, TOOL + 1)]),
        ClassKind::Unknown
    );
    assert_eq!(
        run(vec![
            raw("h:w:1", HookKind::PreTool, TOOL + 100),
            raw("h:w:1", HookKind::PostTool, TOOL + 50),
        ]),
        ClassKind::Unknown
    );
}

#[trace("FR-034-AC-5")]
#[test]
fn repeated_stops_make_a_loop_but_fewer_or_interleaved_do_not() {
    let stops = |n: u64| -> Vec<RawEvent> {
        (0..n)
            .map(|i| raw("h:w:1", HookKind::Stop, 100 + i * 10))
            .collect()
    };
    let run = |events| class_of(&World::one_host(&["h:w:1"], events).run(), "h:w:1").0;
    assert_eq!(run(stops(3)), ClassKind::Unknown);
    assert_eq!(run(stops(2)), ClassKind::Unknown);
    let mut interleaved = stops(3);
    interleaved.push(raw("h:w:1", HookKind::PreTool, 115));
    interleaved.push(raw("h:w:1", HookKind::PostTool, 114));
    assert_eq!(run(interleaved), ClassKind::Working);
}

#[trace("FR-034-AC-9", "FR-034-AC-15")]
#[test]
fn quiet_stale_failed_and_old_sources_add_defects_and_keep_the_lanes() {
    let mut world = World::one_host(
        &["h:w:1", "h:w:2", "h:w:3"],
        vec![
            raw("h:w:1", HookKind::Stop, NO_EVENTS + 1),
            raw("h:w:2", HookKind::Prompt, NO_EVENTS + 1),
        ],
    );
    world.relay.lists.push(HostLaneList {
        refreshed_ms: NOW - 90_000,
        ..list("old", &["old:w:1"])
    });
    let mut bad = series(WINDOW);
    bad.probes[0].ok = false;
    bad.sample_age = Some(Duration::from_secs(61));
    world.series.hosts.insert("old".to_owned(), Ok(bad));
    let report = world.run();
    assert_eq!(class_of(&report, "h:w:1").0, ClassKind::Unknown);
    let no_events = |lane: &str| {
        report
            .defects
            .iter()
            .any(|d| d.kind == DefectKind::NoEvents && d.lane.as_deref() == Some(lane))
    };
    assert!(
        no_events("h:w:2"),
        "a stale prompt with no later event is not quiet"
    );
    assert!(!no_events("h:w:1"), "a newest stop is quiet");
    assert!(!no_events("h:w:3"), "a lane with no event is quiet");
    let defect = report
        .defects
        .iter()
        .find(|d| d.kind == DefectKind::NoEvents && d.lane.as_deref() == Some("h:w:2"))
        .unwrap();
    assert!(defect.reason.contains("lane=h:w:2"));
    assert!(defect.reason.contains(&format!(
        "last_event_ms={}",
        NOW - i64::try_from((NO_EVENTS + 1) * 1000).unwrap()
    )));
    assert!(
        defect
            .reason
            .contains(&format!("hook_silence_secs={}", NO_EVENTS + 1))
    );
    assert_eq!(class_of(&report, "old:w:1").0, ClassKind::Unknown);
    assert!(has_defect(&report, DefectKind::StaleHostRegistry));
    assert!(has_defect(&report, DefectKind::StaleSource));
    assert!(
        report
            .defects
            .iter()
            .any(|d| d.kind == DefectKind::UnreadableSource && d.source == "probe:cpu")
    );
    assert_eq!(report.rows.len(), 4);
}

#[trace("FR-034-AC-11")]
#[test]
fn the_working_window_is_the_relay_value_and_no_second_constant_exists() {
    let events = vec![raw("h:w:1", HookKind::Prompt, 300)];
    let mut short = World::one_host(&["h:w:1"], events.clone());
    short.series.hosts.insert("h".to_owned(), Ok(series(200)));
    assert_eq!(class_of(&short.run(), "h:w:1").0, ClassKind::Unknown);
    let long = World::one_host(&["h:w:1"], events);
    assert_eq!(class_of(&long.run(), "h:w:1").0, ClassKind::Working);
    let sources = [
        include_str!("../src/fleet/classify.rs"),
        include_str!("../src/fleet/config.rs"),
        include_str!("../src/fleet/report.rs"),
        include_str!("../src/fleet/live.rs"),
    ]
    .concat();
    // Capacity ramp-up has an independent duration; this concerns
    // relay-owned classification thresholds only.
    let sources = sources
        .lines()
        .filter(|line| !line.trim_start().starts_with("capacity_rampup:"))
        .collect::<Vec<_>>()
        .join("\n");
    for constant in [
        "from_secs(10 * 60)",
        "from_secs(2 * 60 * 60)",
        "from_secs(30 * 60)",
    ] {
        assert_eq!(
            sources.matches(constant).count(),
            1,
            "{constant} is defined once"
        );
    }
    for literal in ["from_secs(600)", "from_secs(7200)", "from_secs(1800)"] {
        assert!(!sources.contains(literal), "{literal}");
    }
}

#[trace("FR-034-AC-16", "FR-034-AC-12")]
#[test]
fn relay_owned_thresholds_are_refused_locally_and_ix_board_ones_override() {
    for key in [
        "working_window_secs",
        "max_tool_runtime_secs",
        "no_events_after_secs",
    ] {
        let file: toml::Value = toml::from_str(&format!("[fleet]\n{key} = 5\n")).unwrap();
        let error = FleetConfig::from_toml(Some(&file), None)
            .unwrap_err()
            .to_string();
        assert!(error.contains("relay"), "{error}");
    }
    let file: toml::Value =
        toml::from_str("[fleet]\nloop_stops = 5\ndead_after_secs = 60\nmax_clock_skew_secs = 2\n")
            .unwrap();
    let config = FleetConfig::from_toml(Some(&file), None).unwrap();
    assert_eq!(config.loop_stops, 5);
    assert_eq!(config.dead_after, Duration::from_secs(60));
    assert_eq!(config.max_clock_skew, Duration::from_secs(2));
}

#[trace("FR-034-AC-12")]
#[test]
fn dead_after_and_loop_stops_boundaries_classify_as_specified() {
    let registered = |age_secs: u64| {
        let mut world = World::one_host(&["h:w:1"], vec![]);
        world.relay.registrations = vec![RegInfo {
            addr: "h:w:1".to_owned(),
            queue: String::new(),
            session_id: None,
            last_seen_ms: ms_ago(age_secs),
            has_pane: false,
        }];
        world.cfg.dead_after = Duration::from_secs(900);
        class_of(&world.run(), "h:w:1").0
    };
    assert_eq!(registered(900), ClassKind::Dead);
    assert_eq!(registered(901), ClassKind::Dead);
    let mut world = World::one_host(
        &["h:w:1"],
        vec![
            raw("h:w:1", HookKind::Stop, 50),
            raw("h:w:1", HookKind::Stop, 40),
        ],
    );
    world.cfg.loop_stops = 2;
    assert_eq!(class_of(&world.run(), "h:w:1").0, ClassKind::Unknown);
}

#[trace("FR-034-AC-13")]
#[test]
fn clock_skew_raises_a_defect_and_ages_stay_on_the_relay_clock() {
    let world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 100)]);
    let baseline = world.run_at(NOW);
    assert!(!has_defect(&baseline, DefectKind::ClockSkew));
    let skewed = world.run_at(NOW + 31_000);
    assert!(has_defect(&skewed, DefectKind::ClockSkew));
    assert_eq!(skewed.rows[0].state_age_secs, Some(100));
    assert_eq!(skewed.rows[0].class, ClassKind::Working);
    assert!(!has_defect(
        &world.run_at(NOW + 30_000),
        DefectKind::ClockSkew
    ));
}

#[trace("FR-034-AC-14")]
#[test]
fn one_slow_host_is_a_defect_within_the_bound_and_leaves_other_rows_alone() {
    let mut hosts = BTreeMap::new();
    for host in ["a", "b"] {
        hosts.insert(host.to_owned(), Ok(series(WINDOW)));
    }
    let mut world = World {
        relay: RelaySnapshot {
            now_ms: NOW,
            lists: vec![list("a", &["a:w:1"]), list("b", &["b:w:1"])],
            events: vec![
                raw("a:w:1", HookKind::Prompt, 5),
                raw("b:w:1", HookKind::Prompt, 5),
            ],
            ..RelaySnapshot::default()
        },
        series: FakeSeries { hosts, slow: None },
        cfg: FleetConfig::default(),
    };
    let baseline = world.run();
    world.cfg.host_timeout = Duration::from_millis(200);
    world.series.slow = Some(("b".to_owned(), Duration::from_secs(3)));
    let started = Instant::now();
    let report = world.run();
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(
        serde_json::to_value(&report.rows[0]).unwrap(),
        serde_json::to_value(&baseline.rows[0]).unwrap()
    );
    assert_eq!(report.rows.len(), 2);
    assert!(
        report
            .defects
            .iter()
            .any(|d| d.kind == DefectKind::UnreadableSource && d.host.as_deref() == Some("b"))
    );
}

#[trace("FR-034-AC-15")]
#[test]
fn text_and_json_carry_the_same_report_and_identical_evidence_gives_identical_json() {
    let mut world = World::one_host(&["h:w:1", "h:w:2"], vec![raw("h:w:1", HookKind::Prompt, 5)]);
    world.cfg.scope_lanes = Some(vec!["h:w:1".into(), "h:w:2".into(), "h:w:3".into()]);
    let report = world.run();
    let text = render_text(&report);
    let json = serde_json::to_value(&report).unwrap();
    for row in json["rows"].as_array().unwrap() {
        let lane = row["lane"].as_str().unwrap();
        let line = text.lines().find(|l| l.starts_with(lane)).unwrap();
        let class = match row["reason"].as_str() {
            Some(reason) => format!("{}({reason})", row["class"].as_str().unwrap()),
            None => row["class"].as_str().unwrap().to_owned(),
        };
        assert!(line.contains(&class), "{line} vs {class}");
    }
    assert_eq!(
        text.lines().filter(|l| l.starts_with("defect:")).count(),
        json["defects"].as_array().unwrap().len()
    );
    assert!(text.ends_with(&format!("evidence_complete: {}", json["evidence_complete"])));
    let mask = |mut value: serde_json::Value| {
        value["run_ms"] = serde_json::Value::Null;
        for row in value["rows"].as_array_mut().unwrap() {
            row["state_age_secs"] = serde_json::Value::Null;
        }
        value
    };
    assert_eq!(mask(json), mask(serde_json::to_value(world.run()).unwrap()));
}

struct CannedProm(BTreeMap<&'static str, &'static str>);
impl PromQuery for CannedProm {
    fn query(&self, expr: &str) -> Result<String, SourceError> {
        self.0
            .iter()
            .find(|(prefix, _)| expr.starts_with(*prefix))
            .map(|(_, body)| (*body).to_owned())
            .ok_or_else(|| SourceError(format!("unexpected query {expr}")))
    }
}

fn vector(samples: &str) -> &'static str {
    Box::leak(
        format!(r#"{{"status":"success","data":{{"resultType":"vector","result":[{samples}]}}}}"#)
            .into_boxed_str(),
    )
}

#[trace("FR-034-AC-11", "FR-034-AC-9")]
#[test]
fn prometheus_responses_become_host_series_with_relay_thresholds() {
    let mut canned = BTreeMap::new();
    canned.insert(
        "ix_fleet_probe_ok",
        vector(r#"{"metric":{"source":"cpu"},"value":[1,"1"]},{"metric":{"source":"compilers"},"value":[1,"0"]}"#),
    );
    canned.insert(
        "ix_fleet_config",
        vector(r#"{"metric":{"name":"working_window"},"value":[1,"300"]},{"metric":{"name":"max_tool_runtime"},"value":[1,"7200"]},{"metric":{"name":"no_events_after"},"value":[1,"1800"]}"#),
    );
    canned.insert(
        "ix_fleet_lane_compile_seconds_total",
        vector(r#"{"metric":{"lane":"host-d:wB:pN"},"value":[1,"42.5"]}"#),
    );
    canned.insert(
        "ix_fleet_host_busy_ratio",
        vector(r#"{"metric":{"host":"host-d"},"value":[1,"0.73"]}"#),
    );
    canned.insert(
        "time() - timestamp",
        vector(r#"{"metric":{},"value":[1,"12"]}"#),
    );
    let source = PrometheusSeries {
        query: CannedProm(canned),
    };
    let read = source.host_series("host-d").unwrap();
    assert_eq!(read.config.working_window, Some(Duration::from_secs(300)));
    assert_eq!(read.compile_seconds.get("host-d:wb:pn"), Some(&42.5));
    assert_eq!(read.busy_ratio, Some(0.73));
    assert_eq!(read.sample_age, Some(Duration::from_secs(12)));
    assert_eq!(read.probes.iter().filter(|p| !p.ok).count(), 1);
    let failing = PrometheusSeries {
        query: CannedProm(BTreeMap::new()),
    };
    assert!(failing.host_series("host-d").is_err());
    let bad = PrometheusSeries {
        query: CannedProm(BTreeMap::from([("ix_fleet", r#"{"status":"error"}"#)])),
    };
    assert!(bad.host_series("host-d").is_err());
}

#[trace("FR-038-AC-23")]
#[test]
fn invalid_duplicate_and_missing_busy_samples_are_busy_only_reading_errors() {
    let read = |busy: &'static str| {
        PrometheusSeries {
            query: CannedProm(BTreeMap::from([
                ("ix_fleet_host_busy_ratio", vector(busy)),
                (
                    "ix_fleet_probe_ok",
                    vector(r#"{"metric":{"source":"cpu"},"value":[1,"1"]}"#),
                ),
                (
                    "ix_fleet_config",
                    vector(r#"{"metric":{"name":"working_window"},"value":[1,"300"]},{"metric":{"name":"max_tool_runtime"},"value":[1,"7200"]},{"metric":{"name":"no_events_after"},"value":[1,"1800"]}"#),
                ),
                ("ix_fleet_lane_compile_seconds_total", vector("")),
                (
                    "time() - timestamp(ix_fleet_host_busy_ratio",
                    vector(r#"{"metric":{},"value":[1,"12"]}"#),
                ),
                (
                    "time() - timestamp",
                    vector(r#"{"metric":{},"value":[1,"12"]}"#),
                ),
            ])),
        }
        .host_series("host-a")
        .unwrap()
    };

    let invalid = read(r#"{"metric":{"host":"host-a"},"value":[1,"NaN"]}"#);
    assert!(invalid.busy_ratio.is_none());
    assert!(invalid.busy_ratio_error.is_some());
    assert_eq!(
        invalid
            .probes
            .iter()
            .map(|probe| probe.source.as_str())
            .collect::<Vec<_>>(),
        ["cpu"]
    );
    assert_eq!(
        invalid.config.working_window,
        Some(Duration::from_secs(300))
    );
    let invalid_report = report_with_busy_reading(invalid);
    assert!(invalid_report.defects.iter().any(|defect| {
        defect.source == "prometheus.host_busy"
            && defect.host.as_deref() == Some("host-a")
            && defect.kind == DefectKind::UnreadableSource
    }));

    let out_of_range = read(r#"{"metric":{"host":"host-a"},"value":[1,"1.5"]}"#);
    assert!(out_of_range.busy_ratio.is_none());
    assert!(out_of_range.busy_ratio_error.is_some());

    let duplicate = read(
        r#"{"metric":{"host":"host-a","job":"watcher"},"value":[1,"0.2"]},{"metric":{"host":"host-a","job":"other"},"value":[1,"0.3"]}"#,
    );
    assert!(duplicate.busy_ratio.is_none());
    assert!(duplicate.busy_ratio_error.is_some());
    assert_eq!(duplicate.busy_sample_age, Some(Duration::from_secs(12)));

    let missing = read("");
    assert!(missing.busy_ratio.is_none());
    assert!(missing.busy_ratio_error.is_none());
    assert!(
        missing
            .absent
            .iter()
            .any(|name| name == live::series::HOST_BUSY_RATIO)
    );
    let missing_report = report_with_busy_reading(missing);
    assert!(missing_report.defects.iter().any(|defect| {
        defect.source == "prometheus.host_busy"
            && defect.host.as_deref() == Some("host-a")
            && defect.kind == DefectKind::UnreadableSource
    }));
}

/// The live luna loss: the watcher pushed nothing for three minutes, so both of the host's
/// series were old. No lane row is read from their age, so no row or host loses evidence.
#[trace("FR-034-AC-51", "FR-038-AC-36")]
#[test]
fn a_stale_host_series_is_named_and_leaves_the_hosts_lanes_incomplete() {
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::PostTool, 5)]);
    let reading = world.series.hosts.get_mut("h").unwrap().as_mut().unwrap();
    reading.sample_age = Some(Duration::from_secs(180));
    reading.busy_sample_age = Some(Duration::from_secs(180));

    let report = world.run_final();

    assert!(!report.rows[0].evidence_complete, "{:?}", report.defects);
    assert!(!report.hosts[0].evidence_complete);
    let lost = ix_board::fleet::tick::LostSource::from_defects(&report.defects, &[], NOW);
    let named: Vec<_> = lost
        .iter()
        .map(|lost| {
            (
                lost.source.as_str(),
                lost.host.as_deref(),
                lost.affects.as_str(),
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            ("prometheus", Some("h"), "host:h"),
            ("prometheus.host_busy", Some("h"), "none")
        ]
    );
    assert!(lost[0].reason.contains("180s old"), "{}", lost[0].reason);
}

const ELEVEN: [&str; 11] = [
    "h:w:1", "h:w:2", "h:w:3", "h:w:4", "h:w:5", "h:w:6", "h:w:7", "h:w:8", "h:w:9", "h:w:10",
    "h:w:11",
];

fn eleven_lanes() -> World {
    let mut world = World::one_host(
        &ELEVEN,
        ELEVEN
            .iter()
            .map(|lane| raw(lane, HookKind::PostTool, 5))
            .collect(),
    );
    let reading = world.series.hosts.get_mut("h").unwrap().as_mut().unwrap();
    reading.busy_ratio = Some(0.2);
    reading.busy_sample_age = Some(Duration::from_secs(1));
    world
}

fn classes(report: &FleetReport) -> Vec<(String, ClassKind)> {
    report
        .rows
        .iter()
        .map(|row| (row.lane.clone(), row.class))
        .collect()
}

fn incomplete(report: &FleetReport) -> Vec<String> {
    report
        .rows
        .iter()
        .filter(|row| !row.evidence_complete)
        .map(|row| row.lane.clone())
        .collect()
}

/// Every single lost fact against eleven lanes: the classes never change and only the lanes
/// whose evidence is read from that fact are incomplete.
#[trace("FR-034-AC-51", "FR-034-AC-54")]
#[test]
fn each_lost_fact_voids_only_the_lanes_that_read_it() {
    type Fault = fn(&mut World);
    fn series_of(world: &mut World) -> &mut HostSeries {
        world.series.hosts.get_mut("h").unwrap().as_mut().unwrap()
    }
    fn lose(world: &mut World, fact: &str) {
        series_of(world)
            .lost
            .insert(fact.to_owned(), "HTTP 500".to_owned());
    }
    fn failed_probe(world: &mut World, source: &str) {
        series_of(world).probes.push(ProbeReading {
            source: source.to_owned(),
            ok: false,
            failure: None,
        });
    }
    fn lose_source(world: &mut World, source: &str) {
        world
            .relay
            .source_errors
            .insert(source.to_owned(), "timed out".into());
    }
    let complete = eleven_lanes().run_final();
    assert_eq!(complete.rows.len(), 11);
    assert!(complete.evidence_complete, "{:?}", complete.defects);
    let all: Vec<String> = complete.rows.iter().map(|row| row.lane.clone()).collect();
    let only_third = vec!["h:w:3".to_owned()];
    let faults: [(&str, Fault, Vec<String>); 15] = [
        (
            "series age unread",
            |world| {
                series_of(world).sample_age = None;
                lose(world, "prometheus.sample_age");
            },
            all.clone(),
        ),
        (
            "series stale",
            |world| series_of(world).sample_age = Some(Duration::from_secs(180)),
            all.clone(),
        ),
        (
            "all scopes unread",
            |world| lose_source(world, "relay.lane_scope"),
            all.clone(),
        ),
        (
            "activity unread",
            |world| lose_source(world, "relay.activity"),
            all.clone(),
        ),
        (
            "registrations unread",
            |world| lose_source(world, "relay.registrations"),
            all.clone(),
        ),
        (
            "host busy omitted",
            |world| series_of(world).busy_ratio = None,
            Vec::new(),
        ),
        (
            "compile query failed",
            |world| lose(world, "prometheus.compile_seconds"),
            Vec::new(),
        ),
        (
            "probe query failed",
            |world| lose(world, "prometheus.probes"),
            all.clone(),
        ),
        (
            "capacity probe failed",
            |world| failed_probe(world, "capacity"),
            Vec::new(),
        ),
        (
            "inbox depths unread",
            |world| {
                world
                    .relay
                    .source_errors
                    .insert("relay.input".into(), "timed out".into());
            },
            Vec::new(),
        ),
        (
            "one lane scope corrupt",
            |world| {
                world.relay.lane_errors.insert(
                    ("h:w:3".into(), "relay.lane_scope".into()),
                    "did not decode".into(),
                );
            },
            only_third.clone(),
        ),
        (
            "one lane's history incomplete",
            |world| {
                world.relay.unreadable_lane_events.insert("h:w:3".into(), 1);
            },
            only_third,
        ),
        (
            "redis probe failed",
            |world| failed_probe(world, "redis"),
            all.clone(),
        ),
        (
            "pauses unread",
            |world| {
                world
                    .relay
                    .source_errors
                    .insert("relay.lane_pause".into(), "timed out".into());
            },
            all.clone(),
        ),
        (
            "host unreadable",
            |world| {
                world
                    .series
                    .hosts
                    .insert("h".into(), Err(SourceError("HTTP 500".into())));
            },
            all,
        ),
    ];
    for (name, fault, expected) in faults {
        let mut world = eleven_lanes();
        fault(&mut world);
        let report = world.run_final();
        // With no hook evidence at all a lane has no class to keep; only completeness applies.
        if name != "activity unread" {
            assert_eq!(classes(&report), classes(&complete), "{name}");
        }
        assert_eq!(
            incomplete(&report),
            expected,
            "{name}: {:?}",
            report.defects
        );
    }
}

/// One query that fails loses its own fact; the rest of the host's series are kept.
#[trace("FR-034-AC-54")]
#[test]
fn a_failed_prometheus_query_keeps_the_hosts_other_series() {
    let source = PrometheusSeries {
        query: CannedProm(BTreeMap::from([
            (
                "ix_fleet_config",
                vector(r#"{"metric":{"name":"working_window"},"value":[1,"300"]}"#),
            ),
            (
                "ix_fleet_probe_ok",
                vector(r#"{"metric":{"source":"cpu"},"value":[1,"1"]}"#),
            ),
        ])),
    };
    let read = source.host_series("h").unwrap();
    assert_eq!(read.config.working_window, Some(Duration::from_secs(300)));
    assert_eq!(read.probes.len(), 1);
    assert!(read.busy_ratio_error.is_some());
    assert!(read.lost.contains_key("prometheus.compile_seconds"));
}

/// A query that hangs costs its own fact: it gets a share of the host's budget, not all of it.
#[trace("FR-034-AC-54")]
#[test]
fn a_stalled_prometheus_query_keeps_the_hosts_other_series() {
    struct Stalled(CannedProm, Duration);
    impl PromQuery for Stalled {
        fn query(&self, expr: &str) -> Result<String, SourceError> {
            self.0.query(expr)
        }
        fn budget(&self) -> Option<Duration> {
            Some(self.1)
        }
        fn query_within(&self, expr: &str, limit: Duration) -> Result<String, SourceError> {
            if expr.starts_with("ix_fleet_probe_ok") {
                std::thread::sleep(limit);
                return Err(SourceError("timed out".into()));
            }
            self.query(expr)
        }
    }
    let budget = Duration::from_secs(2);
    let source = PrometheusSeries {
        query: Stalled(
            CannedProm(BTreeMap::from([(
                "ix_fleet_config",
                vector(r#"{"metric":{"name":"working_window"},"value":[1,"300"]}"#),
            )])),
            budget,
        ),
    };
    let started = std::time::Instant::now();
    let read = source.host_series("h").unwrap();
    assert!(started.elapsed() < budget, "{:?}", started.elapsed());
    assert!(read.lost.contains_key("prometheus.probes"));
    assert_eq!(read.config.working_window, Some(Duration::from_secs(300)));
}

/// A lost action-send read says nothing about any lane.
#[trace("FR-034-AC-51")]
#[test]
fn an_unreadable_action_send_record_voids_no_lane() {
    let world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::PostTool, 5)]);
    let mut report = world.run_final();
    report.add_unreadable_source(
        ix_board::fleet::UnscopedSource::RelayActionSends,
        "recording gap".to_owned(),
    );
    assert!(report.rows[0].evidence_complete, "{:?}", report.defects);
    assert!(report.hosts[0].evidence_complete);
    assert!(!report.evidence_complete);
}

fn report_with_busy_reading(reading: HostSeries) -> FleetReport {
    let mut world = World::one_host(&["host-a:w:1"], vec![]);
    world.series.hosts.insert("host-a".to_owned(), Ok(reading));
    world.run()
}

#[trace("FR-038-AC-23")]
#[test]
fn stale_busy_ratio_is_a_host_defect_and_not_used_by_the_tick() {
    let mut world = World::one_host(&["h:w:1"], vec![]);
    world.cfg.push_interval = Duration::from_secs(30);
    let reading = world.series.hosts.get_mut("h").unwrap().as_mut().unwrap();
    reading.busy_ratio = Some(0.2);
    // This falls between the configured threshold (60s) and a mismatched 120s
    // threshold, so both the defect and report output must use the same bound.
    reading.busy_sample_age = Some(Duration::from_secs(90));

    let report = world.run();

    assert!(!report.host_busy.contains_key("h"));
    assert!(report.defects.iter().any(|defect| {
        defect.kind == DefectKind::StaleSource
            && defect.source == "prometheus.host_busy"
            && defect.host.as_deref() == Some("h")
    }));
}

#[trace("FR-034-AC-9")]
#[test]
fn a_failed_relay_read_is_a_defect_with_no_rows() {
    let sources = Sources {
        relay: Err(SourceError("connection refused".to_owned())),
        series: Some(Arc::new(FakeSeries {
            hosts: BTreeMap::new(),
            slow: None,
        })),
    };
    let report = build_report(&FleetConfig::default(), &sources, NOW);
    assert!(report.rows.is_empty() && !report.evidence_complete);
    assert_eq!(report.coverage(), Coverage::Failed);
}

#[trace("FR-034-AC-1")]
#[test]
fn stored_relay_events_parse_and_unreadable_ones_are_refused() {
    let good = r#"{"addr":"h:w:1","server_ms":5,"kind":"pre_tool","tool":"Bash"}"#;
    let parsed = parse_event(good).unwrap();
    assert_eq!(parsed.addr, "h:w:1");
    assert_eq!(parsed.event.kind, HookKind::PreTool);
    assert!(parse_event(r#"{"addr":"h:w:1","server_ms":5,"kind":"mystery"}"#).is_none());
    assert!(parse_event("not json").is_none());
}

#[trace("FR-034-AC-4")]
#[test]
fn a_later_stop_or_idle_event_ends_an_open_pre_tool() {
    // A later blocked hook makes the lane BLOCKED instead (FR-034-AC-46, state tests).
    for later in [HookKind::Stop, HookKind::Idle] {
        // An interrupted tool: the pre_tool is older than max_tool_runtime but not the newest
        // event, so the lane is neither STUCK nor kept WORKING by it.
        let report = World::one_host(
            &["h:w:1"],
            vec![
                raw("h:w:1", HookKind::PreTool, TOOL + 100),
                raw("h:w:1", later, TOOL + 50),
            ],
        )
        .run();
        assert_eq!(
            class_of(&report, "h:w:1").0,
            ClassKind::Unknown,
            "{later:?}"
        );
        // Inside the working window the pre_tool still counts as hook evidence.
        let recent = World::one_host(
            &["h:w:1"],
            vec![
                raw("h:w:1", HookKind::PreTool, 100),
                raw("h:w:1", later, 50),
            ],
        )
        .run();
        assert_eq!(
            class_of(&recent, "h:w:1").0,
            ClassKind::Working,
            "{later:?}"
        );
    }
    // Still open when it is the newest event.
    let stuck = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::PreTool, TOOL + 1)]).run();
    assert_eq!(class_of(&stuck, "h:w:1").0, ClassKind::Unknown);
}

#[trace("FR-034-AC-17")]
#[test]
fn absent_sources_and_unresolvable_registrations_are_run_level_defects() {
    let mut world = World::one_host(&["h:w:1"], vec![]);
    world.relay.activity_absent = true;
    world.relay.lane_registry_absent = true;
    world.relay.registration_defects =
        vec!["registration lead-b: record did not decode".to_owned()];
    world.relay.stale_registrations =
        vec!["registration lead-a: no verified session/pane/place binding".to_owned()];
    let report = world.run();
    assert!(has_defect(&report, DefectKind::RelayActivityAbsent));
    assert!(has_defect(&report, DefectKind::LaneRegistryAbsent));
    let registrations: Vec<_> = report
        .notices
        .iter()
        .filter(|d| d.source == "relay.registrations")
        .collect();
    assert_eq!(registrations.len(), 1);
    assert!(registrations.iter().any(|d| d.reason.contains("lead-a")));
    assert_eq!(
        registrations
            .iter()
            .find(|d| d.reason.contains("lead-a"))
            .unwrap()
            .kind,
        DefectKind::StaleRegistration
    );
    assert!(report.defects.iter().any(|defect| {
        defect.source == "relay.registrations"
            && defect.reason.contains("lead-b")
            && defect.kind == DefectKind::UnreadableSource
    }));
    assert!(!report.evidence_complete);
    assert_eq!(report.coverage(), Coverage::Partial);

    // A watcher series absent on every host is one run-level defect; absent on one host is not.
    let mut world = World::one_host(&["h:w:1", "g:w:1"], vec![]);
    let mut gone = series(WINDOW);
    gone.absent = vec!["ix_fleet_lane_compile_seconds_total".to_owned()];
    world.series.hosts.insert("h".to_owned(), Ok(gone.clone()));
    world
        .series
        .hosts
        .insert("g".to_owned(), Ok(series(WINDOW)));
    assert!(!has_defect(&world.run(), DefectKind::SeriesAbsent));
    world.series.hosts.insert("g".to_owned(), Ok(gone));
    let report = world.run();
    assert_eq!(
        report
            .defects
            .iter()
            .filter(|d| d.kind == DefectKind::SeriesAbsent)
            .count(),
        1
    );
}

#[trace("FR-034-AC-18", "FR-034-AC-9")]
#[test]
fn the_report_carries_per_host_capacity_with_unreachable_as_not_working() {
    let mut world = World::one_host(&["h:w:1", "h:w:2"], vec![raw("h:w:1", HookKind::Prompt, 5)]);
    world.relay.lists.push(HostLaneList {
        refreshed_ms: NOW - 90_000,
        ..list("old", &["old:w:1"])
    });
    world
        .series
        .hosts
        .insert("old".to_owned(), Ok(series(WINDOW)));
    let report = world.run();
    let summary: Vec<_> = report
        .hosts
        .iter()
        .map(|h| (h.host.as_str(), h.lanes, h.working, h.not_working))
        .collect();
    assert_eq!(summary, [("h", 2, 1, 1), ("old", 1, 0, 1)]);
    assert!(render_text(&report).contains("host old: lanes=1 working=0 not_working=1"));
}

#[trace("FR-034-AC-19")]
#[test]
fn an_unreadable_prometheus_keeps_hook_evidence_with_marked_default_thresholds() {
    let events = vec![
        raw("h:w:1", HookKind::Prompt, 100),
        raw("h:w:2", HookKind::PreTool, TOOL + 1),
    ];
    let mut world = World::one_host(&["h:w:1", "h:w:2"], events);
    // Unset URL: one run-level defect with the remedy, no per-host defects.
    let sources = Sources {
        relay: Ok(world.relay.clone()),
        series: None,
    };
    let report = build_report(&world.cfg, &sources, NOW);
    assert_eq!(class_of(&report, "h:w:1").0, ClassKind::Working);
    assert_eq!(class_of(&report, "h:w:2").0, ClassKind::Unknown);
    assert!(report.rows.iter().all(|r| r.thresholds_defaulted));
    let prom: Vec<_> = report
        .defects
        .iter()
        .filter(|d| d.source == "prometheus")
        .collect();
    assert_eq!(prom.len(), 1);
    assert!(
        prom[0]
            .reason
            .contains("set IX_PROMETHEUS_URL or [fleet] prometheus_url")
    );
    // A host that fails to read is marked the same way, with its own reason.
    world.series.hosts.insert(
        "h".to_owned(),
        Err(SourceError("client build failed: tls".to_owned())),
    );
    let report = world.run_final();
    assert_eq!(class_of(&report, "h:w:1").0, ClassKind::Working);
    assert!(report.rows.iter().all(|r| r.thresholds_defaulted));
    assert!(
        report
            .defects
            .iter()
            .any(|d| d.reason.contains("client build failed"))
    );
    // A healthy host is not marked.
    let healthy = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)]).run();
    assert!(healthy.rows.iter().all(|r| !r.thresholds_defaulted));
}

#[trace("FR-034-AC-19", "FR-034-AC-9")]
#[test]
fn a_registration_does_not_override_a_lapsed_host_list() {
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)]);
    world.relay.lists.push(HostLaneList {
        refreshed_ms: NOW - 90_000,
        ..list("old", &["old:w:1"])
    });
    world.relay.registrations = vec![RegInfo {
        addr: "old:w:1".to_owned(),
        queue: String::new(),
        session_id: None,
        last_seen_ms: NOW - 1000,
        has_pane: true,
    }];
    world
        .series
        .hosts
        .insert("old".to_owned(), Ok(series(WINDOW)));
    let report = world.run();
    assert_eq!(class_of(&report, "old:w:1").0, ClassKind::Unknown);
    assert!(has_defect(&report, DefectKind::StaleHostRegistry));
}

#[trace("FR-034-AC-17")]
#[test]
fn empty_prometheus_results_mark_the_required_series_absent_under_one_set_of_names() {
    use ix_board::fleet::live::series;
    let empty = vector("");
    let source = PrometheusSeries {
        query: CannedProm(BTreeMap::from([
            ("ix_fleet_probe_ok", empty),
            ("ix_fleet_config", empty),
            ("ix_fleet_lane_compile_seconds_total", empty),
            ("ix_fleet_host_busy_ratio", empty),
            ("time() - timestamp", empty),
        ])),
    };
    let read = source.host_series("h").unwrap();
    assert_eq!(
        read.absent,
        [
            series::HOST_BUSY_RATIO,
            series::PROBE_OK,
            series::CONFIG,
            series::COMPILE_SECONDS
        ]
    );
    assert_eq!(series::PROBE_OK, "ix_fleet_probe_ok_ratio");
    assert_eq!(series::CONFIG, "ix_fleet_config_seconds");
    assert_eq!(
        series::COMPILE_SECONDS,
        "ix_fleet_lane_compile_seconds_total"
    );
    assert_eq!(series::HOST_BUSY_RATIO, "ix_fleet_host_busy_ratio");
}

#[trace("FR-034-AC-20")]
#[test]
fn a_readable_prometheus_without_the_always_present_series_raises_one_naming_defect() {
    use ix_board::fleet::live::series;
    let mut world = World::one_host(&["h:w:1", "g:w:1"], vec![]);
    let mut wrong = series(WINDOW);
    wrong.absent = vec![series::PROBE_OK.to_owned(), series::CONFIG.to_owned()];
    world.series.hosts.insert("h".to_owned(), Ok(wrong.clone()));
    world.series.hosts.insert("g".to_owned(), Ok(wrong));
    let report = world.run();
    let naming: Vec<_> = report
        .defects
        .iter()
        .filter(|d| d.kind == DefectKind::SeriesNamingUnverified)
        .collect();
    assert_eq!(naming.len(), 1);
    assert!(
        naming[0].reason.contains(series::PROBE_OK) && naming[0].reason.contains(series::CONFIG)
    );
    assert!(!has_defect(&report, DefectKind::SeriesAbsent));
    // One of the two series present on any host: no naming defect.
    let mut partial = series(WINDOW);
    partial.absent = vec![series::PROBE_OK.to_owned()];
    world.series.hosts.insert("h".to_owned(), Ok(partial));
    assert!(!has_defect(
        &world.run(),
        DefectKind::SeriesNamingUnverified
    ));
    // An unreadable Prometheus is not a naming problem.
    world
        .series
        .hosts
        .insert("h".to_owned(), Err(SourceError("503".to_owned())));
    world
        .series
        .hosts
        .insert("g".to_owned(), Err(SourceError("503".to_owned())));
    assert!(!has_defect(
        &world.run(),
        DefectKind::SeriesNamingUnverified
    ));
}

#[trace("FR-034-AC-21")]
#[test]
fn per_host_absence_is_visible_even_when_other_hosts_have_data() {
    let mut world = World::one_host(&["h:w:1", "g:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)]);
    // Host `n` has a registration and no published lane list; host `g` has a list and lanes
    // with no hook event while `h` has events.
    world.relay.lists.push(list("g", &["g:w:1"]));
    world
        .relay
        .lists
        .retain(|l| l.machine.as_str() != "h" || !l.lanes.is_empty());
    world.relay.registrations = vec![RegInfo {
        addr: "n:w:1".to_owned(),
        queue: String::new(),
        session_id: None,
        last_seen_ms: NOW - 1000,
        has_pane: true,
    }];
    world
        .series
        .hosts
        .insert("n".to_owned(), Ok(series(WINDOW)));
    world
        .series
        .hosts
        .insert("g".to_owned(), Ok(series(WINDOW)));
    let report = world.run();
    assert_eq!(class_of(&report, "n:w:1").0, ClassKind::Unknown);
    let on = |kind, host: &str| {
        report
            .defects
            .iter()
            .filter(|d| d.kind == kind && d.host.as_deref() == Some(host))
            .count()
    };
    assert_eq!(on(DefectKind::HostLaneListAbsent, "n"), 1);
    assert_eq!(on(DefectKind::HostHookEventsAbsent, "g"), 1);
    assert_eq!(on(DefectKind::HostHookEventsAbsent, "n"), 1);
    assert_eq!(on(DefectKind::HostHookEventsAbsent, "h"), 0);
    assert_eq!(on(DefectKind::HostLaneListAbsent, "h"), 0);
    assert_eq!(class_of(&report, "h:w:1").0, ClassKind::Working);
    // With the whole stream absent only the run-level defect is raised, not one per host.
    world.relay.activity_absent = true;
    assert_eq!(on_count(&world.run(), DefectKind::HostHookEventsAbsent), 0);
}

fn on_count(report: &FleetReport, kind: DefectKind) -> usize {
    report
        .defects
        .iter()
        .chain(&report.notices)
        .filter(|d| d.kind == kind)
        .count()
}

#[test]
#[trace("FR-034-AC-19")]
fn watcher_publisher_failure_is_one_cause_instead_of_dependent_metric_defects() {
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Stop, 5)]);
    world.relay.metrics_failures.insert(
        "h".into(),
        "connect_failed: Permission denied; macOS Local Network permission for relay-watcher"
            .into(),
    );
    world
        .series
        .hosts
        .insert("h".into(), Ok(HostSeries::default()));
    let report = world.run();
    let failures: Vec<_> = report
        .defects
        .iter()
        .filter(|d| d.source == "relay.metrics" || d.source.starts_with("prometheus"))
        .collect();
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert!(failures[0].reason.contains("Local Network permission"));
    assert!(report.rows[0].thresholds_defaulted);
    let mut with_probe = HostSeries::default();
    with_probe.probes.push(ProbeReading {
        source: "cpu".into(),
        ok: false,
        failure: Some("cpu read failed".into()),
    });
    world.series.hosts.insert("h".into(), Ok(with_probe));
    assert!(world.run().defects.iter().any(|d| d.source == "probe:cpu"));
    world
        .series
        .hosts
        .insert("h".into(), Err(SourceError("HTTP 500".into())));
    assert!(
        world
            .run()
            .defects
            .iter()
            .any(|d| d.source == "prometheus" && d.reason == "HTTP 500")
    );
}

fn receipt(id: &str, outcome: ReceiptOutcome, queue: &str) -> ReceiptEvent {
    ReceiptEvent {
        event_id: format!("{id}/{outcome:?}"),
        original_id: id.to_owned(),
        attempt_id: None,
        outcome,
        sender: "s".to_owned(),
        target: queue.to_owned(),
        event_time_ms: Some(1),
        observed_at_ms: 1,
        evidence: None,
        reason: None,
        handoff: None,
    }
}

fn page(
    events: Vec<ReceiptEvent>,
    reasons: Vec<ReceiptCoverageReason>,
    next: Option<&str>,
) -> ReceiptExport {
    ReceiptExport {
        requested_since_ms: 0,
        requested_until_ms: 0,
        covered_since_ms: None,
        covered_until_ms: None,
        instrumentation_start_ms: None,
        retention_boundary_ms: 0,
        recording_gap_start_ms: Some(10),
        recording_gap_end_ms: Some(20),
        pending_observations: 3,
        complete: reasons.is_empty(),
        reasons,
        events: events
            .into_iter()
            .map(|event| OrderedReceipt {
                cursor: "1-0".to_owned(),
                event,
            })
            .collect(),
        next_cursor: next.map(str::to_owned),
        has_more: next.is_some(),
    }
}

/// The paged receipt read `fleet assign` and the assignment completion use.
#[trace("FR-035-AC-16")]
#[test]
fn receipt_pages_are_followed_by_cursor_and_the_read_is_bounded() {
    let mut cursors = Vec::new();
    let (events, gaps) = live::collect_receipts(|after| {
        cursors.push(after.clone());
        Ok(match after.as_deref() {
            None => page(
                vec![receipt("a", ReceiptOutcome::Queued, "q")],
                vec![],
                Some("c1"),
            ),
            Some(_) => page(
                vec![receipt("b", ReceiptOutcome::Queued, "q")],
                vec![],
                None,
            ),
        })
    })
    .unwrap();
    assert_eq!(events.len(), 2);
    assert!(gaps.is_empty());
    assert_eq!(cursors, vec![None, Some("c1".to_owned())]);

    let mut reads = 0;
    let error = live::collect_receipts(|_| {
        reads += 1;
        Ok(page(vec![], vec![], Some("more")))
    })
    .unwrap_err();
    let bound =
        relay_core::receipts::RECEIPT_EVENT_CAP / relay_core::receipts::RECEIPT_PAGE_CAP + 1;
    assert_eq!(reads, bound);
    assert!(error.0.contains(&bound.to_string()));
}

#[trace("FR-035-AC-16")]
#[test]
fn receipt_coverage_reasons_split_into_failures_and_gaps() {
    use ReceiptCoverageReason::{
        BeforeInstrumentation, CursorEvicted, CursorUnavailable, ObservationPending, RecordingGap,
        Retention, SourceUnavailable,
    };
    for strict in [SourceUnavailable, CursorEvicted, CursorUnavailable] {
        let error = live::collect_receipts(|_| Ok(page(vec![], vec![strict], None))).unwrap_err();
        assert!(error.0.contains(&format!("{strict:?}")), "{}", error.0);
    }
    let (_, gaps) = live::collect_receipts(|_| {
        let mut instrumented = page(
            vec![],
            vec![
                BeforeInstrumentation,
                RecordingGap,
                ObservationPending,
                Retention,
            ],
            None,
        );
        instrumented.instrumentation_start_ms = Some(1);
        Ok(instrumented)
    })
    .unwrap();
    assert_eq!(gaps.len(), 4);
    assert!(
        gaps[0].starts_with(
            "before_instrumentation: requested_since_ms=0, instrumentation_start_ms=1"
        )
    );
    assert!(gaps[1].contains("recording_gap: start_ms=Some(10), end_ms=Some(20)"));
    assert!(gaps[2].contains("observation_pending: pending_observations=3"));
    assert!(gaps[3].contains("retention: requested_since_ms=0, retention_boundary_ms=0"));
    let (_, none) =
        live::collect_receipts(|_| Ok(page(vec![], vec![BeforeInstrumentation], None))).unwrap();
    assert_eq!(none.len(), 1);
    assert!(none[0].starts_with("no_instrumentation_start:"));
}

#[trace("FR-034-AC-9")]
#[test]
fn capacity_probe_diagnostics_reach_defects_and_do_not_hide_lanes() {
    let mut query = BTreeMap::from([
        (
            "ix_fleet_host_busy_ratio",
            vector(r#"{"metric":{},"value":[1,"0.1"]}"#),
        ),
        (
            "ix_fleet_config",
            vector(
                r#"{"metric":{"name":"working_window"},"value":[1,"600"]},{"metric":{"name":"max_tool_runtime"},"value":[1,"7200"]},{"metric":{"name":"no_events_after"},"value":[1,"1800"]}"#,
            ),
        ),
        (
            "ix_fleet_lane_compile_seconds_total",
            vector(r#"{"metric":{"lane":"h:QSL:code"},"value":[1,"0"]}"#),
        ),
        (
            "time() - timestamp",
            vector(r#"{"metric":{},"value":[1,"1"]}"#),
        ),
        (
            "ix_fleet_probe_ok",
            vector(r#"{"metric":{"source":"capacity"},"value":[1,"0"]}"#),
        ),
    ]);
    query.insert("ix_fleet_probe_failure", vector(r#"{"metric":{"source":"capacity","error_class":"wrong_type","error_message":"capacity store key must be a Redis hash"},"value":[1,"1"]},{"metric":{"source":"capacity","error_class":"parse","error_message":"capacity record does not match the stored JSON schema"},"value":[1,"0"]}"#));
    let mut world = World::one_host(
        &["h:QSL:code"],
        vec![raw("h:QSL:code", HookKind::Prompt, 1)],
    );
    let read = PrometheusSeries {
        query: CannedProm(query.clone()),
    }
    .host_series("h")
    .unwrap();
    assert_eq!(
        read.probes[0].failure.as_deref(),
        Some("ix_fleet_probe_ok is 0 (wrong_type): capacity store key must be a Redis hash")
    );
    world.series.hosts.insert("h".into(), Ok(read));
    let report = world.run_final();
    assert_eq!(report.rows.len(), 1);
    assert!(!report.evidence_complete);
    let defect = report
        .defects
        .iter()
        .find(|d| d.source == "probe:capacity")
        .unwrap();
    assert!(defect.reason.contains("wrong_type"));
    assert!(
        defect
            .reason
            .contains("capacity store key must be a Redis hash")
    );
    query.insert(
        "ix_fleet_probe_ok",
        vector(r#"{"metric":{"source":"capacity"},"value":[1,"1"]}"#),
    );
    world.series.hosts.insert(
        "h".into(),
        Ok(PrometheusSeries {
            query: CannedProm(query.clone()),
        }
        .host_series("h")
        .unwrap()),
    );
    let recovered = world.run_final();
    assert_eq!(recovered.rows.len(), 1);
    assert!(recovered.evidence_complete, "{:?}", recovered.defects);
    query.insert("ix_fleet_probe_failure", vector(""));
    // Older watchers remain readable and their missing explanation is explicit.
    query.insert(
        "ix_fleet_probe_ok",
        vector(r#"{"metric":{"source":"capacity"},"value":[1,"0"]}"#),
    );
    world.series.hosts.insert(
        "h".into(),
        Ok(PrometheusSeries {
            query: CannedProm(query),
        }
        .host_series("h")
        .unwrap()),
    );
    assert!(
        world
            .run()
            .defects
            .iter()
            .any(|d| d.reason.contains("watcher supplied no error detail"))
    );
}

#[trace("FR-034-AC-9")]
#[test]
fn probe_diagnostic_labels_are_bounded_and_neutralised() {
    let class = "x".repeat(500);
    let message = format!("\u{1b}[31m{}", "\n".repeat(1000));
    let response = vector(&format!(
        r#"{{"metric":{{"source":"capacity","error_class":{},"error_message":{}}},"value":[1,"1"]}}"#,
        serde_json::to_string(&class).unwrap(),
        serde_json::to_string(&message).unwrap()
    ));
    let query = CannedProm(BTreeMap::from([
        ("ix_fleet_probe_failure", response),
        (
            "ix_fleet_probe_ok",
            vector(r#"{"metric":{"source":"capacity"},"value":[1,"0"]}"#),
        ),
        ("ix_fleet_host_busy_ratio", vector("")),
        ("ix_fleet_config", vector("")),
        ("ix_fleet_lane_compile_seconds_total", vector("")),
        ("time() - timestamp", vector("")),
    ]));
    let read = PrometheusSeries { query }.host_series("h").unwrap();
    let failure = read.probes[0].failure.as_deref().unwrap();
    assert!(!failure.contains('\u{1b}'));
    assert!(failure.chars().count() < 256);
}

fn lane_pause(lane: &str) -> relay_work_wire::LanePauseRecord {
    relay_work_wire::LanePauseRecord {
        lane: lane.to_owned(),
        until_ms: Some(NOW + 3_600_000),
        reason: Some("quota resets at 18:00".to_owned()),
        by: "h:w:plan".to_owned(),
        at_ms: NOW - 60_000,
    }
}

#[trace("FR-034-AC-45")]
#[test]
fn an_operator_pause_classes_the_lane_paused_with_until_reason_and_writer() {
    let mut world = World::one_host(
        &["h:w:paused", "h:w:busy"],
        vec![
            raw("h:w:paused", HookKind::PostTool, 5),
            raw("h:w:busy", HookKind::PostTool, 5),
        ],
    );
    world.relay.lane_pauses = BTreeMap::from([("h:w:paused".to_owned(), lane_pause("h:w:paused"))]);
    let mut report = world.run();
    let row = report
        .rows
        .iter()
        .find(|row| row.lane == "h:w:paused")
        .expect("paused row");
    assert_eq!(row.class, ClassKind::Paused);
    assert_eq!(row.reason, None);
    assert_eq!(row.pause, Some(lane_pause("h:w:paused")));
    let evidence = row
        .evidence
        .iter()
        .find(|item| item.source == "relay.lane_pause")
        .expect("pause evidence");
    assert!(evidence.item.contains("until_ms=1003600000"));
    assert!(evidence.item.contains("by=h:w:plan"));
    assert!(evidence.item.contains("reason=quota resets at 18:00"));
    assert!(evidence.item.contains("evidence class WORKING"));
    assert_ne!(class_of(&report, "h:w:busy").0, ClassKind::Paused);

    activity::enrich(&mut report, &world.cfg, BTreeMap::new());
    assert_eq!(class_of(&report, "h:w:paused").0, ClassKind::Paused);
    assert!(
        report
            .defects
            .iter()
            .all(|defect| !(defect.lane.as_deref() == Some("h:w:paused")
                && defect.source == "lane_state")),
        "a paused lane is not an unknown lane: {:?}",
        report.defects
    );
    let text = render_text(&report);
    assert!(
        text.contains("PAUSED  paused until_ms=1003600000 by=h:w:plan: quota resets at 18:00"),
        "{text}"
    );
    let json = serde_json::to_value(&report).expect("json");
    assert!(
        json["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .any(|row| row["class"] == "PAUSED" && row["pause"]["by"] == "h:w:plan")
    );
}

fn branch_event(secs_ago: u64, branch: &str) -> observed::ObservedEvent {
    observed::ObservedEvent {
        server_ms: ms_ago(secs_ago),
        cwd: format!("/work/{branch}"),
        branch: branch.to_owned(),
        session: "sid".to_owned(),
    }
}

fn lane_scope(refs: &[(ScopeRefKind, &str)]) -> Scope {
    Scope::new(
        refs.iter()
            .map(|(kind, id)| ScopeRef {
                kind: *kind,
                id: (*id).to_owned(),
                label: None,
            })
            .collect(),
        None,
        "h:w:orch",
    )
}

/// A snapshot holding `tickets` in project p-9 and initiative i-9, fetched at `fetched_at`.
fn membership_snapshot(tickets: &[&str], fetched_at: i64) -> ix_board::WorkspaceSnapshot {
    let issues = tickets
        .iter()
        .map(|identifier| {
            serde_json::from_value(serde_json::json!({
                "id": format!("id-{identifier}"), "identifier": identifier,
                "title": "t", "description": null, "state": "Todo",
                "state_name": "Todo", "state_type": "unstarted",
                "parent_id": null, "team_key": "SWM",
                "assignee_id": null, "assignee_name": null, "project_id": "p-9",
                "project_milestone_id": null, "priority": 0.0, "sort_order": 0.0, "blocked_by": [],
                "created_at": null, "updated_at": null, "attachment_urls": [],
                "attachments_complete": true,
            }))
            .unwrap()
        })
        .collect();
    ix_board::WorkspaceSnapshot {
        projects: Vec::new(),
        issues,
        fetched_at,
    }
}

#[trace("FR-037-AC-6")]
#[test]
fn a_project_or_initiative_scope_leaves_a_ticket_missing_from_the_snapshot_unresolved() {
    let mut world = World::one_host(
        &["h:w:p", "h:w:i"],
        vec![
            raw("h:w:p", HookKind::PostTool, 5),
            raw("h:w:i", HookKind::PostTool, 5),
        ],
    );
    world.relay.lane_scopes = BTreeMap::from([
        (
            "h:w:p".to_owned(),
            lane_scope(&[(ScopeRefKind::Project, "p-1")]),
        ),
        (
            "h:w:i".to_owned(),
            lane_scope(&[(ScopeRefKind::Initiative, "i-1")]),
        ),
    ]);
    world.relay.observed_events = BTreeMap::from([
        ("h:w:p".to_owned(), vec![branch_event(30, "swm-50-new")]),
        ("h:w:i".to_owned(), vec![branch_event(30, "swm-9-old")]),
    ]);
    world.cfg.team_keys = vec!["SWM".to_owned()];
    // SWM-50 was created after the snapshot; SWM-9 is in it, in project p-9.
    world.cfg.membership = Some(Arc::new(membership_snapshot(&["SWM-9"], NOW / 1000)));
    let outside = |report: &FleetReport| -> Vec<String> {
        report
            .notices
            .iter()
            .filter(|notice| notice.kind == DefectKind::OutOfScope)
            .filter_map(|notice| notice.lane.clone())
            .collect()
    };
    assert_eq!(
        outside(&world.run()),
        ["h:w:i"],
        "the new ticket is unresolved"
    );
    // The same snapshot read long after it was fetched decides nothing.
    world.cfg.membership = Some(Arc::new(membership_snapshot(&["SWM-9"], NOW / 1000 - 7200)));
    assert!(
        outside(&world.run()).is_empty(),
        "an old snapshot leaves both unresolved"
    );
}

#[trace("FR-037-AC-9", "FR-055-AC-6", "FR-055-AC-7")]
#[test]
fn an_observed_ticket_outside_the_lane_scope_raises_out_of_scope() {
    let mut world = World::one_host(
        &["h:w:wrong", "h:w:right", "h:w:none"],
        vec![
            raw("h:w:wrong", HookKind::PostTool, 5),
            raw("h:w:right", HookKind::PostTool, 5),
            raw("h:w:none", HookKind::PostTool, 5),
        ],
    );
    world.relay.lane_scopes = BTreeMap::from([
        (
            "h:w:wrong".to_owned(),
            lane_scope(&[(ScopeRefKind::Ticket, "SWM-1")]),
        ),
        (
            "h:w:right".to_owned(),
            lane_scope(&[
                (ScopeRefKind::Ticket, "SWM-2"),
                (ScopeRefKind::Ticket, "SWM-4"),
            ]),
        ),
    ]);
    world.relay.observed_events = BTreeMap::from([
        (
            "h:w:wrong".to_owned(),
            vec![branch_event(30, "swm-9-other")],
        ),
        ("h:w:right".to_owned(), vec![branch_event(30, "swm-4-fix")]),
        ("h:w:none".to_owned(), vec![branch_event(30, "swm-3-x")]),
    ]);
    // Without a snapshot holding the observed ticket it is unresolved and raises nothing.
    assert!(
        !world
            .run()
            .notices
            .iter()
            .any(|notice| notice.kind == DefectKind::OutOfScope)
    );
    world.cfg.membership = Some(Arc::new(membership_snapshot(
        &["SWM-9", "SWM-4"],
        NOW / 1000,
    )));
    let report = world.run();
    let outside: Vec<_> = report
        .notices
        .iter()
        .filter(|notice| notice.kind == DefectKind::OutOfScope)
        .collect();
    assert_eq!(outside.len(), 1, "{:?}", report.notices);
    assert_eq!(outside[0].lane.as_deref(), Some("h:w:wrong"));
    assert!(outside[0].reason.contains("observed ticket SWM-9"));
    assert!(outside[0].reason.contains("ticket:SWM-1"));
    assert!(
        !report
            .defects
            .iter()
            .any(|defect| defect.kind == DefectKind::OutOfScope)
    );
    let row = |lane: &str| {
        report
            .rows
            .iter()
            .find(|row| row.lane == lane)
            .expect("row")
    };
    assert_eq!(row("h:w:wrong").observed.as_deref(), Some("SWM-9"));
    assert_eq!(row("h:w:right").observed.as_deref(), Some("SWM-4"));
    assert_eq!(
        row("h:w:right").scope.as_ref().unwrap().tickets(),
        ["SWM-2", "SWM-4"]
    );
    let json = serde_json::to_value(row("h:w:right")).unwrap();
    assert!(json.get("current").is_none());
    assert_eq!(json["observed"], "SWM-4");
    assert_eq!(row("h:w:none").scope, None);
    assert_eq!(row("h:w:none").observed, None);
    let text = render_text(&report);
    assert!(
        text.contains("scope=ticket:SWM-1  observed=SWM-9"),
        "{text}"
    );
}

#[trace("FR-055-AC-7")]
#[test]
fn lanes_sharing_a_project_or_initiative_raise_scope_overlap() {
    let mut world = World::one_host(
        &["h:w:a", "h:w:b", "h:w:c"],
        vec![
            raw("h:w:a", HookKind::PostTool, 5),
            raw("h:w:b", HookKind::PostTool, 5),
            raw("h:w:c", HookKind::PostTool, 5),
        ],
    );
    world.relay.lane_scopes = BTreeMap::from([
        (
            "h:w:a".to_owned(),
            lane_scope(&[
                (ScopeRefKind::Project, "p-1"),
                (ScopeRefKind::Ticket, "SWM-1"),
            ]),
        ),
        (
            "h:w:b".to_owned(),
            lane_scope(&[
                (ScopeRefKind::Ticket, "SWM-1"),
                (ScopeRefKind::Project, "p-1"),
            ]),
        ),
        (
            "h:w:c".to_owned(),
            lane_scope(&[(ScopeRefKind::Project, "p-2")]),
        ),
    ]);
    let report = world.run();
    let overlaps: Vec<_> = report
        .notices
        .iter()
        .filter(|notice| notice.kind == DefectKind::ScopeOverlap)
        .collect();
    assert_eq!(overlaps.len(), 1, "{:?}", report.notices);
    assert!(overlaps[0].reason.contains("h:w:a and h:w:b"));
    assert!(overlaps[0].reason.contains("project:p-1"));
}

#[trace("FR-034-AC-47")]
#[test]
fn only_scope_lanes_are_evaluated_and_an_unregistered_one_is_dead_unless_a_live_pane_is_found() {
    let mut world = World::one_host(&["h:w:out"], vec![raw("h:w:out", HookKind::PostTool, 5)]);
    world.cfg.scope_lanes = Some(vec![
        "h:w:nopane".into(),
        "h:w:live".into(),
        "h:w:paused".into(),
    ]);
    world.relay.lane_pauses = BTreeMap::from([("h:w:paused".to_owned(), lane_pause("h:w:paused"))]);
    let no_pane = || {
        let mut input = ActivityInput::default();
        input.turn = ActivityObservation {
            value: None,
            unknown: Some("no live pane for registered lane".to_owned()),
        };
        input
    };
    let live_pane = || {
        let mut input = ActivityInput::default();
        input.pane_live = true;
        input
    };

    // No live pane anywhere: the unregistered scope lanes stay DEAD and the report is complete.
    let mut report = world.run();
    activity::enrich(
        &mut report,
        &world.cfg,
        BTreeMap::from([
            ("h:w:nopane".to_owned(), no_pane()),
            ("h:w:live".to_owned(), no_pane()),
            ("h:w:out".to_owned(), live_pane()),
        ]),
    );
    assert!(
        report.rows.iter().all(|row| row.lane != "h:w:out"),
        "outside the scope"
    );
    assert_eq!(
        class_of(&report, "h:w:nopane"),
        (ClassKind::Dead, Some("not_registered".to_owned()))
    );
    assert_eq!(class_of(&report, "h:w:paused").0, ClassKind::Paused);
    assert!(report.evidence_complete, "{:?}", report.defects);

    // A live pane found on its host makes the unregistered lane UNKNOWN with a registry defect.
    let mut report = world.run();
    activity::enrich(
        &mut report,
        &world.cfg,
        BTreeMap::from([
            ("h:w:nopane".to_owned(), no_pane()),
            ("h:w:live".to_owned(), live_pane()),
        ]),
    );
    assert_eq!(
        class_of(&report, "h:w:nopane"),
        (ClassKind::Dead, Some("not_registered".to_owned()))
    );
    assert_eq!(
        class_of(&report, "h:w:live"),
        (
            ClassKind::Unknown,
            Some("discovered by fresh host probe; registry missing".to_owned())
        )
    );
    assert!(!report.evidence_complete);
}

/// An open-PR record store that counts its reads.
struct FakeRecords {
    record: Option<ix_board::fleet::open_prs::OpenPrRecord>,
    reads: std::sync::Mutex<Vec<String>>,
}

impl OpenPrRecords for FakeRecords {
    fn read(
        &self,
        program: &str,
    ) -> Result<Option<ix_board::fleet::open_prs::OpenPrRecord>, String> {
        self.reads.lock().unwrap().push(program.to_owned());
        Ok(self.record.clone())
    }
}

#[trace("FR-034-AC-52", "FR-034-AC-53")]
#[test]
fn the_fleet_status_builder_applies_the_open_pr_fact_from_the_record_only() {
    use ix_board::fleet::open_prs::{OpenPr, OpenPrRecord};
    let sources = Sources {
        relay: Ok(RelaySnapshot {
            now_ms: NOW,
            ..RelaySnapshot::default()
        }),
        series: Some(Arc::new(FakeSeries {
            hosts: BTreeMap::new(),
            slow: None,
        })),
    };
    let config = FleetConfig {
        program: Some("prog".into()),
        ..FleetConfig::default()
    };
    let records = FakeRecords {
        record: Some(OpenPrRecord {
            at_ms: NOW - 1_000,
            repositories: vec!["o/r".into()],
            complete: true,
            prs: vec![OpenPr {
                url: "https://github.com/o/r/pull/1".into(),
                title: "SWM-1: fix".into(),
                head_ref: "dev/swm-1".into(),
            }],
        }),
        reads: std::sync::Mutex::new(Vec::new()),
    };
    let mut report = program_status_report(&config, &sources, NOW, &records);
    assert_eq!(*records.reads.lock().unwrap(), ["prog"]);
    assert_eq!(report.open_prs_observed_ms, Some(NOW - 1_000));

    // The same builder pass on a lane whose turn was not read and which owns no work.
    let scope: Scope = serde_json::from_value(serde_json::json!({
        "refs":[{"kind":"ticket","id":"SWM-1"}],"description":"work",
        "set_by":"orchestrator","set_at_ms":1
    }))
    .unwrap();
    let mut row = report_row("host-a:prog:code");
    row.class = ClassKind::Idle;
    row.reason = Some("turn_unknown_no_owned_work".into());
    row.scope = Some(scope);
    report.rows.push(row);
    apply_program_facts(&mut report, &config, &records);
    assert_eq!(report.rows[0].class, ClassKind::Waiting);
    assert_eq!(report.rows[0].reason.as_deref(), Some("open_pr"));

    let without = FakeRecords {
        record: None,
        reads: std::sync::Mutex::new(Vec::new()),
    };
    report.rows[0].class = ClassKind::Idle;
    report.rows[0].reason = Some("turn_unknown_no_owned_work".into());
    report.rows[0].evidence_complete = true;
    apply_program_facts(&mut report, &config, &without);
    assert_eq!(report.rows[0].class, ClassKind::Idle);
    assert!(!report.rows[0].evidence_complete);
}

fn report_row(lane: &str) -> LaneRow {
    LaneRow {
        activity: None,
        lane: lane.into(),
        session_id: None,
        state_evidence: None,
        host: lane.split(':').next().unwrap_or_default().into(),
        class: ClassKind::Working,
        reason: None,
        contradictions: Vec::new(),
        state_age_secs: None,
        last_event_ms: None,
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
