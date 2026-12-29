// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `plan` events a plan command appends to the factory log (FR-088): what the command did,
//! in the vocabulary of `factory-event/1`, with the revision of the program document it writes.
//! The relay appends them in the same atomic step as the document.

use ix_trace_rs::implements;

use super::{
    PlanCode, PlanError,
    document::{Event, Kind, Plan},
    edit::{Mark, RADIUS_SET},
    rules::Rules,
};
use crate::factory::{
    error::FactoryError,
    event::{
        ActivityRecorded, Assigned, DispatchRecorded, EventId, ForecastVoided, HoldReleased,
        HoldSet, ItemAdded, Moved, NewEvent, OrderSet, Origin, Payload, RadiusSet, Reconciled,
        TakenBack, VerifySet, WaitsSet,
    },
    log::candidate,
    model::{
        BatchName, ForecastId, GroupName, ItemId, LaneName, ProgramId, Source, Subject, Ticket,
        Timestamp,
    },
    stream::Candidate,
};

/// The plan's former document history, read from its durable factory events.
#[must_use]
pub(crate) fn activities<'a>(
    events: impl IntoIterator<Item = &'a crate::factory::event::Event>,
) -> Vec<Event> {
    let mut activities = events
        .into_iter()
        .filter_map(|event| match &event.payload {
            Payload::PlanActivityRecorded(activity) => {
                let legacy_index = event
                    .id
                    .as_str()
                    .rsplit_once(":legacy:")
                    .and_then(|(_, index)| index.parse::<usize>().ok());
                Some((legacy_index, &activity.activity))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    activities.sort_by_key(|(legacy_index, _)| (legacy_index.is_none(), *legacy_index));
    activities
        .into_iter()
        .map(|(_, activity)| activity.clone())
        .collect()
}

/// The events of one command, each naming `revision`, the revision its program document write
/// will reach, ready for the atomic step.
///
/// # Errors
///
/// [`PlanCode::Store`] when an event cannot be formed or is over the size limit
/// (`FE_TOO_LARGE`) or its time cannot be written (`FE_PAYLOAD`); the caller then writes no plan.
#[implements("FR-088-AC-20")]
pub(super) fn plan_candidates(
    program: &str,
    revision: u64,
    plan: &Plan,
    rules: &Rules,
    (history, marks): (&[Event], &[(usize, Mark)]),
    open: &[(ForecastId, Vec<ItemId>)],
    legacy_history: &[Event],
    recorded_activities: &[Event],
) -> Result<Vec<Candidate>, PlanError> {
    let mut facts = legacy_events(program, revision, plan, legacy_history, recorded_activities)?;
    facts.extend(
        plan_events(program, revision, plan, rules, history, marks, open)
            .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?,
    );
    candidates_of(&facts)
}

/// Archived legacy evidence, using the same stable identities as normal migration.
pub(super) fn recovery_candidates(
    program: &str,
    revision: u64,
    plan: &Plan,
    legacy_history: &[Event],
    recorded_activities: &[Event],
) -> Result<Vec<Candidate>, PlanError> {
    if legacy_history.iter().any(super::handoff::is_activity) {
        return Err(PlanError::refused(
            "named handoffs are restored by their authoritative event stream",
        ));
    }
    candidates_of(&legacy_events(
        program,
        revision,
        plan,
        legacy_history,
        recorded_activities,
    )?)
}

fn legacy_events(
    program: &str,
    revision: u64,
    plan: &Plan,
    legacy_history: &[Event],
    recorded_activities: &[Event],
) -> Result<Vec<NewEvent>, PlanError> {
    let mut facts = Vec::new();
    let program_id = ProgramId::new(program)
        .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?;
    for (index, activity) in legacy_history.iter().enumerate() {
        if recorded_activities.contains(activity) {
            continue;
        }
        let subject = subject_of(plan, &activity.item)
            .unwrap_or_else(|_| Subject::Program(program_id.clone()));
        facts.push(NewEvent {
            id: EventId::new(Source::Plan, &format!("{program}:legacy:{index}"))
                .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?,
            host: None,
            subject,
            related: vec![Subject::Program(program_id.clone())],
            event_time: Some(
                Timestamp::from_millis(activity.at_ms)
                    .map_err(|error| PlanError::new(PlanCode::Store, error.to_string()))?,
            ),
            time_quality: crate::factory::model::TimeQuality::Exact,
            payload: Payload::PlanActivityRecorded(ActivityRecorded {
                revision,
                activity: activity.clone(),
            }),
        });
    }
    Ok(facts)
}

/// The stream's form of `facts`, the log having seen them now.
fn candidates_of(facts: &[NewEvent]) -> Result<Vec<Candidate>, PlanError> {
    let store = |error: FactoryError| {
        PlanError::new(
            PlanCode::Store,
            format!("{}: {}", error.code, error.message),
        )
    };
    let observed = Timestamp::from_millis(crate::work_scope::now_ms()).map_err(store)?;
    facts
        .iter()
        .map(|fact| candidate(fact, observed).map_err(store))
        .collect()
}

/// The event that `fleet assign` took back the record of the assignment of `lane` to `batch`,
/// naming the revision the taking back writes.
///
/// # Errors
///
/// As [`plan_candidates`].
#[implements("FR-088-AC-20")]
pub(super) fn taken_back(
    program: &str,
    revision: u64,
    batch: &str,
    lane: &str,
    topology: &[Event],
) -> Result<Vec<Candidate>, PlanError> {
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
    let unavailable = |error: FactoryError| PlanError::new(PlanCode::Store, error.to_string());
    let mut facts = vec![fact().map_err(unavailable)?];
    let id = ProgramId::new(program).map_err(unavailable)?;
    for (index, activity) in topology.iter().enumerate() {
        facts.push(NewEvent {
            id: EventId::new(Source::Plan, &format!("{program}:{revision}:{}", index + 1))
                .map_err(unavailable)?,
            host: None,
            subject: Subject::Program(id.clone()),
            related: Vec::new(),
            event_time: Some(Timestamp::from_millis(activity.at_ms).map_err(unavailable)?),
            time_quality: crate::factory::model::TimeQuality::Exact,
            payload: Payload::PlanActivityRecorded(ActivityRecorded {
                revision,
                activity: activity.clone(),
            }),
        });
    }
    candidates_of(&facts)
}

fn subject_of(plan: &Plan, item: &str) -> Result<Subject, FactoryError> {
    Ok(match plan.kind(item) {
        Some(Kind::Change) => Subject::Change(Ticket::new(item)?),
        Some(Kind::Batch) => Subject::Batch(BatchName::new(item)?),
        Some(Kind::LandingGroup) => Subject::LandingGroup(GroupName::new(item)?),
        None => return Err(FactoryError::store(format!("the plan has no item {item}"))),
    })
}

/// The forecasts of `events` that are open for an item: issued and not voided for it.
pub(super) fn open_forecasts(
    events: &[crate::factory::event::Event],
) -> Vec<(ForecastId, Vec<ItemId>)> {
    let mut open: std::collections::BTreeMap<ForecastId, Vec<ItemId>> =
        std::collections::BTreeMap::new();
    for event in events {
        match (&event.payload, &event.subject) {
            (
                Payload::FactoryForecastIssued(issued)
                | Payload::FactoryOperationForecastIssued(issued),
                Subject::Forecast(forecast),
            ) => {
                open.insert(forecast.clone(), issued.items.clone());
            }
            (Payload::FactoryForecastVoided(voided), Subject::Forecast(forecast)) => {
                if let Some(items) = open.get_mut(forecast) {
                    items.retain(|item| *item != voided.item);
                }
            }
            _ => {}
        }
    }
    open.into_iter().collect()
}

/// The events of a command's history entries, in order. An entry the plan no longer holds an
/// item for is not an event of the log.
#[implements("FR-088-AC-18", "FR-088-AC-21")]
fn plan_events(
    program: &str,
    revision: u64,
    plan: &Plan,
    rules: &Rules,
    history: &[Event],
    marks: &[(usize, Mark)],
    open: &[(ForecastId, Vec<ItemId>)],
) -> Result<Vec<NewEvent>, FactoryError> {
    let program = ProgramId::new(program)?;
    let mut out = Vec::new();
    let mut voided = Vec::new();
    for (at, entry) in history.iter().enumerate() {
        let subject = if super::handoff::is_activity(entry) {
            Subject::Program(program.clone())
        } else if let Ok(subject) = subject_of(plan, &entry.item) {
            subject
        } else {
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
            let cancels = plan.kind(&entry.item).is_some_and(|kind| {
                rules.of(kind).is_ok_and(|rules| {
                    rules
                        .pack
                        .operations
                        .get(operation)
                        .is_some_and(|declared| declared.cancels)
                })
            });
            if cancels {
                for (forecast, items) in open.iter().filter(|(_, items)| items.contains(&item)) {
                    let _ = items;
                    voided.push(NewEvent {
                        id: EventId::new(
                            Source::Factory,
                            &format!("{}:voided:{}", forecast.as_str(), item.as_str()),
                        )?,
                        host: None,
                        subject: Subject::Forecast(forecast.clone()),
                        related: vec![subject.clone()],
                        event_time: Some(Timestamp::from_millis(entry.at_ms)?),
                        time_quality: crate::factory::model::TimeQuality::Exact,
                        payload: Payload::FactoryForecastVoided(ForecastVoided {
                            item: item.clone(),
                        }),
                    });
                }
            }
            payloads.push(Payload::PlanMoved(Moved {
                revision,
                item: item.clone(),
                operation: operation.clone(),
                from: from.clone(),
                to: to.clone(),
                guard_not_checked: entry.guard_not_checked.clone(),
                r#final: ended,
                origin: if marks.contains(&(at, Mark::Advanced)) {
                    Origin::Advance
                } else {
                    Origin::Command
                },
                source: entry.source.clone(),
            }));
        }
        for (_, mark) in marks.iter().filter(|(marked, _)| *marked == at) {
            match mark {
                Mark::Advanced => {}
                Mark::Assigned => payloads.push(Payload::PlanAssigned(Assigned {
                    revision,
                    item: item.clone(),
                    lane: entry.other.as_deref().map(LaneName::new).transpose()?,
                })),
                Mark::WaitsSet => {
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
                Mark::Added => payloads.push(Payload::PlanItemAdded(ItemAdded {
                    revision,
                    item: item.clone(),
                    item_kind: plan.kind(&entry.item).unwrap_or(Kind::Change),
                    repository: None,
                })),
                Mark::Dispatched(stage) => {
                    if let Some(lane) = entry.other.as_deref() {
                        payloads.push(Payload::PlanDispatchRecorded(DispatchRecorded {
                            revision,
                            item: item.clone(),
                            stage: *stage,
                            lane: LaneName::new(lane)?,
                        }));
                    }
                }
            }
        }
        match entry.command.as_str() {
            "hold" => payloads.push(Payload::PlanHoldSet(HoldSet {
                kind: entry.wait_kind,
                revision,
                item: item.clone(),
                reason: entry.reason.clone().unwrap_or_default(),
                on: entry.other.clone(),
            })),
            "release" => payloads.push(Payload::PlanHoldReleased(HoldReleased {
                revision,
                item: item.clone(),
            })),
            "reconcile" | "reconcile-many" => payloads.push(Payload::PlanReconciled(Reconciled {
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
        let sequence = out.len();
        out.push(NewEvent {
            id: EventId::new(Source::Plan, &format!("{program}:{revision}:{sequence}"))?,
            host: None,
            subject,
            related: vec![Subject::Program(program.clone())],
            event_time: Some(Timestamp::from_millis(entry.at_ms)?),
            time_quality: crate::factory::model::TimeQuality::Exact,
            payload: if plan.handoffs.operation_model && super::handoff::is_activity(entry) {
                Payload::PlanHandoffRecorded(Box::new(super::handoff::typed_activity(
                    entry, revision,
                )?))
            } else {
                Payload::PlanActivityRecorded(ActivityRecorded {
                    revision,
                    activity: entry.clone(),
                })
            },
        });
    }
    out.extend(voided);
    Ok(out)
}
