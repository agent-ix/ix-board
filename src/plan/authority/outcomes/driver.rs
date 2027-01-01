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
    operation: &Original,
    command: Command,
) -> Result<(), Hold> {
    command.check()?;
    if command.program != journal.program.name() {
        return Err(Hold::Conflict);
    }
    let same = |record: &&Record| {
        record.command.original.source.subject == command.original.source.subject
    };
    let original = coordination::outcome_records(&journal.rows)
        .rev()
        .find(same)
        .cloned();
    if let Some(prior) = original {
        if prior.command != command || prior.operation != *operation {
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
    let decision = decide(state.as_ref(), &command)?;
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
        operation: operation.clone(),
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
        && let obligation::Event::OneShot(event) = event.as_ref()
    {
        let key = journal::key("M68", &(&event.request.owner, &event.request.key))?;
        if command.subject.kind != "scheduled_obligation" || command.subject.issued_id != key.id {
            return Err(Hold::Refused("exact original duty key"));
        }
        if let Some(scope) = &event.request.method
            && let Some(action) = match event.command {
                one_shot::Command::Admit { .. } => Some(one_shot::FenceAction::Admit),
                one_shot::Command::RetireUnadmitted => Some(one_shot::FenceAction::Retire),
                _ => None,
            }
        {
            let fence: one_shot::MethodFence =
                coordination::ingress::attestation(journal, "Methods", command)?;
            if fence.scope != *scope
                || fence.action != action
                || fence.original_cut != event.request.origin
            {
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
        check_feature_source(&journal.rows, event)?;
    }
    Ok(())
}

fn check_feature_source(rows: &[journal::Record], event: &feature::Event) -> Result<(), Hold> {
    use feature::Event as F;
    let binding = match event {
        F::Duty(binding) => binding,
        F::Arm(timer) | F::Due { timer, .. } | F::SettleClock { timer, .. } => &timer.binding,
        F::Waive { settlement, .. } => &settlement.duty,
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
    match event {
        F::Arm(timer) | F::Due { timer, .. } => {
            let obligation::Mode::Recurring { period, .. } = &duty.mode else {
                return Err(Hold::Unverified(
                    "owner-declared recurring M57 feature timer",
                ));
            };
            if period.clock != timer.clock
                || period.identity != timer.period
                || period.deadline != timer.deadline
            {
                return Err(Hold::Conflict);
            }
            if let F::Due { overdue, .. } = event
                && (duty.miss.as_ref() != Some(overdue) || duty.phase != obligation::Phase::Overdue)
            {
                return Err(Hold::Unverified(
                    "exact original M68 T19 expiry disposition",
                ));
            }
        }
        F::Waive { settlement, .. }
            if duty.phase != obligation::Phase::Waived
                || duty.waiver.as_ref().is_none_or(|waiver| {
                    waiver.original != settlement.original_waiver
                        || waiver.reason != settlement.reason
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
        let (operation, command) =
            coordination::ingress::outcome_command(&mut journal, machine, selector)?;
        if !mode.admits(&command.data) {
            return Err(Hold::Refused("owner step outside the command mode"));
        }
        let before = journal.program.revision();
        apply(&mut journal, &operation, command)?;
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
    serde_json::to_string(&Status {
        revision,
        phase: phase.as_ref().map(State::name),
        stage: record.stage.clone(),
        row: record.decision.row.clone(),
    })
    .map_err(|_| Hold::Conflict)
}
