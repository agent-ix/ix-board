// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Independent observations for display. Neither a quiet branch nor an inbox proves idleness.

use super::{FleetReport, LaneRow, RelaySnapshot, activity::Policy};
use crate::{WorkspaceSnapshot, lead, program_review::ProgramScope};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::time::{Duration, Instant};

/// Transport backlog at the relay, distinct from native editor input and consumption.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct RelayInput {
    /// Messages still awaiting delivery.
    pub queued: usize,
    /// Messages claimed but not yet acknowledged.
    pub in_flight: usize,
    /// Oldest queued message's sender timestamp, when readable.
    pub oldest_sent_at_ms: Option<i64>,
}

/// Measurable branch evidence only. A local commit does not establish a push.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Progress {
    /// Age at observation time of the pane branch's last commit.
    pub commit_age_secs: u64,
    /// Whether the configured working-without-progress window has elapsed.
    pub quiet: bool,
}

/// A read-only projection of the same result as the Stop guard.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Continuation {
    /// Only authoritative for a complete parent-bound native observation.
    #[serde(default)]
    pub native_complete: bool,
    /// Current active workers, independent of tracker progress.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occupied: Option<usize>,
    /// Configured lane slots for this observation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slots: Option<u32>,
    /// Verified lead identity for matching the panel's current binding.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// Read-only native worker matches and unresolved lifecycle evidence.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub worker_reconciliation: Vec<lead::workers::Reconciliation>,
    /// Shared decision status or UNKNOWN.
    pub status: String,
    /// Next duty if the evidence supports one.
    pub action: Option<String>,
    /// Ticket for that duty.
    pub ticket: Option<String>,
    /// Specific PR or other scoped subject.
    pub subject: Option<String>,
    /// Missing evidence. An unknown result does not imply completion.
    pub gaps: Vec<String>,
    /// The time of the oldest PR head record the decision used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence_observed_ms: Option<i64>,
    /// PRs the decision depends on with no head record the read accepted: the row's evidence
    /// is incomplete.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub missing_pr_records: usize,
}

/// Session, transport, artifact and work signals for a single observation.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Signals {
    /// Snapshot of the fleet classifier input to the role decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_basis: Option<super::state::LaneState>,
    /// Native parent turn lifecycle. An open turn does not establish progress.
    pub turn_open: Option<bool>,
    /// Unreadable or ambiguous queues have no count.
    pub relay_input: Option<RelayInput>,
    /// Last branch artifact, when a working branch can be measured.
    pub progress: Option<Progress>,
    /// Assignment stamp for checking cached results against a newer scope.
    pub scope_set_at_ms: Option<i64>,
    /// A bound lane may only take work explicitly requested for its role.
    #[serde(default)]
    pub request_only: bool,
    /// Unset when no program evaluation ran.
    pub continuation: Option<Continuation>,
}

impl Signals {
    /// A general-purpose lane can return to the ready pool after exhausting its assignment.
    #[implements("FR-1571-AC-3", "FR-1571-AC-4", "FR-059-AC-5")]
    pub(crate) fn can_staff(&self) -> bool {
        self.ready_for_prompt()
            && !self.request_only
            && self.continuation.as_ref().is_some_and(|c| {
                c.native_complete
                    && c.gaps.is_empty()
                    && matches!(c.status.as_str(), "UNASSIGNED" | "COMPLETE")
            })
    }

    /// A queued request must settle before another prompt is suggested.
    #[implements("FR-059-AC-5")]
    pub(crate) fn ready_for_prompt(&self) -> bool {
        self.turn_open == Some(false)
            && self
                .relay_input
                .is_some_and(|q| q.queued == 0 && q.in_flight == 0)
    }

    /// Return only a duty selected by the shared engine, preserving its assignment.
    #[implements("FR-1571-AC-3", "FR-1571-AC-4", "FR-059-AC-5")]
    pub(crate) fn next_duty(&self) -> Option<(&str, &str)> {
        self.report_duty(true)
    }
    #[implements("FR-1571-AC-4", "FR-059-AC-5")]
    pub(crate) fn report_duty(&self, protected: bool) -> Option<(&str, &str)> {
        let result = self.continuation.as_ref()?;
        if !self.ready_for_prompt()
            || protected && !result.native_complete
            || result.status != "CONTINUE"
        {
            return None;
        }
        Some((result.ticket.as_deref()?, result.action.as_deref()?))
    }
}

impl fmt::Display for Signals {
    #[implements("FR-059-AC-1", "FR-059-AC-2", "FR-059-AC-3")]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let turn = match self.turn_open {
            Some(true) => "open",
            Some(false) => "closed",
            None => "unknown",
        };
        write!(f, "turn={turn}")?;
        if let Some(input) = self.relay_input {
            write!(
                f,
                " relay_queued={} in_flight={}",
                input.queued, input.in_flight
            )?;
        } else {
            write!(f, " relay_input=unknown")?;
        }
        if let Some(progress) = self.progress {
            write!(
                f,
                " branch_commit={}s{}",
                progress.commit_age_secs,
                if progress.quiet { "(quiet)" } else { "" }
            )?;
        } else {
            write!(f, " branch_commit=unknown")?;
        }
        if let Some(c) = &self.continuation {
            write!(f, " duty={}", c.status)?;
            for field in [c.action.as_ref(), c.ticket.as_ref(), c.subject.as_ref()]
                .into_iter()
                .flatten()
            {
                write!(
                    f,
                    " {}",
                    field.split_whitespace().collect::<Vec<_>>().join(" ")
                )?;
            }
            if !c.gaps.is_empty() {
                write!(
                    f,
                    " gaps={}",
                    c.gaps
                        .join(", ")
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ")
                )?;
            }
        }
        Ok(())
    }
}

/// Read all queue counters in one pipeline, without reading any message into a report.
#[implements("FR-059-AC-1", "FR-058-AC-4")]
pub(super) fn read_inputs(
    relay: &mut relay_core::Relay,
    registrations: &[relay_core::Registration],
    now_ms: i64,
    selected: Option<&[String]>,
) -> Result<BTreeMap<String, RelayInput>, relay_core::Error> {
    let lanes: Vec<_> = registrations
        .iter()
        .filter_map(|reg| {
            let lane = reg.full_address()?.to_string().to_lowercase();
            if selected.is_some_and(|lanes| !lanes.iter().any(|s| s.eq_ignore_ascii_case(&lane))) {
                return None;
            }
            let verified =
                crate::relay_identity::verified_registration(registrations, &lane, now_ms)?;
            Some((lane, &verified.name))
        })
        .collect();
    let names: Vec<_> = lanes.iter().map(|(_, name)| *name).collect();
    let queues = relay.lead_overviews(&names)?;
    Ok(lanes
        .into_iter()
        .zip(queues)
        .filter_map(|((lane, _), result)| {
            let q = result.ok()?;
            Some((
                lane,
                RelayInput {
                    queued: q.len,
                    in_flight: q.in_flight,
                    oldest_sent_at_ms: q.oldest_sent_at_ms,
                },
            ))
        })
        .collect())
}

#[implements("FR-059-AC-1", "FR-059-AC-2")]
pub(super) fn attach(report: &mut FleetReport, relay: Option<&RelaySnapshot>, policy: &Policy) {
    for row in &mut report.rows {
        let Some(activity) = row.activity.as_mut() else {
            continue;
        };
        let turn = activity.sources.turn.value.as_ref();
        let session = turn.and_then(|t| t.session_id.value());
        let bound = session.is_some() && session == row.session_id.as_ref();
        let relay_input = relay
            .filter(|_| bound)
            .and_then(|snapshot| snapshot.relay_inputs.get(&row.lane.to_lowercase()))
            .copied();
        let progress = activity.sources.branch.value.as_ref().and_then(|branch| {
            if branch.ahead == 0 || branch.last_commit == 0 {
                return None;
            }
            let age = u64::try_from(report.run_ms / 1000)
                .ok()?
                .checked_sub(branch.last_commit)?;
            Some(Progress {
                commit_age_secs: age,
                quiet: age >= policy.working_without_progress_secs,
            })
        });
        activity.signals = Signals {
            activity_basis: None,
            turn_open: turn.and_then(|t| t.turn_open.value().copied()),
            relay_input,
            progress,
            scope_set_at_ms: row.scope.as_ref().map(|scope| scope.set_at_ms),
            request_only: false,
            continuation: None,
        };
    }
}

#[implements(
    "FR-059-AC-3",
    "FR-058-AC-1",
    "FR-057-AC-9",
    "FR-057-AC-10",
    "FR-057-AC-11",
    "FR-057-AC-12",
    "FR-057-AC-13",
    "FR-057-AC-14",
    "FR-057-AC-22"
)]
fn decision(
    row: &LaneRow,
    program: &ProgramScope,
    snapshot: Option<&WorkspaceSnapshot>,
    budget: Duration,
    freshness: lead::Freshness,
    ssh: Option<&str>,
    diagnostics: &mut Vec<lead::workers::Reconciliation>,
) -> Result<lead::Report, String> {
    let snapshot = snapshot.ok_or("tracker unavailable")?;
    let scope = row.scope.as_ref().ok_or(if row.pause.is_some() {
        "lane paused"
    } else {
        "no assignment"
    })?;
    let session = row.session_id.as_ref().ok_or("missing session")?;
    let turn = row
        .activity
        .as_ref()
        .and_then(|a| a.sources.turn.value.as_ref());
    if turn.and_then(|t| t.session_id.value()) != Some(session) {
        return Err("unverified session".into());
    }
    if budget.is_zero() {
        return Err("observation deadline".into());
    }
    let target = lead::Target {
        lane: row.lane.clone(),
        program: program.program.clone(),
    };
    let work = lead::read_work_on(&target, None, ssh, budget)?;
    if work.binding.session != *session || work.scope.as_ref() != Some(&scope.into()) {
        return Err("session or scope changed".into());
    }
    if row.pause.is_some() && work.paused.is_none() {
        return Err("pause changed".into());
    }
    let declared =
        crate::agents::lead_eval::child_dispatch_enabled(&program.program, &work.binding)?;
    let native = lead::native::from_row(row, &work).map(|sample| {
        sample
            .with_epochs(&work)
            .with_declared_children(&program.program, &work, declared, None)
    });
    if work.paused.is_none() && native.is_none() {
        return Err("verified native lifecycle unavailable".into());
    }
    let now = crate::coordinator::now_ms();
    let mut decision = lead::evaluate_with_freshness(
        &row.lane,
        program,
        &work,
        snapshot,
        now,
        native.as_ref(),
        freshness,
    )
    .inspect_err(|_| {
        if native.as_ref().is_some_and(|e| e.matches(&work, now)) {
            *diagnostics = lead::workers::diagnostics(&work, native.as_ref(), now, snapshot);
        }
    })?;
    lead::recovery::annotate(&mut decision);
    Ok(decision)
}

fn activity_basis(row: &LaneRow) -> super::state::LaneState {
    super::state::LaneState {
        class: row.class,
        reason: row.reason.clone(),
        evidence: row.evidence.clone(),
        contradictions: row.contradictions.clone(),
    }
}

#[implements("FR-1570-AC-4", "FR-1571-AC-3", "FR-1571-AC-4")]
pub(crate) fn governed_unscoped(
    row: &mut LaneRow,
    program: &ProgramScope,
    qualify: impl FnOnce(
        &str,
        &super::activity::IdleProof,
        &str,
    ) -> Option<crate::plan::authority::coordination::obligation::Label>,
) -> bool {
    use crate::plan::authority::coordination::obligation::Label;
    if !program.protected() || row.scope.is_some() || row.pause.is_some() {
        return false;
    }
    let basis = activity_basis(row);
    let Some(activity) = row.activity.as_mut() else {
        return false;
    };
    let signals = &mut activity.signals;
    let verified = basis.class == super::ClassKind::Idle
        && row.evidence_complete
        && basis.contradictions.is_empty()
        && row
            .session_id
            .as_deref()
            .zip(activity.idle.as_ref())
            .is_some_and(|(session, idle)| {
                !idle.epoch.trim().is_empty()
                    && idle
                        .proven_since_ms
                        .is_some_and(|since| since > 0 && since <= crate::work_scope::now_ms())
                    && qualify(session, idle, &row.lane) == Some(Label::Unassigned)
            });
    signals.activity_basis = Some(basis);
    signals.request_only = program
        .lanes
        .iter()
        .any(|lane| lane.address.eq_ignore_ascii_case(&row.lane) && lane.binding.is_some());
    signals.continuation = Some(if verified {
        Continuation {
            native_complete: true,
            status: Label::Unassigned.as_str().into(),
            session: row.session_id.clone(),
            occupied: Some(0),
            ..Default::default()
        }
    } else {
        Continuation {
            status: Label::Unknown.as_str().into(),
            gaps: vec!["unverified assignment or idle custody".into()],
            ..Default::default()
        }
    });
    true
}

/// Enrich a program's report with the shared read-only decision. A bounded number of
/// simultaneous reads share a deadline. No claims, delivery, tracker refreshes or GitHub
/// requests occur here: PR head records are read as stored, accepted by `freshness`.
#[implements(
    "FR-059-AC-3",
    "FR-059-AC-6",
    "FR-057-AC-9",
    "FR-057-AC-10",
    "FR-057-AC-11",
    "FR-057-AC-14",
    "FR-062-AC-1"
)]
pub fn annotate(
    report: &mut FleetReport,
    program: &ProgramScope,
    snapshot: Option<&WorkspaceSnapshot>,
    timeout: Duration,
    freshness: lead::Freshness,
) {
    let start = Instant::now();
    // Remote agent-msg snapshots verify the foreground process and can take several
    // seconds each. A shared queue keeps a slow host from stranding the rest of its chunk.
    let budget = timeout.min(Duration::from_secs(20));
    // A lane on another machine is read there, over the SSH target the configuration names for it.
    let hosts = configured_ssh_hosts();
    let workers = report.rows.len().min(8);
    let rows = std::sync::Mutex::new(report.rows.iter_mut());
    let next_row = || rows.lock().ok().and_then(|mut rows| rows.next());
    std::thread::scope(|threads| {
        for _ in 0..workers {
            threads.spawn(|| {
                while let Some(row) = next_row() {
                    let mut diagnostics = vec![];
                    let result = decision(
                        row,
                        program,
                        snapshot,
                        budget
                            .saturating_sub(start.elapsed())
                            .min(Duration::from_secs(10)),
                        freshness,
                        ssh_target(&hosts, &row.host),
                        &mut diagnostics,
                    );
                    if result.is_err()
                        && governed_unscoped(row, program, |session, idle, lane| {
                            crate::plan::authority::coordination::obligation::unassigned(
                                program, lane, session, idle,
                            )
                            .ok()
                        })
                    {
                        continue;
                    }
                    let basis = activity_basis(row);
                    if let Some(activity) = row.activity.as_mut() {
                        activity.signals.activity_basis = Some(basis);
                        activity.signals.request_only = program.lanes.iter().any(|lane| {
                            lane.address.eq_ignore_ascii_case(&row.lane) && lane.binding.is_some()
                        });
                        if result.as_ref().is_ok_and(|r| r.missing_pr_records > 0) {
                            row.evidence_complete = false;
                        }
                        activity.signals.continuation = Some(match result {
                            Ok(r) => Continuation {
                                native_complete: r.native_complete,
                                occupied: r.native_complete.then_some(r.occupied),
                                slots: r.native_complete.then_some(r.slots),
                                session: r.native_complete.then_some(r.binding.session),
                                worker_reconciliation: r.worker_reconciliation,
                                status: r.status.to_owned(),
                                action: r.action.map(str::to_owned),
                                ticket: r.next,
                                subject: r.subject,
                                gaps: r.gaps,
                                evidence_observed_ms: r.evidence_observed_ms,
                                missing_pr_records: r.missing_pr_records,
                            },
                            Err(reason) => Continuation {
                                worker_reconciliation: diagnostics,
                                status: lead::unavailable_status(&reason).into(),
                                action: None,
                                ticket: None,
                                subject: None,
                                gaps: vec![reason],
                                ..Default::default()
                            },
                        });
                    }
                }
            });
        }
    });
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(value: &usize) -> bool {
    *value == 0
}

/// Retain the existing evidence array type for historical ledger consumers.
#[implements("FR-059-AC-4")]
pub(super) fn ledger_evidence(row: &LaneRow, run_ms: i64) -> serde_json::Result<String> {
    let mut evidence = row.evidence.clone();
    if let Some(activity) = &row.activity {
        evidence.push(super::Evidence {
            source: "fleet.signals".into(),
            item: serde_json::to_string(&activity.signals)?,
            ts_ms: Some(run_ms),
        });
    }
    serde_json::to_string(&evidence)
}

/// `[fleet.activity.hosts]` of the settings: the SSH target the
/// configuration gives each machine. Unreadable settings give no target.
fn configured_ssh_hosts() -> BTreeMap<String, String> {
    let file = crate::settings_value().ok().flatten();
    super::FleetConfig::from_toml(file.as_ref(), None)
        .map(|config| {
            config
                .activity
                .hosts
                .into_iter()
                .map(|(host, target)| (host.to_lowercase(), target))
                .collect()
        })
        .unwrap_or_default()
}

/// The SSH target of `host`, when the configuration names one other than `local`: host names
/// compare without regard to case. A host with no target, or `local`, is read from this machine.
fn ssh_target<'a>(hosts: &'a BTreeMap<String, String>, host: &str) -> Option<&'a str> {
    hosts
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(host))
        .map(|(_, target)| target.as_str())
        .filter(|target| *target != "local")
}

/// The SSH target of the machine a lane runs on: the host is the first part of the lane's
/// address. `None` for a lane on this machine (`local` or no configured target).
pub(crate) fn lane_ssh_target(lane: &str) -> Option<String> {
    lane_target(&configured_ssh_hosts(), lane).map(str::to_owned)
}

/// The SSH target the configuration gives a machine; `None` for `local` or an unlisted machine.
pub(crate) fn host_ssh_target(host: &str) -> Option<String> {
    ssh_target(&configured_ssh_hosts(), host).map(str::to_owned)
}

fn lane_target<'a>(hosts: &'a BTreeMap<String, String>, lane: &str) -> Option<&'a str> {
    let host = lane.split(':').next().filter(|host| !host.is_empty())?;
    ssh_target(hosts, host)
}

#[cfg(test)]
mod ssh_target_tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-057-AC-2")]
    fn a_lane_host_finds_its_configured_target_whatever_its_case() {
        let hosts = BTreeMap::from([
            ("Terra".to_owned(), "cave".to_owned()),
            ("titan".to_owned(), "local".to_owned()),
        ]);
        assert_eq!(ssh_target(&hosts, "terra"), Some("cave"));
        assert_eq!(ssh_target(&hosts, "TERRA"), Some("cave"));
        assert_eq!(ssh_target(&hosts, "titan"), None, "local is read here");
        assert_eq!(ssh_target(&hosts, "luna"), None, "an unlisted host too");
    }

    #[test]
    #[trace("FR-057-AC-2")]
    fn a_lane_is_read_at_the_target_of_the_host_in_its_address() {
        let hosts = BTreeMap::from([
            ("terra".to_owned(), "cave".to_owned()),
            ("titan".to_owned(), "local".to_owned()),
        ]);
        assert_eq!(lane_target(&hosts, "terra:QSL:code"), Some("cave"));
        assert_eq!(lane_target(&hosts, "Terra:QSL:code"), Some("cave"));
        assert_eq!(lane_target(&hosts, "titan:QSL:code"), None);
        assert_eq!(lane_target(&hosts, "luna:QSL:code"), None);
        assert_eq!(lane_target(&hosts, ""), None);
    }
}
