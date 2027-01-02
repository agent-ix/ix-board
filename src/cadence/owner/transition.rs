// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Closed M57 guard selection, with independently captured run and control terms.
use super::*;
use ix_factory_contracts::operations::cadence::*;
use ix_factory_contracts::operations::cadence::{Action as JobAction, Record as JobRecord};
use ix_factory_contracts::operations::{Action, Record};
use ix_trace_rs::implements;

#[implements("FR-1693-AC-1")]
fn declaration(d: &Declaration) -> bool {
    d.job.validate().is_ok()
        && d.owner.validate().is_ok()
        && !d.hosts.is_empty()
        && d.hosts.iter().all(|h| h.validate().is_ok())
        && d.hosts
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
            == d.hosts.len()
        && d.interval > 0
        && d.deadline_bound > 0
        && d.claim_bound > 0
        && d.execution_bound > 0
        && d.receipt_kind.validate().is_ok()
        && !d.command.is_empty()
        && d.command.iter().all(|s| !s.is_empty() && !s.contains('\0'))
}
fn result(
    c: &Command,
    q: &Qualified,
    row: u16,
    r: Option<JobRecord>,
    refusal: Option<Refusal>,
    events: &[&str],
) -> Result<Decision, Refusal> {
    output(
        c,
        q,
        row,
        r.map(|record| Record::Cadence(Box::new(record))),
        refusal,
        events,
        vec![],
    )
}
#[implements("FR-1693-AC-3")]
fn due(r: &JobRecord) -> Result<&Due, Refusal> {
    let id = r.current_due.as_ref().ok_or(Refusal::UnknownEvidence)?;
    r.dues
        .iter()
        .find(|d| &d.id == id)
        .ok_or(Refusal::UnknownEvidence)
}
#[implements("FR-1693-AC-1", "FR-1693-AC-3")]
fn live(r: &JobRecord) -> bool {
    matches!(r.state, State::Claimed | State::Running)
}
#[implements("FR-1693-AC-1")]
fn matching(
    r: &JobRecord,
    run: &ix_factory_contracts::identity::QualifiedRef,
    claim: &ix_factory_contracts::identity::QualifiedRef,
) -> bool {
    r.run
        .as_ref()
        .is_some_and(|v| &v.id == run && &v.claim == claim)
}
#[implements("FR-1693-AC-3")]
fn retry(r: &JobRecord) -> bool {
    r.run
        .as_ref()
        .is_some_and(|v| v.attempt <= v.declaration.retries)
}
#[implements("FR-1693-AC-3")]
fn completed_projection(r: &JobRecord, failed: bool) -> State {
    if !r.enabled {
        State::Disabled
    } else if failed && retry(r) {
        State::Due
    } else {
        State::NotDue
    }
}

#[implements("FR-1693-AC-1", "FR-1693-AC-3")]
pub(super) fn select(
    c: &Command,
    old: Option<&JobRecord>,
    q: &Qualified,
) -> Result<Decision, Refusal> {
    let Action::Cadence(action) = &c.action else {
        return Err(Refusal::WrongScope);
    };
    let action = action.as_ref();
    if let JobAction::Declare { declaration: d } = action {
        let authorized = q.authority(c, Capability::DeclareJob);
        let sourced = q.fact(|f| {
            if let Fact::Job(v) = f {
                Some(v.as_ref())
            } else {
                None
            }
        });
        if authorized.is_err()
            || sourced != Ok(d)
            || d.owner != c.actor
            || !declaration(d)
            || d.job.subject != c.subject
        {
            return result(
                c,
                q,
                2,
                old.cloned(),
                Some(Refusal::InvalidDeclaration),
                &[],
            );
        }
        if let Some(old) = old {
            if d.job.revision == old.declaration.job.revision {
                return result(
                    c,
                    q,
                    29,
                    Some(old.clone()),
                    Some(Refusal::StaleRevision),
                    &[],
                );
            }
            if !matches!(
                old.state,
                State::Scheduled | State::NotDue | State::Disabled
            ) {
                return Err(Refusal::WrongPhase);
            }
            let mut r = old.clone();
            r.declaration = d.clone();
            return result(c, q, 3, Some(r), None, &[]);
        }
        return result(
            c,
            q,
            1,
            Some(JobRecord {
                declaration: d.clone(),
                state: State::Scheduled,
                enabled: true,
                control_revision: c.revision + 1,
                dues: vec![],
                current_due: None,
                run: None,
                completions: vec![],
                deferral: None,
                missed: vec![],
            }),
            None,
            &[],
        );
    }
    let mut r = old.cloned().ok_or(Refusal::WrongPhase)?;
    match action {
        JobAction::Declare { .. } => Err(Refusal::WrongPhase),
        JobAction::EvaluateDue | JobAction::SuccessorDue => {
            let e = q.fact(|f| {
                if let Fact::Due(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if matches!(e, DueEvaluation::Unknown { .. }) {
                q.authority(c, Capability::NativeHandle)?;
                return result(c, q, 5, Some(r), Some(Refusal::UnknownEvidence), &["E464"]);
            }
            q.authority(c, Capability::Schedule)?;
            let DueEvaluation::Window {
                due: d,
                previous_receipt,
                observed,
            } = e
            else {
                return Err(Refusal::WrongScope);
            };
            let successor = matches!(action, JobAction::SuccessorDue);
            if !r.enabled
                || live(&r)
                || (!successor && !matches!(r.state, State::Scheduled | State::NotDue))
                || (successor && r.state != State::Overdue)
            {
                return Err(Refusal::WrongPhase);
            }
            if d.schedule != r.declaration.job
                || d.control_revision != r.control_revision
                || d.due_at > *observed
                || d.clock.observed != *observed
                || !clock_valid(&d.clock)
                || d.clock.deadline
                    != d.due_at
                        .checked_add(r.declaration.deadline_bound)
                        .ok_or(Refusal::Conflict)?
                || r.dues.iter().any(|v| {
                    v.id == d.id
                        || v.period == d.period
                        || v.event == d.event
                        || v.outbox == d.outbox
                })
            {
                return Err(Refusal::Conflict);
            }
            let expected = r.completions.last().and_then(|v| v.receipt.as_ref());
            if previous_receipt.as_ref() != expected {
                return Err(Refusal::WrongScope);
            }
            if successor {
                let previous = due(&r)?.clone();
                if d.prior.as_ref() != Some(&previous.period) || d.due_at <= previous.due_at {
                    return Err(Refusal::WrongScope);
                }
                r.missed.push(previous.period);
            } else if d.prior.is_some() {
                return Err(Refusal::WrongScope);
            }
            r.current_due = Some(d.id.clone());
            r.dues.push(d.clone());
            r.state = State::Due;
            r.run = None;
            r.deferral = None;
            let mut decision = result(
                c,
                q,
                if successor { 12 } else { 4 },
                Some(r),
                None,
                &["E244"],
            )?;
            decision.publications[0].id = d.event.clone();
            Ok(decision)
        }
        JobAction::RecoverDue => {
            q.authority(c, Capability::NativeHandle)?;
            let DueEvaluation::Original {
                due: d,
                publication,
            } = q.fact(|f| {
                if let Fact::Due(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?
            else {
                return Err(Refusal::UnknownEvidence);
            };
            if !r.dues.contains(d) {
                return Err(Refusal::WrongScope);
            }
            let settled_success = r.run.as_ref().is_some_and(|run| {
                run.due == *d
                    && r.completions.iter().any(|completion| {
                        completion.run == run.id
                            && completion.claim == run.claim
                            && completion.outcome == RunOutcome::Succeeded
                    })
            });
            if !settled_success
                && r.current_due.as_ref() == Some(&d.id)
                && r.enabled
                && !live(&r)
                && matches!(
                    r.state,
                    State::Scheduled | State::NotDue | State::Deferred | State::Overdue
                )
            {
                r.state = State::Due
            }
            let events = if publication.is_none() {
                vec!["E244"]
            } else {
                vec![]
            };
            let mut decision = result(c, q, 26, Some(r), None, &events)?;
            if let Some(p) = decision.publications.first_mut() {
                p.id = d.event.clone();
            }
            Ok(decision)
        }
        JobAction::RetryDue => {
            q.authority(c, Capability::Schedule)?;
            if r.state != State::Deferred || !r.enabled || live(&r) {
                return Err(Refusal::WrongPhase);
            }
            let original = r.deferral.as_ref().ok_or(Refusal::UnknownEvidence)?;
            let read = q.fact(|f| {
                if let Fact::Deferral(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if original.due != read.due
                || original.cause != read.cause
                || !same_clock(&original.retry, &read.retry)
                || read.retry.observed < original.retry.deadline
                || original.due != due(&r)?.id
            {
                return Err(Refusal::WrongScope);
            }
            let DueEvaluation::Original { due: d, .. } = q.fact(|f| {
                if let Fact::Due(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?
            else {
                return Err(Refusal::UnknownEvidence);
            };
            if due(&r)? != d {
                return Err(Refusal::WrongScope);
            }
            r.state = State::Due;
            result(c, q, 9, Some(r), None, &[])
        }
        JobAction::Claim { run } => {
            let run = run.as_ref();
            q.authority(c, Capability::Schedule)?;
            if live(&r) {
                return result(c, q, 7, Some(r), Some(Refusal::AlreadyClaimed), &[]);
            }
            if !r.enabled || !matches!(r.state, State::Due | State::Overdue) {
                return Err(Refusal::WrongPhase);
            }
            let sourced = q.fact(|f| {
                if let Fact::Run(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if sourced != run {
                return result(c, q, 7, Some(r), Some(Refusal::AlreadyClaimed), &[]);
            }
            run.id.validate().map_err(|_| Refusal::WrongScope)?;
            run.claim.validate().map_err(|_| Refusal::WrongScope)?;
            run.worker.validate().map_err(|_| Refusal::WrongScope)?;
            let attempt = r
                .run
                .as_ref()
                .map_or(Some(1), |r| r.attempt.checked_add(1))
                .ok_or(Refusal::Conflict)?;
            if sourced != run
                || run.due != *due(&r)?
                || run.declaration != r.declaration
                || run.attempt != attempt
                || !clock_valid(&run.start_clock)
                || !clock_valid(&run.execution_clock)
                || run.start_clock.domain != run.due.clock.domain
                || run.execution_clock.domain != run.due.clock.domain
                || run.start_clock.deadline
                    != run
                        .start_clock
                        .observed
                        .checked_add(run.declaration.claim_bound)
                        .ok_or(Refusal::Conflict)?
                || run.execution_clock.deadline
                    != run
                        .execution_clock
                        .observed
                        .checked_add(run.declaration.execution_bound)
                        .ok_or(Refusal::Conflict)?
            {
                return Err(Refusal::WrongScope);
            }
            let row = if r.state == State::Overdue { 11 } else { 6 };
            r.run = Some(run.clone());
            r.state = State::Claimed;
            result(c, q, row, Some(r), None, &["E245"])
        }
        JobAction::Defer => {
            q.authority(c, Capability::Schedule)?;
            if r.state != State::Due || !r.enabled {
                return Err(Refusal::WrongPhase);
            }
            let d = q.fact(|f| {
                if let Fact::Deferral(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if d.due != due(&r)?.id
                || !clock_valid(&d.retry)
                || d.retry.deadline <= d.retry.observed
            {
                return Err(Refusal::WrongScope);
            }
            r.deferral = Some(d.clone());
            r.state = State::Deferred;
            result(c, q, 8, Some(r), None, &["E460"])
        }
        JobAction::Overdue => {
            q.authority(c, Capability::Schedule)?;
            let clock = q.fact(|f| {
                if let Fact::Clock(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if !matches!(r.state, State::Due | State::Failed) || !r.enabled {
                return Err(Refusal::WrongPhase);
            }
            if !same_clock(&due(&r)?.clock, clock) || clock.observed < clock.deadline {
                return Err(Refusal::UnknownEvidence);
            }
            let failed = r
                .completions
                .last()
                .is_some_and(|receipt| receipt.outcome != RunOutcome::Succeeded);
            let row = if r.state == State::Failed || failed {
                22
            } else {
                10
            };
            r.state = State::Overdue;
            result(c, q, row, Some(r), None, &["E248"])
        }
        JobAction::Start { run, claim } => {
            q.authority(c, Capability::NativeHandle)?;
            if !matching(&r, run, claim) {
                return result(c, q, 21, Some(r), Some(Refusal::StaleRun), &[]);
            }
            if r.state == State::Running {
                return result(c, q, 20, Some(r), None, &[]);
            }
            if r.state != State::Claimed {
                return Err(Refusal::WrongPhase);
            }
            let sourced = q.fact(|f| {
                if let Fact::Run(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if r.run.as_ref() != Some(sourced) {
                return Err(Refusal::WrongScope);
            }
            r.state = State::Running;
            result(c, q, 13, Some(r), None, &["E246"])
        }
        JobAction::Finish { completion } => {
            q.authority(c, Capability::NativeHandle)?;
            if r.completions.contains(completion) {
                let worker_replay = r.state == State::Running
                    && r.run.as_ref().is_some_and(|run| run.worker == c.actor);
                return result(
                    c,
                    q,
                    if worker_replay { 20 } else { 28 },
                    Some(r),
                    None,
                    &[],
                );
            }
            if !matching(&r, &completion.run, &completion.claim) {
                return result(c, q, 21, Some(r), Some(Refusal::StaleRun), &[]);
            }
            if r.state != State::Running {
                return Err(Refusal::WrongPhase);
            }
            if q.fact(|f| {
                if let Fact::Completion(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })? != completion
            {
                return Err(Refusal::WrongScope);
            }
            let kind = &r
                .run
                .as_ref()
                .ok_or(Refusal::UnknownEvidence)?
                .declaration
                .receipt_kind;
            let valid = completion
                .receipt
                .as_ref()
                .is_some_and(|receipt| receipt.validate().is_ok())
                && &completion.receipt_kind == kind;
            let row = match completion.outcome {
                RunOutcome::Succeeded if valid => 15,
                RunOutcome::Succeeded => 16,
                _ => 17,
            };
            r.completions.push(completion.clone());
            r.state = if row == 15 {
                State::Succeeded
            } else {
                State::Failed
            };
            result(c, q, row, Some(r), None, &["E247"])
        }
        JobAction::Lost => {
            q.authority(c, Capability::Supervise)?;
            if !live(&r) {
                return Err(Refusal::WrongPhase);
            }
            let loss = q.fact(|f| {
                if let Fact::Supervisor(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if !matching(&r, &loss.run, &loss.claim) {
                return Err(Refusal::StaleRun);
            }
            let run = r.run.as_ref().ok_or(Refusal::UnknownEvidence)?;
            let clock = if r.state == State::Claimed {
                &run.start_clock
            } else {
                &run.execution_clock
            };
            if !same_clock(clock, &loss.clock)
                || loss.clock.observed < clock.deadline
                || loss.state != WorkerState::Gone
            {
                return result(c, q, 19, Some(r), Some(Refusal::UnknownEvidence), &["E464"]);
            }
            let row = if r.state == State::Claimed { 14 } else { 18 };
            r.state = if row == 14 {
                if r.enabled {
                    State::Due
                } else {
                    State::Disabled
                }
            } else {
                State::Failed
            };
            result(c, q, row, Some(r), None, &["E462"])
        }
        JobAction::Control { enabled } => {
            if q.authority(c, Capability::ControlJob).is_err() {
                return result(c, q, 25, Some(r), Some(Refusal::Unauthorized), &[]);
            }
            let row = if *enabled {
                if r.state != State::Disabled {
                    return Err(Refusal::WrongPhase);
                }
                24
            } else if live(&r) {
                27
            } else {
                23
            };
            r.enabled = *enabled;
            r.control_revision = c.revision + 1;
            if !live(&r) {
                r.state = if *enabled {
                    State::Scheduled
                } else {
                    State::Disabled
                }
            }
            result(c, q, row, Some(r), None, &["E461"])
        }
        JobAction::ProjectCompletion => {
            q.authority(c, Capability::Schedule)?;
            let failed = match r.state {
                State::Succeeded => false,
                State::Failed => true,
                _ => return Err(Refusal::WrongPhase),
            };
            r.state = completed_projection(&r, failed);
            result(c, q, if failed { 31 } else { 30 }, Some(r), None, &[])
        }
    }
}
