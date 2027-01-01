// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Current, read-only parent and child evidence. A fleet read shares the host's
//! existing probe. A standalone check uses a bounded, single-session read.

use crate::agents::{
    AgentId, Availability, EvidenceSource, HarnessKind, Host, Probe, ProbeRequest, SessionQuery,
    SystemHost, WorkerObservation, WorkerRole, count_workers,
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
const ACTIVITY_AFTER_START: &str = "activity_after_collection_start";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum NativeFailure {
    CollectionTimeout,
    IncompleteLifecycle,
    IncompleteGraph,
    ConflictingGraph,
    ConcurrentWorkerActivity,
}

impl NativeFailure {
    fn reason(self) -> &'static str {
        match self {
            Self::CollectionTimeout => "native collection timeout",
            Self::IncompleteLifecycle => "incomplete or unbound native lifecycle",
            Self::IncompleteGraph => "incomplete native worker coverage",
            Self::ConflictingGraph => "conflicting native worker identity or state",
            Self::ConcurrentWorkerActivity => "native worker activity during collection",
        }
    }
}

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
        if !files.lifecycle_availability.complete
            || !files.lifecycle_availability.reasons.is_empty()
        {
            return None;
        }
        Self::capture_parent(probe, session, pane, harness)
    }

    fn capture_parent(probe: &Probe, session: &str, pane: &str, harness: &str) -> Option<Self> {
        let files = probe.sessions.get(session)?;
        let parent = &files.parent_lifecycle;
        if session.is_empty()
            || pane.is_empty()
            || probe.started_at == 0
            || probe.started_at > probe.finished_at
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
    fn bind(
        &self,
        work: &Snapshot,
        workers: &[WorkerObservation],
    ) -> Result<Evidence, NativeFailure> {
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
            return Err(NativeFailure::ConflictingGraph);
        }
        let source = match self.kind {
            HarnessKind::Claude => EvidenceSource::Claude,
            HarnessKind::Codex => EvidenceSource::Codex,
            HarnessKind::Other => return Err(NativeFailure::ConflictingGraph),
        };
        if workers.iter().any(|w| {
            w.source != source
                || !(self.started_at..=self.finished_at).contains(&w.observed_at)
                || w.state_changed_at.is_some_and(|at| at > w.observed_at)
        }) {
            return Err(NativeFailure::ConflictingGraph);
        }
        let during_collection = |worker: &WorkerObservation| {
            self.kind == HarnessKind::Codex
                && worker.role == WorkerRole::Worker
                && worker
                    .issues
                    .iter()
                    .any(|issue| issue == ACTIVITY_AFTER_START)
                && worker.last_activity_at.is_some_and(|activity| {
                    self.started_at < activity && activity <= worker.observed_at
                })
        };
        let concurrent = workers.iter().any(during_collection);
        let diagnostic_workers = concurrent.then(|| {
            let mut sample = workers.to_vec();
            for worker in sample.iter_mut().filter(|worker| during_collection(worker)) {
                worker.issues.retain(|issue| issue != ACTIVITY_AFTER_START);
            }
            sample
        });
        // Ignore only the verified timing marker to classify the failure. A
        // concurrent observation never supplies workers to a lead decision.
        let graph = count_workers(
            &AgentId(self.session.clone()),
            diagnostic_workers.as_deref().unwrap_or(workers),
            Availability::available(),
        );
        if graph.availability.reasons.iter().any(|reason| {
            matches!(
                reason.as_str(),
                "worker_state_limit" | "descendant_references_incomplete"
            )
        }) {
            return Err(NativeFailure::IncompleteGraph);
        }
        if !graph.availability.complete || graph.workers.len() != workers.len() {
            return Err(NativeFailure::ConflictingGraph);
        }
        if concurrent {
            return Err(NativeFailure::ConcurrentWorkerActivity);
        }
        let millis = |timestamp| {
            i64::try_from(timestamp)
                .ok()
                .and_then(|seconds| seconds.checked_mul(1000))
                .ok_or(NativeFailure::ConflictingGraph)
        };
        Ok(Evidence {
            declared_children: None,
            guarded: Vec::new(),
            builds: None,
            epochs: Default::default(),
            binding: binding.clone(),
            started_ms: millis(self.started_at)?,
            finished_ms: millis(self.finished_at)?,
            workers: graph.workers,
            unavailable: None,
        })
    }
}

pub(crate) struct Evidence {
    pub(super) declared_children:
        Option<Result<super::declared_child::Projection, super::declared_child::ObservationError>>,
    pub(super) guarded: Vec<String>,
    pub(super) builds: Option<Vec<super::sources::Build>>,
    pub(super) epochs: super::epochs::Epochs,
    binding: Binding,
    pub(super) started_ms: i64,
    finished_ms: i64,
    pub(crate) workers: Vec<WorkerObservation>,
    unavailable: Option<&'static str>,
}

/// Return one exact, current direct child from complete native lifecycle evidence.
/// A missing child is distinct from an unavailable or conflicting inventory.
pub(crate) fn direct_live_child<'a>(
    sample: &'a Evidence,
    work: &Snapshot,
    child_id: &str,
    now_ms: i64,
) -> Result<&'a WorkerObservation, &'static str> {
    if !sample.matches(work, now_ms) || sample.unavailable().is_some() || child_id.is_empty() {
        return Err("native child inventory unavailable");
    }
    let mut found = sample
        .workers
        .iter()
        .filter(|worker| worker.id.0 == child_id);
    let worker = found.next().ok_or("native child is not present")?;
    if found.next().is_some()
        || worker.role != WorkerRole::Worker
        || worker.parent_id.as_ref().map(|parent| parent.0.as_str())
            != Some(work.binding.session.as_str())
        || worker.declared_depth.is_some_and(|depth| depth != 1)
        || !worker.descendants_complete
        || !worker.issues.is_empty()
        || !worker.state.is_active()
        || worker.observed_at.checked_mul(1000).is_none_or(|observed| {
            i64::try_from(observed)
                .ok()
                .is_none_or(|observed| !super::fresh_ms(now_ms, observed, super::REPORT_AGE_MS))
        })
    {
        return Err("native child identity or state is incomplete or conflicting");
    }
    Ok(worker)
}

impl Evidence {
    pub(crate) fn case_journal_fence(
        &self,
    ) -> Result<Option<&super::declared_child::JournalFence>, &'static str> {
        self.declared_children
            .as_ref()
            .map(|view| {
                let view = view
                    .as_ref()
                    .map_err(|_| "protected child inventory is unavailable")?;
                if view.provisional {
                    return Err("protected child ticket binding remains provisional");
                }
                view.fence
                    .as_ref()
                    .ok_or("protected child journal fence is missing")
            })
            .transpose()
    }
    /// Attach declared child evidence from the native sample used for decisions.
    #[implements("FR-057-AC-22")]
    pub(crate) fn with_declared_children(
        mut self,
        program: &str,
        work: &Snapshot,
        declared: bool,
        stop_child: Option<&str>,
    ) -> Self {
        if declared {
            let now = crate::work_scope::now_ms();
            self.declared_children = Some(super::declared_child::project(
                program, work, &self, now, stop_child,
            ));
        }
        self
    }

    /// Return only the complete relay assignment revision bound to this native sample.
    pub(crate) fn epochs_for_declared_child(
        &self,
        work: &Snapshot,
    ) -> Result<super::epochs::Epochs, &'static str> {
        if self.unavailable().is_some() || self.epochs.assignment_revision(work).is_none() {
            return Err("verified native assignment revision unavailable");
        }
        Ok(self.epochs.clone())
    }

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
            declared_children: None,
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

pub(super) fn case_sample(
    program: &str,
    work: &Snapshot,
    deadline: Option<Instant>,
) -> Result<Evidence, &'static str> {
    let declared = crate::agents::lead_eval::child_dispatch_enabled(program, &work.binding)
        .map_err(|_| "native child role is unavailable")?;
    let sample = if declared {
        observe_governed(work, deadline)
    } else {
        observe(work, false, false, deadline).ok_or("target native session unavailable")?
    };
    Ok(sample
        .with_epochs(work)
        .with_declared_children(program, work, declared, None))
}

#[cfg(test)]
pub(crate) fn fixture(work: &Snapshot, workers: Vec<WorkerObservation>) -> Evidence {
    Evidence {
        declared_children: None,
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
    let Some((stamp, workers)) = input
        .native
        .as_ref()
        .zip(input.workers.value.as_ref())
        .filter(|_| input.workers.unknown.is_none() && input.worker_partial.is_empty())
    else {
        return Some(Evidence::missing(
            work,
            "incomplete or unbound fleet lifecycle",
        ));
    };
    Some(match stamp.bind(work, workers) {
        Ok(mut sample) => {
            if input.builds.unknown.is_none() {
                sample.builds = input.builds.value.as_ref().map(|b| b.tickets.clone());
            }
            sample
        }
        Err(failure) => Evidence::missing(work, failure.reason()),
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

/// Collect independent parent evidence without deriving child lifecycle from the rollout.
#[implements("FR-057-AC-30")]
pub(crate) fn observe_governed(work: &Snapshot, deadline: Option<Instant>) -> Evidence {
    #[cfg(target_os = "linux")]
    {
        let binding = &work.binding;
        let current = || deadline.is_none_or(|limit| Instant::now() < limit);
        if current()
            && let Ok(probe) = crate::agents::lead_eval::governed_native_interval(binding)
            && current()
            && let Some(stamp) =
                Stamp::capture_parent(&probe, &binding.session, &binding.pane, "codex")
            && let Ok(sample) = stamp
                .with_process_id(Some(binding.process_id))
                .bind(work, &[])
        {
            return sample;
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = deadline;
    Evidence::missing(work, "governed native parent is unavailable")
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
    let sample = bind_probe(&probe, work);
    #[cfg(target_os = "linux")]
    let sample = if local_codex
        && matches!(sample, Err(NativeFailure::ConcurrentWorkerActivity))
        && let Some(remaining) = timeout
            .checked_sub(start.elapsed())
            .filter(|time| !time.is_zero())
        && let Ok(probe) = SystemHost::local()
            .with_timeout(remaining)
            .probe_codex_recipient(binding, &request)
    {
        bind_probe(&probe, work)
    } else {
        sample
    };
    Some(sample.unwrap_or_else(|failure| Evidence::missing(work, failure.reason())))
}

fn bind_probe(probe: &Probe, work: &Snapshot) -> Result<Evidence, NativeFailure> {
    let binding = &work.binding;
    let files = probe
        .sessions
        .get(&binding.session)
        .ok_or(NativeFailure::IncompleteLifecycle)?;
    let stamp =
        Stamp::capture(probe, &binding.session, &binding.pane, &binding.kind).ok_or_else(|| {
            if files
                .lifecycle_availability
                .reasons
                .iter()
                .chain(&files.transcript_availability.reasons)
                .any(|reason| reason == "collection_timeout")
            {
                NativeFailure::CollectionTimeout
            } else {
                NativeFailure::IncompleteLifecycle
            }
        })?;
    stamp.bind(work, &files.workers)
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
            bind_probe(&active, &work).unwrap().workers[0].state,
            WorkerState::Running
        );
        let done = sample(
            r#"{"timestamp":"2026-10-18T10:00:09Z","type":"event_msg","payload":{"type":"task_complete","turn_id":"next"}}"#,
        );
        let evidence = bind_probe(&done, &work).unwrap();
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
        assert!(stamp.bind(&work, &done.sessions["session"].workers).is_ok());
        assert!(
            stamp
                .bind(&changed, &done.sessions["session"].workers)
                .is_err()
        );
        changed.binding.process_id = work.binding.process_id;
        changed.binding.pane = "elsewhere".into();
        assert!(matches!(
            stamp.bind(&changed, &done.sessions["session"].workers),
            Err(NativeFailure::ConflictingGraph)
        ));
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
        {
            let input = &mut row.activity.as_mut().unwrap().sources;
            let stamp = input.native.as_ref().unwrap();
            let worker = &mut input.workers.value.as_mut().unwrap()[0];
            worker.observed_at = stamp.started_at + 1;
            worker.last_activity_at = Some(worker.observed_at);
            worker.issues.push(ACTIVITY_AFTER_START.into());
            input.native.as_mut().unwrap().finished_at = worker.observed_at;
        }
        let unavailable = from_row(row, &work).unwrap();
        assert_eq!(
            unavailable.unavailable(),
            Some("native worker activity during collection")
        );
        assert!(unavailable.workers.is_empty());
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
            bind_probe(&probe, &work).unwrap().workers[0].state,
            WorkerState::Stopped
        );
        let mut files = probe.sessions["session"].clone();
        files.transcript_availability.missing("record_size_limit");
        probe.sessions.insert("session".into(), files.clone());
        assert!(matches!(
            bind_probe(&probe, &work),
            Err(NativeFailure::IncompleteLifecycle)
        ));
        files.transcript_availability = Availability::available();
        files.workers.push(files.workers[0].clone());
        probe.sessions.insert("session".into(), files.clone());
        assert!(matches!(
            bind_probe(&probe, &work),
            Err(NativeFailure::ConflictingGraph)
        ));
        files.workers.pop();
        files.parent_lifecycle.identity = Some((AgentId("other".into()), None));
        probe.sessions.insert("session".into(), files);
        assert!(matches!(
            bind_probe(&probe, &work),
            Err(NativeFailure::IncompleteLifecycle)
        ));
    }

    #[test]
    #[trace("FR-057-AC-9", "FR-057-AC-11")]
    fn core_graph_distinguishes_concurrent_worker_activity_from_conflict_and_partial_coverage() {
        let (_, work, _) = lead_fixture();
        let mut probe = sample("");
        probe.started_at = 1_798_597_409;
        probe.finished_at = probe.started_at + 4;
        let sampled = &mut probe.sessions.get_mut("session").unwrap().workers;
        let original = sampled[0].clone();
        // Match the live core read's graph size and relative native event times.
        *sampled = (0..94)
            .map(|i| WorkerObservation {
                id: AgentId(format!("worker-{i}")),
                state: if i < 91 {
                    WorkerState::Completed
                } else {
                    WorkerState::Running
                },
                observed_at: probe.finished_at,
                last_activity_at: Some(probe.started_at - 1),
                state_changed_at: Some(probe.started_at - 1),
                ..original.clone()
            })
            .collect();
        let latest = sampled.last_mut().unwrap();
        latest.last_activity_at = Some(probe.started_at + 1);
        latest.state_changed_at = latest.last_activity_at;
        latest.issues.push(ACTIVITY_AFTER_START.into());
        let classify = |probe: &Probe| bind_probe(probe, &work).err();
        assert_eq!(
            classify(&probe),
            Some(NativeFailure::ConcurrentWorkerActivity)
        );

        let mut conflicting = probe.clone();
        conflicting
            .sessions
            .get_mut("session")
            .unwrap()
            .workers
            .last_mut()
            .unwrap()
            .issues
            .push("child_snapshot_conflict".into());
        assert_eq!(
            classify(&conflicting),
            Some(NativeFailure::ConflictingGraph)
        );

        let mut partial = probe.clone();
        partial
            .sessions
            .get_mut("session")
            .unwrap()
            .workers
            .last_mut()
            .unwrap()
            .descendants_complete = false;
        assert_eq!(classify(&partial), Some(NativeFailure::IncompleteGraph));

        let mut next = probe;
        next.started_at = next.finished_at + 1;
        next.finished_at = next.started_at + 1;
        let workers = &mut next.sessions.get_mut("session").unwrap().workers;
        for worker in workers.iter_mut() {
            worker.observed_at = next.finished_at;
        }
        workers.last_mut().unwrap().issues.clear();
        let sample = bind_probe(&next, &work).unwrap();
        assert_eq!(
            sample
                .workers
                .iter()
                .filter(|worker| worker.state == WorkerState::Running)
                .count(),
            3
        );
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
