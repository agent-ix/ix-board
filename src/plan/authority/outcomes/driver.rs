// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Reopen the exact owner chain for each admitted stage of a Board decision.

use serde::{Deserialize, Serialize};

use super::*;
use crate::{plan::authority::coordination, program_registry};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
enum Stage {
    Prepared,
    Appended(crate::factory::log::board_facts::AppendReceipt),
    Committed,
    Checkpointed(Checkpoint),
    Cursor(Checkpoint),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Checkpoint {
    append: crate::factory::log::board_facts::AppendReceipt,
    disposition: Original,
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Record {
    operation: Original,
    command: Command,
    decision: Decision,
    authorities: Vec<Original>,
    stage: Stage,
}

impl Record {
    fn needs_resume(&self) -> bool {
        matches!(
            self.stage,
            Stage::Prepared | Stage::Appended(_) | Stage::Checkpointed(_)
        ) || self.stage == Stage::Committed
            && self
                .decision
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::Append | Effect::Issue(_)))
    }

    fn accepts(&self, machine: Machine, selector: &str) -> bool {
        self.command.data.machine() == machine && self.command.subject.issued_id == selector
    }

    fn id(&self) -> Result<Original, Hold> {
        journal::key("Board-outcome", &(&self.operation, &self.stage))
    }

    fn disposition(&self) -> Result<ix_factory_contracts::identity::SubjectRevision, Hold> {
        let mut committed = self.clone();
        committed.stage = Stage::Committed;
        let revision = self
            .command
            .expected_revision
            .checked_add(u64::from(self.decision.next.is_some()))
            .ok_or(Hold::Stale)?;
        Ok(ix_factory_contracts::identity::SubjectRevision {
            subject: QualifiedRef {
                kind: "owner-decision".into(),
                issuer: self.command.data.machine().label().into(),
                issued_id: committed.id()?.id,
            },
            revision: revision.to_string(),
        })
    }

    pub(in crate::plan::authority) fn write_port(&self) -> crate::source::operation::Port {
        use crate::source::operation::Port;
        match self.stage {
            Stage::Appended(_) => Port::BoardJournalAppend,
            Stage::Checkpointed(_) => Port::BoardJournalCheckpoint,
            Stage::Cursor(_) => Port::BoardJournalCursorAdvance,
            Stage::Prepared | Stage::Committed => Port::BoardCompareCommit,
        }
    }
}

pub(in crate::plan::authority) fn apply(
    journal: &mut journal::Journal<'_>,
    command: Command,
) -> Result<(), Hold> {
    command.check()?;
    if command.program != journal.program.name() {
        return Err(Hold::Conflict);
    }
    let operation = journal::key(
        command.data.machine().label(),
        &(
            &command.program,
            &command.subject,
            &command.original.source.subject,
        ),
    )?;
    let same = |record: &&Record| record.operation == operation;
    let original = coordination::outcome_records(&journal.rows)
        .rev()
        .find(same)
        .cloned();
    if let Some(prior) = original {
        if prior.command != command {
            return Err(Hold::Conflict);
        }
        return return_or_resume(journal, prior);
    }
    if coordination::outcome_records(&journal.rows)
        .rev()
        .find(|record| record.accepts(command.data.machine(), &command.subject.issued_id))
        .is_some_and(Record::needs_resume)
    {
        return Err(Hold::Unverified("original owner decision pending"));
    }
    if journal.phase != "Active" {
        return Err(Hold::Refused("active program required"));
    }
    let prior = current(&journal.rows, command.data.machine(), &command.subject)?;
    let (revision, state) = prior;
    if command.expected_revision != revision {
        return Err(Hold::Stale);
    }
    let authorities = evidence::owner_read(journal, &command)?;
    validate_local(journal, &command)?;
    let mut decision = decide(state.as_ref(), &command)?;
    bind_successor(journal, &command, state.as_ref(), &mut decision)?;
    if let Data::Feature(event) = &command.data {
        use crate::plan::authority::intake;
        let ready = match (event.as_ref(), state.as_ref()) {
            (feature::Event::Found(planned), None) => intake::planned(journal, planned, None)?,
            (
                feature::Event::Rework {
                    planned,
                    prior_verdict,
                    readback,
                },
                Some(State::Feature(previous)),
            ) => {
                if !*readback && command.original.source != planned.accepted {
                    return Err(Hold::Unverified("original rework E012"));
                }
                intake::planned(journal, planned, Some((&previous.planned, prior_verdict)))?
            }
            _ => true,
        };
        if !ready {
            return Ok(());
        }
    }
    let stage = if decision
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::Append | Effect::Issue(_)))
    {
        Stage::Prepared
    } else {
        Stage::Committed
    };
    let record = Record {
        operation,
        command,
        authorities,
        decision,
        stage,
    };
    persist(journal, record)
}

fn current(
    rows: &[journal::Record],
    machine: Machine,
    subject: &QualifiedRef,
) -> Result<(u64, Option<State>), Hold> {
    let qualifying = coordination::outcome_records(rows).filter(|record| {
        record.command.data.machine() == machine
            && record.command.subject == *subject
            && record.stage == Stage::Committed
    });
    let mut revision = 0u64;
    let mut state = None;
    for record in qualifying {
        if record.command.expected_revision != revision {
            return Err(Hold::Conflict);
        }
        if let Some(next) = &record.decision.next {
            state = Some(next.clone());
            revision = revision.checked_add(1).ok_or(Hold::Stale)?;
        }
    }
    Ok((revision, state))
}

fn validate_local(journal: &mut journal::Journal<'_>, command: &Command) -> Result<(), Hold> {
    if let Data::Obligation(event) = &command.data
        && let obligation::Event::Declare {
            declaration,
            period,
        } = event.as_ref()
        && command.subject != recurring_subject(declaration, period)?
    {
        return Err(Hold::Refused("exact original recurring duty key"));
    }
    if let Data::Obligation(event) = &command.data
        && let obligation::Event::Overdue { period, .. } = event.as_ref()
    {
        let due = evidence::due_original(journal, command)?;
        let established = coordination::outcome_records(&journal.rows).any(|record| {
            record.stage == Stage::Committed && record.command.subject == command.subject
                && record.command.original.source == due
                && matches!(&record.command.data, Data::Obligation(event)
                    if matches!(event.as_ref(), obligation::Event::Due { period: original, .. } if original == period))
                && matches!(&record.decision.next, Some(State::Obligation(duty)) if duty.phase == obligation::Phase::Due)
        });
        if !established {
            return Err(Hold::Unverified(
                "exact original due owner decision for E248",
            ));
        }
    }
    if let Data::Obligation(event) = &command.data
        && let obligation::Event::OneShot(event) = event.as_ref()
    {
        if command.subject != one_shot_subject(&event.request)? {
            return Err(Hold::Refused("exact original duty key"));
        }
        if let Some(scope) = &event.request.method
            && let Some(action) = match event.command {
                one_shot::Command::Admit { .. } => Some(one_shot::FenceAction::Admit),
                one_shot::Command::RetireUnadmitted => Some(one_shot::FenceAction::Retire),
                _ => None,
            }
        {
            coordination::require_codec(journal, METHOD_SCOPE_CODEC)?;
            let fence: one_shot::MethodFence =
                coordination::ingress::attestation(journal, "Methods", command)?;
            if !fence.covers(&event.request, action) {
                return Err(Hold::Unverified(
                    "same-boundary M70 original agreement and protected fence",
                ));
            }
            let reserved = coordination::outcome_records(&journal.rows).any(|record| {
                if record.stage != Stage::Committed { return false; }
                matches!(&record.decision.next, Some(State::Obligation(duty)) if duty.original_request()
                    .and_then(|request| request.method.as_ref()) == Some(scope)
                    && (record.command.subject != command.subject || action == one_shot::FenceAction::Retire))
                    || record.decision.effects.iter().any(|effect|
                        matches!(effect, Effect::FinalNonAdmission(original) if original.method.as_ref() == Some(scope)))
            });
            if reserved {
                return Err(Hold::Refused(
                    "original method scope is reserved or retired",
                ));
            }
        }
        if event.request.origin.subject.kind == "E268"
            && matches!(event.command, one_shot::Command::Admit { .. })
            && !coordination::outcome_records(&journal.rows).any(|record| {
                record.stage == Stage::Committed
                && record.decision.effects.iter().any(|effect|
                    matches!(effect, Effect::Issue(request) if request.as_ref() == &event.request))
            })
        {
            return Err(Hold::Unverified("original M66-issued judgement outbox"));
        }
    }
    if let Data::Feature(event) = &command.data {
        check_feature_source(&journal.rows, &command.subject, event)?;
    }
    Ok(())
}

pub(super) fn recurring_subject(
    declaration: &obligation::Declaration,
    period: &obligation::Period,
) -> Result<QualifiedRef, Hold> {
    let key = journal::key(
        "M68",
        &(&declaration.original.subject, &period.identity.subject),
    )?;
    Ok(QualifiedRef {
        kind: "scheduled_obligation".into(),
        issuer: key.issuer,
        issued_id: key.id,
    })
}

pub(super) fn one_shot_subject(request: &obligation::Request) -> Result<QualifiedRef, Hold> {
    let key = journal::key("M68", &(&request.owner, &request.key))?;
    Ok(QualifiedRef {
        kind: "scheduled_obligation".into(),
        issuer: key.issuer,
        issued_id: key.id,
    })
}

pub(super) fn read_only(
    journal: &mut journal::Journal<'_>,
    command: &Command,
) -> Result<Option<String>, Hold> {
    if command.program != journal.program.name() {
        return Err(Hold::Conflict);
    }
    let original = match &command.data {
        Data::Forecast(event) => match event.as_ref() {
            forecast::Event::ReadOriginal(original) => Some(("M63_T14", original)),
            _ => None,
        },
        Data::Improvement(event) => match event.as_ref() {
            improvement::Event::ReadOriginal(original) => Some(("M66_T19", original)),
            _ => None,
        },
        Data::Obligation(event) => match event.as_ref() {
            obligation::Event::ReadOriginal(original) => Some(("M68_T27", original)),
            _ => None,
        },
        Data::Feature(_) => None,
    };
    let report = match &command.data {
        _ if let Some((rule, original)) = original => {
            original_read(journal, command, rule, original)?
        }
        Data::Improvement(event)
            if matches!(event.as_ref(), improvement::Event::ReadJudgement { .. }) =>
        {
            command.check()?;
            evidence::owner_read(journal, command)?;
            let (revision, state) = current(&journal.rows, Machine::Improvement, &command.subject)?;
            let Some(State::Improvement(state)) = state else {
                return Err(Hold::Unverified("original M66 intervention"));
            };
            if revision != command.expected_revision {
                return Err(Hold::Stale);
            }
            let read = decide(Some(&State::Improvement(state.clone())), command)?;
            let intent = state
                .intent
                .ok_or(Hold::Unverified("original M66 judgement intent"))?;
            let duty = intent
                .issued
                .as_ref()
                .map(|request| duty_read(&journal.rows, request, None))
                .transpose()?;
            serde_json::json!({ "row": read.row, "intent": intent, "original_duty": duty })
        }
        Data::Obligation(event) => {
            let obligation::Event::OneShot(event) = event.as_ref() else {
                return Ok(None);
            };
            let one_shot::Command::Read { supplied_admission } = &event.command else {
                return Ok(None);
            };
            command.check()?;
            one_shot::validate(&event.request)?;
            if command.subject != one_shot_subject(&event.request)? {
                return Err(Hold::Conflict);
            }
            evidence::owner_read(journal, command)?;
            duty_read(&journal.rows, &event.request, supplied_admission.as_ref())?
        }
        _ => return Ok(None),
    };
    serde_json::to_string(&report)
        .map(Some)
        .map_err(|_| Hold::Conflict)
}

fn original_read(
    journal: &mut journal::Journal<'_>,
    command: &Command,
    rule: &str,
    original: &ix_factory_contracts::identity::SubjectRevision,
) -> Result<serde_json::Value, Hold> {
    command.check()?;
    evidence::owner_read(journal, command)?;
    let machine = command.data.machine();
    let (revision, state) = current(&journal.rows, machine, &command.subject)?;
    if revision != command.expected_revision {
        return Err(Hold::Stale);
    }
    let phase = state.as_ref().map(State::name);
    let row = model::select(machine, phase, None, &command.event(), &command.actor, rule)?;
    let record = coordination::outcome_records(&journal.rows)
        .rev()
        .find(|record| {
            record.command.subject == command.subject
                && record.command.data.machine() == machine
                && &record.command.original.source == original
                && matches!(
                    record.stage,
                    Stage::Committed | Stage::Checkpointed(_) | Stage::Cursor(_)
                )
        })
        .ok_or(Hold::Unverified("exact already processed original"))?;
    Ok(serde_json::json!({ "row": row.binding.id, "phase": phase,
        "original": record.disposition()?, "outbox": record.decision.emitted }))
}

fn duty_read(
    rows: &[journal::Record],
    supplied: &obligation::Request,
    admission: Option<&ix_factory_contracts::identity::SubjectRevision>,
) -> Result<serde_json::Value, Hold> {
    let subject = one_shot_subject(supplied)?;
    let (revision, state) = current(rows, Machine::Obligation, &subject)?;
    if let Some(State::Obligation(duty)) = state {
        if duty.original_request() != Some(supplied)
            || admission.is_some_and(|received| duty.admission.as_ref() != Some(received))
        {
            return Err(Hold::Conflict);
        }
        let record = coordination::outcome_records(rows)
            .rev()
            .find(|record| {
                record.stage == Stage::Committed
                    && record.command.subject == subject
                    && record.decision.next.is_some()
            })
            .ok_or(Hold::Unverified("retained M68 owner disposition"))?;
        return Ok(
            serde_json::json!({ "disposition": "original", "subject": subject,
            "revision": revision, "duty": duty, "commit": record.disposition()?, "outbox": record.decision.emitted }),
        );
    }
    if admission.is_some() {
        return Err(Hold::Unverified("original admission unavailable"));
    }
    for record in
        coordination::outcome_records(rows).filter(|record| record.stage == Stage::Committed)
    {
        if let Some(scope) = supplied.method.as_ref()
            && let Some(State::Obligation(duty)) = &record.decision.next
            && duty
                .original_request()
                .is_some_and(|original| original.method.as_ref() == Some(scope))
        {
            return Ok(
                serde_json::json!({"disposition": "scope_reserved", "subject": record.command.subject, "original_admission": duty.admission }),
            );
        }
        if record.decision.effects.iter().any(|effect| {
            matches!(effect,
            Effect::FinalNonAdmission(original) if original.as_ref() == supplied
                || supplied.method.is_some() && original.method == supplied.method)
        }) {
            return Ok(
                serde_json::json!({"disposition": "final_nonadmission", "original_fence": record.disposition()? }),
            );
        }
    }
    Ok(serde_json::json!({"disposition": "pending_unknown"}))
}

fn bind_successor(
    journal: &mut journal::Journal<'_>,
    command: &Command,
    prior: Option<&State>,
    decision: &mut Decision,
) -> Result<(), Hold> {
    let Some(State::Obligation(duty)) = prior else {
        return Ok(());
    };
    let obligation::Mode::Recurring {
        declaration,
        period,
    } = &duty.mode
    else {
        return Ok(());
    };
    let ensure = decision
        .effects
        .iter()
        .any(|effect| matches!(effect, Effect::EnsureSuccessor(_)));
    let Data::Obligation(event) = &command.data else {
        return Ok(());
    };
    let (successor, lapsed) = match event.as_ref() {
        obligation::Event::Lapse { successor, .. }
            if decision
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::ReuseSuccessor(_))) =>
        {
            (successor.clone(), true)
        }
        _ if ensure => match coordination::ingress::attestation(journal, "Declaration", command)? {
            obligation::Recurrence::Next {
                declaration: original,
                period,
            } if original == declaration.original => (*period, false),
            obligation::Recurrence::Disabled {
                original,
                replacement,
            } if original == declaration.original
                && !replacement.enabled
                && replacement.original.subject == declaration.original.subject
                && replacement.original.revision != declaration.original.revision =>
            {
                decision
                    .effects
                    .retain(|effect| !matches!(effect, Effect::EnsureSuccessor(_)));
                return Ok(());
            }
            _ => {
                return Err(Hold::Unverified(
                    "current recurring declaration and successor",
                ));
            }
        },
        _ => return Ok(()),
    };
    if !obligation::declared(declaration, &successor)
        || successor.job != period.job
        || successor.start.domain != period.start.domain
        || successor.start.milliseconds <= period.start.milliseconds
        || successor.deadline.milliseconds <= period.deadline.milliseconds
        || successor.identity == period.identity
    {
        return Err(Hold::Unverified("exact advancing recurrence and deadline"));
    }
    let subject = recurring_subject(declaration, &successor)?;
    let (_, observed) = current(&journal.rows, Machine::Obligation, &subject)?;
    if !matches!(observed, Some(State::Obligation(next))
        if matches!(next.mode, obligation::Mode::Recurring { declaration: ref declared, period: ref stored }
            if declared == declaration && stored == &successor)
            && (!lapsed || next.phase != obligation::Phase::Scheduled))
    {
        return Err(Hold::Unverified("original newer M68 successor instance"));
    }
    for effect in &mut decision.effects {
        if matches!(effect, Effect::EnsureSuccessor(_)) {
            *effect = Effect::ReuseSuccessor(successor.identity.clone());
        }
    }
    Ok(())
}

fn check_feature_source(
    rows: &[journal::Record],
    subject: &QualifiedRef,
    event: &feature::Event,
) -> Result<(), Hold> {
    use feature::Event as F;
    let binding = match event {
        F::Duty(binding) => binding,
        F::Arm(timer) | F::Due { timer, .. } | F::SettleClock { timer, .. } => &timer.binding,
        F::Waive { settlement, .. } => &settlement.duty,
        F::CloseAccepted {
            duty_settlement, ..
        } => {
            let (_, feature) = current(rows, Machine::Feature, subject)?;
            let Some(State::Feature(feature)) = feature else {
                return Err(Hold::Stale);
            };
            if let Some(binding) = feature.duty {
                let (_, duty) = current(rows, Machine::Obligation, &binding.duty.subject)?;
                if !matches!(duty, Some(State::Obligation(duty)) if duty.phase.terminal()
                    && duty.assignment.as_ref() == Some(&binding.assignment)
                    && &duty.terminal == duty_settlement)
                {
                    return Err(Hold::Unverified("original M68 feature settlement"));
                }
            }
            return Ok(());
        }
        _ => return Ok(()),
    };
    let (_, state) = current(rows, Machine::Obligation, &binding.duty.subject)?;
    let Some(State::Obligation(duty)) = state else {
        return Err(Hold::Unverified("original Board M68 duty instance"));
    };
    if duty.assignment.as_ref() != Some(&binding.assignment)
        || duty
            .principal
            .as_ref()
            .is_none_or(|principal| principal.holder() != &binding.checker)
    {
        return Err(Hold::Unverified("matching original M68 E274 and checker"));
    }
    let records =
        || coordination::outcome_records(rows).filter(|record| record.stage == Stage::Committed);
    if !records().any(|record| {
        record.command.subject == binding.duty.subject
            && record.command.original.source == binding.assignment
            && record
                .command
                .expected_revision
                .checked_add(1)
                .is_some_and(|revision| revision.to_string() == binding.duty.revision)
            && matches!(record.decision.next, Some(State::Obligation(_)))
    }) {
        return Err(Hold::Unverified("exact original E274 assignment revision"));
    }
    match event {
        F::Arm(timer) | F::Due { timer, .. } => {
            let obligation::Mode::Recurring { period, .. } = &duty.mode else {
                return Err(Hold::Unverified(
                    "owner-declared recurring M57 feature timer",
                ));
            };
            if period.clock != timer.clock
                || period.job != timer.job
                || period.identity != timer.period
                || period.start != timer.start
                || period.deadline != timer.deadline
                || period
                    .feature_check
                    .as_ref()
                    .is_none_or(|scope| !scope.matches(timer))
            {
                return Err(Hold::Conflict);
            }
            if let F::Due {
                overdue, observed, ..
            } = event
            {
                let mut armed = false;
                let qualified = records().any(|record| {
                    if &record.command.subject == subject
                        && matches!(&record.command.data, Data::Feature(event)
                            if matches!(event.as_ref(), F::Arm(original) if original == timer))
                    { armed = true; }
                    armed && record.command.subject == binding.duty.subject
                        && record.command.original.source.subject.kind == "E248"
                        && matches!(&record.command.data, Data::Obligation(event)
                            if matches!(event.as_ref(), obligation::Event::Overdue { period: ended, at, miss }
                                if ended == period && at == observed && miss == overdue))
                        && matches!(&record.decision.next, Some(State::Obligation(ended))
                            if ended.phase == obligation::Phase::Overdue)
                });
                if !qualified
                    || duty.miss.as_ref() != Some(overdue)
                    || duty.phase != obligation::Phase::Overdue
                {
                    return Err(Hold::Unverified(
                        "exact original M68 T19 expiry after timer arm",
                    ));
                }
            }
        }
        F::Waive { settlement, .. }
            if duty.phase != obligation::Phase::Waived
                || duty.waiver.as_ref().is_none_or(|waiver| {
                    waiver.original != settlement.original_waiver
                        || waiver.reason != settlement.reason
                })
                || !records().any(|record| {
                    record.command.subject == binding.duty.subject
                        && record.disposition().as_ref() == Ok(&settlement.original_commit)
                        && matches!(&record.decision.next, Some(State::Obligation(waived))
                        if waived.phase == obligation::Phase::Waived
                        && waived.terminal.as_ref() == Some(&settlement.original_waiver))
                }) =>
        {
            return Err(Hold::Unverified(
                "exact committed M68 Waived and original E276",
            ));
        }
        F::SettleClock { settlement, .. }
            if !duty.phase.terminal() || duty.terminal.as_ref() != Some(settlement) =>
        {
            return Err(Hold::Unverified("exact M68 terminal timer disposition"));
        }
        _ => {}
    }
    Ok(())
}

fn persist(journal: &mut journal::Journal<'_>, record: Record) -> Result<(), Hold> {
    let id = record.id()?;
    coordination::append_outcome(journal, &id, record)
}

fn verify_append(
    journal: &journal::Journal<'_>,
    record: &Record,
    append: &crate::factory::log::board_facts::AppendReceipt,
) -> Result<(), Hold> {
    let mut expected = record.clone();
    expected.stage = Stage::Prepared;
    let prepared = expected.id()?;
    expected.stage = Stage::Appended(append.clone());
    let sequence = journal.position(&expected.id()?)?;
    if journal.position(&prepared)? >= sequence {
        return Err(Hold::Conflict);
    }
    append.compare(&crate::factory::log::board_facts::receipt(
        &record.command.original,
        sequence,
        &record.command.common_revision,
        &prepared,
    )?)
}

fn return_or_resume(journal: &mut journal::Journal<'_>, mut record: Record) -> Result<(), Hold> {
    record.stage = match &record.stage {
        Stage::Prepared => {
            let sequence = u64::try_from(journal.length).map_err(|_| Hold::Conflict)?;
            let receipt = crate::factory::log::board_facts::receipt(
                &record.command.original,
                sequence,
                &record.command.common_revision,
                &record.id()?,
            )?;
            Stage::Appended(receipt)
        }
        Stage::Appended(append) => {
            verify_append(journal, &record, append)?;
            let (revision, _) = current(
                &journal.rows,
                record.command.data.machine(),
                &record.command.subject,
            )?;
            if revision != record.command.expected_revision {
                return Err(Hold::Stale);
            }
            Stage::Committed
        }
        Stage::Committed
            if record
                .decision
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::Append | Effect::Issue(_))) =>
        {
            let append = coordination::outcome_records(&journal.rows)
                .find_map(|prior| match &prior.stage {
                    Stage::Appended(append)
                        if prior.operation == record.operation
                            && prior.command == record.command
                            && prior.decision == record.decision
                            && prior.authorities == record.authorities =>
                    {
                        Some(append.clone())
                    }
                    _ => None,
                })
                .ok_or(Hold::Unverified("original M55 E240 before disposition"))?;
            verify_append(journal, &record, &append)?;
            let disposition = record.id()?;
            if journal.position(&disposition)? <= append.sequence() {
                return Err(Hold::Conflict);
            }
            Stage::Checkpointed(Checkpoint {
                append,
                disposition,
            })
        }
        Stage::Checkpointed(checkpoint) => {
            verify_append(journal, &record, &checkpoint.append)?;
            if journal.position(&checkpoint.disposition)? <= checkpoint.append.sequence()
                || journal.position(&record.id()?)? <= journal.position(&checkpoint.disposition)?
            {
                return Err(Hold::Conflict);
            }
            let pending = coordination::outcome_records(&journal.rows).any(|previous| {
                matches!(&previous.stage, Stage::Appended(append)
                    if append.sequence() < checkpoint.append.sequence())
                    && !coordination::outcome_records(&journal.rows).any(|candidate| {
                        candidate.operation == previous.operation
                            && matches!(&candidate.stage, Stage::Checkpointed(_) | Stage::Cursor(_))
                    })
            });
            if pending {
                return Err(Hold::Unverified("contiguous M55 disposition prefix"));
            }
            Stage::Cursor(checkpoint.clone())
        }
        Stage::Committed | Stage::Cursor(_) => return Ok(()),
    };
    persist(journal, record)
}

fn convert_forecast(effect: forecast::Effect) -> Effect {
    match effect {
        forecast::Effect::Append => Effect::Append,
        forecast::Effect::Conflict => Effect::Conflict,
        forecast::Effect::Divergence => Effect::Reconcile,
        forecast::Effect::HorizonMiss => Effect::ObserveMiss,
        forecast::Effect::Resume(cut) => Effect::Resume(cut),
        forecast::Effect::Late => Effect::Late,
        forecast::Effect::Missing(reason) => Effect::Held(reason.into()),
    }
}

fn convert_improvement(effect: improvement::Effect) -> Effect {
    match effect {
        improvement::Effect::Append => Effect::Append,
        improvement::Effect::Conflict => Effect::Conflict,
        improvement::Effect::Issue(request) => Effect::Issue(request),
        improvement::Effect::Refused(reason) => Effect::Held(reason.into()),
        improvement::Effect::Late => Effect::Late,
        improvement::Effect::Recover => Effect::Reconcile,
    }
}

fn convert_duty(effect: obligation::Effect) -> Effect {
    match effect {
        obligation::Effect::Assign(principal) => Effect::Assign(principal),
        obligation::Effect::Miss(source) => Effect::Miss(source),
        obligation::Effect::WithdrawMiss(source) => Effect::WithdrawMiss(source),
        obligation::Effect::Successor(source) => Effect::EnsureSuccessor(source),
        obligation::Effect::BindExistingSuccessor(source) => Effect::ReuseSuccessor(source),
        obligation::Effect::RetireClock(source) => Effect::RetireClock(source),
        obligation::Effect::Settle(source) => Effect::Settle(source),
        obligation::Effect::FinalNonAdmission(request) => Effect::FinalNonAdmission(request),
        obligation::Effect::Refused(reason) => Effect::Held(reason.into()),
        obligation::Effect::Late => Effect::Late,
    }
}

fn decide(prior: Option<&State>, command: &Command) -> Result<Decision, Hold> {
    let source = &command.original.source;
    let (rule, next, effects) = match (prior, &command.data) {
        (None | Some(State::Forecast(_)), Data::Forecast(event)) => {
            let state = prior.and_then(|value| {
                if let State::Forecast(state) = value {
                    Some(state.as_ref())
                } else {
                    None
                }
            });
            let step = forecast::transition(state, event, &command.original)?;
            (
                step.rule,
                step.state.map(|next| State::Forecast(Box::new(next))),
                step.effect.into_iter().map(convert_forecast).collect(),
            )
        }
        (None | Some(State::Improvement(_)), Data::Improvement(event)) => {
            let state = prior.and_then(|value| {
                if let State::Improvement(state) = value {
                    Some(state.as_ref())
                } else {
                    None
                }
            });
            let step = improvement::transition(state, event, source)?;
            (
                step.rule,
                step.state.map(|next| State::Improvement(Box::new(next))),
                step.effect.into_iter().map(convert_improvement).collect(),
            )
        }
        (None | Some(State::Obligation(_)), Data::Obligation(event)) => {
            let state = prior.and_then(|value| {
                if let State::Obligation(state) = value {
                    Some(state.as_ref())
                } else {
                    None
                }
            });
            let step = obligation::transition(state, event, source)?;
            (
                step.rule,
                step.state.map(|next| State::Obligation(Box::new(next))),
                step.effects.into_iter().map(convert_duty).collect(),
            )
        }
        (None | Some(State::Feature(_)), Data::Feature(event)) => {
            let state = prior.and_then(|value| {
                if let State::Feature(state) = value {
                    Some(state.as_ref())
                } else {
                    None
                }
            });
            let step = feature::transition(state, event, source)?;
            (
                step.rule,
                Some(State::Feature(Box::new(step.next))),
                Vec::new(),
            )
        }
        _ => return Err(Hold::Conflict),
    };
    if matches!(rule, "found" | "settle-clock") {
        return Ok(Decision {
            row: rule.into(),
            next,
            effects,
            emitted: Vec::new(),
        });
    }
    let row = model::select(
        command.data.machine(),
        prior.map(State::name),
        next.as_ref().map(State::name),
        &command.event(),
        &command.actor,
        rule,
    )?;
    let emitted = row
        .binding
        .emitted_events
        .iter()
        .filter(|name| !name.ends_with("/E211") || effects.contains(&Effect::Reconcile))
        .map(|kind| {
            Ok(Emission {
                kind: kind.clone(),
                original: journal::key("Board-outbox", &(&source.subject, kind, &command.subject))?,
            })
        })
        .collect::<Result<_, Hold>>()?;
    Ok(Decision {
        row: row.binding.id.clone(),
        next,
        effects,
        emitted,
    })
}

#[derive(Serialize)]
struct Status {
    revision: u64,
    phase: Option<&'static str>,
    stage: Stage,
    row: String,
    original: Option<ix_factory_contracts::identity::SubjectRevision>,
    emitted: Vec<Emission>,
    effects: Vec<Effect>,
}

/// Advance one original command selected by its exact Board subject.
pub(crate) fn advance(program: &str, machine: Machine, selector: &str) -> Result<String, Hold> {
    advance_selected(program, machine, Some(selector), Mode::Reconcile)
}

/// Select the exact owner-retained original when the command has no manual override.
pub(crate) fn advance_declared(program: &str, machine: Machine) -> Result<String, Hold> {
    advance_selected(program, machine, None, Mode::Issue)
}

/// Submit the original artifact selected for this exact duty.
pub(crate) fn submit(program: &str, instance: &str) -> Result<String, Hold> {
    advance_selected(
        program,
        Machine::Obligation,
        Some(instance),
        Mode::Submission,
    )
}

#[derive(Clone, Copy)]
enum Mode {
    Reconcile,
    Issue,
    Submission,
}
impl Mode {
    fn admits(self, data: &Data) -> bool {
        match (self, data) {
            (Self::Reconcile, _) => true,
            (Self::Issue, Data::Forecast(event)) => {
                matches!(event.as_ref(), forecast::Event::Issue(_))
            }
            (Self::Issue, Data::Improvement(event)) => matches!(
                event.as_ref(),
                improvement::Event::Propose(_) | improvement::Event::Apply(_)
            ),
            (Self::Submission, Data::Obligation(event)) => matches!(
                event.as_ref(),
                obligation::Event::Submit(_) | obligation::Event::SubmitAssessment(_)
            ),
            _ => false,
        }
    }
}

fn advance_selected(
    program: &str,
    machine: Machine,
    selector: Option<&str>,
    mode: Mode,
) -> Result<String, Hold> {
    let mut store = connect(program)?;
    let selected = program_registry::fetch(&mut store, program)
        .map_err(|_| Hold::Unverified("original program scope"))?;
    let mut journal = journal::Journal::recover(&mut store, &selected)?;
    let declared;
    let selector = match selector {
        Some(id) => id,
        None => {
            declared = coordination::ingress::outcome_subject(&mut journal, machine)?;
            &declared
        }
    };
    let scope = read_scope(program, machine, selector)?;
    evidence::native_read(&mut journal, &scope)?;
    let pending = coordination::outcome_records(&journal.rows)
        .rev()
        .find(|record| record.accepts(machine, selector))
        .cloned();
    if let Some(record) = pending.filter(|record| record.needs_resume()) {
        if !mode.admits(&record.command.data) {
            return Err(Hold::Refused("owner step outside the command mode"));
        }
        return_or_resume(&mut journal, record)?;
    } else {
        let command = coordination::ingress::outcome_command(&mut journal, machine, selector)?;
        if !mode.admits(&command.data) {
            return Err(Hold::Refused("owner step outside the command mode"));
        }
        if let Some(report) = read_only(&mut journal, &command)? {
            return Ok(report);
        }
        let before = journal.program.revision();
        apply(&mut journal, command)?;
        if before != journal.program.revision()
            && !coordination::outcome_records(&journal.rows)
                .any(|record| record.accepts(machine, selector))
        {
            return Ok(
                r#"{"stage":"planned_handoff","disposition":"pending_feature_decision"}"#.into(),
            );
        }
    }
    status(&journal.rows, machine, selector)
}

/// Read only the duty subjects permitted by the installed role view.
pub(crate) fn list_duties(program: &str, role: Option<&str>) -> Result<(String, bool), Hold> {
    let mut store = connect(program)?;
    let selected = program_registry::fetch(&mut store, program)
        .map_err(|_| Hold::Unverified("original program scope"))?;
    let mut journal = journal::Journal::recover(&mut store, &selected)?;
    let lookup = format!("obligations/{}", role.unwrap_or("*"));
    evidence::native_read(
        &mut journal,
        &read_scope(program, Machine::Obligation, &lookup)?,
    )?;
    let subjects: std::collections::BTreeSet<_> = coordination::outcome_records(&journal.rows)
        .filter(|record| record.command.data.machine() == Machine::Obligation)
        .map(|record| &record.command.subject)
        .collect();
    if subjects.len() > 256 {
        return Err(Hold::Refused("scoped duty view exceeded its bound"));
    }
    let mut display = Vec::new();
    let mut all_done = true;
    for subject in subjects {
        let (revision, state) = current(&journal.rows, Machine::Obligation, subject)?;
        if let Some(State::Obligation(duty)) = state
            && role.is_none_or(|role| role == duty.definition().role.subject.issued_id)
        {
            let done = matches!(
                duty.phase,
                obligation::Phase::Accepted | obligation::Phase::Closed
            ) && duty.acceptance.is_some();
            all_done &= done;
            display.push((subject, revision, duty.phase, done));
        }
    }
    serde_json::to_string(&display)
        .map(|report| (report, all_done && !display.is_empty()))
        .map_err(|_| Hold::Conflict)
}

/// Read one retained outcome without changing its authority or custody.
pub(crate) fn inspect(program: &str, machine: Machine, selector: &str) -> Result<String, Hold> {
    let mut store = connect(program)?;
    let selected = program_registry::fetch(&mut store, program)
        .map_err(|_| Hold::Unverified("original program scope"))?;
    let mut journal = journal::Journal::recover(&mut store, &selected)?;
    evidence::native_read(&mut journal, &read_scope(program, machine, selector)?)?;
    status(&journal.rows, machine, selector)
}

fn connect(program: &str) -> Result<crate::program_store::RelayStore, Hold> {
    use crate::source::operation::{Port, board_timeout};
    let timeout = board_timeout(Port::BoardProgramRead)
        .map_err(|_| Hold::Unverified("Board owner operation budget"))?;
    program_registry::connect_within(timeout)
        .map(|store| store.for_board(program))
        .map_err(|_| Hold::Unverified("Board program store"))
}

fn read_scope(program: &str, machine: Machine, subject: &str) -> Result<ReadScope, Hold> {
    Ok(ReadScope {
        program: program.into(),
        machine,
        subject: subject.into(),
        caller: program_registry::caller_address()
            .map_err(|_| Hold::Unverified("verified Board caller"))?,
    })
}

pub(super) fn status(
    rows: &[journal::Record],
    machine: Machine,
    selector: &str,
) -> Result<String, Hold> {
    let record = coordination::outcome_records(rows)
        .rev()
        .find(|record| record.accepts(machine, selector))
        .ok_or(Hold::Unverified("exact original Board decision"))?;
    let (revision, phase) = current(rows, machine, &record.command.subject)?;
    let committed = matches!(
        record.stage,
        Stage::Committed | Stage::Checkpointed(_) | Stage::Cursor(_)
    );
    serde_json::to_string(&Status {
        revision,
        phase: phase.as_ref().map(State::name),
        stage: record.stage.clone(),
        row: record.decision.row.clone(),
        original: if committed {
            Some(record.disposition()?)
        } else {
            None
        },
        emitted: if committed {
            record.decision.emitted.clone()
        } else {
            Vec::new()
        },
        effects: if committed {
            record.decision.effects.clone()
        } else {
            Vec::new()
        },
    })
    .map_err(|_| Hold::Conflict)
}
