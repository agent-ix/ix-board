// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Current, read-only parent and child evidence. A fleet read shares the host's
//! existing probe. A standalone check uses one bounded, single-session probe.

use crate::agents::{
    AgentId, Availability, EvidenceSource, HarnessKind, Host, Probe, ProbeRequest, SessionQuery,
    SystemHost, WorkerObservation, count_workers,
};
use crate::fleet::LaneRow;
use ix_trace_rs::implements;
use relay_work_wire::{Binding, Snapshot};
use std::time::{Duration, Instant};

const SAMPLE_AGE_MS: i64 = 60_000;
const CODEX_ROLE_STOP_PROBE_TIMEOUT: Duration = Duration::from_secs(6);
const CODEX_ROLE_CHECK_PROBE_TIMEOUT: Duration = Duration::from_secs(9);
const OTHER_STOP_PROBE_TIMEOUT: Duration = Duration::from_millis(1500);
const OTHER_CHECK_PROBE_TIMEOUT: Duration = Duration::from_secs(5);

fn probe_timeout(
    kind: HarnessKind,
    stop: bool,
    local: bool,
    managed_code_lead_stop: bool,
    remaining: Option<Duration>,
) -> Duration {
    let configured = if kind == HarnessKind::Codex && local {
        if stop && managed_code_lead_stop {
            CODEX_ROLE_STOP_PROBE_TIMEOUT
        } else if stop {
            OTHER_STOP_PROBE_TIMEOUT
        } else {
            CODEX_ROLE_CHECK_PROBE_TIMEOUT
        }
    } else if stop {
        OTHER_STOP_PROBE_TIMEOUT
    } else {
        OTHER_CHECK_PROBE_TIMEOUT
    };
    remaining.map_or(configured, |remaining| {
        configured.min(remaining.saturating_sub(Duration::from_millis(250)))
    })
}

/// Identity of an in-memory host sample. Never restored from the ledger.
#[derive(Clone, Debug, PartialEq)]
pub struct Stamp {
    session: String,
    pane: String,
    kind: HarnessKind,
    process_id: Option<u32>,
    started_at: u64,
    finished_at: u64,
}

impl Stamp {
    #[implements("FR-057-AC-9")]
    pub(crate) fn capture(probe: &Probe, session: &str, pane: &str, harness: &str) -> Option<Self> {
        let files = probe.sessions.get(session)?;
        let parent = &files.parent_lifecycle;
        if session.is_empty()
            || pane.is_empty()
            || probe.started_at == 0
            || probe.started_at > probe.finished_at
            || !files.lifecycle_availability.complete
            || !files.lifecycle_availability.reasons.is_empty()
            || !files.transcript_availability.complete
            || !files.transcript_availability.reasons.is_empty()
            || !parent.issues.is_empty()
        {
            return None;
        }
        let kind = match harness {
            "codex" if matches!(&parent.identity, Some((id, None)) if id.0 == session) => {
                HarnessKind::Codex
            }
            "claude"
                if parent
                    .root_session_id
                    .as_ref()
                    .is_some_and(|id| id.0 == session)
                    && parent.record_agent_id.is_none() =>
            {
                HarnessKind::Claude
            }
            _ => return None,
        };
        Some(Self {
            session: session.into(),
            pane: pane.into(),
            kind,
            process_id: None,
            started_at: probe.started_at,
            finished_at: probe.finished_at,
        })
    }

    pub(crate) fn with_process_id(mut self, process_id: Option<u32>) -> Self {
        self.process_id = process_id;
        self
    }

    #[implements("FR-057-AC-9", "FR-057-AC-11", "FR-057-AC-12")]
    fn bind(&self, work: &Snapshot, workers: &[WorkerObservation]) -> Option<Evidence> {
        let binding = &work.binding;
        if self.session != binding.session
            || self.pane != binding.pane
            || self.kind.as_str() != binding.kind
            || binding.process_id == 0
            || self.process_id.is_some_and(|pid| pid != binding.process_id)
            || binding
                .address
                .split(':')
                .next()
                .is_none_or(|machine| !machine.eq_ignore_ascii_case(&binding.machine))
        {
            return None;
        }
        let source = match self.kind {
            HarnessKind::Claude => EvidenceSource::Claude,
            HarnessKind::Codex => EvidenceSource::Codex,
            HarnessKind::Other => return None,
        };
        if workers.iter().any(|w| {
            w.source != source
                || !(self.started_at..=self.finished_at).contains(&w.observed_at)
                || w.state_changed_at.is_some_and(|at| at > w.observed_at)
        }) {
            return None;
        }
        let graph = count_workers(
            &AgentId(self.session.clone()),
            workers,
            Availability::available(),
        );
        if !graph.availability.complete || graph.workers.len() != workers.len() {
            return None;
        }
        Some(Evidence {
            guarded: Vec::new(),
            builds: None,
            epochs: Default::default(),
            binding: binding.clone(),
            started_ms: i64::try_from(self.started_at).ok()?.checked_mul(1000)?,
            finished_ms: i64::try_from(self.finished_at).ok()?.checked_mul(1000)?,
            workers: graph.workers,
            unavailable: None,
        })
    }
}

pub(crate) struct Evidence {
    pub(super) guarded: Vec<String>,
    pub(super) builds: Option<Vec<super::sources::Build>>,
    pub(super) epochs: super::epochs::Epochs,
    binding: Binding,
    pub(super) started_ms: i64,
    finished_ms: i64,
    pub(crate) workers: Vec<WorkerObservation>,
    unavailable: Option<&'static str>,
}

impl Evidence {
    #[implements("FR-057-AC-13")]
    pub(crate) fn with_epochs(mut self, work: &Snapshot) -> Self {
        if self.unavailable.is_none() {
            match super::epochs::Epochs::read(work) {
                Some(epochs) => self.epochs = epochs,
                None => self.unavailable = Some("scope epoch evidence unavailable"),
            }
        }
        self
    }

    #[implements("FR-057-AC-11")]
    fn missing(work: &Snapshot, reason: &'static str) -> Self {
        Self {
            guarded: Vec::new(),
            builds: None,
            epochs: Default::default(),
            binding: work.binding.clone(),
            started_ms: work.observed_at_ms,
            finished_ms: work.observed_at_ms,
            workers: Vec::new(),
            unavailable: Some(reason),
        }
    }

    #[implements("FR-057-AC-11")]
    pub(crate) fn unavailable(&self) -> Option<&'static str> {
        self.unavailable
    }

    #[implements("FR-057-AC-9", "FR-057-AC-11")]
    pub(crate) fn matches(&self, work: &Snapshot, now_ms: i64) -> bool {
        self.binding == work.binding
            && super::fresh_ms(now_ms, self.started_ms, SAMPLE_AGE_MS)
            && super::fresh_ms(now_ms, self.finished_ms, SAMPLE_AGE_MS)
    }
}

#[cfg(test)]
pub(crate) fn fixture(work: &Snapshot, workers: Vec<WorkerObservation>) -> Evidence {
    Evidence {
        guarded: Vec::new(),
        builds: None,
        epochs: Default::default(),
        binding: work.binding.clone(),
        started_ms: work.observed_at_ms,
        finished_ms: work.observed_at_ms,
        workers,
        unavailable: None,
    }
}

#[implements("FR-057-AC-9", "FR-057-AC-11", "FR-062-AC-2")]
pub(crate) fn from_row(row: &LaneRow, work: &Snapshot) -> Option<Evidence> {
    let input = &row.activity.as_ref()?.sources;
    if !row.lane.eq_ignore_ascii_case(&work.binding.address)
        || !row.host.eq_ignore_ascii_case(&work.binding.machine)
        || row.session_id.as_deref() != Some(work.binding.session.as_str())
        || input.turn.value.as_ref()?.session_id.value() != Some(&work.binding.session)
        || !input.pane_live
        || input.turn.unknown.is_some()
    {
        return None;
    }
    if input.workers.unknown.is_some() || !input.worker_partial.is_empty() || input.native.is_none()
    {
        return Some(Evidence::missing(
            work,
            "incomplete or unbound fleet lifecycle",
        ));
    }
    input
        .native
        .as_ref()?
        .bind(work, input.workers.value.as_ref()?)
        .map(|mut sample| {
            if input.builds.unknown.is_none() {
                sample.builds = input.builds.value.as_ref().map(|b| b.tickets.clone());
            }
            sample
        })
        .or_else(|| {
            Some(Evidence::missing(
                work,
                "incomplete or conflicting native graph",
            ))
        })
}

#[implements("FR-057-AC-9")]
fn host_for(machine: &str, stop: bool) -> Option<SystemHost> {
    let local = relay_core::machine_name().ok()?;
    if local.as_str().eq_ignore_ascii_case(machine) {
        return Some(SystemHost::local());
    }
    if stop {
        return None;
    }
    saved_herdr_machine(machine).or_else(|| {
        // No saved Herdr machine: the SSH target the fleet configuration names for the host,
        // the one the work snapshot of its lanes is read at.
        crate::fleet::signals::host_ssh_target(machine)
            .map(|target| SystemHost::remote(machine, target))
    })
}

fn saved_herdr_machine(machine: &str) -> Option<SystemHost> {
    let profiles = SystemHost::local()
        .with_timeout(Duration::from_millis(500))
        .herdr(&["machine", "list", "--json"])
        .ok()?;
    let mut matches = crate::agents::parse_machines(&profiles)
        .ok()?
        .into_iter()
        .filter(|host| host.enabled && host.label.eq_ignore_ascii_case(machine));
    let host = matches.next()?;
    matches
        .next()
        .is_none()
        .then(|| SystemHost::remote(host.label, host.target))
}

#[implements("FR-057-AC-9", "FR-057-AC-12")]
pub(crate) fn needs_observation(work: &Snapshot) -> bool {
    work.paused.is_none()
        && work.scope.is_some()
        && matches!(work.binding.kind.as_str(), "codex" | "claude")
}

#[implements("FR-057-AC-9")]
pub(crate) fn observe(
    work: &Snapshot,
    stop: bool,
    managed_code_lead_stop: bool,
    deadline: Option<Instant>,
) -> Option<Evidence> {
    let binding = &work.binding;
    let kind = match binding.kind.as_str() {
        "codex" => HarnessKind::Codex,
        "claude" => HarnessKind::Claude,
        _ => return None,
    };
    let start = Instant::now();
    #[cfg(target_os = "linux")]
    let local_codex = kind == HarnessKind::Codex
        && relay_core::machine_name()
            .ok()
            .is_some_and(|machine| machine.as_str().eq_ignore_ascii_case(&binding.machine));
    #[cfg(not(target_os = "linux"))]
    let local_codex = false;
    let remaining = deadline.map(|deadline| deadline.saturating_duration_since(Instant::now()));
    let timeout = probe_timeout(kind, stop, local_codex, managed_code_lead_stop, remaining);
    let host =
        host_for(&binding.machine, stop)?.with_timeout(timeout.saturating_sub(start.elapsed()));
    let request = ProbeRequest {
        sessions: vec![SessionQuery {
            kind,
            session_id: binding.session.clone(),
        }],
        ..Default::default()
    };
    #[cfg(target_os = "linux")]
    let probe = if local_codex {
        host.probe_codex_recipient(binding, &request)
            .map_err(|_| ())
    } else {
        let host = if kind == HarnessKind::Codex {
            host.with_codex_role_lane(&binding.address)
        } else {
            host
        };
        host.probe(&request).map_err(|_| ())
    };
    #[cfg(not(target_os = "linux"))]
    let probe = {
        let host = if kind == HarnessKind::Codex {
            host.with_codex_role_lane(&binding.address)
        } else {
            host
        };
        host.probe(&request).map_err(|_| ())
    };
    let Ok(probe) = probe else {
        return Some(Evidence::missing(work, "native probe failed or timed out"));
    };
    let Some(stamp) = Stamp::capture(&probe, &binding.session, &binding.pane, &binding.kind) else {
        let timed_out = probe.sessions.get(&binding.session).is_some_and(|files| {
            files
                .lifecycle_availability
                .reasons
                .iter()
                .chain(&files.transcript_availability.reasons)
                .any(|r| r == "collection_timeout")
        });
        return Some(Evidence::missing(
            work,
            if timed_out {
                "native collection timeout"
            } else {
                "incomplete or unbound native lifecycle"
            },
        ));
    };
    stamp
        .bind(work, &probe.sessions.get(&binding.session)?.workers)
        .or_else(|| {
            Some(Evidence::missing(
                work,
                "incomplete or conflicting native graph",
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::{WorkerState, collect_probe};
    use crate::lead::tests::{NOW, fixture as lead_fixture};
    use ix_trace_rs::trace;
    use std::fs;

    #[test]
    #[trace("FR-057-AC-9")]
    fn swm1474_verified_local_codex_gets_a_bounded_native_read_budget() {
        assert_eq!(
            probe_timeout(HarnessKind::Codex, true, true, true, None),
            Duration::from_secs(6)
        );
        assert_eq!(
            probe_timeout(HarnessKind::Codex, false, true, false, None),
            Duration::from_secs(9)
        );
        assert_eq!(
            probe_timeout(HarnessKind::Codex, true, true, false, None),
            Duration::from_millis(1500)
        );
        assert_eq!(
            probe_timeout(HarnessKind::Codex, true, false, true, None),
            Duration::from_millis(1500)
        );
        assert_eq!(
            probe_timeout(HarnessKind::Claude, true, true, true, None),
            Duration::from_millis(1500)
        );
        assert_eq!(
            probe_timeout(
                HarnessKind::Codex,
                true,
                true,
                true,
                Some(Duration::from_secs(3))
            ),
            Duration::from_millis(2750)
        );
    }

    fn sample(resume: &str) -> Probe {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join(".codex/sessions");
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("rollout-parent.jsonl"),concat!(
            r#"{"timestamp":"2026-10-18T10:00:00Z","type":"session_meta","payload":{"id":"session","source":"cli"}}"#, "\n",
            r#"{"timestamp":"2026-10-18T10:00:01Z","type":"event_msg","payload":{"type":"task_started","turn_id":"p"}}"#, "\n",
            r#"{"timestamp":"2026-10-18T10:00:04Z","type":"event_msg","payload":{"type":"item_completed","item":{"type":"SubAgentActivity","id":"one","kind":"completed","agent_path":"/root/c","agent_thread_id":"child"}}}"#, "\n",
            r#"{"timestamp":"2026-10-18T10:00:05Z","type":"response_item","payload":{"type":"function_call","name":"followup_task","call_id":"two","arguments":"{}"}}"#, "\n",
            r#"{"timestamp":"2026-10-18T10:00:05Z","type":"event_msg","payload":{"type":"item_completed","item":{"type":"SubAgentActivity","id":"two","kind":"interacted","agent_path":"/root/c","agent_thread_id":"child"}}}"#, "\n"
        )).unwrap();
        let child = concat!(
            r#"{"timestamp":"2026-10-18T10:00:02Z","type":"session_meta","payload":{"id":"child","parent_thread_id":"session","source":{"subagent":{"thread_spawn":{"parent_thread_id":"session","depth":1,"agent_path":"/root/c"}}}}}"#,
            "\n",
            r#"{"timestamp":"2026-10-18T10:00:03Z","type":"event_msg","payload":{"type":"task_started","turn_id":"first"}}"#,
            "\n",
            r#"{"timestamp":"2026-10-18T10:00:04Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"first"}}"#,
            "\n",
            r#"{"timestamp":"2026-10-18T10:00:06Z","type":"event_msg","payload":{"type":"task_started","turn_id":"next"}}"#,
            "\n"
        );
        fs::write(root.join("rollout-child.jsonl"), format!("{child}{resume}")).unwrap();
        collect_probe(
            home.path(),
            &ProbeRequest {
                sessions: vec![SessionQuery {
                    session_id: "session".into(),
                    kind: HarnessKind::Codex,
                }],
                ..Default::default()
            },
        )
        .unwrap()
    }

    fn bind(probe: &Probe, work: &Snapshot) -> Option<Evidence> {
        let files = &probe.sessions["session"];
        Stamp::capture(probe, "session", "pane", "codex")?.bind(work, &files.workers)
    }

    #[test]
    #[trace(
        "FR-057-AC-9",
        "FR-057-AC-11",
        "FR-018-AC-10",
        "FR-018-AC-12",
        "FR-057-AC-12"
    )]
    fn native_resume_requires_a_new_child_terminal_event() {
        let (_, work, _) = lead_fixture();
        let active = sample("");
        assert_eq!(
            bind(&active, &work).unwrap().workers[0].state,
            WorkerState::Running
        );
        let done = sample(
            r#"{"timestamp":"2026-10-18T10:00:09Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"next"}}"#,
        );
        let evidence = bind(&done, &work).unwrap();
        assert_eq!(evidence.workers[0].state, WorkerState::Completed);
        assert_eq!(evidence.workers[0].agent_path.as_deref(), Some("/root/c"));
        assert!(evidence.matches(&work, evidence.finished_ms));
        assert!(!evidence.matches(&work, evidence.started_ms + SAMPLE_AGE_MS + 1));
        assert!(!evidence.matches(&work, NOW));
        let mut changed = work.clone();
        changed.binding.process_id += 1;
        assert!(!evidence.matches(&changed, evidence.finished_ms));
        let stamp = Stamp::capture(&done, "session", "pane", "codex")
            .unwrap()
            .with_process_id(Some(work.binding.process_id));
        assert!(
            stamp
                .bind(&work, &done.sessions["session"].workers)
                .is_some()
        );
        assert!(
            stamp
                .bind(&changed, &done.sessions["session"].workers)
                .is_none()
        );
        changed.binding.pane = "elsewhere".into();
        assert!(bind(&done, &changed).is_none());
    }

    #[test]
    #[trace("FR-057-AC-9", "FR-057-AC-11")]
    fn native_fleet_evidence_requires_a_current_bound_sample() {
        use crate::fleet::{
            FleetConfig, RegInfo, RelaySnapshot, Sources,
            activity::{Activity, Input, Observation},
            build_report,
            evidence::TurnFacts,
        };
        let (_, work, _) = lead_fixture();
        let probe = sample(
            r#"{"timestamp":"2026-10-18T10:00:08Z","type":"event_msg","payload":{"type":"turn_aborted","turn_id":"next"}}"#,
        );
        let mut fleet = build_report(
            &FleetConfig::default(),
            &Sources {
                relay: Ok(RelaySnapshot {
                    now_ms: NOW,
                    registrations: vec![RegInfo {
                        addr: work.binding.address.clone(),
                        queue: work.binding.address.clone(),
                        session_id: Some("session".into()),
                        last_seen_ms: NOW,
                        has_pane: true,
                    }],
                    ..Default::default()
                }),
                series: None,
            },
            NOW,
        );
        let row = &mut fleet.rows[0];
        let sources = Input {
            pane_live: true,
            native: Stamp::capture(&probe, "session", "pane", "codex"),
            turn: Observation {
                value: Some(TurnFacts::from_probe(
                    &probe,
                    Some("session"),
                    Some("session"),
                )),
                unknown: None,
            },
            workers: Observation {
                value: Some(probe.sessions["session"].workers.clone()),
                unknown: None,
            },
            ..Default::default()
        };
        let cached: Input =
            serde_json::from_value(serde_json::to_value(&sources).unwrap()).unwrap();
        row.activity = Some(Activity {
            sources,
            signals: Default::default(),
            idle: None,
            phrases: vec![],
            diagnostics: Default::default(),
        });
        assert_eq!(from_row(row, &work).unwrap().workers.len(), 1);
        row.activity.as_mut().unwrap().sources = cached;
        assert!(from_row(row, &work).unwrap().unavailable().is_some());
        row.session_id = Some("replacement".into());
        assert!(from_row(row, &work).is_none());
    }

    #[test]
    #[trace("FR-057-AC-9", "FR-057-AC-11")]
    fn native_refuses_partial_duplicate_and_unbound_graphs() {
        let (_, work, _) = lead_fixture();
        let mut probe = sample(
            r#"{"timestamp":"2026-10-18T10:00:08Z","type":"event_msg","payload":{"type":"turn_aborted","turn_id":"next"}}"#,
        );
        assert_eq!(
            bind(&probe, &work).unwrap().workers[0].state,
            WorkerState::Stopped
        );
        let mut files = probe.sessions["session"].clone();
        files.transcript_availability.missing("record_size_limit");
        probe.sessions.insert("session".into(), files.clone());
        assert!(bind(&probe, &work).is_none());
        files.transcript_availability = Availability::available();
        files.workers.push(files.workers[0].clone());
        probe.sessions.insert("session".into(), files.clone());
        assert!(bind(&probe, &work).is_none());
        files.workers.pop();
        files.parent_lifecycle.identity = Some((AgentId("other".into()), None));
        probe.sessions.insert("session".into(), files);
        assert!(bind(&probe, &work).is_none());
    }

    #[test]
    #[trace("FR-057-AC-11")]
    fn swm1474_role_replay_c6_observer_unknown_replays_the_lead_evaluator_result() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/swm1474-real-failures.json"
        ))
        .unwrap();
        let (program, work, snapshot) = lead_fixture();
        let reason = match fixture["C6"]["observer_gap"].as_str() {
            Some("incomplete or conflicting native graph") => {
                "incomplete or conflicting native graph"
            }
            other => panic!("unexpected C6 observer fixture: {other:?}"),
        };
        let observed_native = Evidence::missing(&work, reason);
        let report = crate::lead::evaluate_with_workers(
            &work.binding.address,
            &program,
            &work,
            &snapshot,
            NOW,
            Some(&observed_native),
        )
        .unwrap();
        let observed = format!("{}/{}", report.status, report.gaps.join(";"));
        assert_eq!(report.status, "UNKNOWN");
        assert!(report.gaps.iter().any(|gap| gap == reason));
        crate::role_state::replay_case(
            "C6-observer-unknown-incomplete-native-graph",
            "UNKNOWN/incomplete or conflicting native graph",
            &observed,
            &[],
        );
    }
}
