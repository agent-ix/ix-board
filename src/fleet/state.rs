// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One pure turn-first state machine for fleet lane status.

use ix_trace_rs::implements;
use serde::Serialize;

use crate::agents::{WorkerObservation, WorkerState};
use crate::fleet::contract::Fact;
use crate::fleet::evidence::TurnFacts;

use super::activity::{Builds, Input};
use super::classify::{ClassKind, Evidence, HookEvent, HookKind, LaneInput, Thresholds, age};

/// Turn-first evidence gathered for one lane. Unknown facts stay unknown through classification.
#[derive(Clone, Debug)]
pub struct LaneEvidence {
    /// Relay address of the lane.
    pub addr: String,
    /// Current host probe result.
    pub host_probe: Fact<bool>,
    /// Parent session's typed lifecycle facts.
    pub turn: Fact<TurnFacts>,
    /// Owner-attributed build state.
    pub builds: Fact<Builds>,
    /// Complete child-session observations.
    pub children: Fact<Vec<WorkerObservation>>,
    /// Relay events in chronological order.
    pub hooks: Fact<Vec<HookEvent>>,
    /// Relay blocked-series reason.
    pub blocked_reason: Fact<Option<String>>,
    /// Whether Herdr says the lane is working.
    pub herdr_working: Fact<bool>,
    /// A pane timer or active Claude spinner is visible.
    pub pane_timer: Fact<bool>,
    /// Unattributed host builds with labels matching the lane's tab or ticket.
    pub matching_unattributed_builds: Fact<Vec<String>>,
    /// Confirmed pane presence; false means the lane pane is gone.
    pub has_pane: Fact<bool>,
    /// Registration age in seconds, when available.
    pub registration_age_secs: Fact<Option<u64>>,
    /// Pane dialog while waiting for human input.
    pub pane_dialog: Fact<Option<String>>,
    /// Pane-reported background task.
    pub pane_background: Fact<bool>,
    /// Expired order exists; its value says whether delivery was recorded.
    pub expired_order: Fact<Option<bool>>,
}

/// Relay inputs and the thresholds resolved for the same report row.
#[derive(Clone, Debug)]
pub struct LaneContext {
    /// Relay-side evidence retained through the host evidence join.
    pub relay: LaneInput,
    /// Relay-owned and ix-board-owned thresholds resolved for this lane.
    pub thresholds: Thresholds,
}

/// The final class, evidence, contradictions and non-class stale-order flag.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LaneState {
    /// The sole lane class; activity verdicts are not classified separately.
    pub class: ClassKind,
    /// Human-readable reason for a parameterized class.
    pub reason: Option<String>,
    /// Stale order remains a flag and does not replace the class.
    pub stale_order: bool,
    /// Sources and values that support the class.
    pub evidence: Vec<Evidence>,
    /// Contradictory corroboration, with both sides named.
    pub contradictions: Vec<Evidence>,
}

impl LaneEvidence {
    /// Build the typed state-machine input from relay evidence and independently collected facts.
    #[implements(
        "FR-034-AC-33",
        "FR-034-AC-34",
        "FR-034-AC-35",
        "FR-034-AC-37",
        "FR-034-AC-43"
    )]
    pub fn from_sources(relay: &LaneInput, activity: &Input, observed_at: u64) -> Self {
        let turn = activity.turn.value.as_ref().map_or_else(
            || {
                Fact::unavailable(
                    activity
                        .turn
                        .unknown
                        .as_deref()
                        .unwrap_or("turn_unavailable"),
                )
            },
            |turn| Fact::known(turn.clone(), observed_at),
        );
        let builds = activity.builds.value.as_ref().map_or_else(
            || {
                Fact::unavailable(
                    activity
                        .builds
                        .unknown
                        .as_deref()
                        .unwrap_or("builds_unavailable"),
                )
            },
            |builds| Fact::known(builds.clone(), observed_at),
        );
        let children = if !activity.worker_partial.is_empty() {
            Fact::unavailable("children_incomplete")
        } else if let Some(reason) = activity.workers.unknown.as_deref() {
            Fact::unavailable(reason)
        } else {
            activity.turn.value.as_ref().map_or_else(
                || Fact::unavailable("children_unavailable"),
                |turn| turn.live_children.clone(),
            )
        };
        let hooks = relay.activity_unavailable.as_deref().map_or_else(
            || Fact::known(relay.events.clone(), observed_at),
            Fact::unavailable,
        );
        let blocked_reason = if let Some(reason) = relay.blocked_unavailable.as_deref() {
            Fact::unavailable(reason)
        } else {
            match (&relay.blocked_reason, relay.blocked_observed_at) {
                (Some(reason), Some(blocked_at)) => Fact::known(Some(reason.clone()), blocked_at),
                (Some(_), None) => Fact::unavailable("blocked_report_timestamp_unavailable"),
                (None, _) => Fact::known(None, observed_at),
            }
        };
        let herdr_working = activity.herdr_working.value.map_or_else(
            || {
                Fact::unavailable(
                    activity
                        .herdr_working
                        .unknown
                        .as_deref()
                        .unwrap_or("herdr_status_unavailable"),
                )
            },
            |working| Fact::known(working, observed_at),
        );
        let pane_timer = activity.pane.value.as_ref().map_or_else(
            || {
                Fact::unavailable(
                    activity
                        .pane
                        .unknown
                        .as_deref()
                        .unwrap_or("pane_unavailable"),
                )
            },
            |pane| Fact::known(pane.working_secs.is_some(), observed_at),
        );
        let matching_unattributed_builds = activity.unattributed_builds.value.as_ref().map_or_else(
            || {
                Fact::unavailable(
                    activity
                        .unattributed_builds
                        .unknown
                        .as_deref()
                        .unwrap_or("unattributed_builds_unavailable"),
                )
            },
            |owners| {
                let host = relay.addr.split(':').next().unwrap_or_default();
                let tab = relay.addr.rsplit(':').next().unwrap_or_default();
                let branch = activity
                    .branch
                    .value
                    .as_ref()
                    .map(|branch| branch.name.as_str());
                let matching = owners
                    .iter()
                    .filter(|owner| {
                        if owner.lane_address.is_some() {
                            owner.matches_lane(&relay.addr)
                        } else {
                            owner.host.eq_ignore_ascii_case(host)
                                && (owner.final_segment().eq_ignore_ascii_case(tab)
                                    || owner.label.eq_ignore_ascii_case(tab)
                                    || branch.is_some_and(|branch| {
                                        branch.split('/').any(|part| {
                                            owner.label.eq_ignore_ascii_case(part)
                                                || owner.final_segment().eq_ignore_ascii_case(part)
                                        })
                                    }))
                        }
                    })
                    .map(|owner| format!("{}@{}:{}", owner.user, owner.host, owner.label))
                    .collect();
                Fact::known(matching, observed_at)
            },
        );
        let has_pane = if let Some(reason) = relay.registration_unavailable.as_deref() {
            Fact::unavailable(reason)
        } else {
            relay.has_pane.map_or_else(
                || Fact::unavailable("pane_presence_unavailable"),
                |present| Fact::known(present, observed_at),
            )
        };
        let registration_age_secs = if let Some(reason) = relay.registration_unavailable.as_deref()
        {
            Fact::unavailable(reason)
        } else {
            relay.registered_age.map_or_else(
                || Fact::known(None, observed_at),
                |age| Fact::known(Some(age.as_secs()), observed_at),
            )
        };
        let pane_dialog = activity.pane.value.as_ref().map_or_else(
            || {
                Fact::unavailable(
                    activity
                        .pane
                        .unknown
                        .as_deref()
                        .unwrap_or("pane_unavailable"),
                )
            },
            |pane| Fact::known(pane.dialog.clone(), observed_at),
        );
        let pane_background = activity.pane.value.as_ref().map_or_else(
            || {
                Fact::unavailable(
                    activity
                        .pane
                        .unknown
                        .as_deref()
                        .unwrap_or("pane_unavailable"),
                )
            },
            |pane| Fact::known(pane.background_work || pane.waiting, observed_at),
        );
        let expired_order = relay.expired_order.map_or_else(
            || Fact::known(None, observed_at),
            |delivered| Fact::known(Some(delivered), observed_at),
        );
        let host_probe = activity.host_probe.value.map_or_else(
            || {
                Fact::unavailable(
                    activity
                        .host_probe
                        .unknown
                        .as_deref()
                        .unwrap_or("host_probe_unavailable"),
                )
            },
            |probe_ok| Fact::known(probe_ok, observed_at),
        );
        Self {
            addr: relay.addr.clone(),
            host_probe,
            turn,
            builds,
            children,
            hooks,
            blocked_reason,
            herdr_working,
            pane_timer,
            matching_unattributed_builds,
            has_pane,
            registration_age_secs,
            pane_dialog,
            pane_background,
            expired_order,
        }
    }

    /// Inputs available before the per-pane probe completes.
    #[implements("FR-034-AC-1", "FR-034-AC-2", "FR-034-AC-3", "FR-034-AC-6")]
    pub fn from_relay(relay: &LaneInput, observed_at: u64) -> Self {
        Self {
            addr: relay.addr.clone(),
            host_probe: Fact::unavailable("host_probe_not_run"),
            turn: Fact::unavailable("session_unbound"),
            builds: Fact::unavailable("builds_not_collected"),
            children: Fact::unavailable("children_not_collected"),
            hooks: relay.activity_unavailable.as_deref().map_or_else(
                || Fact::known(relay.events.clone(), observed_at),
                Fact::unavailable,
            ),
            blocked_reason: if let Some(reason) = relay.blocked_unavailable.as_deref() {
                Fact::unavailable(reason)
            } else {
                match (&relay.blocked_reason, relay.blocked_observed_at) {
                    (Some(reason), Some(blocked_at)) => {
                        Fact::known(Some(reason.clone()), blocked_at)
                    }
                    (Some(_), None) => Fact::unavailable("blocked_report_timestamp_unavailable"),
                    (None, _) => Fact::known(None, observed_at),
                }
            },
            herdr_working: Fact::unavailable("herdr_status_unavailable"),
            pane_timer: Fact::unavailable("pane_not_collected"),
            matching_unattributed_builds: Fact::unavailable("unattributed_builds_unavailable"),
            has_pane: if let Some(reason) = relay.registration_unavailable.as_deref() {
                Fact::unavailable(reason)
            } else {
                relay.has_pane.map_or_else(
                    || Fact::unavailable("pane_presence_unavailable"),
                    |present| Fact::known(present, observed_at),
                )
            },
            registration_age_secs: if let Some(reason) = relay.registration_unavailable.as_deref() {
                Fact::unavailable(reason)
            } else {
                relay.registered_age.map_or_else(
                    || Fact::known(None, observed_at),
                    |age| Fact::known(Some(age.as_secs()), observed_at),
                )
            },
            pane_dialog: Fact::unavailable("pane_not_collected"),
            pane_background: Fact::unavailable("pane_not_collected"),
            expired_order: relay.expired_order.map_or_else(
                || Fact::known(None, observed_at),
                |delivered| Fact::known(Some(delivered), observed_at),
            ),
        }
    }
}

/// Reduce one lane's typed evidence to its only class and corroboration list.
#[implements(
    "FR-034-AC-1",
    "FR-034-AC-2",
    "FR-034-AC-3",
    "FR-034-AC-4",
    "FR-034-AC-5",
    "FR-034-AC-6",
    "FR-034-AC-9",
    "FR-034-AC-13",
    "FR-034-AC-33",
    "FR-034-AC-34",
    "FR-034-AC-35",
    "FR-034-AC-36",
    "FR-034-AC-37",
    "FR-034-AC-43"
)]
pub fn lane_state(e: &LaneEvidence, t: &Thresholds, now_ms: i64) -> LaneState {
    let mut evidence = Vec::new();
    let mut contradictions = Vec::new();
    let hooks = e.hooks.value();
    let newest = hooks.and_then(|events| events.last()).copied();
    let recent = |at: i64, window: std::time::Duration| age(now_ms, at) <= window;
    let turn_open = e
        .turn
        .value()
        .and_then(|turn| turn.turn_open.value())
        .copied();
    let open_calls = e
        .turn
        .value()
        .and_then(|turn| turn.open_tool_calls.value())
        .map(Vec::as_slice);
    let builds = e.builds.value();
    let build_live = builds.is_some_and(|b| b.running > 0 || b.queued > 0);
    let children = e.children.value();
    let live_child = children.is_some_and(|workers| {
        workers.iter().any(|worker| {
            worker.issues.is_empty()
                && matches!(worker.state, WorkerState::Running | WorkerState::Waiting)
        })
    });
    let record_at = e
        .turn
        .value()
        .and_then(|turn| turn.last_record_at.value())
        .copied()
        .flatten();
    let now_secs = u64::try_from(now_ms.max(0) / 1000).unwrap_or_default();
    let max_clock_skew_secs = t.max_clock_skew.as_secs();
    let record_clock_skew = record_at
        .is_some_and(|at| at > now_secs && at.saturating_sub(now_secs) > max_clock_skew_secs);
    let record_age = record_at.and_then(|at| {
        if at <= now_secs {
            Some(now_secs - at)
        } else if at.saturating_sub(now_secs) <= max_clock_skew_secs {
            Some(0)
        } else {
            None
        }
    });
    let record_within_working_window = record_age.is_some_and(|record_age| {
        t.working_window
            .is_some_and(|window| record_age <= window.as_secs())
    });
    let record_within_stuck_window =
        record_age.is_some_and(|record_age| record_age < t.stuck_after.as_secs());
    let hook_fresh = hooks.is_some_and(|events| {
        events.iter().rev().any(|event| {
            matches!(
                event.kind,
                HookKind::Prompt | HookKind::PreTool | HookKind::PostTool
            ) && (t
                .working_window
                .is_some_and(|window| recent(event.server_ms, window))
                || (event.kind == HookKind::PreTool
                    && t.max_tool_runtime
                        .is_some_and(|limit| recent(event.server_ms, limit))))
        })
    });
    let mut class: ClassKind;
    let mut reason;
    let stale_order = e.expired_order.value().is_some_and(Option::is_some);
    let pane_gone = e.has_pane.value() == Some(&false);
    let session_ended = newest.is_some_and(|event| event.kind == HookKind::SessionEnd);
    let block = e.blocked_reason.value().and_then(Option::as_deref);

    if record_clock_skew {
        class = ClassKind::Unknown;
        reason = Some("clock_skew".into());
        evidence.push(fact_evidence(
            "session_record",
            "future_timestamp_exceeds_max_clock_skew",
            record_at,
        ));
    } else if e.host_probe.value() == Some(&false)
        && !record_within_stuck_window
        && !hook_fresh
        && !build_live
        && !live_child
        && !pane_gone
        && !session_ended
    {
        class = ClassKind::Unreachable;
        reason = Some("host_probe_failed".into());
        evidence.push(fact_evidence(
            "host_probe",
            "failed",
            fact_observed_at(&e.host_probe),
        ));
    } else if session_ended || pane_gone {
        class = ClassKind::Dead;
        reason = Some("session_ended_or_pane_gone".into());
        if let Some(event) = newest.filter(|event| event.kind == HookKind::SessionEnd) {
            evidence.push(hook_evidence(event));
        }
    } else {
        let block_fresh = block.is_some_and(|raw| super::classify::blocked_class(raw).is_some())
            && block.is_some_and(|_| {
                let block_at = fact_observed_at(&e.blocked_reason).unwrap_or(0);
                let latest_turn_record = e
                    .turn
                    .value()
                    .and_then(|turn| turn.last_record_at.value())
                    .copied()
                    .flatten();
                latest_turn_record.is_none_or(|record| record <= block_at)
            });
        let dialog = e.pane_dialog.value().and_then(Option::as_deref);
        if turn_open == Some(true) && (block_fresh || dialog.is_some()) {
            let raw = block.or(dialog).unwrap_or("dialog");
            class = ClassKind::Blocked;
            reason = Some(
                super::classify::blocked_class(raw)
                    .unwrap_or("dialog")
                    .to_owned(),
            );
            evidence.push(fact_evidence(
                "blocked",
                raw,
                fact_observed_at(&e.blocked_reason).or_else(|| fact_observed_at(&e.pane_dialog)),
            ));
        } else if let Some(turn_open) = turn_open {
            if let Some(call) = open_calls.and_then(|calls| calls.first()) {
                class = ClassKind::Waiting;
                reason = Some(format!("tool:{}", call.name));
                evidence.push(fact_evidence(
                    "open_tool_call",
                    &call.name,
                    fact_observed_at(&e.turn),
                ));
            } else if build_live {
                class = ClassKind::Waiting;
                reason = Some("build".into());
                evidence.push(fact_evidence(
                    "owned_build",
                    "running_or_queued",
                    fact_observed_at(&e.builds),
                ));
            } else if live_child {
                class = ClassKind::Waiting;
                reason = Some("child".into());
                evidence.push(fact_evidence(
                    "live_child",
                    "running_or_waiting",
                    fact_observed_at(&e.children),
                ));
            } else if e.pane_background.value() == Some(&true) {
                class = ClassKind::Waiting;
                reason = Some("background".into());
            } else if turn_open && block == Some("wait_loop") {
                class = ClassKind::Waiting;
                reason = Some("dependency_wait".into());
                evidence.push(fact_evidence(
                    "prometheus",
                    "wait_loop",
                    fact_observed_at(&e.blocked_reason),
                ));
            } else if !turn_open {
                if e.builds.value().is_some()
                    && children.is_some()
                    && open_calls.is_some_and(|calls| calls.is_empty())
                {
                    class = ClassKind::Idle;
                    reason = Some("turn_closed_no_owned_work".into());
                } else {
                    class = ClassKind::Unknown;
                    reason = Some(unknown_source(&[
                        ("builds", is_unknown(&e.builds)),
                        ("children", is_unknown(&e.children)),
                        ("open_tool_calls", open_calls.is_none()),
                    ]));
                }
            } else if hooks.is_some_and(|events| repeated_stops(events, t, now_ms)) {
                class = ClassKind::Loop;
                reason = Some("repeated_stops".into());
            } else if record_within_working_window || record_within_stuck_window {
                class = ClassKind::Working;
                reason = Some("turn_open_recent_record".into());
            } else if record_at.is_some() {
                if builds.is_some() && children.is_some() && open_calls.is_some() {
                    class = ClassKind::Stuck;
                    reason = Some("turn_silent_past_stuck_after".into());
                } else {
                    class = ClassKind::Unknown;
                    reason = Some(unknown_source(&[
                        ("builds", is_unknown(&e.builds)),
                        ("children", is_unknown(&e.children)),
                        ("open_tool_calls", open_calls.is_none()),
                    ]));
                }
            } else {
                class = ClassKind::Unknown;
                reason = Some("turn_record_time_unknown".into());
            }
        } else if open_calls.is_some_and(|calls| !calls.is_empty()) {
            class = ClassKind::Waiting;
            reason = Some(format!(
                "tool:{}",
                open_calls
                    .and_then(|calls| calls.first())
                    .map_or("unknown", |call| call.name.as_str())
            ));
        } else if build_live {
            class = ClassKind::Waiting;
            reason = Some("build".into());
        } else if live_child {
            class = ClassKind::Waiting;
            reason = Some("child".into());
        } else if e.pane_background.value() == Some(&true) {
            class = ClassKind::Waiting;
            reason = Some("background".into());
        } else if block == Some("wait_loop") {
            class = ClassKind::Waiting;
            reason = Some("dependency_wait".into());
            evidence.push(fact_evidence(
                "prometheus",
                "wait_loop",
                fact_observed_at(&e.blocked_reason),
            ));
        } else if hook_fresh {
            class = ClassKind::Working;
            reason = Some("recent_relay_hook".into());
            evidence.extend(
                hooks
                    .into_iter()
                    .flatten()
                    .filter(|event| {
                        t.working_window
                            .is_some_and(|window| recent(event.server_ms, window))
                    })
                    .map(|event| hook_evidence(*event)),
            );
        } else {
            class = ClassKind::Unknown;
            reason = Some(unknown_source(&[
                ("turn", is_unknown(&e.turn) || turn_open.is_none()),
                ("builds", is_unknown(&e.builds)),
                ("children", is_unknown(&e.children)),
                ("open_tool_calls", open_calls.is_none()),
            ]));
        }
    }

    if let Some(delivered) = e.expired_order.value().copied().flatten() {
        evidence.push(Evidence {
            item: if delivered {
                "ack_expired"
            } else {
                "timed_out"
            }
            .to_owned(),
            ts_ms: fact_observed_at(&e.expired_order)
                .and_then(|at| i64::try_from(at.saturating_mul(1000)).ok()),
            source: "relay.receipts".to_owned(),
        });
    }

    if class == ClassKind::Idle && is_unknown(&e.hooks) {
        evidence.push(fact_evidence(
            "relay.activity",
            "hook_corroboration_unavailable",
            fact_observed_at(&e.hooks),
        ));
    }

    let contradiction_window = t.contradiction_window;
    if matches!(class, ClassKind::Idle | ClassKind::Stuck) {
        for (present, source, item, fact) in [
            (
                e.herdr_working.value() == Some(&true),
                "herdr.agent_status",
                "working",
                &e.herdr_working,
            ),
            (
                e.pane_timer.value() == Some(&true),
                "herdr.pane",
                "status_timer",
                &e.pane_timer,
            ),
        ] {
            if present {
                contradictions.push(Evidence {
                    item: format!("{source}={item}"),
                    ts_ms: fact_observed_at(fact)
                        .and_then(|at| i64::try_from(at.saturating_mul(1000)).ok()),
                    source: source.into(),
                });
            }
        }
        if let Some(builds) = e.matching_unattributed_builds.value() {
            contradictions.extend(builds.iter().map(|owner| {
                Evidence {
                    item: format!("matching_build={owner}"),
                    ts_ms: fact_observed_at(&e.matching_unattributed_builds)
                        .and_then(|at| i64::try_from(at.saturating_mul(1000)).ok()),
                    source: "ixbuild.unattributed".into(),
                }
            }));
        }
        let turn_ended_at = e
            .turn
            .value()
            .and_then(|turn| turn.turn_ended_at.value())
            .copied()
            .flatten();
        if let Some(event) = hooks.and_then(|events| {
            events.iter().rev().find(|event| {
                matches!(
                    event.kind,
                    HookKind::Prompt | HookKind::PreTool | HookKind::PostTool
                ) && contradiction_window.is_some_and(|window| recent(event.server_ms, window))
                    && turn_ended_at
                        .is_some_and(|ended| i128::from(event.server_ms) > i128::from(ended) * 1000)
            })
        }) {
            contradictions.push(hook_evidence(*event));
        }
        if !contradictions.is_empty() {
            evidence.push(fact_evidence(
                "candidate_class",
                if class == ClassKind::Idle {
                    "IDLE"
                } else {
                    "STUCK"
                },
                None,
            ));
            class = ClassKind::Unknown;
            reason = Some("contradiction".into());
        }
    }
    LaneState {
        class,
        reason,
        stale_order,
        evidence,
        contradictions,
    }
}

fn unknown_source(facts: &[(&str, bool)]) -> String {
    facts
        .iter()
        .find_map(|(name, unknown)| unknown.then(|| (*name).to_owned()))
        .unwrap_or_else(|| "turn_state_unknown".into())
}

fn is_unknown<T>(fact: &Fact<T>) -> bool {
    matches!(fact, Fact::Unknown { .. })
}

fn fact_observed_at<T>(fact: &Fact<T>) -> Option<u64> {
    match fact {
        Fact::Known { observed_at, .. } => Some(*observed_at),
        Fact::Unknown { .. } => None,
    }
}

fn hook_evidence(event: HookEvent) -> Evidence {
    Evidence {
        item: format!("{:?}", event.kind).to_lowercase(),
        ts_ms: Some(event.server_ms),
        source: "relay.activity".into(),
    }
}

fn fact_evidence(source: &str, item: &str, at: Option<u64>) -> Evidence {
    Evidence {
        item: item.to_owned(),
        ts_ms: at.and_then(|at| i64::try_from(at.saturating_mul(1000)).ok()),
        source: source.to_owned(),
    }
}

fn repeated_stops(events: &[HookEvent], t: &Thresholds, now_ms: i64) -> bool {
    let Some(window) = t.working_window else {
        return false;
    };
    let mut stops = 0;
    for event in events.iter().rev() {
        if age(now_ms, event.server_ms) > window {
            break;
        }
        match event.kind {
            HookKind::Stop => stops += 1,
            HookKind::PreTool | HookKind::PostTool | HookKind::Prompt => break,
            _ => {}
        }
    }
    stops >= t.loop_stops
}

#[cfg(test)]
#[path = "state/tests.rs"]
mod tests;
