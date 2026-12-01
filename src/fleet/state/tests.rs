// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use crate::agents::{AgentId, EvidenceSource, WorkerRole};
use crate::fleet::classify::{ClassKind, HookEvent};
use crate::fleet::contract::Fact;
use crate::fleet::contract::rollout::OpenCall;
use crate::fleet::evidence::TurnFacts;
use ix_trace_rs::trace;
use std::time::Duration;

const NOW: i64 = 2_000_000;

fn thresholds() -> Thresholds {
    Thresholds {
        working_window: Some(Duration::from_secs(600)),
        max_tool_runtime: Some(Duration::from_secs(7200)),
        no_events_after: Some(Duration::from_secs(1800)),
        loop_stops: 3,
        dead_after: Duration::from_secs(900),
        stuck_after: Duration::from_secs(1800),
        max_clock_skew: Duration::from_secs(30),
        contradiction_window: Some(Duration::from_secs(120)),
    }
}

fn turn(
    open: Option<bool>,
    last_record: Option<u64>,
    calls: Option<Vec<OpenCall>>,
) -> Fact<TurnFacts> {
    Fact::known(
        TurnFacts {
            session_id: Fact::known("session".into(), 100),
            turn_open: open.map_or_else(
                || Fact::unavailable("turn_state_unavailable"),
                |value| Fact::known(value, 100),
            ),
            turn_started_at: Fact::known(Some(1), 100),
            turn_ended_at: Fact::known(None, 100),
            last_record_at: Fact::known(last_record, 100),
            open_tool_calls: calls.map_or_else(
                || Fact::unavailable("open_tool_calls_unavailable"),
                |calls| Fact::known(calls, 100),
            ),
            live_children: Fact::known(Vec::new(), 100),
        },
        100,
    )
}

fn closed_turn(ended_at: u64, last_record: u64, calls: Option<Vec<OpenCall>>) -> Fact<TurnFacts> {
    let mut facts = turn(Some(false), Some(last_record), calls)
        .value()
        .unwrap()
        .clone();
    facts.turn_ended_at = Fact::known(Some(ended_at), 100);
    Fact::known(facts, 100)
}

fn evidence() -> LaneEvidence {
    LaneEvidence {
        addr: "host:team:lane".into(),
        host_probe: Fact::known(true, 100),
        turn: turn(Some(false), Some(1999), Some(Vec::new())),
        builds: Fact::known(Builds::default(), 100),
        children: Fact::known(Vec::new(), 100),
        hooks: Fact::known(Vec::new(), 100),
        blocked_reason: Fact::known(None, 100),
        herdr_working: Fact::known(false, 100),
        pane_timer: Fact::known(false, 100),
        matching_unattributed_builds: Fact::known(Vec::new(), 100),
        has_pane: Fact::known(true, 100),
        registration_age_secs: Fact::known(None, 100),
        pane_dialog: Fact::known(None, 100),
        pane_background: Fact::known(false, 100),
        expired_order: Fact::known(None, 100),
    }
}

fn child() -> WorkerObservation {
    WorkerObservation {
        id: AgentId("child".into()),
        parent_id: Some(AgentId("session".into())),
        agent_path: None,
        declared_depth: Some(1),
        role: WorkerRole::Worker,
        state: WorkerState::Running,
        last_activity_at: Some(99),
        state_changed_at: Some(99),
        timestamp_unavailable_reason: None,
        observed_at: 100,
        source: EvidenceSource::Codex,
        provenance: Vec::new(),
        descendants_complete: true,
        issues: Vec::new(),
    }
}

#[test]
#[trace("FR-034-AC-1", "FR-034-AC-35", "FR-034-AC-44")]
fn every_state_class_has_one_precedence_and_one_reason() {
    let mut cases = Vec::new();

    let mut unreachable = evidence();
    unreachable.host_probe = Fact::known(false, 100);
    unreachable.turn = Fact::unavailable("session_unbound");
    unreachable.builds = Fact::unavailable("ixbuild_unavailable");
    unreachable.children = Fact::unavailable("children_unavailable");
    unreachable.hooks = Fact::known(Vec::new(), 100);
    cases.push((unreachable, ClassKind::Unreachable, "host_probe_failed"));

    let mut dead = evidence();
    dead.hooks = Fact::known(
        vec![HookEvent {
            server_ms: NOW,
            kind: HookKind::SessionEnd,
        }],
        100,
    );
    cases.push((dead, ClassKind::Dead, "session_ended_or_pane_gone"));

    let mut blocked = evidence();
    blocked.turn = turn(Some(true), Some(1999), Some(Vec::new()));
    blocked.blocked_reason = Fact::known(
        Some("permission".into()),
        u64::try_from(NOW / 1000).unwrap(),
    );
    cases.push((blocked, ClassKind::Blocked, "dialog"));

    let mut tool = evidence();
    tool.turn = turn(
        Some(true),
        Some(99),
        Some(vec![OpenCall {
            name: "exec_command".into(),
            at: Some(99),
        }]),
    );
    cases.push((tool, ClassKind::Waiting, "tool:exec_command"));

    let mut build = evidence();
    build.turn = turn(Some(true), Some(99), Some(Vec::new()));
    build.builds = Fact::known(
        Builds {
            running: 1,
            ..Builds::default()
        },
        100,
    );
    cases.push((build, ClassKind::Waiting, "build"));

    // A build client attributed only by the lane's Herdr tab id (ticket owner string, or a
    // build run on another host over ssh) is a live build with the turn open or closed.
    for turn_fact in [
        turn(Some(true), Some(99), Some(Vec::new())),
        closed_turn(50, 50, Some(Vec::new())),
    ] {
        let mut process_build = evidence();
        process_build.turn = turn_fact;
        process_build.builds = Fact::known(
            Builds {
                processes: 1,
                ..Builds::default()
            },
            100,
        );
        cases.push((process_build, ClassKind::Waiting, "build"));
    }

    let mut worker = evidence();
    worker.turn = turn(Some(true), Some(99), Some(Vec::new()));
    worker.children = Fact::known(vec![child()], 100);
    cases.push((worker, ClassKind::Waiting, "child"));

    let mut working = evidence();
    working.turn = turn(Some(true), Some(1999), Some(Vec::new()));
    cases.push((working, ClassKind::Working, "turn_open_recent_record"));

    let mut looped = evidence();
    looped.turn = turn(Some(true), Some(1), Some(Vec::new()));
    looped.hooks = Fact::known(
        (1..=3)
            .map(|second| HookEvent {
                server_ms: NOW - (100 - second) * 1000,
                kind: HookKind::Stop,
            })
            .collect(),
        100,
    );
    cases.push((looped, ClassKind::Loop, "repeated_stops"));

    let mut stuck = evidence();
    stuck.turn = turn(Some(true), Some(1), Some(Vec::new()));
    cases.push((stuck, ClassKind::Stuck, "turn_silent_past_stuck_after"));

    let mut idle = evidence();
    idle.turn = turn(Some(false), Some(1999), Some(Vec::new()));
    cases.push((idle, ClassKind::Idle, "turn_closed_no_owned_work"));

    for (input, expected_class, expected_reason) in cases {
        let state = lane_state(&input, &thresholds(), NOW);
        assert_eq!(state.class, expected_class, "{input:?}");
        assert_eq!(state.reason.as_deref(), Some(expected_reason), "{input:?}");
    }
}

#[test]
#[trace("FR-034-AC-2", "FR-034-AC-3")]
fn wait_loop_is_waiting_without_turn_state_and_unknown_builds_are_not_contradictions() {
    let mut waiting = evidence();
    waiting.turn = Fact::unavailable("session_unbound");
    waiting.blocked_reason = Fact::known(Some("wait_loop".into()), 100);
    assert_eq!(
        lane_state(&waiting, &thresholds(), NOW).class,
        ClassKind::Waiting
    );

    let mut idle = evidence();
    idle.turn = turn(Some(false), Some(1999), Some(Vec::new()));
    idle.matching_unattributed_builds = Fact::unavailable("unattributed_builds_unavailable");
    assert_eq!(lane_state(&idle, &thresholds(), NOW).class, ClassKind::Idle);
}

#[test]
#[trace("FR-034-AC-6")]
fn a_turn_record_newer_than_the_blocked_observation_clears_the_block() {
    let mut resumed = evidence();
    resumed.turn = turn(Some(true), Some(2001), Some(Vec::new()));
    resumed.blocked_reason = Fact::known(Some("permission".into()), 2000);
    assert_eq!(
        lane_state(&resumed, &thresholds(), NOW + 2000).class,
        ClassKind::Working
    );
}

#[test]
#[trace("FR-034-AC-26", "FR-034-AC-35", "FR-034-AC-40", "FR-034-AC-41")]
fn unknown_turn_build_or_child_facts_never_prove_idle() {
    for unknown_turn in [true, false] {
        for unknown_builds in [true, false] {
            for unknown_children in [true, false] {
                if !unknown_turn && !unknown_builds && !unknown_children {
                    continue;
                }
                let mut input = evidence();
                if unknown_turn {
                    input.turn = Fact::unavailable("session_unbound");
                } else {
                    input.turn = turn(Some(false), Some(1999), Some(Vec::new()));
                }
                if unknown_builds {
                    input.builds = Fact::unavailable("ixbuild_contract_violation");
                }
                if unknown_children {
                    input.children = Fact::unavailable("children_incomplete");
                }
                assert_ne!(
                    lane_state(&input, &thresholds(), NOW).class,
                    ClassKind::Idle
                );
            }
        }
    }
}

#[test]
#[trace("FR-034-AC-26", "FR-034-AC-35")]
fn a_bound_turn_with_undecided_state_and_nothing_running_is_idle() {
    // Session bound and transcript read, but its open/closed state is undecided.
    let mut input = evidence();
    input.turn = turn(None, Some(1999), Some(Vec::new()));
    let state = lane_state(&input, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Idle);
    assert_eq!(state.reason.as_deref(), Some("turn_unknown_no_owned_work"));
    assert!(state.evidence.iter().any(|e| e.item == "turn_unknown"));

    // The same lane with unknown builds or a live build is not IDLE.
    let mut unknown_builds = input.clone();
    unknown_builds.builds = Fact::unavailable("ixbuild_contract_violation");
    assert_ne!(
        lane_state(&unknown_builds, &thresholds(), NOW).class,
        ClassKind::Idle
    );
    let mut building = input;
    building.builds = Fact::known(
        Builds {
            processes: 1,
            ..Builds::default()
        },
        100,
    );
    assert_eq!(
        lane_state(&building, &thresholds(), NOW).class,
        ClassKind::Waiting
    );
}

#[test]
#[trace("FR-034-AC-4", "FR-034-AC-35")]
fn open_tool_and_owned_running_build_are_waiting_at_any_age() {
    let mut tool = evidence();
    tool.turn = turn(
        Some(true),
        Some(1),
        Some(vec![OpenCall {
            name: "exec_command".into(),
            at: Some(1),
        }]),
    );
    assert_eq!(
        lane_state(&tool, &thresholds(), NOW).class,
        ClassKind::Waiting
    );

    let mut build = evidence();
    build.turn = turn(Some(true), Some(1), Some(Vec::new()));
    build.builds = Fact::known(
        Builds {
            running: 1,
            ..Builds::default()
        },
        100,
    );
    assert_eq!(
        lane_state(&build, &thresholds(), NOW).class,
        ClassKind::Waiting
    );
}

#[test]
#[trace("FR-034-AC-37")]
fn corroboration_downgrades_idle_and_stuck_and_records_both_sides() {
    for class in [ClassKind::Idle, ClassKind::Stuck] {
        let mut input = evidence();
        if class == ClassKind::Stuck {
            input.turn = turn(Some(true), Some(1), Some(Vec::new()));
        }
        // Herdr status and pane timers are not work evidence and never contradict.
        input.herdr_working = Fact::known(true, 100);
        input.pane_timer = Fact::known(true, 101);
        let state = lane_state(&input, &thresholds(), NOW);
        assert_eq!(state.class, class);
        assert!(state.contradictions.is_empty());

        input.matching_unattributed_builds = Fact::known(vec!["peter@host:lane".into()], 102);
        let state = lane_state(&input, &thresholds(), NOW);
        assert_eq!(state.class, ClassKind::Unknown);
        assert_eq!(state.reason.as_deref(), Some("contradiction"));
        assert!(
            state
                .evidence
                .iter()
                .any(|e| e.item == "IDLE" || e.item == "STUCK")
        );
        assert!(
            state
                .contradictions
                .iter()
                .any(|e| e.source == "ixbuild.unattributed" && e.ts_ms == Some(102_000))
        );
    }
}

#[test]
#[trace("FR-034-AC-6")]
fn blocked_gauge_sample_time_clears_when_a_newer_turn_record_exists() {
    let relay = LaneInput {
        addr: "host:team:lane".into(),
        stale: false,
        events: Vec::new(),
        activity_unavailable: None,
        registration_unavailable: None,
        blocked_unavailable: None,
        registered_age: None,
        has_pane: Some(true),
        blocked_reason: Some("permission".into()),
        blocked_observed_at: Some(2_000),
        expired_order: None,
    };
    let mut activity = crate::fleet::activity::Input::default();
    activity.turn = crate::fleet::activity::Observation::known(TurnFacts {
        session_id: Fact::known("session".into(), 2_100),
        turn_open: Fact::known(true, 2_100),
        turn_started_at: Fact::known(Some(2_001), 2_100),
        turn_ended_at: Fact::known(None, 2_100),
        last_record_at: Fact::known(Some(2_100), 2_100),
        open_tool_calls: Fact::known(Vec::new(), 2_100),
        live_children: Fact::known(Vec::new(), 2_100),
    });
    activity.builds = crate::fleet::activity::Observation::known(Builds::default());
    activity.workers = crate::fleet::activity::Observation::known(Vec::new());
    activity.host_probe = crate::fleet::activity::Observation::known(true);

    let facts = LaneEvidence::from_sources(&relay, &activity, 2_100);
    assert_eq!(
        lane_state(&facts, &thresholds(), NOW + 100_000).class,
        ClassKind::Working
    );
    let mut missing_timestamp = relay;
    missing_timestamp.blocked_observed_at = None;
    let facts = LaneEvidence::from_sources(&missing_timestamp, &activity, 2_100);
    assert_ne!(
        lane_state(&facts, &thresholds(), NOW + 100_000).class,
        ClassKind::Blocked
    );
}

#[test]
#[trace("FR-034-AC-37")]
fn pane_without_a_status_line_is_known_not_working() {
    let relay = LaneInput {
        addr: "host:team:lane".into(),
        stale: false,
        events: Vec::new(),
        activity_unavailable: None,
        registration_unavailable: None,
        blocked_unavailable: None,
        registered_age: None,
        has_pane: Some(true),
        blocked_reason: None,
        blocked_observed_at: None,
        expired_order: None,
    };
    let mut activity = crate::fleet::activity::Input::default();
    activity.pane =
        crate::fleet::activity::Observation::known(crate::fleet::activity::Pane::default());
    let facts = LaneEvidence::from_sources(&relay, &activity, 100);
    assert_eq!(facts.pane_timer.value(), Some(&false));
    assert_eq!(facts.pane_background.value(), Some(&false));
}

#[test]
#[trace("FR-034-AC-37")]
fn matching_unattributed_host_build_downgrades_idle_to_unknown() {
    let mut activity = crate::fleet::activity::Input::default();
    activity.host_probe = crate::fleet::activity::Observation::known(true);
    activity.turn = crate::fleet::activity::Observation::known(
        turn(Some(false), Some(1999), Some(Vec::new()))
            .value()
            .unwrap()
            .clone(),
    );
    activity.builds = crate::fleet::activity::Observation::known(Builds::default());
    activity.workers = crate::fleet::activity::Observation::known(Vec::new());
    activity.herdr_working = crate::fleet::activity::Observation::known(false);
    activity.pane =
        crate::fleet::activity::Observation::known(crate::fleet::activity::Pane::default());
    activity.unattributed_builds = crate::fleet::activity::Observation::known(vec![
        crate::fleet::contract::ixbuild::BuildOwner::parse("builder@HOST:SWM-605").unwrap(),
    ]);
    activity.branch = crate::fleet::activity::Observation::known(crate::fleet::activity::Branch {
        name: "feature/SWM-605".into(),
        ..crate::fleet::activity::Branch::default()
    });
    let relay = LaneInput {
        addr: "host:team:lane".into(),
        stale: false,
        events: Vec::new(),
        activity_unavailable: None,
        registration_unavailable: None,
        blocked_unavailable: None,
        registered_age: None,
        has_pane: Some(true),
        blocked_reason: None,
        blocked_observed_at: None,
        expired_order: None,
    };

    let facts = LaneEvidence::from_sources(&relay, &activity, 100);
    let state = lane_state(&facts, &thresholds(), NOW);

    assert_eq!(state.class, ClassKind::Unknown);
    assert_eq!(state.reason.as_deref(), Some("contradiction"));
    assert!(state.contradictions.iter().any(|evidence| {
        evidence.source == "ixbuild.unattributed"
            && evidence.item.contains("builder@HOST:SWM-605")
            && evidence.ts_ms == Some(100_000)
    }));
}

#[test]
#[trace("FR-034-AC-36")]
fn a_silent_open_turn_becomes_stuck_at_the_threshold() {
    for (record_at, expected) in [(201, ClassKind::Working), (200, ClassKind::Stuck)] {
        let mut input = evidence();
        input.turn = turn(Some(true), Some(record_at), Some(Vec::new()));
        assert_eq!(lane_state(&input, &thresholds(), NOW).class, expected);
    }
}

#[test]
#[trace("FR-034-AC-13", "FR-034-AC-33", "FR-034-AC-36")]
fn bounded_future_record_skew_has_zero_age_and_large_skew_is_unknown() {
    let mut small_skew = evidence();
    small_skew.turn = turn(Some(true), Some(2_005), Some(Vec::new()));
    assert_eq!(
        lane_state(&small_skew, &thresholds(), NOW).class,
        ClassKind::Working
    );

    let mut large_skew = evidence();
    large_skew.turn = turn(Some(true), Some(2_600), Some(Vec::new()));
    let state = lane_state(&large_skew, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Unknown);
    assert_eq!(state.reason.as_deref(), Some("clock_skew"));
    assert_ne!(state.class, ClassKind::Stuck);
    assert_ne!(state.class, ClassKind::Idle);
}

#[test]
#[trace("FR-034-AC-33", "FR-034-AC-34", "FR-034-AC-36")]
fn unknown_open_tool_calls_do_not_hide_recent_work_or_a_live_child() {
    let mut recent = evidence();
    recent.turn = turn(Some(true), Some(1_971), None);
    assert_eq!(
        lane_state(&recent, &thresholds(), NOW).class,
        ClassKind::Working
    );

    let mut child_wait = recent.clone();
    child_wait.children = Fact::known(vec![child()], 100);
    let state = lane_state(&child_wait, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Waiting);
    assert_eq!(state.reason.as_deref(), Some("child"));

    let mut silent = recent;
    silent.turn = turn(Some(true), Some(1), None);
    let state = lane_state(&silent, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Unknown);
    assert_eq!(state.reason.as_deref(), Some("open_tool_calls"));
}

#[test]
#[trace("FR-034-AC-37")]
fn only_post_close_activity_hooks_contradict_idle() {
    let mut stopped = evidence();
    stopped.turn = closed_turn(1_990, 1_990, Some(Vec::new()));
    stopped.hooks = Fact::known(
        vec![HookEvent {
            server_ms: NOW,
            kind: HookKind::Stop,
        }],
        100,
    );
    assert_eq!(
        lane_state(&stopped, &thresholds(), NOW).class,
        ClassKind::Idle
    );

    let mut newer_post_tool = evidence();
    newer_post_tool.turn = closed_turn(1_970, 1_970, Some(Vec::new()));
    newer_post_tool.hooks = Fact::known(
        vec![HookEvent {
            server_ms: NOW,
            kind: HookKind::PostTool,
        }],
        100,
    );
    let state = lane_state(&newer_post_tool, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Unknown);
    assert_eq!(state.reason.as_deref(), Some("contradiction"));

    let mut older_post_tool = evidence();
    older_post_tool.turn = closed_turn(1_990, 1_990, Some(Vec::new()));
    older_post_tool.hooks = Fact::known(
        vec![HookEvent {
            server_ms: 1_980_000,
            kind: HookKind::PostTool,
        }],
        100,
    );
    assert_eq!(
        lane_state(&older_post_tool, &thresholds(), NOW).class,
        ClassKind::Idle
    );
}

#[test]
#[trace("FR-034-AC-5", "FR-034-AC-35", "FR-034-AC-37", "FR-034-AC-43")]
fn wait_loop_never_overrides_closed_turn_and_yields_to_specific_work() {
    let mut old_gauge = evidence();
    old_gauge.turn = closed_turn(1_900, 1_900, Some(Vec::new()));
    old_gauge.blocked_reason = Fact::known(Some("wait_loop".into()), 1_800);
    assert_eq!(
        lane_state(&old_gauge, &thresholds(), NOW).class,
        ClassKind::Idle
    );

    let mut new_gauge = old_gauge.clone();
    new_gauge.blocked_reason = Fact::known(Some("wait_loop".into()), 1_950);
    let state = lane_state(&new_gauge, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Idle);
    assert_eq!(state.reason.as_deref(), Some("turn_closed_no_owned_work"));

    let mut build_wait = new_gauge.clone();
    build_wait.builds = Fact::known(
        Builds {
            queued: 1,
            ..Builds::default()
        },
        100,
    );
    let state = lane_state(&build_wait, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Waiting);
    assert_eq!(state.reason.as_deref(), Some("build"));

    let mut open_wait = evidence();
    open_wait.turn = turn(Some(true), Some(1_999), Some(Vec::new()));
    open_wait.blocked_reason = Fact::known(Some("wait_loop".into()), 1_999);
    let state = lane_state(&open_wait, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Waiting);
    assert_eq!(state.reason.as_deref(), Some("dependency_wait"));
}

#[test]
#[trace("FR-034-AC-13", "FR-034-AC-36")]
fn clock_skew_properties_hold_at_and_around_both_boundaries() {
    let now_secs = u64::try_from(NOW / 1000).unwrap();
    for delta in [-31_i64, -30, -1, 0, 1, 30, 31] {
        let record = u64::try_from(i128::from(now_secs) + i128::from(delta)).unwrap();
        let mut input = evidence();
        input.turn = turn(Some(true), Some(record), Some(Vec::new()));
        let state = lane_state(&input, &thresholds(), NOW);
        if (-30..=30).contains(&delta) {
            assert_ne!(state.class, ClassKind::Stuck, "delta={delta}: {state:?}");
            assert_ne!(state.reason.as_deref(), Some("clock_skew"), "delta={delta}");
            assert_ne!(state.class, ClassKind::Unknown, "delta={delta}: {state:?}");
        }
        if delta > 30 {
            assert_ne!(state.class, ClassKind::Idle, "delta={delta}: {state:?}");
            assert_ne!(state.class, ClassKind::Stuck, "delta={delta}: {state:?}");
            assert_eq!(state.class, ClassKind::Unknown, "delta={delta}: {state:?}");
            assert_eq!(state.reason.as_deref(), Some("clock_skew"));
        }
    }
    let mut ended = evidence();
    ended.turn = turn(Some(false), Some(now_secs + 31), Some(Vec::new()));
    ended.hooks = Fact::known(
        vec![HookEvent {
            server_ms: NOW,
            kind: HookKind::SessionEnd,
        }],
        100,
    );
    let state = lane_state(&ended, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Unknown);
    assert_eq!(state.reason.as_deref(), Some("clock_skew"));
}

#[test]
#[trace("FR-034-AC-37")]
fn contradiction_hook_properties_cover_kinds_and_both_candidate_classes() {
    let closed_at = u64::try_from(NOW / 1000).unwrap() - 120;
    for kind in [HookKind::Stop, HookKind::SessionEnd] {
        let mut idle = evidence();
        idle.turn = closed_turn(closed_at, closed_at, Some(Vec::new()));
        idle.hooks = Fact::known(
            vec![HookEvent {
                kind,
                server_ms: NOW - 60_000,
            }],
            100,
        );
        let idle_state = lane_state(&idle, &thresholds(), NOW);
        assert!(idle_state.contradictions.is_empty());

        let mut stuck = evidence();
        stuck.turn = turn(Some(true), Some(1), Some(Vec::new()));
        stuck.hooks = Fact::known(
            vec![HookEvent {
                kind,
                server_ms: NOW - 60_000,
            }],
            100,
        );
        let stuck_state = lane_state(&stuck, &thresholds(), NOW);
        assert!(stuck_state.contradictions.is_empty());
        if kind == HookKind::Stop {
            assert_eq!(idle_state.class, ClassKind::Idle);
            assert_eq!(stuck_state.class, ClassKind::Stuck);
        } else {
            assert_eq!(idle_state.class, ClassKind::Dead);
            assert_eq!(stuck_state.class, ClassKind::Dead);
        }
    }

    for kind in [HookKind::Prompt, HookKind::PreTool, HookKind::PostTool] {
        let hook = HookEvent {
            kind,
            server_ms: NOW - 60_000,
        };
        let mut idle = evidence();
        idle.turn = closed_turn(closed_at, closed_at, Some(Vec::new()));
        idle.hooks = Fact::known(vec![hook], 100);
        let idle_state = lane_state(&idle, &thresholds(), NOW);
        assert_eq!(idle_state.class, ClassKind::Unknown, "{kind:?}");
        assert_eq!(idle_state.reason.as_deref(), Some("contradiction"));

        let mut stuck = evidence();
        stuck.turn = turn(Some(true), Some(1), Some(Vec::new()));
        let mut turn_facts = stuck.turn.value().unwrap().clone();
        turn_facts.turn_ended_at = Fact::known(Some(closed_at), 100);
        stuck.turn = Fact::known(turn_facts, 100);
        stuck.hooks = Fact::known(vec![hook], 100);
        let stuck_state = lane_state(&stuck, &thresholds(), NOW);
        assert_eq!(stuck_state.class, ClassKind::Unknown, "{kind:?}");
        assert_eq!(stuck_state.reason.as_deref(), Some("contradiction"));
    }
}

#[test]
#[trace("FR-034-AC-33", "FR-034-AC-35")]
fn recent_open_turn_records_dominate_every_open_tool_call_fact() {
    for calls in [
        Some(Vec::new()),
        None,
        Some(vec![OpenCall {
            name: "exec_command".into(),
            at: Some(1_999),
        }]),
    ] {
        let mut input = evidence();
        input.turn = turn(Some(true), Some(1_999), calls);
        let state = lane_state(&input, &thresholds(), NOW);
        assert_ne!(state.class, ClassKind::Unknown, "{state:?}");
        assert_ne!(state.class, ClassKind::Idle, "{state:?}");
    }
}

#[test]
#[trace("FR-034-AC-5", "FR-034-AC-35", "FR-034-AC-43")]
fn closed_known_empty_work_is_idle_for_every_wait_loop_gauge_sample() {
    let closed_at = u64::try_from(NOW / 1000).unwrap() - 120;
    for reason in [None, Some("wait_loop"), Some("permission")] {
        for observed_at in [
            closed_at.saturating_sub(1),
            closed_at,
            closed_at + 1,
            2_000_000,
        ] {
            let mut input = evidence();
            input.turn = closed_turn(closed_at, closed_at, Some(Vec::new()));
            input.blocked_reason = Fact::known(reason.map(str::to_owned), observed_at);
            let state = lane_state(&input, &thresholds(), NOW);
            assert_eq!(
                state.class,
                ClassKind::Idle,
                "{reason:?} at {observed_at}: {state:?}"
            );
        }
    }
}

#[test]
#[trace("FR-034-AC-43")]
fn relay_outage_keeps_turn_derived_classes_and_names_missing_idle_hooks() {
    let mut open = evidence();
    open.turn = turn(Some(true), Some(1_999), Some(Vec::new()));
    open.hooks = Fact::unavailable("relay_activity_timeout");
    open.blocked_reason = Fact::unavailable("relay_blocked_timeout");
    open.has_pane = Fact::unavailable("relay_registration_timeout");
    assert_eq!(
        lane_state(&open, &thresholds(), NOW).class,
        ClassKind::Working
    );

    let mut closed = evidence();
    closed.turn = closed_turn(1_900, 1_900, Some(Vec::new()));
    closed.hooks = Fact::unavailable("relay_activity_timeout");
    closed.blocked_reason = Fact::unavailable("relay_blocked_timeout");
    closed.has_pane = Fact::unavailable("relay_registration_timeout");
    let state = lane_state(&closed, &thresholds(), NOW);
    assert_eq!(state.class, ClassKind::Idle);
    assert!(state.evidence.iter().any(|item| {
        item.source == "relay.activity" && item.item == "hook_corroboration_unavailable"
    }));
}

#[test]
#[trace("FR-034-AC-37")]
fn recent_hook_contradiction_is_deterministic_and_names_the_hook() {
    let mut input = evidence();
    let ended_at = u64::try_from(NOW / 1000).unwrap() - 120;
    input.turn = closed_turn(ended_at, ended_at, Some(Vec::new()));
    input.hooks = Fact::known(
        vec![HookEvent {
            server_ms: NOW - 60_000,
            kind: HookKind::Prompt,
        }],
        100,
    );
    let first = lane_state(&input, &thresholds(), NOW);
    let second = lane_state(&input, &thresholds(), NOW);
    assert_eq!(first, second);
    assert_eq!(first.class, ClassKind::Unknown);
    assert_eq!(first.reason.as_deref(), Some("contradiction"));
    assert!(first.contradictions.iter().any(|e| e.item == "prompt"));
}
