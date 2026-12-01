// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;

use super::*;
use crate::agents::{Availability, Lifecycle, SessionFiles};
use crate::fleet::contract::UnknownReason;

fn session(state: WorkerState, complete: bool) -> SessionFiles {
    SessionFiles {
        parent_lifecycle: Lifecycle {
            state,
            state_changed_at: Some(100),
            execution_started_at: Some(100),
            last_activity_at: Some(200),
            ..Lifecycle::default()
        },
        transcript_availability: Availability {
            complete,
            reasons: Vec::new(),
        },
        lifecycle_availability: Availability {
            complete,
            reasons: Vec::new(),
        },
        ..SessionFiles::default()
    }
}

#[test]
#[trace("FR-034-AC-40")]
fn session_binding_prefers_herdr_and_falls_back_to_relay_registration() {
    let mut probe = Probe {
        finished_at: 300,
        ..Probe::default()
    };
    probe
        .sessions
        .insert("herdr".into(), session(WorkerState::Running, true));
    probe
        .sessions
        .insert("relay".into(), session(WorkerState::Completed, true));

    let herdr = TurnFacts::from_probe(&probe, Some("herdr"), Some("relay"));
    assert_eq!(herdr.session_id.value().map(String::as_str), Some("herdr"));
    assert_eq!(herdr.turn_open.value(), Some(&true));

    let fallback = TurnFacts::from_probe(&probe, Some("missing"), Some("relay"));
    assert_eq!(
        fallback.session_id.value().map(String::as_str),
        Some("relay")
    );
    assert_eq!(fallback.turn_open.value(), Some(&false));
}

#[test]
#[trace("FR-034-AC-35", "FR-034-AC-40")]
fn unbound_session_makes_every_turn_fact_unknown() {
    let facts = TurnFacts::from_probe(&Probe::default(), None, None);

    for fact_is_unknown in [
        matches!(facts.session_id, Fact::Unknown { .. }),
        matches!(facts.turn_open, Fact::Unknown { .. }),
        matches!(facts.turn_started_at, Fact::Unknown { .. }),
        matches!(facts.turn_ended_at, Fact::Unknown { .. }),
        matches!(facts.last_record_at, Fact::Unknown { .. }),
        matches!(facts.open_tool_calls, Fact::Unknown { .. }),
        matches!(facts.live_children, Fact::Unknown { .. }),
    ] {
        assert!(fact_is_unknown);
    }
    assert!(matches!(
        facts.turn_open,
        Fact::Unknown {
            reason: UnknownReason::Unavailable { ref reason }
        } if reason == "session_unbound"
    ));
}

#[test]
#[trace("FR-034-AC-33", "FR-034-AC-34", "FR-034-AC-40")]
fn incomplete_codex_tail_keeps_empty_open_tool_calls_unknown() {
    let mut probe = Probe {
        finished_at: 300,
        ..Probe::default()
    };
    probe
        .sessions
        .insert("session".into(), session(WorkerState::Running, false));

    let facts = TurnFacts::from_probe(&probe, Some("session"), None);
    assert_eq!(facts.turn_open.value(), Some(&true));
    assert!(matches!(facts.open_tool_calls, Fact::Unknown { .. }));
}

#[test]
#[trace("FR-053-AC-1", "FR-053-AC-6")]
fn transcript_contract_violation_keeps_turn_facts_unknown() {
    let mut broken = session(WorkerState::Completed, true);
    broken.parent_lifecycle.issues.push(
        crate::fleet::contract::Rule::RolloutTurnCloseWithoutOpen
            .as_str()
            .into(),
    );
    let mut probe = Probe {
        finished_at: 300,
        ..Probe::default()
    };
    probe.sessions.insert("session".into(), broken);

    let facts = TurnFacts::from_probe(&probe, Some("session"), None);
    assert!(matches!(facts.turn_open, Fact::Unknown { .. }));
    assert!(matches!(
        facts.turn_open,
        Fact::Unknown {
            reason: UnknownReason::ContractViolation { ref violation }
        } if violation.rule == crate::fleet::contract::Rule::RolloutTurnCloseWithoutOpen
    ));
}

#[test]
#[trace("FR-034-AC-35", "FR-034-AC-40")]
fn incomplete_child_discovery_never_becomes_a_known_empty_list() {
    let mut probe = Probe {
        finished_at: 300,
        ..Probe::default()
    };
    probe
        .sessions
        .insert("herdr".into(), session(WorkerState::Completed, false));

    let facts = TurnFacts::from_probe(&probe, Some("herdr"), None);
    assert!(matches!(facts.live_children, Fact::Unknown { .. }));
}

#[test]
#[trace("FR-034-AC-39")]
fn build_owners_match_case_insensitively_and_allow_multiple_configured_owners() {
    let lane = "host-a:QSL:qsl-gate";
    for raw in ["user@host-a:qsl-gate", "user@Host-A:qsl-gate"] {
        assert!(owner_matches_lane(&BuildOwner::parse(raw).unwrap(), lane));
    }
    let repo_owner = BuildOwner::parse("user@node:APP:filament-spec-language").unwrap();
    assert!(!owner_matches_lane(&repo_owner, "node:APP:node-codex-0"));
    let lane_address = BuildOwner::parse("terra:QSL:ir-1568").unwrap();
    assert!(owner_matches_lane(&lane_address, "TERRA:qsl:IR-1568"));
    assert!(!owner_matches_lane(&lane_address, "terra:other:ir-1568"));

    let configured = [
        BuildOwner::parse("first@host-a:ticket-a").unwrap(),
        BuildOwner::parse("second@host-a:ticket-b").unwrap(),
    ];
    assert!(owner_matches_configured(
        &BuildOwner::parse("SECOND@HOST-A:ticket-b").unwrap(),
        &configured
    ));
    let configured_lane = [BuildOwner::parse("terra:QSL:ir-1568").unwrap()];
    assert!(owner_matches_configured(
        &BuildOwner::parse("TERRA:qsl:IR-1568").unwrap(),
        &configured_lane
    ));
    assert!(!owner_matches_configured(
        &BuildOwner::parse("terra:OTHER:ir-1568").unwrap(),
        &configured_lane
    ));
}
