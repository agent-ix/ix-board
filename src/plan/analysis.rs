// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Evidence a planner records for one batch. These observations never decide eligibility.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::PlanError;
use super::document::{Batch, Event, Plan};

const ARCHIVE_COMMAND: &str = "batch analysis archive";
// Bound each part below the factory event limit after JSON escaping and envelope fields.
const ARCHIVE_PART_BYTES: usize = 16 * 1024;

/// Keep the current analysis in the plan and encode superseded records as durable activities.
/// The caller must commit the returned activities and the compacted plan together.
#[implements("FR-075-AC-27")]
pub(super) fn archive_superseded(plan: &mut Plan) -> Result<Vec<Event>, PlanError> {
    let mut archived = Vec::new();
    for batch in &mut plan.batches {
        for (kind, records) in &mut batch.planning.analyses {
            let superseded = records.len().saturating_sub(1);
            for record in records.drain(..superseded) {
                let evidence = serde_json::to_string(&(kind, &record))
                    .map_err(|error| PlanError::refused(error.to_string()))?;
                let event = Event {
                    item: batch.name.clone(),
                    at_ms: record.at_ms,
                    by: record.by,
                    command: ARCHIVE_COMMAND.to_owned(),
                    ..Event::default()
                };
                if evidence.len() <= ARCHIVE_PART_BYTES {
                    archived.push(Event {
                        reason: Some(evidence),
                        ..event
                    });
                    continue;
                }
                let mut remaining = evidence.as_str();
                let mut parts = Vec::new();
                while !remaining.is_empty() {
                    let end = remaining.floor_char_boundary(ARCHIVE_PART_BYTES);
                    let (part, rest) = remaining.split_at(end);
                    parts.push(part);
                    remaining = rest;
                }
                let total = parts.len();
                archived.extend(parts.into_iter().enumerate().map(|(index, part)| Event {
                    operation: Some(format!("{}/{total}", index + 1)),
                    reason: Some(part.to_owned()),
                    ..event.clone()
                }));
            }
        }
    }
    Ok(archived)
}

/// Join consecutively written archive parts for plan display. Leave incomplete groups visible
/// as individual parts instead of presenting an incomplete record as intact.
#[implements("FR-075-AC-27")]
pub(super) fn join_archive_parts(events: &mut Vec<Event>) {
    let mut joined = Vec::new();
    let mut remaining = std::mem::take(events).into_iter().peekable();
    while let Some(event) = remaining.next() {
        let total = (event.command == ARCHIVE_COMMAND)
            .then(|| {
                event
                    .operation
                    .as_deref()?
                    .strip_prefix("1/")?
                    .parse::<usize>()
                    .ok()
            })
            .flatten()
            .filter(|total| *total > 1);
        let Some(total) = total else {
            joined.push(event);
            continue;
        };
        let mut parts = vec![event];
        for index in 2..=total {
            let first = &parts[0];
            let expected = format!("{index}/{total}");
            let matches = remaining.peek().is_some_and(|part| {
                part.command == ARCHIVE_COMMAND
                    && part.item == first.item
                    && part.by == first.by
                    && part.at_ms == first.at_ms
                    && part.operation.as_deref() == Some(expected.as_str())
                    && part.reason.is_some()
            });
            if !matches {
                break;
            }
            parts.extend(remaining.next());
        }
        if parts.len() == total && parts[0].reason.is_some() {
            let mut first = parts.remove(0);
            let mut reason = first.reason.take().unwrap_or_default();
            for part in parts {
                reason.push_str(part.reason.as_deref().unwrap_or_default());
            }
            first.reason = Some(reason);
            first.operation = None;
            joined.push(first);
        } else {
            joined.extend(parts);
        }
    }
    *events = joined;
}

/// One explicit result from a planning pass.
#[derive(clap::Args, Debug)]
pub(super) struct AnalysisArgs {
    /// Batch name.
    pub name: String,
    /// Permit writing planning fields that older ix-board readers may reject.
    #[arg(long)]
    pub allow_incompatible_readers: bool,
    /// Which question was checked.
    #[arg(value_enum)]
    pub kind: Analysis,
    /// Revision, commit or snapshot the pass examined.
    #[arg(long)]
    pub inputs: String,
    /// Link to the evidence or a named receipt.
    #[arg(long)]
    pub evidence: String,
    /// Conclusion, including any unresolved exception.
    #[arg(long)]
    pub finding: String,
    /// Who owns the next step.
    #[arg(long)]
    pub owner: String,
    /// Next action.
    #[arg(long)]
    pub next: String,
    /// Reason for this entry or revision.
    #[arg(long)]
    pub reason: String,
    /// Record incomplete coverage.
    #[arg(long)]
    pub partial: bool,
    /// When the evidence expires, RFC 3339.
    #[arg(long, value_parser = crate::factory::model::Timestamp::parse)]
    pub valid_until: Option<crate::factory::model::Timestamp>,
}

/// The independent reviews of a batch's planning assumptions.
#[derive(
    Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize, clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
pub enum Analysis {
    /// Blockers and their order.
    Dependencies,
    /// Scope, consumers and ownership.
    Impact,
    /// Demand and contention.
    Staffing,
    /// Basis for a duration or cost range.
    Estimate,
}

impl Analysis {
    const ALL: [Self; 4] = [
        Self::Dependencies,
        Self::Impact,
        Self::Staffing,
        Self::Estimate,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Dependencies => "dependencies",
            Self::Impact => "impact",
            Self::Staffing => "staffing",
            Self::Estimate => "estimate",
        }
    }
}

/// A dated observation. A completed check may still find a blocker.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// Caller who recorded the analysis.
    pub by: String,
    /// Unix milliseconds when recorded.
    pub at_ms: i64,
    /// Subject or input version supplied by the analyst.
    pub inputs: String,
    /// The evidence reference.
    pub evidence: String,
    /// What the analyst found.
    pub finding: String,
    /// Who owns the follow-up.
    pub owner: String,
    /// What happens next.
    pub next: String,
    /// Why this result was recorded or revised.
    pub reason: String,
    /// Work still in progress.
    pub partial: bool,
    /// Explicit expiry, if the evidence is time limited.
    pub valid_until: Option<crate::factory::model::Timestamp>,
    /// Fingerprint of the relevant plan inputs at recording time.
    pub basis: String,
}

/// What was requested and the successive results for each pass.
#[derive(Clone, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Planning {
    /// A count supplied by the planner. An absent request is unknown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_lanes: Option<u16>,
    /// Records in append order, including superseded findings.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub analyses: BTreeMap<Analysis, Vec<Record>>,
}

impl Planning {
    /// Whether the batch predates planning evidence.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.requested_lanes.is_none() && self.analyses.is_empty()
    }
}

/// What the last recorded pass establishes against the current plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Progress {
    /// No explicit analysis record.
    Missing,
    /// The author recorded incomplete coverage.
    Partial,
    /// A completed record on the current inputs.
    Done,
    /// Inputs changed or the observation expired.
    Stale,
}

impl Progress {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Missing => "missing",
            Self::Partial => "partial",
            Self::Done => "done",
            Self::Stale => "stale",
        }
    }
}

/// Last recorded work and its present status.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ResultRow {
    /// A stable state, even for a missing record.
    pub status: Progress,
    /// The latest explicit report, including stale evidence.
    pub record: Option<Record>,
}

/// One distinct lane with a recorded turn, at its latest event time.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SeenLane {
    /// Relay lane address.
    pub lane: String,
    /// Source time, never a time inferred from a plan assignment.
    pub at_ms: i64,
}

/// Staffing evidence kept separate from scheduling decisions.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Lanes {
    /// Explicit demand, independent of the roster.
    pub requested: Option<u16>,
    /// Distinct current plan owners of the batch and its open members.
    pub assigned: BTreeSet<String>,
    /// Recent ticket-linked turns. None means that activity is unknown.
    pub observed: Option<Vec<SeenLane>>,
    /// Why the activity count cannot be reported.
    pub unknown_reason: Option<String>,
}

/// The projection of one batch.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BatchReport {
    /// Always contains all four passes.
    pub analyses: BTreeMap<Analysis, ResultRow>,
    /// Capacity request, assignments and dated activity.
    pub lanes: Lanes,
}

/// Live planning evidence, in the same form for the CLI and the display.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PlanningReport {
    /// Reference time for stale evidence, Unix milliseconds.
    pub at_ms: i64,
    /// Batches by name.
    pub batches: BTreeMap<String, BatchReport>,
    /// Scope outside all live batches, omitted on a single-item read.
    pub unplanned: Option<super::unplanned::Unplanned>,
}

fn assigned(plan: &Plan, batch: &Batch) -> BTreeSet<String> {
    batch
        .status
        .lane
        .iter()
        .chain(batch.members.iter().filter_map(|ticket| {
            plan.change(ticket)
                .filter(|c| !c.status.ended)?
                .status
                .lane
                .as_ref()
        }))
        .cloned()
        .collect()
}

// The version is local to a pass. A new estimate, for example, must not
// invalidate an unchanged dependency review or another batch's estimate.
pub(super) fn basis(plan: &Plan, batch: &Batch, kind: Analysis) -> Result<String, PlanError> {
    let inputs = batch
        .members
        .iter()
        .map(|id| {
            let member = plan.change(id);
            let radius = member.and_then(|c| c.radius.as_ref());
            let dependencies = radius.map(|r| &r.depends_on);
            match kind {
                Analysis::Dependencies => {
                    let uses: Vec<_> = plan
                        .handoffs
                        .uses
                        .iter()
                        .filter(|usage| usage.operation.change == *id)
                        .collect();
                    let needs: Vec<_> = plan
                        .delivery
                        .needs
                        .iter()
                        .filter(|need| need.ticket == *id)
                        .collect();
                    if uses.is_empty() && needs.is_empty() {
                        serde_json::json!((id, dependencies))
                    } else if uses.is_empty() {
                        serde_json::json!((id, dependencies, needs))
                    } else {
                        let outputs: Vec<_> = plan
                            .handoffs
                            .outputs
                            .iter()
                            .filter(|output| {
                                uses.iter().any(|usage| usage.input == output.output.id)
                            })
                            .collect();
                        if needs.is_empty() {
                            serde_json::json!((id, dependencies, uses, outputs))
                        } else {
                            serde_json::json!((id, dependencies, uses, outputs, needs))
                        }
                    }
                }
                Analysis::Impact => serde_json::json!((
                    id,
                    member.map(|c| &c.repository),
                    radius.map(|r| (&r.repositories, &r.files, &r.risk, &r.consequence))
                )),
                Analysis::Staffing => {
                    serde_json::json!((id, member.map(|c| (&c.status.lane, c.status.ended))))
                }
                Analysis::Estimate => serde_json::json!((id, radius)),
            }
        })
        .collect::<Vec<_>>();
    let waits = (kind == Analysis::Dependencies).then_some(&batch.waits_on);
    let staff = (kind == Analysis::Staffing)
        .then(|| (batch.planning.requested_lanes, assigned(plan, batch)));
    // Heads are keyed by repository and pull number, independent of ticket ids.
    let heads = (kind == Analysis::Impact).then_some(&batch.heads);
    let data = serde_json::to_vec(&(kind, inputs, waits, staff, heads))
        .map_err(|error| PlanError::refused(error.to_string()))?;
    Ok(format!("{:x}", Sha256::digest(data)))
}

fn result(plan: &Plan, batch: &Batch, kind: Analysis, now: i64) -> ResultRow {
    let record = batch
        .planning
        .analyses
        .get(&kind)
        .and_then(|rows| rows.last());
    let status = match record {
        None => Progress::Missing,
        Some(r)
            if r.valid_until.is_some_and(|end| end.millis() <= now)
                || basis(plan, batch, kind).as_ref() != Ok(&r.basis) =>
        {
            Progress::Stale
        }
        Some(r) if r.partial => Progress::Partial,
        Some(_) => Progress::Done,
    };
    ResultRow {
        status,
        record: record.cloned(),
    }
}

/// Read only local evidence and show unavailable telemetry explicitly.
pub(crate) fn live(
    program: &crate::program_registry::ProgramDefinition,
    item: Option<&str>,
    log: Result<&[crate::factory::event::Event], &str>,
    unplanned: Option<super::unplanned::Unplanned>,
) -> PlanningReport {
    let now = crate::work_scope::now_ms();
    let turns =
        log.and_then(|events| crate::factory::view::lane_turns(events, program.revision(), now));
    report(
        &program.scope().plan,
        item,
        turns.as_ref().map_err(|reason| *reason),
        unplanned,
        now,
    )
}

/// Derive a current projection from the recorded plan and live source evidence.
#[implements("FR-075-AC-16", "FR-090-AC-2", "FR-090-AC-4")]
pub(crate) fn report(
    plan: &Plan,
    item: Option<&str>,
    activity: Result<&BTreeMap<String, BTreeMap<String, i64>>, &str>,
    unplanned: Option<super::unplanned::Unplanned>,
    now: i64,
) -> PlanningReport {
    let mut batches = BTreeMap::new();
    for batch in plan
        .batches
        .iter()
        .filter(|b| !b.status.ended && item.is_none_or(|id| b.name == id))
    {
        let analyses = Analysis::ALL
            .into_iter()
            .map(|kind| (kind, result(plan, batch, kind, now)))
            .collect();
        let mut seen = BTreeMap::<&str, i64>::new();
        let mut unknown = activity.err().map(str::to_owned);
        if let Ok(turns) = activity {
            for id in batch.members.iter().chain(std::iter::once(&batch.name)) {
                for (lane, &at) in turns.get(id).into_iter().flatten() {
                    seen.entry(lane)
                        .and_modify(|last| *last = (*last).max(at))
                        .or_insert(at);
                }
            }
            if seen.is_empty() {
                unknown = Some("no recent linked lane turns".into());
            }
        }
        let lanes = Lanes {
            requested: batch.planning.requested_lanes,
            assigned: assigned(plan, batch),
            observed: unknown.is_none().then(|| {
                seen.into_iter()
                    .map(|(lane, at_ms)| SeenLane {
                        lane: lane.to_owned(),
                        at_ms,
                    })
                    .collect()
            }),
            unknown_reason: unknown,
        };
        batches.insert(batch.name.clone(), BatchReport { analyses, lanes });
    }
    PlanningReport {
        at_ms: now,
        batches,
        unplanned,
    }
}
