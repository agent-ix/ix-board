// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Refresh policy through the production caller gate with isolated durable state.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::trace;

use super::*;
use crate::coordinator::{Binding, ConditionKind, Config, LaneObservation};
use crate::fleet::ClassKind;

const PROGRAM: &str = "refresh-test";
const COORDINATOR: &str = "draco:refresh-test:plan";
const SESSION: &str = "verified-coordinator-session";
const PANE: &str = "verified-coordinator-pane";
const REVISION: &str = "verified-scope-revision";

fn setup(directory: &std::path::Path) -> (Config, Program) {
    let entry = Program {
        coordinator: COORDINATOR.into(),
        scope: Box::new(crate::program_review::ProgramScope::new("qsl")),
        enforce: true,
    };
    (
        Config {
            state_path: directory.join("guard.sqlite3"),
        },
        entry,
    )
}

fn binding(at: i64) -> Binding {
    Binding {
        session_id: SESSION.into(),
        pane: PANE.into(),
        verified_at_ms: at,
    }
}

fn caller() -> HookCaller<'static> {
    HookCaller {
        session_id: SESSION,
        pane: PANE,
        revision: REVISION,
        halt: None,
    }
}

fn unverified(_: &Program, _: Duration) -> Result<Option<Binding>, GuardError> {
    Ok(None)
}

fn fault_observation(at: i64, binding: Option<Binding>) -> Observation {
    Observation {
        observed_ms: at,
        scope_revision: REVISION.into(),
        binding,
        lanes: vec![LaneObservation {
            signals: None,
            lane: "draco:refresh-test:code".into(),
            class: ClassKind::Unknown,
            observed: None,
            assignments: Some(Vec::new()),
            unavailable: Some("worker evidence unavailable".into()),
            idle_epoch: None,
            idle_proven_since_ms: None,
            pause: None,
            scope: None,
            out_of_scope: None,
        }],
        inventory: Inventory {
            observed_ms: at,
            ready: Vec::new(),
            open_tickets: BTreeMap::new(),
            member_tickets: BTreeSet::new(),
            membership_read: false,
            actionable_tickets: Default::default(),
            terminal_tickets: BTreeMap::new(),
            evidence_complete: false,
            unavailable: vec!["worker source unavailable".into()],
        },
        faults: BTreeMap::from([("worker_source".into(), "worker evidence unavailable".into())]),
        assignment: Default::default(),
    }
}

fn seed(config: &Config, entry: &Program, at: i64) {
    Store::open(&config.state_path)
        .expect("scratch store")
        .observe(PROGRAM, entry, fault_observation(at, Some(binding(at))))
        .expect("persist a verified caller hint");
}

fn assert_empty(output: &HookOutput) {
    assert_eq!(
        serde_json::to_value(output).expect("Claude output"),
        serde_json::json!({})
    );
}

#[test]
#[trace("FR-054-AC-25")]
fn strict_stop_continuation_blocks_after_source_prompt_and_timeout() {
    let directory = tempfile::tempdir().unwrap();
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    seed(&config, &entry, at);
    let now = Cell::new(at);
    let verify = |_: &Program, _: Duration| Ok(Some(binding(now.get())));
    let refresh = |_: &str, _: Duration| Err(GuardError::Source("source deadline".into()));
    let reads = HookReads {
        refresh: &refresh,
        verify: &verify,
    };
    let prompt = claim_for_caller(PROGRAM, &config, &entry, &caller(), None, &reads, &|| at)
        .expect("claim initial source prompt");
    assert!(matches!(prompt.decision, Some(HookDecision::Block)));
    assert_empty(
        &claim_for_caller(PROGRAM, &config, &entry, &caller(), None, &reads, &|| at)
            .expect("source prompt already spent"),
    );
    for time in [at, at + 1, at + super::super::CACHE_MAX_AGE_MS + 1] {
        now.set(time);
        let output = require_completion(
            PROGRAM,
            &config,
            &entry,
            &caller(),
            Duration::from_secs(2),
            &reads,
            &|| now.get(),
        )
        .unwrap();
        assert!(matches!(output.decision, Some(HookDecision::Block)));
    }
    let wrong = HookCaller {
        session_id: "unrelated-session",
        ..caller()
    };
    assert_empty(
        &require_completion(
            PROGRAM,
            &config,
            &entry,
            &wrong,
            Duration::from_secs(2),
            &reads,
            &|| now.get(),
        )
        .unwrap(),
    );
}

#[test]
#[trace("FR-054-AC-25")]
fn strict_completion_requires_terminal_work_or_an_explicit_pause() {
    let directory = tempfile::tempdir().unwrap();
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    let mut observation = fault_observation(at, Some(binding(at)));
    observation.faults.clear();
    observation.inventory.unavailable.clear();
    observation.inventory.evidence_complete = true;
    observation.inventory.member_tickets.insert("SWM-1".into());
    observation.lanes[0].class = ClassKind::Working;
    observation.lanes[0].unavailable = None;
    observation.lanes[0].assignments = Some(vec!["SWM-1".into()]);
    let mut store = Store::open(&config.state_path).unwrap();
    let open = store.observe(PROGRAM, &entry, observation.clone()).unwrap();
    assert!(open.completion_hold(at).unwrap().contains("SWM-1"));
    let mut paused = observation.clone();
    paused.lanes[0].pause = Some(relay_work_wire::LanePauseRecord {
        lane: paused.lanes[0].lane.clone(),
        at_ms: at,
        until_ms: Some(at + 10_000),
        reason: Some("operator verified an external blocker".into()),
        by: COORDINATOR.into(),
    });
    let parked = store.observe(PROGRAM, &entry, paused).unwrap();
    assert!(parked.completion_hold(at).is_none());
    assert!(parked.completion_hold(at + 10_000).is_some());
    observation
        .inventory
        .terminal_tickets
        .insert("SWM-1".into(), crate::WorkflowStateType::Completed);
    let settled = store.observe(PROGRAM, &entry, observation).unwrap();
    assert!(settled.completion_hold(at).is_none());
}

#[test]
#[trace("FR-054-AC-25")]
fn strict_stop_refreshes_clear_cache_before_accepting_new_idle_assignment() {
    let directory = tempfile::tempdir().unwrap();
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();

    // The previous check was clear. A new assignment arrives before Stop.
    let mut clear = fault_observation(at, Some(binding(at)));
    clear.faults.clear();
    clear.inventory.unavailable.clear();
    clear.inventory.evidence_complete = true;
    clear.inventory.ready.push("SWM-1".into());
    clear.inventory.member_tickets.insert("SWM-1".into());
    clear
        .inventory
        .open_tickets
        .insert("SWM-1".into(), "Ready".into());
    clear.lanes[0].class = ClassKind::Idle;
    clear.lanes[0].unavailable = None;
    clear.lanes[0].assignments = Some(Vec::new());
    clear.lanes[0].idle_epoch = Some("closed-turn-before-assignment".into());
    let cached = Store::open(&config.state_path)
        .unwrap()
        .observe(PROGRAM, &entry, clear)
        .unwrap();
    assert_eq!(cached.result, super::super::ResultKind::Clear);
    assert!(cached.completion_hold(at).is_none());

    let refreshes = Cell::new(0);
    let refresh = |_: &str, _: Duration| {
        refreshes.set(refreshes.get() + 1);
        let mut fresh = fault_observation(at, Some(binding(at)));
        fresh.faults.clear();
        fresh.inventory.unavailable.clear();
        fresh.inventory.evidence_complete = true;
        fresh.inventory.ready.push("SWM-1".into());
        fresh.inventory.member_tickets.insert("SWM-1".into());
        fresh
            .inventory
            .open_tickets
            .insert("SWM-1".into(), "Ready".into());
        fresh.lanes[0].class = ClassKind::Idle;
        fresh.lanes[0].unavailable = None;
        fresh.lanes[0].idle_epoch = Some("new-assignment-after-clear".into());
        fresh.lanes[0].assignments = Some(vec!["SWM-1".into()]);
        Store::open(&config.state_path)?.observe(PROGRAM, &entry, fresh)
    };
    let verify = |_: &Program, _: Duration| Ok(Some(binding(at)));
    let output = require_completion(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Duration::from_secs(2),
        &HookReads {
            refresh: &refresh,
            verify: &verify,
        },
        &|| at,
    )
    .unwrap();

    assert_eq!(refreshes.get(), 1);
    assert!(matches!(output.decision, Some(HookDecision::Block)));
    let value = serde_json::to_value(output).unwrap();
    assert!(
        value["reason"].as_str().unwrap().contains("SWM-1"),
        "unexpected coordinator Stop response: {value}"
    );
    assert!(
        value["reason"]
            .as_str()
            .unwrap()
            .contains("draco:refresh-test:code"),
        "the completion block must identify the idle lane: {value}"
    );
    let declaration = crate::role_state::Declaration::parse_final_message(
        value["systemMessage"].as_str(),
        Role::Coordinator,
    )
    .unwrap();
    assert_eq!(declaration.state, State::Working);
    assert_eq!(declaration.result, TurnResult::Move);
    assert_eq!(declaration.next_move, Some(RoleMove::RecordProgress));

    let terminal_refresh = |_: &str, _: Duration| {
        let mut terminal = fault_observation(at, Some(binding(at)));
        terminal.faults.clear();
        terminal.inventory.unavailable.clear();
        terminal.inventory.evidence_complete = true;
        terminal.inventory.member_tickets.insert("SWM-1".into());
        terminal
            .inventory
            .terminal_tickets
            .insert("SWM-1".into(), crate::WorkflowStateType::Completed);
        terminal.lanes[0].class = ClassKind::Idle;
        terminal.lanes[0].unavailable = None;
        terminal.lanes[0].idle_epoch = Some("ticket-completed".into());
        terminal.lanes[0].assignments = Some(vec!["SWM-1".into()]);
        Store::open(&config.state_path)?.observe(PROGRAM, &entry, terminal)
    };
    let allowed = require_completion(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Duration::from_secs(2),
        &HookReads {
            refresh: &terminal_refresh,
            verify: &verify,
        },
        &|| at,
    )
    .unwrap();
    assert!(
        allowed.decision.is_none(),
        "terminal ticket should allow Stop: {}",
        serde_json::to_value(&allowed).unwrap()
    );
}

#[test]
#[trace("FR-054-AC-25", "FR-054-AC-26", "FR-057-AC-20")]
fn swm1474_role_replay_verified_operator_pause_allows_blocked_stop() {
    let directory = tempfile::tempdir().unwrap();
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    let refresh = |_: &str, _: Duration| {
        let mut fresh = fault_observation(at, Some(binding(at)));
        fresh.faults.clear();
        fresh.inventory.unavailable.clear();
        fresh.inventory.evidence_complete = true;
        fresh.inventory.ready.push("SWM-1".into());
        fresh.inventory.member_tickets.insert("SWM-1".into());
        fresh
            .inventory
            .open_tickets
            .insert("SWM-1".into(), "Ready".into());
        fresh.lanes[0].class = ClassKind::Idle;
        fresh.lanes[0].unavailable = None;
        fresh.lanes[0].idle_epoch = Some("operator-paused-assignment".into());
        fresh.lanes[0].assignments = Some(vec!["SWM-1".into()]);
        fresh.lanes[0].pause = Some(relay_work_wire::LanePauseRecord {
            lane: fresh.lanes[0].lane.clone(),
            at_ms: at,
            until_ms: Some(at + 10_000),
            reason: Some("verified upstream dependency".into()),
            by: COORDINATOR.into(),
        });
        Store::open(&config.state_path)?.observe(PROGRAM, &entry, fresh)
    };
    let verify = |_: &Program, _: Duration| Ok(Some(binding(at)));
    let pause_evidence = format!("pause:{at}");
    let halt = serde_json::from_value(serde_json::json!({
        "last_assistant_message": format!(
            "ROLE_STATE {{\"role\":\"coordinator\",\"state\":\"blocked\",\"result\":\"blocked\",\"next_move\":null}}\nHALT {{\"ticket\":\"SWM-1\",\"state\":\"blocked\",\"blocker\":\"OPERATOR-PAUSE\",\"evidence\":\"{pause_evidence}\"}}"
        )
    }))
    .unwrap();
    let caller = HookCaller {
        halt: Some(&halt),
        ..caller()
    };
    let halt_evidence = |_: &Report, _: i64| {
        let mut facts = crate::halt::Facts::default();
        let mut ticket = crate::halt::TicketFacts::default();
        ticket
            .blockers
            .insert("OPERATOR-PAUSE".into(), pause_evidence.clone());
        facts.tickets.insert("SWM-1".into(), ticket);
        Some((facts, BTreeSet::from(["SWM-1".into()])))
    };
    let output = require_completion_with_halt_evidence(
        PROGRAM,
        &config,
        &entry,
        &caller,
        Duration::from_secs(2),
        &HookReads {
            refresh: &refresh,
            verify: &verify,
        },
        &|| at,
        &halt_evidence,
    )
    .unwrap();

    assert!(output.decision.is_none());
    let value = serde_json::to_value(output).unwrap();
    let declaration = crate::role_state::Declaration::parse_final_message(
        value["systemMessage"].as_str(),
        Role::Coordinator,
    )
    .unwrap();
    assert_eq!(declaration.role, Role::Coordinator);
    assert_eq!(declaration.state, State::Blocked);
    assert_eq!(declaration.result, TurnResult::Blocked);
    crate::role_state::replay_case(
        "blocked-stop-with-verified-operator-pause",
        "blocked_allowed",
        if declaration.result == TurnResult::Blocked && value["decision"].is_null() {
            "blocked_allowed"
        } else {
            "blocked_refused"
        },
        &[],
    );
}

#[test]
#[trace("FR-054-AC-26")]
fn swm1474_role_replay_coordinator_tracks_other_eligible_work_and_wait_evidence() {
    let directory = tempfile::tempdir().unwrap();
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    let mut observation = fault_observation(at, Some(binding(at)));
    observation.faults.clear();
    observation.inventory.unavailable.clear();
    observation.inventory.evidence_complete = true;
    observation.inventory.member_tickets.insert("SWM-1".into());
    observation.inventory.ready.push("SWM-1".into());
    observation.lanes[0].class = ClassKind::Idle;
    observation.lanes[0].unavailable = None;
    observation.lanes[0].idle_epoch = Some("quiet-wake-idle-epoch".into());
    let mut store = Store::open(&config.state_path).unwrap();
    let mut report = store.observe(PROGRAM, &entry, observation).unwrap();
    let eligible = BTreeSet::from(["SWM-1".to_owned()]);
    assert!(report.findings.iter().all(|finding| !finding.eligible));
    let idle_work = coordinator_open_obligation(&report, at, Some(&eligible));
    assert!(
        idle_work
            .as_deref()
            .is_some_and(|reason| reason.contains("SWM-1"))
    );
    crate::role_state::replay_case(
        "other-eligible-work-on-idle-lane",
        "move",
        if idle_work.is_some() {
            "move"
        } else {
            "no_move"
        },
        &[],
    );

    let lane = &mut report.lanes[0];
    report.inventory.ready.clear();
    report.inventory.actionable_tickets.insert("SWM-1".into());
    lane.assignments = Some(vec!["SWM-1".into()]);
    lane.observed = Some("SWM-1".into());
    lane.class = ClassKind::Working;
    lane.signals = Some(crate::fleet::signals::Signals {
        turn_open: Some(false),
        relay_input: Some(crate::fleet::signals::RelayInput {
            queued: 1,
            in_flight: 0,
            oldest_sent_at_ms: Some(at),
        }),
        continuation: Some(crate::fleet::signals::Continuation {
            native_complete: true,
            session: Some("worker-session".into()),
            ..Default::default()
        }),
        ..Default::default()
    });
    let queued_without_turn = coordinator_open_obligation(&report, at, Some(&eligible));
    assert!(
        queued_without_turn
            .as_deref()
            .is_some_and(|reason| reason.contains("SWM-1"))
    );
    crate::role_state::replay_case(
        "CHECK_WORK-queued-but-no-native-turn",
        "move_remains_pending",
        if queued_without_turn.is_some() {
            "move_remains_pending"
        } else {
            "completed"
        },
        &["new native turn start"],
    );

    let acknowledged_case: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/codex-wait/short-ack-no-native-turn.json"
    ))
    .unwrap();
    let receipt: relay_core::receipts::ReceiptEvent =
        serde_json::from_value(acknowledged_case["relay_receipt"].clone()).unwrap();
    let before_turn = crate::fleet::contract::Fact::known(
        Some(
            acknowledged_case["native_turns"]["before"]["turn_started_at"]
                .as_u64()
                .unwrap(),
        ),
        acknowledged_case["native_turns"]["before"]["observed_at"]
            .as_u64()
            .unwrap(),
    );
    let after_turn = crate::fleet::contract::Fact::known(
        Some(
            acknowledged_case["native_turns"]["after"]["turn_started_at"]
                .as_u64()
                .unwrap(),
        ),
        acknowledged_case["native_turns"]["after"]["observed_at"]
            .as_u64()
            .unwrap(),
    );
    let acknowledged = receipt.outcome == relay_core::receipts::ReceiptOutcome::Acknowledged;
    let native_turn_started = match (before_turn.value(), after_turn.value()) {
        (Some(before), Some(after)) => after > before,
        _ => false,
    };
    let recovery = &acknowledged_case["recovery"];
    assert!(acknowledged);
    assert_eq!(recovery["outcome"], "QUEUED");
    assert_eq!(recovery["action"], "CHECK_WORK");
    report.lanes[0].signals.as_mut().unwrap().relay_input =
        Some(crate::fleet::signals::RelayInput {
            queued: 0,
            in_flight: 0,
            oldest_sent_at_ms: None,
        });
    report.lanes[0].signals.as_mut().unwrap().turn_open = Some(native_turn_started);
    let acknowledged_obligation = coordinator_open_obligation(&report, at, Some(&eligible));
    let move_remains_pending = acknowledged
        && recovery["action"] == "CHECK_WORK"
        && !native_turn_started
        && acknowledged_obligation
            .as_deref()
            .is_some_and(|reason| reason.contains("SWM-1"));
    let observed = if move_remains_pending {
        "move_remains_pending"
    } else if acknowledged_obligation.is_none() {
        "no_open_obligation"
    } else {
        "contradictory_evidence"
    };
    crate::role_state::replay_case(
        "check_work-acknowledged-with-no-new-native-turn",
        "move_remains_pending",
        observed,
        &[],
    );

    report.lanes[0].signals.as_mut().unwrap().turn_open = Some(true);
    report.lanes[0].observed = Some("SWM-2".into());
    let other_ticket_turn = coordinator_open_obligation(&report, at, Some(&eligible));
    assert!(
        other_ticket_turn
            .as_deref()
            .is_some_and(|reason| reason.contains("SWM-1"))
    );
    crate::role_state::replay_case(
        "other-ticket-native-turn-does-not-satisfy-eligible-work",
        "move_remains_pending",
        if other_ticket_turn.is_some() {
            "move_remains_pending"
        } else {
            "eligible_work_misattributed"
        },
        &[],
    );
    report.lanes[0].observed = Some("SWM-1".into());
    assert!(coordinator_open_obligation(&report, at, Some(&eligible)).is_none());
    let snapshot = crate::WorkspaceSnapshot {
        fetched_at: at.div_euclid(1000),
        ..Default::default()
    };
    report.inventory.observed_ms = snapshot.fetched_at * 1000;
    let (facts, _) = coordinator_halt_evidence_from_snapshot(&report, &snapshot, at).unwrap();
    let halt: crate::halt::Input = serde_json::from_value(serde_json::json!({
        "session_crons": [{"id":"registered-wake", "schedule":"*/15 * * * *", "recurring":true,
            "prompt":"RESUME SWM-1 session:worker-session"}]
    }))
    .unwrap();
    assert!(halt.verify_declaration(
        &crate::halt::Context { program: PROGRAM, lane: COORDINATOR, session: SESSION, child: None },
        r#"{"ticket":"SWM-1","state":"waiting","job":"session:worker-session","wake":"registered-wake"}"#,
        &facts,
    ));
    report.lanes[0].signals.as_mut().unwrap().turn_open = Some(false);
    assert!(coordinator_open_obligation(&report, at, Some(&BTreeSet::new())).is_none());
    assert!(coordinator_open_obligation(&report, at, None).is_some());

    report.inventory.evidence_complete = false;
    assert!(
        coordinator_open_obligation(&report, at, Some(&eligible))
            .unwrap()
            .contains("unavailable")
    );
}

#[test]
#[trace("FR-054-AC-26")]
fn swm1474_role_replay_a3_restart_keeps_running_swm1388_duty_open() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/swm1474-real-failures.json"
    ))
    .unwrap();
    let ticket = fixture["A3"]["ticket"].as_str().unwrap();
    let session = fixture["A3"]["pre_restart_session"].as_str().unwrap();
    let directory = tempfile::tempdir().unwrap();
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    let mut sample = fault_observation(at, Some(binding(at)));
    sample.faults.clear();
    sample.inventory.unavailable.clear();
    sample.inventory.evidence_complete = true;
    sample.inventory.member_tickets.insert(ticket.into());
    sample.inventory.actionable_tickets.insert(ticket.into());
    sample.lanes[0].class = ClassKind::Working;
    sample.lanes[0].unavailable = None;
    sample.lanes[0].assignments = Some(vec![ticket.into()]);
    sample.lanes[0].observed = Some(ticket.into());
    sample.lanes[0].signals = Some(crate::fleet::signals::Signals {
        turn_open: Some(true),
        continuation: Some(crate::fleet::signals::Continuation {
            native_complete: true,
            session: Some(session.into()),
            status: "CONTINUE".into(),
            ticket: Some(ticket.into()),
            action: Some("CHECK_WORK".into()),
            ..Default::default()
        }),
        ..Default::default()
    });
    let report = Store::open(&config.state_path)
        .unwrap()
        .observe(PROGRAM, &entry, sample)
        .unwrap();
    let eligible = BTreeSet::from([ticket.to_owned()]);
    let before_restart = coordinator_open_obligation(&report, at, Some(&eligible));
    assert!(before_restart.is_none());

    let mut restarted = report;
    let signals = restarted.lanes[0].signals.as_mut().unwrap();
    signals.turn_open = Some(false);
    let continuation = signals.continuation.as_mut().unwrap();
    continuation.native_complete = false;
    continuation.session = None;
    let after_restart = coordinator_open_obligation(&restarted, at, Some(&eligible));
    let observed = if before_restart.is_none()
        && after_restart
            .as_deref()
            .is_some_and(|reason| reason.contains(ticket))
    {
        "restart_ended_supervision;running_ticket_remains_open"
    } else {
        "supervision_or_ticket_state_differed"
    };
    crate::role_state::replay_case(
        "A3-restart-ended-supervision-of-running-SWM-1388-task",
        "restart_ended_supervision;running_ticket_remains_open",
        observed,
        &[],
    );
}

#[test]
#[trace("FR-054-AC-25")]
fn strict_stop_cannot_accept_complete_evidence_after_its_deadline() {
    let directory = tempfile::tempdir().unwrap();
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    let refreshed = Cell::new(false);
    let refresh = |_: &str, _: Duration| {
        refreshed.set(true);
        std::thread::sleep(Duration::from_millis(1100));
        let mut sample = fault_observation(at, Some(binding(at)));
        sample.lanes[0].class = ClassKind::Working;
        sample.lanes[0].unavailable = None;
        sample.faults.clear();
        sample.inventory.unavailable.clear();
        sample.inventory.evidence_complete = true;
        let report = Store::open(&config.state_path)?.observe(PROGRAM, &entry, sample)?;
        assert!(report.completion_hold(at).is_none());
        Ok(report)
    };
    let verify = |_: &Program, _: Duration| Ok(Some(binding(at)));
    let output = require_completion(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Duration::from_millis(1050),
        &HookReads {
            refresh: &refresh,
            verify: &verify,
        },
        &|| at,
    )
    .unwrap();
    assert!(refreshed.get());
    assert!(matches!(output.decision, Some(HookDecision::Block)));
    assert!(output.reason.unwrap().contains("deadline"));
}

#[test]
#[trace("FR-054-AC-2", "FR-054-AC-13", "FR-054-AC-16", "FR-054-AC-26")]
fn coordinator_deadline_keeps_read_lane_and_clears_stale_membership_fault() {
    let directory = tempfile::tempdir().unwrap();
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    let lane_name = "draco:refresh-test:code";

    let mut prior = fault_observation(at, Some(binding(at)));
    prior.faults.clear();
    prior.inventory.unavailable.clear();
    prior.inventory.evidence_complete = true;
    prior.lanes[0].lane = lane_name.into();
    prior.lanes[0].class = ClassKind::Idle;
    prior.lanes[0].assignments = Some(vec!["SWM-1".into()]);
    prior.lanes[0].unavailable = None;
    prior.lanes[0].idle_epoch = Some("idle-epoch-1".into());
    let first = Store::open(&config.state_path)
        .unwrap()
        .observe(PROGRAM, &entry, prior.clone())
        .unwrap();
    assert!(first.findings.iter().any(|finding| {
        finding.kind == ConditionKind::SourceFault && finding.lane == lane_name
    }));

    prior.observed_ms += 1;
    prior.inventory.observed_ms = prior.observed_ms;
    prior.inventory.evidence_complete = false;
    prior.inventory.unavailable =
        vec!["coordinator source check deadline exceeded before annotations completed".into()];
    prior.faults.insert(
        "check_deadline_or_source".into(),
        "coordinator source check deadline exceeded before annotations completed".into(),
    );
    let mut current = Store::open(&config.state_path)
        .unwrap()
        .observe(PROGRAM, &entry, prior)
        .unwrap();

    assert_eq!(current.lanes[0].class, ClassKind::Idle);
    assert!(current.lanes[0].unavailable.is_none());
    assert!(current.findings.iter().any(|finding| {
        finding.kind == ConditionKind::SourceFault && finding.lane == "check_deadline_or_source"
    }));
    assert!(
        current
            .findings
            .iter()
            .all(|finding| finding.lane != lane_name)
    );
    let unverified = coordinator_open_obligation(&current, at + 1, None)
        .expect("incomplete sources still name the healthy idle lane");
    assert!(unverified.contains(lane_name), "{unverified}");
    assert!(!unverified.contains("SWM-1"), "{unverified}");

    current
        .inventory
        .open_tickets
        .insert("SWM-1".into(), "Started".into());
    let open = coordinator_open_obligation(&current, at + 1, None)
        .expect("fresh open-ticket evidence names the assignment");
    assert!(open.contains("SWM-1"), "{open}");
    assert!(open.contains(lane_name), "{open}");

    let mut second_lane = current.lanes[0].clone();
    second_lane.lane = "terra:refresh-test:review".into();
    second_lane.assignments = Some(vec!["SWM-2".into()]);
    second_lane.idle_epoch = Some("idle-epoch-2".into());
    current.lanes.push(second_lane);
    current.inventory.open_tickets.clear();
    current
        .inventory
        .terminal_tickets
        .insert("SWM-1".into(), crate::WorkflowStateType::Completed);
    current
        .inventory
        .open_tickets
        .insert("SWM-2".into(), "Started".into());
    let later_open = coordinator_open_obligation(&current, at + 1, None)
        .expect("search later idle lanes for verified open work");
    assert!(later_open.contains("SWM-2"), "{later_open}");
    assert!(
        later_open.contains("terra:refresh-test:review"),
        "{later_open}"
    );
    assert!(!later_open.contains("SWM-1"), "{later_open}");

    current.inventory.open_tickets.clear();
    current
        .inventory
        .terminal_tickets
        .insert("SWM-2".into(), crate::WorkflowStateType::Completed);
    let terminal = coordinator_open_obligation(&current, at + 1, None)
        .expect("unknown source evidence still blocks Stop");
    assert!(terminal.contains(lane_name), "{terminal}");
    assert!(!terminal.contains("SWM-1"), "{terminal}");
    assert!(!terminal.contains("SWM-2"), "{terminal}");
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-7", "FR-054-AC-8")]
fn a_fresh_matching_report_claims_without_running_refresh() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    seed(&config, &entry, at);
    let calls = Cell::new(0);
    let refresh = |_: &str, _: Duration| -> Result<Report, GuardError> {
        calls.set(calls.get() + 1);
        panic!("fresh matching cache must not read remote sources")
    };
    let output = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| at,
    )
    .expect("cached claim");
    assert_eq!(calls.get(), 0);
    assert!(matches!(&output.decision, Some(HookDecision::Block)));
    assert!(
        output
            .reason
            .as_ref()
            .is_some_and(|reason| reason.contains("worker_source"))
    );
    assert_eq!(
        serde_json::to_value(&output).expect("Claude JSON")["decision"],
        "block"
    );
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-7", "FR-054-AC-8")]
fn failed_refresh_keeps_a_hint_debounces_then_allows_one_later_verified_refresh() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let (config, entry) = setup(directory.path());
    let anchor = crate::coordinator::now_ms();
    let clock = Cell::new(anchor);
    seed(&config, &entry, anchor - 300_000);
    let calls = Cell::new(0);
    let recover = Cell::new(false);
    let refresh = |name: &str, _: Duration| {
        assert_eq!(name, PROGRAM);
        calls.set(calls.get() + 1);
        let attempt = Store::begin_refresh(&config.state_path, COORDINATOR, PROGRAM)
            .expect("real independent refresh marker");
        let current = recover.get().then(|| binding(clock.get()));
        Store::open(&config.state_path)
            .expect("scratch store")
            .observe_attempt(
                PROGRAM,
                &entry,
                fault_observation(clock.get(), current),
                &attempt,
            )
    };
    let first = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| clock.get(),
    )
    .expect("failed source is a typed UNKNOWN report");
    assert_empty(&first);
    assert_eq!(calls.get(), 1);
    let stored = Store::open(&config.state_path).expect("scratch store");
    assert!(
        stored
            .read(COORDINATOR, PROGRAM)
            .expect("cached report")
            .expect("failure report")
            .binding
            .is_none()
    );
    assert_eq!(
        stored
            .binding_hint(COORDINATOR, PROGRAM)
            .expect("durable hint")
            .expect("retained hint")
            .session_id,
        SESSION
    );
    drop(stored);
    clock.set(crate::coordinator::now_ms().saturating_add(1));
    let repeated = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| clock.get(),
    )
    .expect("debounced failed refresh");
    assert_empty(&repeated);
    assert_eq!(
        calls.get(),
        1,
        "a failed fresh attempt must not cause a repeated source read"
    );
    clock.set(clock.get().saturating_add(300_000));
    recover.set(true);
    let recovered = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| clock.get(),
    )
    .expect("later verified refresh");
    assert_eq!(calls.get(), 2, "one new read after the debounce expires");
    assert!(matches!(recovered.decision, Some(HookDecision::Block)));
    let report = Store::open(&config.state_path)
        .expect("scratch store")
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("fresh report");
    assert_eq!(
        report.binding.expect("fresh matching binding").session_id,
        SESSION
    );
    assert!(report.findings.iter().any(|finding| finding.reminders == 1));
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-8")]
fn a_mismatching_hint_never_authorizes_remote_refresh() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    seed(&config, &entry, at - 300_000);
    let calls = Cell::new(0);
    let refresh = |_: &str, _: Duration| -> Result<Report, GuardError> {
        calls.set(calls.get() + 1);
        panic!("an unrelated caller cannot trigger remote work")
    };
    let other = HookCaller {
        session_id: "other-session",
        pane: PANE,
        revision: REVISION,
        halt: None,
    };
    let output = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &other,
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| at,
    )
    .expect("unrelated caller is allowed to stop");
    assert_empty(&output);
    assert_eq!(calls.get(), 0);
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-7")]
fn a_refresh_with_a_new_native_binding_cannot_claim_for_the_old_caller() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    seed(&config, &entry, at - 300_000);
    let calls = Cell::new(0);
    let refresh = |_: &str, _: Duration| {
        calls.set(calls.get() + 1);
        let attempt =
            Store::begin_refresh(&config.state_path, COORDINATOR, PROGRAM).expect("refresh marker");
        let mut moved = binding(at);
        moved.session_id = "new-native-session".into();
        Store::open(&config.state_path)
            .expect("scratch store")
            .observe_attempt(
                PROGRAM,
                &entry,
                fault_observation(at, Some(moved)),
                &attempt,
            )
    };
    let output = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| at,
    )
    .expect("post-refresh binding mismatch is safe");
    assert_empty(&output);
    assert_eq!(calls.get(), 1);
    let report = Store::open(&config.state_path)
        .expect("scratch store")
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("fresh report");
    assert!(
        report.findings.iter().all(|finding| finding.reminders == 0),
        "a stale caller must not spend another session's budget"
    );
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-12")]
fn a_verified_current_native_caller_bootstraps_missing_or_old_session_hints() {
    for old_hint in [false, true] {
        let directory = tempfile::tempdir().expect("scratch directory");
        let (config, entry) = setup(directory.path());
        let at = crate::coordinator::now_ms();
        if old_hint {
            seed(&config, &entry, at - 300_000);
        }
        let current = HookCaller {
            session_id: "new-native-session",
            pane: PANE,
            revision: REVISION,
            halt: None,
        };
        let verifies = Cell::new(0);
        let refreshes = Cell::new(0);
        let verify = |program: &Program, limit: Duration| {
            assert_eq!(program.coordinator, COORDINATOR);
            assert!(limit <= Duration::from_secs(3));
            verifies.set(verifies.get() + 1);
            Ok(Some(Binding {
                session_id: current.session_id.into(),
                ..binding(at)
            }))
        };
        let refresh = |_: &str, limit: Duration| {
            assert!(limit <= Duration::from_secs(4));
            refreshes.set(refreshes.get() + 1);
            let attempt = Store::begin_refresh(&config.state_path, COORDINATOR, PROGRAM)?;
            Store::open(&config.state_path)?.observe_attempt(
                PROGRAM,
                &entry,
                fault_observation(
                    at,
                    Some(Binding {
                        session_id: current.session_id.into(),
                        ..binding(at)
                    }),
                ),
                &attempt,
            )
        };
        let output = claim_for_caller(
            PROGRAM,
            &config,
            &entry,
            &current,
            Some(Duration::from_secs(4)),
            &HookReads {
                refresh: &refresh,
                verify: &verify,
            },
            &|| at,
        )
        .expect("verified bootstrap");
        assert_eq!(verifies.get(), 1);
        assert_eq!(refreshes.get(), 1);
        assert!(matches!(output.decision, Some(HookDecision::Block)));
    }
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-12")]
fn bootstrap_requires_exact_fresh_identity_and_never_runs_in_cached_mode() {
    let at = crate::coordinator::now_ms();
    for candidate in [
        None,
        Some(Binding {
            session_id: "foreign".into(),
            ..binding(at)
        }),
        Some(Binding {
            pane: "foreign-pane".into(),
            ..binding(at)
        }),
        Some(binding(at - 120_001)),
        Some(binding(at + 1)),
    ] {
        let directory = tempfile::tempdir().expect("scratch directory");
        let (config, entry) = setup(directory.path());
        let verifies = Cell::new(0);
        let verify = |_: &Program, _: Duration| {
            verifies.set(verifies.get() + 1);
            Ok(candidate.clone())
        };
        let refresh = |_: &str, _: Duration| -> Result<Report, GuardError> {
            panic!("unverified caller cannot refresh")
        };
        let reads = HookReads {
            refresh: &refresh,
            verify: &verify,
        };
        assert_empty(
            &claim_for_caller(PROGRAM, &config, &entry, &caller(), None, &reads, &|| at)
                .expect("cached mode"),
        );
        assert_eq!(verifies.get(), 0);
        assert_empty(
            &claim_for_caller(
                PROGRAM,
                &config,
                &entry,
                &caller(),
                Some(Duration::from_secs(4)),
                &reads,
                &|| at,
            )
            .expect("unverified bootstrap"),
        );
        assert_eq!(verifies.get(), 1);
    }
}
