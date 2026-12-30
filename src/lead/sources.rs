// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Build and source transitions from already-selected evidence. History has no
//! dispatch authority and is deliberately separate from watcher invalidations.
use super::{REPORT_AGE_MS, Report, duty::Task, fresh_ms};
use crate::fleet::contract::ixbuild::{AttributedRequest, RequestObservation};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

pub(super) mod journal;
pub(super) use journal::{Args, events, guarded, record, record_declared_build};

/// Read the attributed ix-build source for the verified local native session.
#[implements("FR-057-AC-18", "FR-058-AC-2", "FR-062-AC-2")]
pub(super) fn local_builds(lane: &str, deadline: Instant) -> Option<Vec<Build>> {
    let (source, policy) = local_build_status(deadline)?;
    let now = u64::try_from(crate::work_scope::now_ms() / 1000).ok()?;
    Some(
        crate::fleet::activity::parse_builds(&source, lane, &policy, now)
            .ok()?
            .tickets,
    )
}

#[implements("FR-058-AC-5")]
pub(super) fn local_wake_builds(binding: &relay_work_wire::Binding) -> Option<Vec<Build>> {
    let local = relay_core::machine_name().ok()?;
    if !local.as_str().eq_ignore_ascii_case(&binding.machine) {
        return None;
    }
    let (source, policy) = local_build_status(Instant::now() + Duration::from_millis(500))?;
    Some(
        crate::fleet::activity::parse_wake_builds(
            &source,
            &binding.address,
            &policy,
            crate::work_scope::now_ms(),
        )
        .ok()?
        .tickets,
    )
}

fn local_build_status(deadline: Instant) -> Option<(String, crate::fleet::activity::Policy)> {
    use crate::fleet::activity::{Reader, SystemReader};
    let settings = crate::settings_value().ok()?;
    let config = crate::fleet::FleetConfig::from_toml(settings.as_ref(), None).ok()?;
    let timeout = deadline
        .checked_duration_since(Instant::now())?
        .min(Duration::from_millis(500));
    if timeout.is_zero() {
        return None;
    }
    let reader = SystemReader {
        command_output_limit_bytes: config.command_output_limit_bytes,
    };
    let source = reader.read(None, &["ix-build", "status"], timeout).ok()?;
    Some((source, config.activity))
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Ord, PartialOrd)]
pub(crate) struct Build {
    pub(super) ticket: String,
    pub(super) queued: i64,
    state: String,
    pub(super) finished: Option<i64>,
    attempt: String,
    #[serde(skip)]
    attempt_sha256: String,
    #[serde(skip)]
    running_at_ms: Option<i64>,
    #[serde(skip)]
    pub(super) request_evidence: Option<RequestObservation>,
}

/// Immutable producer identity of a build observed running in this assignment.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RunningAttempt {
    pub(crate) attempt_sha256: String,
    pub(crate) queued_at_ms: i64,
    pub(crate) running_at_ms: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct TerminalAttempt<'a> {
    pub(super) finished_at_ms: i64,
    pub(super) terminal_state: &'a str,
}

impl Build {
    pub(crate) fn retain_exact_request_attribution(&mut self, lane: &str, exact_owner: bool) {
        if !exact_owner
            || self.request_evidence.as_ref().is_some_and(|request| {
                request.ticket != self.ticket
                    || !lane
                        .split_once(':')
                        .is_some_and(|(host, _)| request.host.eq_ignore_ascii_case(host))
            })
        {
            self.request_evidence = None;
        }
    }

    pub(super) fn attempt(&self) -> &str {
        &self.attempt
    }

    #[implements("FR-057-AC-18", "FR-058-AC-2", "FR-062-AC-2")]
    pub(crate) fn running_attempt(&self, epoch_ms: i64, now_ms: i64) -> Option<RunningAttempt> {
        let running_at_ms = self.running_at_ms?;
        (self.state == "running"
            && self.finished.is_none()
            && self.attempt_sha256.len() == 64
            && epoch_ms <= self.queued
            && self.queued <= running_at_ms
            && running_at_ms <= now_ms)
            .then(|| RunningAttempt {
                attempt_sha256: self.attempt_sha256.clone(),
                queued_at_ms: self.queued,
                running_at_ms,
            })
    }

    #[implements("FR-058-AC-2", "FR-062-AC-2")]
    pub(super) fn terminal_attempt(
        &self,
        running: &RunningAttempt,
        now_ms: i64,
    ) -> Option<TerminalAttempt<'_>> {
        let finished_at_ms = self.finished?;
        (self.attempt_sha256 == running.attempt_sha256
            && self.queued == running.queued_at_ms
            && self.running_at_ms == Some(running.running_at_ms)
            && (running.running_at_ms..=now_ms).contains(&finished_at_ms)
            && fresh_ms(now_ms, finished_at_ms, REPORT_AGE_MS)
            && matches!(
                self.state.as_str(),
                "succeeded" | "failed" | "timed_out" | "cancelled" | "refused" | "supervisor_lost"
            ))
        .then_some(TerminalAttempt {
            finished_at_ms,
            terminal_state: &self.state,
        })
    }

    #[implements("FR-062-AC-2")]
    pub(crate) fn from_request(row: &AttributedRequest, now: u64) -> Option<Self> {
        let trace = &row.request.trace;
        let ticket = row.ticket.as_ref()?.to_ascii_uppercase();
        if !crate::work_scope::is_ticket_identifier(&ticket) {
            return None;
        }
        let queued = trace.queued_at_ms.or(row.request.enqueued_at_ms)?;
        let finished = trace.finished_at_ms.or(row.request.ended_at_ms);
        let observed = now.saturating_mul(1000).saturating_add(999);
        if queued == 0
            || queued > observed
            || finished.is_some_and(|at| {
                at < queued || at > observed || observed - at > REPORT_AGE_MS as u64
            })
            || finished.is_some()
                == matches!(
                    trace.lifecycle_state.as_str(),
                    "running" | "queued" | "admitted"
                )
        {
            return None;
        }
        let attempt_sha256 = format!("{:x}", Sha256::digest(row.request.request_id.as_bytes()));
        Some(Self {
            ticket,
            queued: i64::try_from(queued).ok()?,
            state: trace.lifecycle_state.clone(),
            finished: finished.and_then(|at| i64::try_from(at).ok()),
            attempt: attempt_sha256[..16].to_owned(),
            attempt_sha256,
            running_at_ms: trace.running_at_ms.and_then(|at| i64::try_from(at).ok()),
            request_evidence: row.evidence.clone(),
        })
    }
}

#[implements("FR-062-AC-2")]
pub(super) fn scoped(builds: &[Build], report: &Report, now: i64) -> Vec<Build> {
    let mut current: Vec<_> = builds
        .iter()
        .filter(|b| {
            report.assigned.contains(&b.ticket)
                && b.queued >= report.epochs.since(&b.ticket, report.scope_set_at_ms)
                && b.queued <= now
                && b.finished.is_none_or(|at| fresh_ms(now, at, REPORT_AGE_MS))
        })
        .cloned()
        .collect();
    current.sort();
    current
}

#[implements("FR-062-AC-2")]
pub(super) fn protect(
    report: &Report,
    executing: &mut BTreeSet<String>,
    active: &mut BTreeSet<String>,
) {
    for build in report.builds.iter().flatten() {
        active.insert(build.ticket.clone());
        if build.finished.is_none() {
            executing.insert(build.ticket.clone());
        }
    }
}

#[implements("FR-062-AC-2")]
pub(super) fn disposition(report: &Report, ticket: &str) -> Option<Task> {
    let latest = report
        .builds
        .as_ref()?
        .iter()
        .filter(|b| b.ticket == ticket)
        .max_by_key(|b| (b.queued, b.finished, &b.attempt))?;
    latest.finished?;
    Some(Task {
        ticket: ticket.into(),
        action: if latest.state == "succeeded" {
            "CHECK_WORK"
        } else {
            "CHECK_BUILD"
        },
        subject: format!("build-{}-{}", latest.attempt, latest.state),
    })
}

#[cfg(test)]
pub(super) mod tests;
