// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Request identity is independent of how many subjects the test serves (FR-090).

use crate::factory::event::{BuildOutcome, BuildSubject, BuildSubjectKind, Event, Payload};
use crate::factory::model::{BuildRef, Coverage, Subject, Timestamp};
use crate::plan::document::Plan;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A request's last observed phase.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Waiting for admission.
    Queued,
    /// Admitted but not started.
    Admitted,
    /// Started without an end.
    Running,
    /// The service recorded an outcome.
    Ended,
}

/// One request, counted once across all its subjects.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Build {
    /// Store and request together identify a test.
    pub request: BuildRef,
    /// Last phase seen.
    pub phase: Phase,
    /// Queue rank, when sampled.
    pub rank: Option<u32>,
    /// Admission evidence.
    pub wait_cause: Option<String>,
    /// Requested CPU units.
    pub units: Option<u32>,
    /// Requested memory.
    pub memory_bytes: Option<u64>,
    /// Final result.
    pub outcome: Option<BuildOutcome>,
    /// Service explanation.
    pub failure_code: Option<String>,
    /// Batches served, including group members.
    pub batches: BTreeSet<String>,
    /// Groups served.
    pub groups: BTreeSet<String>,
    /// Tickets served, including batch members.
    pub tickets: BTreeSet<String>,
    /// Observed start.
    pub started: Option<Timestamp>,
    /// Observed finish.
    pub ended: Option<Timestamp>,
    /// Time with a recorded start and finish.
    pub run_ms: Option<i64>,
}

/// Latest free resources on a host.
#[derive(Clone, Debug, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Capacity {
    /// Unused units.
    pub units: Coverage,
    /// Unused memory in bytes.
    pub memory: Coverage,
    /// Sample time.
    pub at: Timestamp,
}

/// Request totals and per-ticket attribution.
#[derive(Clone, Debug, Default, Serialize, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Builds {
    /// Each request occurs once.
    pub requests: Vec<Build>,
    /// References into requests, once per ticket.
    pub by_ticket: BTreeMap<String, Vec<BuildRef>>,
    /// Number of distinct requests.
    pub total: usize,
    /// Latest sample per host.
    pub hosts: BTreeMap<String, Capacity>,
}

impl Build {
    fn serve(&mut self, plan: &Plan, subject: &BuildSubject) {
        let id = subject.id.to_string();
        match subject.kind {
            BuildSubjectKind::Ticket => {
                self.tickets.insert(id);
            }
            BuildSubjectKind::Batch => {
                self.batches.insert(id);
            }
            BuildSubjectKind::LandingGroup => {
                if let Some(group) = plan.landing_group(&id) {
                    self.batches
                        .extend(group.members.iter().map(|member| member.batch.clone()));
                }
                self.groups.insert(id);
            }
        }
    }

    pub(crate) fn serves(&self, id: &str) -> bool {
        self.tickets.contains(id) || self.batches.contains(id) || self.groups.contains(id)
    }
}

#[implements("FR-090-AC-9", "FR-089-AC-5")]
pub(crate) fn builds(plan: &Plan, events: &[&Event]) -> Builds {
    let mut requests = BTreeMap::new();
    let mut result = Builds::default();
    for event in events {
        if let (Subject::Host(host), Payload::BuildCapacitySampled(sample)) =
            (&event.subject, &event.payload)
        {
            result.hosts.insert(
                host.to_string(),
                Capacity {
                    units: Coverage::Known(u64::from(
                        sample.units_total.saturating_sub(sample.units_used),
                    )),
                    memory: sample
                        .memory_total
                        .zip(sample.memory_used)
                        .map_or(Coverage::Unknown, |(total, used)| {
                            Coverage::Known(total.saturating_sub(used))
                        }),
                    at: super::time(event),
                },
            );
        }
        let Subject::Build(request) = &event.subject else {
            continue;
        };
        let build = requests.entry(request.clone()).or_insert_with(|| Build {
            request: request.clone(),
            phase: Phase::Queued,
            rank: None,
            wait_cause: None,
            units: None,
            memory_bytes: None,
            outcome: None,
            failure_code: None,
            batches: BTreeSet::new(),
            groups: BTreeSet::new(),
            tickets: BTreeSet::new(),
            started: None,
            ended: None,
            run_ms: None,
        });
        let subjects = match &event.payload {
            Payload::BuildQueued(q) => {
                build.rank = Some(q.queue_position);
                build.units = Some(q.units);
                build.memory_bytes = Some(q.memory_bytes);
                &q.subjects
            }
            Payload::BuildAdmitted(a) => {
                build.phase = Phase::Admitted;
                build.wait_cause.clone_from(&a.wait_cause);
                &a.subjects
            }
            Payload::BuildStarted(s) => {
                build.phase = Phase::Running;
                build.started = event.event_time;
                &s.subjects
            }
            Payload::BuildEnded(e) => {
                build.phase = Phase::Ended;
                build.outcome = Some(e.outcome);
                build.failure_code.clone_from(&e.failure_code);
                build.ended = event.event_time;
                build.run_ms = build
                    .started
                    .zip(build.ended)
                    .filter(|(start, end)| e.ran && end >= start)
                    .map(|(start, end)| end.millis() - start.millis());
                &e.subjects
            }
            _ => continue,
        };
        for subject in subjects {
            build.serve(plan, subject);
        }
    }
    for mut build in requests.into_values() {
        for batch in build.batches.iter().filter_map(|id| plan.batch(id)) {
            build.tickets.extend(batch.members.iter().cloned());
        }
        for ticket in &build.tickets {
            result
                .by_ticket
                .entry(ticket.clone())
                .or_default()
                .push(build.request.clone());
        }
        result.requests.push(build);
    }
    result.total = result.requests.len();
    result
}
