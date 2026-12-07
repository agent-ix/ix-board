// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Fleet lane status acceptance tests over fake relay data and fake Prometheus responses.

use ix_board::fleet::activity::{Input as ActivityInput, Observation as ActivityObservation, Pane};
use ix_board::fleet::live::{self, PromQuery, PrometheusSeries};
use ix_board::fleet::*;
use ix_trace_rs::trace;
use relay_core::fleet::HostLaneList;
use relay_core::receipts::{
    ExpiredOrderState, ExpiredOrders, OrderEscalationState, OrderedReceipt, ReceiptCoverageReason,
    ReceiptEvent, ReceiptExport, ReceiptOutcome,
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

fn series(window: u64, blocked: &[(&str, &str)]) -> HostSeries {
    HostSeries {
        busy_ratio: None,
        busy_ratio_error: None,
        busy_sample_age: None,
        blocked: blocked
            .iter()
            .map(|(lane, reason)| (lane.to_lowercase(), (*reason).to_owned()))
            .collect(),
        // The relay samples each blocked report at relay time; a report without its own sample
        // time is unavailable evidence (FR-053).
        blocked_observed_at: blocked
            .iter()
            .map(|(lane, _)| (lane.to_lowercase(), u64::try_from(NOW / 1000).unwrap()))
            .collect(),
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
    let receipts = Receipts(Ok(Vec::new()), ReceiptRead::default());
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
        receipts: &receipts,
    };
    let config = FleetConfig {
        prometheus_url: Some("http://prometheus.test".into()),
        ..FleetConfig::default()
    };

    let relay_only = build_report(&config, &sources, NOW);
    assert!(!relay_only.complete);

    let final_report = status_report(&config, &sources, NOW);
    assert!(final_report.complete, "{:?}", final_report.defects);
}

#[trace("FR-034-AC-43")]
#[test]
fn relay_timeout_preserves_turn_classes_and_marks_missing_hook_corroboration() {
    let receipts = Receipts(Ok(Vec::new()), ReceiptRead::default());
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
        receipts: &receipts,
    };
    let mut report = build_report(&FleetConfig::default(), &sources, NOW);
    let known = |open, last_record, ended| ActivityInput {
        host_probe: ActivityObservation {
            value: Some(true),
            unknown: None,
        },
        workers: ActivityObservation {
            value: Some(Vec::new()),
            unknown: None,
        },
        herdr_working: ActivityObservation {
            value: Some(false),
            unknown: None,
        },
        turn: ActivityObservation {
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
        },
        builds: ActivityObservation {
            value: Some(ix_board::fleet::activity::Builds::default()),
            unknown: None,
        },
        pane: ActivityObservation {
            value: Some(Pane::default()),
            unknown: None,
        },
        ..ActivityInput::default()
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
    assert!(!report.complete);
    assert_eq!(
        report
            .defects
            .iter()
            .filter(|defect| defect.source == "relay")
            .count(),
        1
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
    let receipts = Receipts(Ok(Vec::new()), ReceiptRead::default());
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
        receipts: &receipts,
    };
    let report = status_report(&FleetConfig::default(), &sources, NOW);
    assert!(report.complete, "{:?}", report.defects);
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

struct Receipts(Result<Vec<ExpiredOrder>, SourceError>, ReceiptRead);
impl OrderReceipts for Receipts {
    fn expired_orders(&self) -> Result<ReceiptRead, SourceError> {
        self.0.clone().map(|orders| ReceiptRead {
            orders,
            ..self.1.clone()
        })
    }
}

struct World {
    relay: RelaySnapshot,
    series: FakeSeries,
    receipts: Result<Vec<ExpiredOrder>, SourceError>,
    read_extra: ReceiptRead,
    cfg: FleetConfig,
}

impl World {
    /// One host `h` with the given lanes, healthy series and the given blocked reasons.
    fn one_host(lanes: &[&str], events: Vec<RawEvent>, blocked: &[(&str, &str)]) -> Self {
        let mut hosts = BTreeMap::new();
        hosts.insert("h".to_owned(), Ok(series(WINDOW, blocked)));
        Self {
            relay: RelaySnapshot {
                now_ms: NOW,
                lists: vec![list("h", lanes)],
                events,
                ..RelaySnapshot::default()
            },
            series: FakeSeries { hosts, slow: None },
            receipts: Ok(Vec::new()),
            read_extra: ReceiptRead::default(),
            cfg: FleetConfig::default(),
        }
    }

    fn run(&self) -> FleetReport {
        self.run_at(NOW)
    }

    fn run_at(&self, local_now_ms: i64) -> FleetReport {
        let receipts = Receipts(self.receipts.clone(), self.read_extra.clone());
        let sources = Sources {
            relay: Ok(self.relay.clone()),
            series: Some(Arc::new(self.series.clone())),
            receipts: &receipts,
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

fn order(addr: &str, delivered: bool) -> ExpiredOrder {
    ExpiredOrder {
        addr: addr.to_owned(),
        delivered,
        order_id: format!("order-{addr}"),
        enqueued_at_ms: 0,
        expect_ticket: None,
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
        hosts.insert(host.to_owned(), Ok(series(WINDOW, &[("b:w:2", "login")])));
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
        receipts: Ok(Vec::new()),
        read_extra: ReceiptRead::default(),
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
            World::one_host(&["h:w:1"], events, &[]).run()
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
    let report = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)], &[]).run();
    assert!(report.rows[0].evidence.iter().all(|e| e.source != "herdr"));
}

#[trace("FR-034-AC-4", "FR-034-AC-12")]
#[test]
fn an_open_pre_tool_is_working_until_max_tool_runtime_then_unknown_without_turn_facts() {
    let run = |events| class_of(&World::one_host(&["h:w:1"], events, &[]).run(), "h:w:1").0;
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
fn wait_loop_and_repeated_stops_make_a_loop_but_fewer_or_interleaved_do_not() {
    let stops = |n: u64| -> Vec<RawEvent> {
        (0..n)
            .map(|i| raw("h:w:1", HookKind::Stop, 100 + i * 10))
            .collect()
    };
    let run = |events, blocked: &[(&str, &str)]| {
        class_of(&World::one_host(&["h:w:1"], events, blocked).run(), "h:w:1").0
    };
    assert_eq!(run(vec![], &[("h:w:1", "wait_loop")]), ClassKind::Waiting);
    assert_eq!(run(stops(3), &[]), ClassKind::Unknown);
    assert_eq!(run(stops(2), &[]), ClassKind::Unknown);
    let mut interleaved = stops(3);
    interleaved.push(raw("h:w:1", HookKind::PreTool, 115));
    interleaved.push(raw("h:w:1", HookKind::PostTool, 114));
    assert_eq!(run(interleaved, &[]), ClassKind::Working);
}

#[trace("FR-034-AC-6")]
#[test]
fn relay_blocked_reasons_need_open_turn_facts_and_session_end_is_dead() {
    let cases = [
        ("dialog", "dialog"),
        ("permission", "dialog"),
        ("question", "question"),
        ("queued_question", "question"),
        ("login", "login"),
        ("usage_limit", "usage_limit"),
    ];
    for (relay, _class) in cases {
        let report = World::one_host(&["h:w:1"], vec![], &[("h:w:1", relay)]).run();
        assert_eq!(
            class_of(&report, "h:w:1"),
            (ClassKind::Unknown, Some("turn".to_owned())),
            "{relay}"
        );
    }
    let dead = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::SessionEnd, 5)], &[]).run();
    assert_eq!(class_of(&dead, "h:w:1").0, ClassKind::Dead);
}

#[trace("FR-034-AC-31")]
#[test]
fn relay_block_series_requires_turn_facts_before_classifying_blocked() {
    for reason in [
        "usage_limit",
        "dialog",
        "permission",
        "login",
        "question",
        "queued_question",
    ] {
        for (kind, age, expected) in [
            (HookKind::Prompt, 5, ClassKind::Working),
            (HookKind::PreTool, 5, ClassKind::Working),
            (HookKind::PostTool, 5, ClassKind::Working),
            (HookKind::PreTool, TOOL, ClassKind::Working),
            (HookKind::PreTool, TOOL + 1, ClassKind::Unknown),
            (HookKind::Prompt, WINDOW, ClassKind::Working),
            (HookKind::PostTool, WINDOW + 1, ClassKind::Unknown),
            (HookKind::Idle, 5, ClassKind::Unknown),
            (HookKind::Stop, 5, ClassKind::Unknown),
            (HookKind::Blocked, 5, ClassKind::Unknown),
            (HookKind::SessionEnd, 5, ClassKind::Dead),
        ] {
            let world = World::one_host(
                &["h:w:1"],
                vec![raw("h:w:1", kind, age)],
                &[("h:w:1", reason)],
            );
            let preliminary = world.run();
            assert_eq!(
                class_of(&preliminary, "h:w:1").0,
                match kind {
                    HookKind::SessionEnd => ClassKind::Dead,
                    HookKind::Prompt | HookKind::PreTool | HookKind::PostTool
                        if age <= WINDOW || (kind == HookKind::PreTool && age <= TOOL) =>
                    {
                        ClassKind::Working
                    }
                    _ => ClassKind::Unknown,
                }
            );
            for (pane_age, result) in [(age + 1, expected), (0, expected)] {
                let mut report = preliminary.clone();
                activity::enrich(
                    &mut report,
                    &FleetConfig::default(),
                    BTreeMap::from([(
                        "h:w:1".into(),
                        activity::Input {
                            pane: activity::Observation {
                                value: Some(activity::Pane {
                                    prompt: true,
                                    stale: Some(true),
                                    unchanged_secs: Some(pane_age),
                                    ..activity::Pane::default()
                                }),
                                unknown: None,
                            },
                            ..activity::Input::default()
                        },
                    )]),
                );
                assert_eq!(
                    class_of(&report, "h:w:1").0,
                    result,
                    "{kind:?} at {age}, pane age {pane_age}"
                );
            }
        }
    }
    for reason in [
        "dialog",
        "permission",
        "login",
        "question",
        "queued_question",
    ] {
        let world = World::one_host(
            &["h:w:1"],
            vec![raw("h:w:1", HookKind::PreTool, 1)],
            &[("h:w:1", reason)],
        );
        assert_eq!(
            class_of(&world.run(), "h:w:1").0,
            ClassKind::Working,
            "{reason}"
        );
    }
    let world = World::one_host(
        &["h:w:1"],
        vec![
            raw("h:w:1", HookKind::PostTool, 5),
            raw("h:w:1", HookKind::Idle, 1),
        ],
        &[("h:w:1", "usage_limit")],
    );
    assert_eq!(
        class_of(&world.run(), "h:w:1").0,
        ClassKind::Working,
        "a later quiet event ends activity"
    );
}

#[trace("FR-034-AC-7")]
#[test]
fn the_class_follows_the_relay_series_not_raw_hook_or_pane_evidence() {
    // A raw `blocked` hook event and a herdr pane signal, with the relay series saying nothing
    // is blocked: the lane is not BLOCKED.
    let world = World::one_host(
        &["h:w:1", "h:w:2"],
        vec![
            raw("h:w:1", HookKind::Blocked, 5),
            raw("h:w:2", HookKind::Prompt, 5),
        ],
        &[("h:w:2", "login")],
    );
    let report = world.run();
    assert_eq!(class_of(&report, "h:w:1").0, ClassKind::Unknown);
    // The series says login while the raw hook says working: the series wins.
    assert_eq!(class_of(&report, "h:w:2").0, ClassKind::Working);
    let source = include_str!("../src/fleet/classify.rs");
    assert!(!source.contains("HookKind::Blocked)") && !source.contains("precedence"));
}

#[trace("FR-034-AC-8")]
#[test]
fn ack_expired_orders_are_stale_with_or_without_a_delivered_receipt() {
    let mut world = World::one_host(
        &["h:w:1", "h:w:2"],
        vec![
            raw("h:w:1", HookKind::Stop, 5),
            raw("h:w:2", HookKind::Stop, 5),
        ],
        &[],
    );
    world.receipts = Ok(vec![order("h:w:1", true), order("h:w:2", false)]);
    let report = world.run();
    assert!(
        report
            .rows
            .iter()
            .find(|row| row.lane == "h:w:1")
            .unwrap()
            .stale_order
    );
    assert!(
        report
            .rows
            .iter()
            .find(|row| row.lane == "h:w:2")
            .unwrap()
            .stale_order
    );
}

#[trace("FR-034-AC-8", "FR-034-AC-9")]
#[test]
fn unavailable_order_receipts_are_a_defect_not_an_empty_list() {
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Stop, 5)], &[]);
    world.receipts = Err(SourceError("relay receipts: connection refused".to_owned()));
    let report = world.run();
    assert!(has_defect(&report, DefectKind::UnreadableSource));
    assert!(!report.complete);
    assert_eq!(report.rows.len(), 1);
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
        &[],
    );
    world.relay.lists.push(HostLaneList {
        refreshed_ms: NOW - 90_000,
        ..list("old", &["old:w:1"])
    });
    let mut bad = series(WINDOW, &[]);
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

#[trace("FR-034-AC-10")]
#[test]
fn a_missing_lane_or_host_is_a_defect_and_the_report_is_partial() {
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)], &[]);
    world.cfg.lanes = vec!["h:w:1".to_owned(), "h:w:9".to_owned()];
    world.cfg.hosts = vec!["h".to_owned(), "ghost".to_owned()];
    world
        .series
        .hosts
        .insert("ghost".to_owned(), Ok(series(WINDOW, &[])));
    let report = world.run();
    assert!(has_defect(&report, DefectKind::MissingLane));
    assert!(has_defect(&report, DefectKind::MissingHost));
    assert!(!report.complete);
    assert_eq!(report.coverage(), Coverage::Partial);
}

#[trace("FR-034-AC-11")]
#[test]
fn the_working_window_is_the_relay_value_and_no_second_constant_exists() {
    let events = vec![raw("h:w:1", HookKind::Prompt, 300)];
    let mut short = World::one_host(&["h:w:1"], events.clone(), &[]);
    short
        .series
        .hosts
        .insert("h".to_owned(), Ok(series(200, &[])));
    assert_eq!(class_of(&short.run(), "h:w:1").0, ClassKind::Unknown);
    let long = World::one_host(&["h:w:1"], events, &[]);
    assert_eq!(class_of(&long.run(), "h:w:1").0, ClassKind::Working);
    let sources = [
        include_str!("../src/fleet/classify.rs"),
        include_str!("../src/fleet/config.rs"),
        include_str!("../src/fleet/report.rs"),
        include_str!("../src/fleet/live.rs"),
    ]
    .concat();
    // Capacity ramp-up and unread-order age have independent durations; this concerns
    // relay-owned classification thresholds only.
    let sources = sources
        .lines()
        .filter(|line| {
            !line.trim_start().starts_with("capacity_rampup:")
                && !line.trim_start().starts_with("unread_order_age:")
        })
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
        let mut world = World::one_host(&["h:w:1"], vec![], &[]);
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
        &[],
    );
    world.cfg.loop_stops = 2;
    assert_eq!(class_of(&world.run(), "h:w:1").0, ClassKind::Unknown);
}

#[trace("FR-034-AC-13")]
#[test]
fn clock_skew_raises_a_defect_and_ages_stay_on_the_relay_clock() {
    let world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 100)], &[]);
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
        hosts.insert(host.to_owned(), Ok(series(WINDOW, &[])));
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
        receipts: Ok(Vec::new()),
        read_extra: ReceiptRead::default(),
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
    let mut world = World::one_host(
        &["h:w:1", "h:w:2"],
        vec![raw("h:w:1", HookKind::Prompt, 5)],
        &[("h:w:2", "dialog")],
    );
    world.cfg.lanes = vec!["h:w:3".to_owned()];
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
    assert!(text.ends_with(&format!("complete: {}", json["complete"])));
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

#[trace("FR-034-AC-6", "FR-034-AC-11", "FR-034-AC-9")]
#[test]
fn prometheus_responses_become_host_series_with_relay_thresholds() {
    let mut canned = BTreeMap::new();
    canned.insert(
        "ix_fleet_lane_blocked",
        vector(r#"{"metric":{"lane":"Host-d:wB:pJ","reason":"permission","host":"host-d"},"value":[1,"1"]},{"metric":{"lane":"host-d:wB:pM","reason":"login"},"value":[1,"0"]}"#),
    );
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
    canned.insert(
        "timestamp(ix_fleet_lane_blocked",
        vector(r#"{"metric":{"lane":"Host-d:wB:pJ","host":"host-d"},"value":[1,"1700"]}"#),
    );
    let source = PrometheusSeries {
        query: CannedProm(canned),
    };
    let read = source.host_series("host-d").unwrap();
    assert_eq!(
        read.blocked.get("host-d:wb:pj").map(String::as_str),
        Some("permission")
    );
    assert_eq!(read.blocked_observed_at.get("host-d:wb:pj"), Some(&1700));
    assert!(!read.blocked.contains_key("host-d:wb:pm"));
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
                    "ix_fleet_lane_blocked",
                    vector(r#"{"metric":{"host":"host-a","lane":"host-a:w:1","reason":"login"},"value":[1,"1"]}"#),
                ),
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
                ("timestamp(ix_fleet_lane_blocked", vector("")),
            ])),
        }
        .host_series("host-a")
        .unwrap()
    };

    let invalid = read(r#"{"metric":{"host":"host-a"},"value":[1,"NaN"]}"#);
    assert!(invalid.busy_ratio.is_none());
    assert!(invalid.busy_ratio_error.is_some());
    assert_eq!(
        invalid.blocked.get("host-a:w:1").map(String::as_str),
        Some("login")
    );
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

fn report_with_busy_reading(reading: HostSeries) -> FleetReport {
    let mut world = World::one_host(&["host-a:w:1"], vec![], &[]);
    world.series.hosts.insert("host-a".to_owned(), Ok(reading));
    world.run()
}

#[trace("FR-038-AC-23")]
#[test]
fn stale_busy_ratio_is_a_host_defect_and_not_used_by_the_tick() {
    let mut world = World::one_host(&["h:w:1"], vec![], &[]);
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
    let receipts = Receipts(Ok(Vec::new()), ReceiptRead::default());
    let sources = Sources {
        relay: Err(SourceError("connection refused".to_owned())),
        series: Some(Arc::new(FakeSeries {
            hosts: BTreeMap::new(),
            slow: None,
        })),
        receipts: &receipts,
    };
    let report = build_report(&FleetConfig::default(), &sources, NOW);
    assert!(report.rows.is_empty() && !report.complete);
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

#[trace("FR-034-AC-12", "FR-034-AC-8")]
#[test]
fn stale_order_follows_only_the_relay_recorded_ack_expired() {
    // The relay applies the order deadline. With no recorded AckExpired an order is never
    // stale, however old; with one recorded it is, and `delivered` picks the reason.
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Stop, 5)], &[]);
    world.receipts = Ok(Vec::new());
    assert!(!world.run().rows[0].stale_order);
    world.receipts = Ok(vec![order("h:w:1", true)]);
    assert!(world.run().rows[0].stale_order);
    world.receipts = Ok(vec![order("h:w:1", false)]);
    assert!(world.run().rows[0].stale_order);
    let sources = [
        include_str!("../src/fleet/classify.rs"),
        include_str!("../src/fleet/report.rs"),
    ]
    .concat();
    let code = sources
        .lines()
        .filter(|l| !l.trim_start().starts_with("//"));
    assert!(
        code.into_iter().all(|l| !l.contains("deadline")),
        "ix-board recomputes no order deadline"
    );
}

#[trace("FR-034-AC-4")]
#[test]
fn a_later_stop_idle_or_blocked_event_ends_an_open_pre_tool() {
    for later in [HookKind::Stop, HookKind::Idle, HookKind::Blocked] {
        // An interrupted tool: the pre_tool is older than max_tool_runtime but not the newest
        // event, so the lane is neither STUCK nor kept WORKING by it.
        let report = World::one_host(
            &["h:w:1"],
            vec![
                raw("h:w:1", HookKind::PreTool, TOOL + 100),
                raw("h:w:1", later, TOOL + 50),
            ],
            &[],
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
            &[],
        )
        .run();
        assert_eq!(
            class_of(&recent, "h:w:1").0,
            ClassKind::Working,
            "{later:?}"
        );
    }
    // Still open when it is the newest event.
    let stuck = World::one_host(
        &["h:w:1"],
        vec![raw("h:w:1", HookKind::PreTool, TOOL + 1)],
        &[],
    )
    .run();
    assert_eq!(class_of(&stuck, "h:w:1").0, ClassKind::Unknown);
}

#[trace("FR-034-AC-17")]
#[test]
fn absent_sources_and_unresolvable_registrations_are_run_level_defects() {
    let mut world = World::one_host(&["h:w:1"], vec![], &[]);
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
    assert!(!report.complete);
    assert_eq!(report.coverage(), Coverage::Partial);

    // A watcher series absent on every host is one run-level defect; absent on one host is not.
    let mut world = World::one_host(&["h:w:1", "g:w:1"], vec![], &[]);
    let mut gone = series(WINDOW, &[]);
    gone.absent = vec!["ix_fleet_lane_compile_seconds_total".to_owned()];
    world.series.hosts.insert("h".to_owned(), Ok(gone.clone()));
    world
        .series
        .hosts
        .insert("g".to_owned(), Ok(series(WINDOW, &[])));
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
    let mut world = World::one_host(
        &["h:w:1", "h:w:2"],
        vec![raw("h:w:1", HookKind::Prompt, 5)],
        &[],
    );
    world.relay.lists.push(HostLaneList {
        refreshed_ms: NOW - 90_000,
        ..list("old", &["old:w:1"])
    });
    world
        .series
        .hosts
        .insert("old".to_owned(), Ok(series(WINDOW, &[])));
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
    let mut world = World::one_host(&["h:w:1", "h:w:2"], events, &[]);
    // Unset URL: one run-level defect with the remedy, no per-host defects.
    let receipts = Receipts(Ok(Vec::new()), ReceiptRead::default());
    let sources = Sources {
        relay: Ok(world.relay.clone()),
        series: None,
        receipts: &receipts,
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
    let healthy = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)], &[]).run();
    assert!(healthy.rows.iter().all(|r| !r.thresholds_defaulted));
}

#[trace("FR-034-AC-19", "FR-034-AC-9")]
#[test]
fn a_registration_does_not_override_a_lapsed_host_list() {
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)], &[]);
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
        .insert("old".to_owned(), Ok(series(WINDOW, &[])));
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
            ("ix_fleet_lane_blocked", empty),
            ("ix_fleet_probe_ok", empty),
            ("ix_fleet_config", empty),
            ("ix_fleet_lane_compile_seconds_total", empty),
            ("ix_fleet_host_busy_ratio", empty),
            ("time() - timestamp", empty),
            ("timestamp(ix_fleet_lane_blocked", empty),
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
    assert_eq!(series::LANE_BLOCKED, "ix_fleet_lane_blocked_ratio");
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
    let mut world = World::one_host(&["h:w:1", "g:w:1"], vec![], &[]);
    let mut wrong = series(WINDOW, &[]);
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
    let mut partial = series(WINDOW, &[]);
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
    let mut world = World::one_host(
        &["h:w:1", "g:w:1"],
        vec![raw("h:w:1", HookKind::Prompt, 5)],
        &[],
    );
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
        .insert("n".to_owned(), Ok(series(WINDOW, &[])));
    world
        .series
        .hosts
        .insert("g".to_owned(), Ok(series(WINDOW, &[])));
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

fn state(id: &str, recipient: &str, delivered: bool) -> ExpiredOrderState {
    ExpiredOrderState {
        original_id: id.to_owned(),
        recipient: recipient.to_owned(),
        expect_ticket: None,
        enqueued_at_ms: 1,
        deadline_ms: 2,
        expired_at_ms: 3,
        delivered_before_expiry: delivered,
        last_state: "Queued".to_owned(),
        escalation: OrderEscalationState::Pending,
    }
}

fn listed(orders: Vec<ExpiredOrderState>) -> ExpiredOrders {
    ExpiredOrders {
        orders,
        skipped: 0,
        indexed_since_ms: Some(1),
        truncated: false,
    }
}

fn lane_addrs(lanes: &[&str]) -> Vec<String> {
    lanes.iter().map(|l| (*l).to_owned()).collect()
}

#[trace("FR-034-AC-12")]
#[test]
fn the_relays_expired_orders_become_expired_orders_per_lane_address() {
    let read = live::receipt_read_from(
        &listed(vec![state("a", "H:W:1", true), state("b", "h:w:2", false)]),
        &lane_addrs(&["h:w:1", "h:w:2"]),
    );
    let mapped: Vec<(&str, bool, &str, i64)> = read
        .orders
        .iter()
        .map(|order| {
            (
                order.addr.as_str(),
                order.delivered,
                order.order_id.as_str(),
                order.enqueued_at_ms,
            )
        })
        .collect();
    assert_eq!(
        mapped,
        vec![("h:w:1", true, "a", 1), ("h:w:2", false, "b", 1)]
    );
    assert!(read.unresolved.is_empty() && !read.truncated && read.skipped == 0);
    assert!(!read.index_not_started);
    let source = include_str!("../src/fleet/live.rs");
    assert!(!source.contains("ack_deadline") && !source.contains("deadline_ms"));
}

#[trace("FR-034-AC-12", "FR-034-AC-17", "FR-034-AC-22", "FR-034-AC-38")]
#[test]
fn an_expired_order_to_an_unregistered_recipient_is_a_defect_row() {
    let read = live::receipt_read_from(
        &listed(vec![state("d", "s:gone:9", false)]),
        &lane_addrs(&["h:w:1"]),
    );
    assert!(read.orders.is_empty());
    assert_eq!(
        read.unresolved,
        vec![UnresolvedOrder {
            expired_at_ms: 3,
            order_id: "d".to_owned(),
            target: "s:gone:9".to_owned()
        }]
    );
    // A determined lane on a host with a usable busy ratio: only the notice is left to judge.
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Prompt, 5)], &[]);
    if let Some(Ok(series)) = world.series.hosts.get_mut("h") {
        series.busy_ratio = Some(0.5);
        series.busy_sample_age = Some(Duration::from_secs(10));
    }
    world.read_extra = read;
    let report = world.run_final();
    assert_eq!(class_of(&report, "h:w:1").0, ClassKind::Working);
    assert!(report.complete, "{:?}", report.defects);
    let notice = report
        .notices
        .iter()
        .find(|d| d.source == "relay.receipts")
        .expect("receipts notice");
    assert_eq!(notice.kind, DefectKind::DestinationGone);
    assert_eq!(notice.lane.as_deref(), Some("s:gone:9"));
    assert!(notice.reason.contains('d') && notice.reason.contains("s:gone:9"));
}

#[trace("FR-034-AC-22")]
#[test]
fn unresolved_expired_orders_are_one_notice_per_target_listing_the_order_ids() {
    let read = live::receipt_read_from(
        &listed(vec![
            state("o1", "s:gone:9", false),
            state("o2", "s:gone:9", false),
            state("o3", "s:other:9", false),
        ]),
        &[],
    );
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Stop, 5)], &[]);
    world.read_extra = read;
    let report = world.run();
    let defects: Vec<_> = report
        .notices
        .iter()
        .filter(|d| d.source == "relay.receipts")
        .collect();
    assert_eq!(defects.len(), 2);
    let gone = defects
        .iter()
        .find(|d| d.reason.contains("s:gone:9"))
        .unwrap();
    assert!(gone.reason.contains("o1") && gone.reason.contains("o2"));
    assert_eq!(gone.kind, DefectKind::DestinationGone);
    assert!(gone.reason.contains("2 AckExpired orders"));
}

#[test]
#[trace("FR-034-AC-22")]
fn departed_destination_expires_only_after_acknowledgment_and_reporting_window() {
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Stop, 5)], &[]);
    let mut expired = state("old-order", "s:gone:9", false);
    expired.expired_at_ms = NOW - 86_400_000;
    for (acknowledged, age, expected) in [
        (false, 86_400_000, 1),
        (true, 86_399_999, 1),
        (true, 86_400_000, 0),
    ] {
        expired.escalation = OrderEscalationState::Filed;
        world.cfg.acknowledged_gone_orders.clear();
        if acknowledged {
            world
                .cfg
                .acknowledged_gone_orders
                .insert(expired.original_id.clone(), expired.recipient.clone());
        }
        expired.expired_at_ms = NOW - age;
        world.read_extra = live::receipt_read_from(&listed(vec![expired.clone()]), &[]);
        assert_eq!(
            on_count(&world.run(), DefectKind::DestinationGone),
            expected
        );
    }
}

#[test]
#[trace("FR-034-AC-19")]
fn watcher_publisher_failure_is_one_cause_instead_of_dependent_metric_defects() {
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Stop, 5)], &[]);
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

#[trace("FR-034-AC-22")]
#[test]
fn a_truncated_skipped_or_unstarted_expired_order_list_is_a_notice_and_keeps_the_rows() {
    let mut list = listed(vec![
        state("o1", "h:w:1", true),
        state("o2", "H:W:9", false),
    ]);
    list.skipped = 2;
    list.truncated = true;
    list.indexed_since_ms = None;
    let read = live::receipt_read_from(&list, &lane_addrs(&["h:w:1"]));
    assert_eq!(read.orders.len(), 1);
    assert_eq!(
        (
            read.orders[0].addr.as_str(),
            read.orders[0].delivered,
            read.orders[0].order_id.as_str()
        ),
        ("h:w:1", true, "o1")
    );
    assert_eq!(read.unresolved.len(), 1);
    assert!(read.truncated && read.skipped == 2 && read.index_not_started);
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Stop, 5)], &[]);
    world.receipts = Ok(read.orders.clone());
    world.read_extra = read;
    let report = world.run();
    assert!(
        report
            .rows
            .iter()
            .find(|row| row.lane == "h:w:1")
            .unwrap()
            .stale_order
    );
    let reasons: Vec<_> = report
        .notices
        .iter()
        .filter(|d| d.source == "relay.receipts")
        .map(|d| d.reason.as_str())
        .collect();
    assert!(reasons.iter().any(|r| r.contains("truncated")));
    assert!(reasons.iter().any(|r| r.contains("2 expired-order rows")));
    assert!(
        reasons
            .iter()
            .any(|r| r.contains("not indexed expired orders yet"))
    );
    assert!(!report.complete);
    assert!(
        report
            .rows
            .iter()
            .any(|row| row.class == ClassKind::Unknown)
    );
    // A complete list with a started index raises nothing.
    let clean = live::receipt_read_from(&listed(vec![]), &[]);
    let mut world = World::one_host(&["h:w:1"], vec![raw("h:w:1", HookKind::Stop, 5)], &[]);
    world.read_extra = clean;
    assert!(
        world
            .run()
            .notices
            .iter()
            .all(|d| d.source != "relay.receipts")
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
        session: None,
        expect_ticket: None,
        delivered_at_ms: None,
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
        Ok(page(
            vec![],
            vec![
                BeforeInstrumentation,
                RecordingGap,
                ObservationPending,
                Retention,
            ],
            None,
        ))
    })
    .unwrap();
    assert_eq!(gaps.len(), 4);
    assert!(gaps[0].starts_with("before_instrumentation: requested_since_ms=0"));
    assert!(gaps[1].contains("recording_gap: start_ms=Some(10), end_ms=Some(20)"));
    assert!(gaps[2].contains("observation_pending: pending_observations=3"));
    assert!(gaps[3].contains("retention: requested_since_ms=0, retention_boundary_ms=0"));
    let (_, none) =
        live::collect_receipts(|_| Ok(page(vec![], vec![BeforeInstrumentation], None))).unwrap();
    assert_eq!(none.len(), 1);
    assert!(none[0].starts_with("before_instrumentation:"));
}

#[trace("FR-034-AC-9")]
#[test]
fn capacity_probe_diagnostics_reach_defects_and_do_not_hide_lanes() {
    let mut query = BTreeMap::from([
        (
            "ix_fleet_host_busy_ratio",
            vector(r#"{"metric":{},"value":[1,"0.1"]}"#),
        ),
        ("ix_fleet_lane_blocked", vector("")),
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
        ("timestamp(ix_fleet_lane_blocked", vector("")),
        (
            "ix_fleet_probe_ok",
            vector(r#"{"metric":{"source":"capacity"},"value":[1,"0"]}"#),
        ),
    ]);
    query.insert("ix_fleet_probe_failure", vector(r#"{"metric":{"source":"capacity","error_class":"wrong_type","error_message":"capacity store key must be a Redis hash"},"value":[1,"1"]},{"metric":{"source":"capacity","error_class":"parse","error_message":"capacity record does not match the stored JSON schema"},"value":[1,"0"]}"#));
    let mut world = World::one_host(
        &["h:QSL:code"],
        vec![raw("h:QSL:code", HookKind::Prompt, 1)],
        &[],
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
    assert!(!report.complete);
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
    assert!(recovered.complete, "{:?}", recovered.defects);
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
        ("ix_fleet_lane_blocked", vector("")),
        ("ix_fleet_config", vector("")),
        ("ix_fleet_lane_compile_seconds_total", vector("")),
        ("time() - timestamp", vector("")),
        ("timestamp(ix_fleet_lane_blocked", vector("")),
    ]));
    let read = PrometheusSeries { query }.host_series("h").unwrap();
    let failure = read.probes[0].failure.as_deref().unwrap();
    assert!(!failure.contains('\u{1b}'));
    assert!(failure.chars().count() < 256);
}

#[test]
#[trace("FR-034-AC-32")]
fn unread_orders_are_reported_at_the_configured_age_without_claiming_they_were_read() {
    use relay_core::receipts::OrderState;
    let mut world = World::one_host(&["h:w:1"], vec![], &[]);
    world.cfg.unread_order_age = Duration::from_secs(60);
    world.read_extra.unread_orders.push(OrderState {
        receipt_state: Some("queued".into()),
        order_id: "fixture-order".into(),
        sender: "h:w:sender".into(),
        recipient: "h:w:1".into(),
        receipt_target: "fixture-queue".into(),
        expect_ticket: None,
        ack_ms: 60_000,
        deadline_at: NOW + 60_000,
        enqueued_at_ms: NOW - 60_000,
        delivered_at_ms: None,
        acted_at_ms: None,
        state: "queued".into(),
        expired: false,
    });
    let report = world.run();
    let unread: Vec<_> = report
        .defects
        .iter()
        .filter(|d| d.kind == DefectKind::UnreadOrder)
        .collect();
    assert_eq!(unread.len(), 1);
    assert!(
        unread[0]
            .reason
            .contains("unread for 60s; transport=queued")
    );
    world.cfg.unread_order_age = Duration::from_secs(61);
    assert!(
        !world
            .run()
            .defects
            .iter()
            .any(|d| d.kind == DefectKind::UnreadOrder)
    );
}

#[test]
#[trace("FR-034-AC-32")]
fn unread_order_age_is_configurable_and_rejects_non_duration_values() {
    assert_eq!(
        FleetConfig::default().unread_order_age,
        Duration::from_secs(1800)
    );
    let file: toml::Value = toml::from_str("[fleet]\nunread_order_age_secs = 61\n").unwrap();
    let cfg = FleetConfig::from_toml(Some(&file), None).unwrap();
    assert_eq!(cfg.unread_order_age, Duration::from_secs(61));
    let bad: toml::Value = toml::from_str("[fleet]\nunread_order_age_secs = 'later'\n").unwrap();
    assert!(FleetConfig::from_toml(Some(&bad), None).is_err());
}

#[test]
#[trace("FR-034-AC-20", "FR-034-AC-29")]
fn empty_blocked_series_distinguishes_recent_missing_and_stale_watcher_telemetry() {
    for (age, probes, expected) in [
        (Some(Duration::from_secs(1)), true, "watcher=recent"),
        (
            Some(Duration::from_secs(61)),
            true,
            "watcher=stale_or_undated",
        ),
        (Some(Duration::from_secs(1)), false, "watcher=unavailable"),
        (None, true, "watcher=stale_or_undated"),
    ] {
        let mut world = World::one_host(&["h:w:1"], vec![], &[]);
        let mut reading = series(600, &[]);
        reading.sample_age = age;
        if !probes {
            reading.probes.clear();
        }
        world.series.hosts.insert("h".into(), Ok(reading));
        let report = world.run();
        let item = report.rows[0]
            .evidence
            .iter()
            .find(|item| item.source == "prometheus.blocked")
            .unwrap();
        assert!(item.item.contains(expected), "{}", item.item);
        assert!(
            item.item
                .contains("ix_fleet_lane_blocked_ratio: blocked_lanes=0")
        );
        assert!(ix_board::fleet::render_text(&report).contains(expected));
    }
}

#[test]
#[trace("FR-034-AC-29", "FR-039-AC-12")]
fn receipt_history_acknowledgement_requires_positive_millisecond_boundary() {
    let file: toml::Value =
        toml::from_str("[fleet]\nacknowledged_receipt_history_before_ms=1234").unwrap();
    assert_eq!(
        FleetConfig::from_toml(Some(&file), None)
            .unwrap()
            .acknowledged_receipt_history_before_ms,
        Some(1234)
    );
    for value in ["0", "-1", "true", "'1234'"] {
        let file = toml::from_str(&format!(
            "[fleet]\nacknowledged_receipt_history_before_ms={value}"
        ))
        .unwrap();
        assert!(
            FleetConfig::from_toml(Some(&file), None).is_err(),
            "{value}"
        );
    }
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
        &[],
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

fn focus_event(secs_ago: u64, branch: &str) -> focus::FocusEvent {
    focus::FocusEvent {
        server_ms: ms_ago(secs_ago),
        cwd: format!("/work/{branch}"),
        branch: branch.to_owned(),
        session: "sid".to_owned(),
    }
}

fn focus_record(lane: &str, ticket: &str) -> relay_work_wire::LaneFocus {
    relay_work_wire::LaneFocus {
        lane: lane.to_owned(),
        session: "sid".to_owned(),
        target: relay_work_wire::FocusTarget {
            kind: relay_work_wire::FocusTargetKind::Ticket,
            id: ticket.to_owned(),
            label: None,
        },
        summary: None,
        set_at_ms: ms_ago(120),
    }
}

#[trace("FR-037-AC-9")]
#[test]
fn a_focus_record_and_a_branch_naming_different_tickets_raise_focus_mismatch() {
    let mut world = World::one_host(
        &["h:w:wrong", "h:w:right", "h:w:none"],
        vec![
            raw("h:w:wrong", HookKind::PostTool, 5),
            raw("h:w:right", HookKind::PostTool, 5),
            raw("h:w:none", HookKind::PostTool, 5),
        ],
        &[],
    );
    world.relay.lane_focuses = BTreeMap::from([
        ("h:w:wrong".to_owned(), focus_record("h:w:wrong", "SWM-1")),
        ("h:w:right".to_owned(), focus_record("h:w:right", "SWM-2")),
    ]);
    world.relay.focus_events = BTreeMap::from([
        ("h:w:wrong".to_owned(), vec![focus_event(30, "swm-9-other")]),
        ("h:w:right".to_owned(), vec![focus_event(30, "swm-2-fix")]),
        ("h:w:none".to_owned(), vec![focus_event(30, "swm-3-x")]),
    ]);
    let report = world.run();
    let mismatches: Vec<_> = report
        .notices
        .iter()
        .filter(|notice| notice.kind == DefectKind::FocusMismatch)
        .collect();
    assert_eq!(mismatches.len(), 1, "{:?}", report.notices);
    assert_eq!(mismatches[0].lane.as_deref(), Some("h:w:wrong"));
    assert!(mismatches[0].reason.contains("names SWM-1"));
    assert!(mismatches[0].reason.contains("branch names SWM-9"));
    assert!(
        !report
            .defects
            .iter()
            .any(|defect| defect.kind == DefectKind::FocusMismatch)
    );
    let row = |lane: &str| {
        report
            .rows
            .iter()
            .find(|row| row.lane == lane)
            .expect("row")
    };
    assert_eq!(row("h:w:wrong").focus.as_deref(), Some("SWM-9"));
    assert_eq!(
        row("h:w:wrong")
            .lane_focus
            .as_ref()
            .map(|focus| focus.target.id.as_str()),
        Some("SWM-1"),
        "neither focus is chosen over the other"
    );
    assert_eq!(row("h:w:right").focus.as_deref(), Some("SWM-2"));
    assert_eq!(row("h:w:none").lane_focus, None);
    assert_eq!(
        row("h:w:none").focus,
        None,
        "no single ticket leaves focus null"
    );
    let text = render_text(&report);
    assert!(
        text.contains("focus=ticket:SWM-1  branch_focus=SWM-9"),
        "{text}"
    );
}
