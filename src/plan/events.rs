// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `plan` events a plan command appends to the factory log (FR-088): what the command did,
//! in the vocabulary of `factory-event/1`, with the revision of the program document it writes.

use ix_trace_rs::implements;

use super::cli::Write;
use super::document::{Event, Kind, Plan};
use super::edit::{Mark, RADIUS_SET};
use super::rules::Rules;
use super::{PlanCode, PlanError};
use crate::factory::error::{FactoryError, FactoryErrorCode};
use crate::factory::event::{
    Assigned, DispatchRecorded, EventId, HoldReleased, HoldSet, ItemAdded, Moved, NewEvent,
    OrderSet, Origin, Payload, RadiusSet, Reconciled, Stage, TakenBack, VerifySet, WaitsSet,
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
    (history, marks): (&[Event], &[(usize, Mark)]),
) -> Result<(), PlanError> {
    let facts = plan_events(write.program, revision, plan, rules, history, marks)
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    append_facts(log, facts)
}

/// Appends the events of one plan step to `log`, all or an error.
///
/// # Errors
///
/// [`PlanCode::Store`] when the log cannot be written, an event is refused (`FE_TOO_LARGE`), or an
/// event id is already in the log (`FE_CONFLICT`), as after a program was deleted and made again.
pub(super) fn append_facts(log: &mut LogWriter<'_>, facts: Vec<NewEvent>) -> Result<(), PlanError> {
    if facts.is_empty() {
        return Ok(());
    }
    let observed = Timestamp::from_millis(crate::work_scope::now_ms())
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    let wanted = facts.len();
    let report = log
        .append(facts, observed)
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    // A plan event has one writer and a new id: one the log already holds, or refuses, means the
    // plan step cannot be recorded, so none of it is written.
    if let Some(refused) = report.refused.first() {
        return Err(PlanError::new(
            PlanCode::Store,
            format!(
                "the plan event of line {} was refused ({}): {}",
                refused.line, refused.error, refused.message
            ),
        ));
    }
    if report.appended.len() != wanted || report.duplicates != 0 || !report.conflicts.is_empty() {
        return Err(PlanError::new(
            PlanCode::Store,
            format!(
                "{}: a plan event id is already in the log; the plan is unchanged",
                FactoryErrorCode::Conflict
            ),
        ));
    }
    Ok(())
}

/// Appends the event that `fleet assign` took back the record of the assignment of `lane` to
/// `batch`, naming the revision the taking back writes.
///
/// # Errors
///
/// As [`append_events`].
#[implements("FR-088-AC-20")]
pub(super) fn append_taken_back(
    log: &mut LogWriter<'_>,
    program: &str,
    revision: u64,
    batch: &str,
    lane: &str,
) -> Result<(), PlanError> {
    let fact = || -> Result<NewEvent, FactoryError> {
        Ok(NewEvent {
            id: EventId::new(Source::Plan, &format!("{program}:{revision}:0"))?,
            host: None,
            subject: Subject::Batch(BatchName::new(batch)?),
            related: vec![Subject::Program(ProgramId::new(program)?)],
            event_time: Some(Timestamp::from_millis(crate::work_scope::now_ms())?),
            time_quality: crate::factory::model::TimeQuality::Exact,
            payload: Payload::PlanRecordTakenBack(TakenBack {
                revision,
                item: ItemId::new(batch)?,
                lane: LaneName::new(lane)?,
            }),
        })
    };
    let fact = fact().map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    append_facts(log, vec![fact])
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
    marks: &[(usize, Mark)],
) -> Result<Vec<NewEvent>, FactoryError> {
    let program = ProgramId::new(program)?;
    let mut out = Vec::new();
    for (at, entry) in history.iter().enumerate() {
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
        for (_, mark) in marks.iter().filter(|(marked, _)| *marked == at) {
            match mark {
                Mark::Assigned => payloads.push(Payload::PlanAssigned(Assigned {
                    revision,
                    item: item.clone(),
                    lane: entry.other.as_deref().map(LaneName::new).transpose()?,
                })),
                Mark::Added => payloads.push(Payload::PlanItemAdded(ItemAdded {
                    revision,
                    item: item.clone(),
                    item_kind: plan.kind(&entry.item).unwrap_or(Kind::Change),
                    repository: None,
                })),
                Mark::Dispatched => {
                    if let Some(lane) = entry.other.as_deref() {
                        payloads.push(Payload::PlanDispatchRecorded(DispatchRecorded {
                            revision,
                            item: item.clone(),
                            stage: Stage::Code,
                            lane: LaneName::new(lane)?,
                        }));
                    }
                }
            }
        }
        match entry.command.as_str() {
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
                event_time: Some(Timestamp::from_millis(entry.at_ms)?),
                time_quality: crate::factory::model::TimeQuality::Exact,
                payload,
            });
        }
    }
    Ok(out)
}
