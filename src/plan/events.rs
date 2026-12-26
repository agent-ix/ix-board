// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `plan` events a plan command appends to the factory log (FR-088): what the command did,
//! in the vocabulary of `factory-event/1`, with the revision of the program document it writes.

use ix_trace_rs::implements;

use super::cli::Write;
use super::document::{Event, Kind, Plan};
use super::edit::RADIUS_SET;
use super::rules::Rules;
use super::{PlanCode, PlanError};
use crate::factory::error::FactoryError;
use crate::factory::event::{
    Assigned, EventId, HoldReleased, HoldSet, ItemAdded, Moved, NewEvent, OrderSet, Origin,
    Payload, RadiusSet, Reconciled, VerifySet, WaitsSet,
};
use crate::factory::log::LogWriter;
use crate::factory::model::{
    BatchName, GroupName, ItemId, LaneName, ProgramId, Source, Subject, Ticket, Timestamp,
};

/// Appends the events of one command, each naming `revision`, the revision its program document
/// write will reach.
///
/// # Errors
///
/// [`PlanCode::Store`] when the log cannot be written; the caller then writes no plan.
#[implements("FR-088-AC-20")]
pub(super) fn append_events(
    log: &mut LogWriter<'_>,
    write: &Write<'_>,
    revision: u64,
    plan: &Plan,
    rules: &Rules,
    history: &[Event],
) -> Result<(), PlanError> {
    let facts = plan_events(write.program, revision, plan, rules, history)
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    if facts.is_empty() {
        return Ok(());
    }
    let observed = Timestamp::from_millis(crate::work_scope::now_ms());
    log.append(facts, observed)
        .map(|_| ())
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))
}

fn subject_of(plan: &Plan, item: &str) -> Result<Subject, FactoryError> {
    Ok(match plan.kind(item) {
        Some(Kind::Change) => Subject::Change(Ticket::new(item)?),
        Some(Kind::Batch) => Subject::Batch(BatchName::new(item)?),
        Some(Kind::LandingGroup) => Subject::LandingGroup(GroupName::new(item)?),
        None => return Err(FactoryError::store(format!("the plan has no item {item}"))),
    })
}

/// The events of a command's history entries, in order. An entry the plan no longer holds an
/// item for is not an event of the log.
fn plan_events(
    program: &str,
    revision: u64,
    plan: &Plan,
    rules: &Rules,
    history: &[Event],
) -> Result<Vec<NewEvent>, FactoryError> {
    let program = ProgramId::new(program)?;
    let mut out = Vec::new();
    for entry in history {
        let Ok(subject) = subject_of(plan, &entry.item) else {
            continue;
        };
        let item = ItemId::new(entry.item.clone())?;
        let mut payloads: Vec<Payload> = Vec::new();
        let moved = entry.command != RADIUS_SET
            && matches!(
                (&entry.operation, &entry.from, &entry.to),
                (Some(_), Some(_), Some(_))
            );
        if moved
            && let (Some(operation), Some(from), Some(to)) =
                (&entry.operation, &entry.from, &entry.to)
        {
            let ended = plan.kind(&entry.item).is_some_and(|kind| {
                rules
                    .of(kind)
                    .is_ok_and(|rules| rules.lifecycle.is_final(to))
            });
            payloads.push(Payload::PlanMoved(Moved {
                revision,
                item: item.clone(),
                operation: operation.clone(),
                from: from.clone(),
                to: to.clone(),
                guard_not_checked: entry.guard_not_checked.clone(),
                r#final: ended,
                origin: Origin::Command,
            }));
        }
        match entry.command.as_str() {
            "add" | "batch create" | "landing create" if !moved => {
                payloads.push(Payload::PlanItemAdded(ItemAdded {
                    revision,
                    item: item.clone(),
                    item_kind: plan.kind(&entry.item).unwrap_or(Kind::Change),
                    repository: None,
                }));
            }
            "assign" => payloads.push(Payload::PlanAssigned(Assigned {
                revision,
                item: item.clone(),
                lane: entry.other.as_deref().map(LaneName::new).transpose()?,
            })),
            "hold" => payloads.push(Payload::PlanHoldSet(HoldSet {
                revision,
                item: item.clone(),
                reason: entry.reason.clone().unwrap_or_default(),
                on: entry.other.clone(),
            })),
            "release" => payloads.push(Payload::PlanHoldReleased(HoldReleased {
                revision,
                item: item.clone(),
            })),
            "reconcile" => payloads.push(Payload::PlanReconciled(Reconciled {
                revision,
                item: item.clone(),
                operation: entry.operation.clone().unwrap_or_default(),
                source: entry.source.clone(),
            })),
            "order" | "landing order" => {
                if let Some(kind) = plan.kind(&entry.item) {
                    payloads.push(Payload::PlanOrderSet(OrderSet {
                        revision,
                        item: item.clone(),
                        order: plan
                            .ids(kind)
                            .into_iter()
                            .map(ItemId::new)
                            .collect::<Result<_, _>>()?,
                    }));
                }
            }
            "batch waits-on" => {
                if let Some(batch) = plan.batch(&entry.item) {
                    payloads.push(Payload::PlanWaitsSet(WaitsSet {
                        revision,
                        item: item.clone(),
                        waits_on: batch
                            .waits_on
                            .iter()
                            .map(ItemId::new)
                            .collect::<Result<_, _>>()?,
                    }));
                }
            }
            "batch verify" => {
                if let Some(verification) = plan
                    .batch(&entry.item)
                    .and_then(|batch| batch.verification.clone())
                {
                    payloads.push(Payload::PlanVerifySet(VerifySet {
                        revision,
                        item: item.clone(),
                        verification,
                    }));
                }
            }
            RADIUS_SET => {
                if let Some(radius) = plan
                    .change(&entry.item)
                    .and_then(|change| change.radius.clone())
                {
                    payloads.push(Payload::PlanRadiusSet(Box::new(RadiusSet {
                        revision,
                        ticket: Ticket::new(entry.item.clone())?,
                        radius,
                    })));
                }
            }
            _ => {}
        }
        for payload in payloads {
            let sequence = out.len();
            out.push(NewEvent {
                id: EventId::new(Source::Plan, &format!("{program}:{revision}:{sequence}"))?,
                host: None,
                subject: subject.clone(),
                related: vec![Subject::Program(program.clone())],
                event_time: Some(Timestamp::from_millis(entry.at_ms)),
                time_quality: crate::factory::model::TimeQuality::Exact,
                payload,
            });
        }
    }
    Ok(out)
}
