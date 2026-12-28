// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Build and source transitions from already-selected evidence. History has no
//! dispatch authority and is deliberately separate from watcher invalidations.
use super::{REPORT_AGE_MS, Report, duty::Task, fresh_ms};
use crate::fleet::contract::ixbuild::AttributedRequest;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

pub(super) mod journal;
pub(super) use journal::{Args, events, guarded, record};

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, Ord, PartialOrd)]
pub(crate) struct Build {
    pub(super) ticket: String,
    pub(super) queued: i64,
    state: String,
    pub(super) finished: Option<i64>,
    attempt: String,
}

impl Build {
    pub(super) fn attempt(&self) -> &str {
        &self.attempt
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
        Some(Self {
            ticket,
            queued: i64::try_from(queued).ok()?,
            state: trace.lifecycle_state.clone(),
            finished: finished.and_then(|at| i64::try_from(at).ok()),
            attempt: format!("{:x}", Sha256::digest(row.request.request_id.as_bytes()))[..16]
                .to_owned(),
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
mod tests;
