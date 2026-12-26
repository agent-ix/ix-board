// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Freeze intent by revision and count each observation once per subject (FR-090).
use super::Context;
use crate::factory::event::Payload;
use crate::factory::fold::Stay;
use crate::factory::model::{BuildRef, ReviewMethod, Subject, Timestamp};
use crate::plan::document::{Dispatch, Radius, Verification};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// A report never turns missing telemetry into a measured zero.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Figure<T> {
    /// A recorded observation.
    Recorded { value: T },
    /// A gap, with the evidence needed to close it.
    NotRecorded { reason: String },
}

impl<T> Figure<T> {
    fn of(value: Option<T>, reason: &str) -> Self {
        match value {
            Some(value) => Self::Recorded { value },
            None => Self::NotRecorded {
                reason: reason.into(),
            },
        }
    }
}

/// Observed usage for one role and model.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Tokens {
    /// Role declared by the collector.
    pub role: String,
    /// Model declared by the collector.
    pub model: String,
    /// Input side of the record.
    pub input: u64,
    /// Output side of the record.
    pub output: u64,
}

/// The baseline and outcome of a batch or a ticket.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    /// Ticket or batch.
    pub item: String,
    /// Dispatch revision used for the comparison.
    pub revision: Figure<u64>,
    /// Frozen membership.
    pub members: Vec<String>,
    /// The planned radii, including files, builds and estimates.
    pub planned: BTreeMap<String, Figure<Radius>>,
    /// Test targets and review methods and rounds.
    pub verification: Figure<Verification>,
    /// Observed changed paths.
    pub files: Figure<BTreeSet<String>>,
    /// Request identities, counted once.
    pub builds: Figure<Vec<BuildRef>>,
    /// Complete observed run time.
    pub test_minutes: Figure<f64>,
    /// Review methods, in round order.
    pub reviews: Figure<Vec<ReviewMethod>>,
    /// Number of recorded reviews.
    pub rounds: Figure<usize>,
    /// Number of findings.
    pub findings: Figure<u64>,
    /// Actual usage by role and model.
    pub tokens: Figure<Vec<Tokens>>,
    /// State intervals and their completeness.
    pub stages: Figure<Vec<Stay>>,
}

#[implements("FR-090-AC-11", "FR-090-AC-9")]
fn compare(
    cx: &Context<'_>,
    first_seen: &BTreeMap<&BuildRef, Timestamp>,
    id: &str,
    dispatch: Option<&Dispatch>,
    batch: Option<&str>,
) -> Comparison {
    let revision = dispatch.map(|d| d.plan_revision);
    let after_dispatch = |event: &crate::factory::event::Event| {
        dispatch.is_none_or(|d| super::time(event).millis() >= d.assignment_ms)
    };
    let members = dispatch
        .filter(|_| batch == Some(id))
        .map_or_else(|| vec![id.to_owned()], |d| d.members.clone());
    let mut planned = BTreeMap::new();
    let mut files = BTreeSet::new();
    let mut verification: Option<(u64, Verification)> = None;
    for ticket in &members {
        let baseline = cx
            .events
            .iter()
            .filter_map(|event| match &event.payload {
                Payload::PlanRadiusSet(r)
                    if r.ticket.as_str() == ticket
                        && revision.is_some_and(|rev| r.revision <= rev) =>
                {
                    Some(r.as_ref())
                }
                _ => None,
            })
            .max_by_key(|r| r.revision)
            .map(|r| {
                let mut radius = r.radius.clone();
                radius.actuals = None;
                radius
            });
        planned.insert(
            ticket.clone(),
            Figure::of(baseline, "no radius recorded by dispatch"),
        );
        let actuals = cx
            .events
            .iter()
            .rev()
            .find_map(|event| match &event.payload {
                Payload::PlanRadiusSet(r)
                    if r.ticket.as_str() == ticket && after_dispatch(event) =>
                {
                    r.radius.actuals.as_ref()
                }
                _ => None,
            });
        if let Some(actuals) = actuals {
            files.extend(actuals.files.iter().cloned());
        }
    }
    let mut reviews = Vec::new();
    let mut review_heads = BTreeSet::new();
    let mut findings = 0u64;
    let mut tokens = BTreeMap::new();
    for event in cx.events {
        match &event.payload {
            Payload::PlanVerifySet(v)
                if Some(v.item.as_str()) == batch
                    && revision.is_some_and(|rev| v.revision <= rev) =>
            {
                if verification.as_ref().is_none_or(|(r, _)| v.revision >= *r) {
                    verification = Some((v.revision, v.verification.clone()));
                }
            }
            Payload::ReviewRecorded(r)
                if after_dispatch(event) && members.iter().any(|t| cx.touches(event, t)) =>
            {
                review_heads.insert((&r.pull_request, &r.head));
                reviews.push(r.method.clone());
                findings = findings.saturating_add(u64::from(r.findings));
            }
            Payload::TokenUsageRecorded(u)
                if after_dispatch(event)
                    && u.tickets
                        .iter()
                        .any(|t| members.iter().any(|member| t.as_str() == member)) =>
            {
                let entry = tokens.entry((&u.role, &u.model)).or_insert_with(|| Tokens {
                    role: u.role.clone(),
                    model: u.model.clone(),
                    input: 0,
                    output: 0,
                });
                entry.input = entry.input.saturating_add(u.input_tokens);
                entry.output = entry.output.saturating_add(u.output_tokens);
            }
            _ => {}
        }
    }
    let requests = cx
        .builds
        .requests
        .iter()
        .filter(|b| {
            (b.serves(id) || members.iter().any(|t| b.serves(t)))
                && dispatch.is_none_or(|d| {
                    first_seen
                        .get(&b.request)
                        .is_some_and(|at| at.millis() >= d.assignment_ms)
                })
        })
        .collect::<Vec<_>>();
    let runs = requests
        .iter()
        .map(|b| b.run_ms)
        .try_fold(0i64, |sum, ms| sum.checked_add(ms?));
    let count = (!reviews.is_empty()).then_some(reviews.len());
    let review_gap = "no review record";
    Comparison {
        item: id.to_owned(),
        revision: Figure::of(revision, "no dispatch"),
        members,
        planned,
        verification: Figure::of(verification.map(|(_, v)| v), "no verification by dispatch"),
        files: Figure::of((!files.is_empty()).then_some(files), "actual paths absent"),
        builds: Figure::of(
            (!requests.is_empty()).then(|| requests.iter().map(|b| b.request.clone()).collect()),
            "no linked request",
        ),
        test_minutes: Figure::of(
            runs.filter(|_| !requests.is_empty())
                .map(|ms| ms as f64 / 60000.0),
            "no complete run interval",
        ),
        reviews: Figure::of(count.map(|_| reviews), review_gap),
        rounds: Figure::of(count.map(|_| review_heads.len()), review_gap),
        findings: Figure::of(count.map(|_| findings), review_gap),
        tokens: Figure::of(
            (!tokens.is_empty()).then(|| tokens.into_values().collect()),
            "no attributed token record",
        ),
        stages: Figure::of(
            cx.item(id)
                .map(|item| {
                    item.stays
                        .iter()
                        .filter(|stay| {
                            dispatch.is_none_or(|d| {
                                stay.entered
                                    .is_some_and(|at| at.millis() >= d.assignment_ms)
                            })
                        })
                        .cloned()
                        .collect::<Vec<_>>()
                })
                .filter(|stages| !stages.is_empty()),
            "no recorded stage transitions",
        ),
    }
}

#[implements("FR-090-AC-11")]
pub(super) fn reports(cx: &Context<'_>) -> Vec<Comparison> {
    // A request already queued before assignment belongs to the previous work,
    // even if its first run starts later or it never gets a slot.
    let mut first_seen = BTreeMap::new();
    for event in cx.events {
        if let Subject::Build(request) = &event.subject {
            first_seen.entry(request).or_insert(super::time(event));
        }
    }
    let mut rows = Vec::new();
    for b in &cx.plan.batches {
        rows.push(compare(
            cx,
            &first_seen,
            &b.name,
            b.dispatch.as_ref(),
            Some(&b.name),
        ));
    }
    for change in &cx.plan.changes {
        let batch = cx
            .plan
            .batches
            .iter()
            .filter(|b| {
                b.dispatch
                    .as_ref()
                    .is_some_and(|d| d.members.contains(&change.ticket))
            })
            .max_by_key(|b| b.dispatch.as_ref().map(|d| d.assignment_ms));
        rows.push(compare(
            cx,
            &first_seen,
            &change.ticket,
            batch.and_then(|b| b.dispatch.as_ref()),
            batch.map(|b| b.name.as_str()),
        ));
    }
    rows
}
