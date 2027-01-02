// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Closed exact-period measurement and immutable target publication selection.
use super::*;
use crate::cadence::owner::{
    self, Capability, Command, Decision, Effect, Fact, Qualified, Refusal,
};
use ix_factory_contracts::{
    Validate,
    operations::{Action as Operation, Record as OwnerRecord},
};
use ix_trace_rs::implements;
use serde::Serialize;
use std::collections::BTreeSet;

fn result(
    c: &Command,
    q: &Qualified,
    row: u16,
    r: Option<Record>,
    refusal: Option<Refusal>,
    events: &[&str],
    effects: Vec<Effect>,
) -> Result<Decision, Refusal> {
    owner::output(
        c,
        q,
        row,
        r.map(|record| OwnerRecord::Measurement(Box::new(record))),
        refusal,
        events,
        effects,
    )
}
#[implements("FR-1695-AC-1")]
fn valid(d: &Declaration) -> bool {
    d.job.validate().is_ok()
        && d.series.validate().is_ok()
        && d.owner.validate().is_ok()
        && d.target.validate().is_ok()
        && !d.producers.is_empty()
        && !d.required.is_empty()
        && d.starts_at < d.ends_at
        && d.ends_at <= d.expires_at
        && !d.domain.is_empty()
        && d.required.iter().collect::<BTreeSet<_>>().len() == d.required.len()
        && d.producers.iter().all(|v| v.validate().is_ok())
}
#[implements("FR-1695-AC-1")]
fn claim(c: &Command, q: &Qualified, r: &Record) -> Result<Claim, Refusal> {
    q.authority(c, Capability::Collect)?;
    let v = q.fact(|f| {
        if let Fact::MeasurementClaim(v) = f {
            Some(v.as_ref())
        } else {
            None
        }
    })?;
    if v.series != r.declaration.series
        || v.run.declaration.job != r.declaration.job
        || v.run.due.schedule != r.declaration.job
        || v.run.due.period != r.declaration.period
        || v.run.worker != c.actor
    {
        return Err(Refusal::WrongScope);
    }
    if r.claim.as_ref().is_some_and(|old| old != v) {
        return Err(Refusal::AlreadyClaimed);
    }
    Ok(v.clone())
}
#[implements("FR-1695-AC-2", "FR-1695-AC-3")]
fn seal(r: &mut Record, revision: u64) {
    r.gaps = r
        .declaration
        .required
        .iter()
        .filter(|source| !r.samples.iter().any(|s| &s.source == *source))
        .cloned()
        .collect();
    let complete = r.gaps.is_empty();
    r.coverage = Some(if complete {
        Coverage::Complete
    } else {
        Coverage::Partial
    });
    r.state = if complete {
        State::Complete
    } else {
        State::Partial
    };
    r.sealed_revision = Some(revision);
    r.sealed_cut = Some(ix_factory_contracts::identity::SubjectRevision {
        subject: r.declaration.period.clone(),
        revision: revision.to_string(),
    });
}

#[derive(Serialize)]
struct Rendered<'a> {
    series: &'a ix_factory_contracts::identity::SubjectRevision,
    period: &'a ix_factory_contracts::identity::QualifiedRef,
    sealed_revision: u64,
    cut: &'a ix_factory_contracts::identity::SubjectRevision,
    collected_at: u64,
    expires_at: u64,
    coverage: Coverage,
    gaps: &'a [Source],
    samples: &'a [Sample],
}

/// Canonical immutable payload represented by an M64 publication attempt.
#[implements("FR-1695-AC-3")]
pub(crate) fn rendered_payload(attempt: &Attempt) -> Result<Vec<u8>, Refusal> {
    serde_json::to_vec(&Rendered {
        series: &attempt.series,
        period: &attempt.period,
        sealed_revision: attempt.sealed_revision,
        cut: &attempt.cut,
        collected_at: attempt.collected_at,
        expires_at: attempt.expires_at,
        coverage: attempt.coverage,
        gaps: &attempt.gaps,
        samples: &attempt.samples,
    })
    .map_err(|_| Refusal::UnknownEvidence)
}
#[implements("FR-1695-AC-1", "FR-1695-AC-2", "FR-1695-AC-3")]
pub(crate) fn select(
    c: &Command,
    old: Option<&Record>,
    q: &Qualified,
) -> Result<Decision, Refusal> {
    let Operation::Measurement(action) = &c.action else {
        return Err(Refusal::WrongScope);
    };
    let action = action.as_ref();
    if let Action::Declare { declaration: d } = action {
        q.authority(c, Capability::DeclareSeries)?;
        if old.is_some() {
            return Err(Refusal::WrongPhase);
        }
        if q.fact(|f| {
            if let Fact::Series(v) = f {
                Some(v.as_ref())
            } else {
                None
            }
        })? != d
            || !valid(d)
            || d.owner != c.actor
            || d.period != c.subject
        {
            return Err(Refusal::InvalidDeclaration);
        }
        return result(
            c,
            q,
            1,
            Some(Record {
                declaration: d.clone(),
                state: State::Scheduled,
                claim: None,
                samples: vec![],
                refused: vec![],
                sealed_revision: None,
                sealed_cut: None,
                coverage: None,
                gaps: vec![],
                attempt: None,
                publication: None,
                journal: None,
                annotations: vec![],
            }),
            None,
            &[],
            vec![],
        );
    }
    let mut r = old.cloned().ok_or(Refusal::WrongPhase)?;
    if let Action::Start { event } = action
        && matches!(event, Event::E246 | Event::E245)
    {
        let actual = q.fact(|f| {
            if let Fact::MeasurementClaim(v) = f {
                Some(v.as_ref())
            } else {
                None
            }
        })?;
        if r.claim.as_ref().is_some_and(|original| original != actual) {
            q.authority(c, Capability::Collect)?;
            return result(
                c,
                q,
                22,
                Some(r),
                Some(Refusal::AlreadyClaimed),
                &[],
                vec![],
            );
        }
    }
    if matches!(r.state, State::Failed | State::Expired) {
        q.authority(c, Capability::NativeHandle)?;
        return result(c, q, 23, Some(r), Some(Refusal::Terminal), &[], vec![]);
    }
    match action {
        Action::Declare { .. } => Err(Refusal::WrongPhase),
        Action::Start { event } => {
            if !matches!(event, Event::E246 | Event::E079) {
                return Err(Refusal::WrongScope);
            }
            if !matches!(r.state, State::Scheduled | State::Collecting) {
                return Err(Refusal::WrongPhase);
            }
            let v = match claim(c, q, &r) {
                Ok(v) => v,
                Err(Refusal::AlreadyClaimed) => {
                    return result(
                        c,
                        q,
                        22,
                        Some(r),
                        Some(Refusal::AlreadyClaimed),
                        &[],
                        vec![],
                    );
                }
                Err(e) => return Err(e),
            };
            let row = if r.state == State::Collecting {
                21
            } else if *event == Event::E079 {
                3
            } else {
                2
            };
            r.claim = Some(v);
            r.state = State::Collecting;
            result(c, q, row, Some(r), None, &[], vec![])
        }
        Action::Collect { event, sample } => {
            q.authority(c, Capability::Collect)?;
            if !matches!(event, Event::E260 | Event::E080 | Event::E254 | Event::E256)
                || r.state != State::Collecting
            {
                return Err(Refusal::WrongPhase);
            }
            if q.fact(|f| {
                if let Fact::Sample(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })? != sample
                || sample.producer != c.actor
            {
                return Err(Refusal::WrongScope);
            }
            if let Some(existing) = r
                .samples
                .iter()
                .chain(&r.refused)
                .find(|s| s.id == sample.id)
            {
                if existing != sample {
                    return Err(Refusal::Conflict);
                }
                return result(c, q, 24, Some(r), None, &[], vec![]);
            }
            let d = &r.declaration;
            let identity = sample.period == d.period
                && d.producers.contains(&sample.producer)
                && d.required.contains(&sample.source)
                && sample.labels == d.labels
                && sample.domain == d.domain;
            let row = if !identity {
                5
            } else {
                match sample.collected_at {
                    None => 6,
                    Some(t) if t < d.starts_at || t >= d.ends_at => 5,
                    _ => 4,
                }
            };
            if row == 4 {
                r.samples.push(sample.clone())
            } else {
                r.refused.push(sample.clone())
            }
            result(
                c,
                q,
                row,
                Some(r),
                if row == 5 {
                    Some(Refusal::WrongScope)
                } else {
                    None
                },
                if row == 5 { &["E003"] } else { &[] },
                vec![],
            )
        }
        Action::Seal { event } => {
            q.authority(c, Capability::Collect)?;
            if !matches!(event, Event::E482 | Event::E083) || r.state != State::Collecting {
                return Err(Refusal::WrongPhase);
            }
            claim(c, q, &r)?;
            seal(&mut r, c.revision + 1);
            let row = if r.state == State::Complete { 7 } else { 8 };
            result(c, q, row, Some(r), None, &[], vec![])
        }
        Action::Finish { outcome } => {
            if !matches!(
                r.state,
                State::Scheduled | State::Collecting | State::Complete | State::Partial
            ) {
                return Err(Refusal::WrongPhase);
            }
            claim(c, q, &r)?;
            let row = match outcome {
                Finish::Succeeded if r.state == State::Collecting => {
                    seal(&mut r, c.revision + 1);
                    10
                }
                Finish::Failed if r.state == State::Collecting => {
                    r.state = State::Failed;
                    9
                }
                Finish::Cancelled => {
                    r.state = State::Failed;
                    25
                }
                _ => return Err(Refusal::WrongPhase),
            };
            result(c, q, row, Some(r), None, &[], vec![])
        }
        Action::Overdue => {
            q.authority(c, Capability::Schedule)?;
            if !matches!(r.state, State::Scheduled | State::Collecting) {
                return Err(Refusal::WrongPhase);
            }
            result(c, q, 11, Some(r), None, &[], vec![])
        }
        Action::Publish { attempt } => {
            q.authority(c, Capability::PublishMeasurement)?;
            if !matches!(r.state, State::Complete | State::Partial) || r.attempt.is_some() {
                return Err(Refusal::UnsettledCustody);
            }
            let d = &r.declaration;
            let slot = q.fact(|fact| {
                if let Fact::MeasurementSlot(slot) = fact {
                    Some(slot.as_ref())
                } else {
                    None
                }
            })?;
            if attempt.series != d.series
                || attempt.period != d.period
                || Some(attempt.sealed_revision) != r.sealed_revision
                || Some(attempt.coverage) != r.coverage
                || attempt.gaps != r.gaps
                || attempt.samples != r.samples
                || attempt.cut != *r.sealed_cut.as_ref().ok_or(Refusal::UnknownEvidence)?
                || attempt.target != d.target
                || slot.target != attempt.target
                || slot.revision != attempt.expected_target_revision
                || slot.target.validate().is_err()
                || attempt.ordering < slot.ordering
                || (attempt.ordering == slot.ordering
                    && slot.current_attempt.as_ref().is_some_and(|current| {
                        attempt.id.issued_id <= current.issued_id
                    }))
                || attempt.expires_at != d.expires_at
                || attempt.ordering != d.starts_at
                || attempt.collected_at
                    != r.samples
                        .iter()
                        .filter_map(|s| s.collected_at)
                        .max()
                        .ok_or(Refusal::UnknownEvidence)?
                || attempt.cut.validate().is_err()
                || attempt.payload.validate().is_err()
                || attempt.payload.source != attempt.cut
                || attempt.payload.bytes != rendered_payload(attempt)?
                || attempt.target.validate().is_err()
            {
                return Err(Refusal::WrongScope);
            }
            let row = if r.state == State::Complete { 12 } else { 13 };
            r.attempt = Some(attempt.clone());
            r.state = State::Publishing;
            result(
                c,
                q,
                row,
                Some(r),
                None,
                &[],
                vec![Effect::PublishMeasurement {
                    attempt: attempt.clone(),
                }],
            )
        }
        Action::ObservePublication => {
            q.authority(c, Capability::PublishMeasurement)?;
            if r.state != State::Publishing {
                return Err(Refusal::WrongPhase);
            }
            let target = q.fact(|f| {
                if let Fact::MeasurementTarget(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if r.attempt.as_ref() != Some(&target.attempt)
                || target.target_revision <= target.attempt.expected_target_revision
                || target.current_ordering < target.attempt.ordering
            {
                return Err(Refusal::WrongScope);
            }
            target.receipt.validate().map_err(|_| Refusal::WrongScope)?;
            let journal = q.fact(|f| {
                if let Fact::Journal(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            });
            let Ok(journal) = journal else {
                let attempt = target.attempt.clone();
                return result(
                    c,
                    q,
                    14,
                    Some(r),
                    Some(Refusal::UnknownEvidence),
                    &[],
                    vec![Effect::JournalMeasurement { attempt }],
                );
            };
            if journal.attempt != target.attempt.id || journal.target_receipt != target.receipt {
                return Err(Refusal::WrongScope);
            }
            journal
                .original
                .validate()
                .map_err(|_| Refusal::WrongScope)?;
            r.publication = Some(target.clone());
            r.journal = Some(journal.clone());
            r.state = State::Published;
            result(c, q, 14, Some(r), None, &[], vec![])
        }
        Action::PublicationFailed { outcome } => {
            q.authority(c, Capability::PublishMeasurement)?;
            if r.state != State::Publishing {
                return Err(Refusal::WrongPhase);
            }
            let attempt = r
                .attempt
                .as_ref()
                .ok_or(Refusal::UnknownEvidence)?
                .id
                .clone();
            let (row, effects) = match outcome {
                Failure::Certain => {
                    r.state = State::Failed;
                    (15, vec![])
                }
                Failure::Uncertain => (16, vec![Effect::Reconcile { attempt }]),
                Failure::Interrupted => (26, vec![Effect::Reconcile { attempt }]),
            };
            result(c, q, row, Some(r), None, &[], effects)
        }
        Action::Expire => {
            q.authority(c, Capability::MeasurementClock)?;
            let clock = q.fact(|f| {
                if let Fact::Clock(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if clock.domain != r.declaration.domain
                || clock.deadline != r.declaration.expires_at
                || clock.observed < clock.deadline
            {
                return Err(Refusal::UnknownEvidence);
            }
            let row = match r.state {
                State::Published => {
                    r.state = State::Expired;
                    17
                }
                State::Scheduled | State::Complete | State::Partial => {
                    r.state = State::Expired;
                    18
                }
                State::Collecting | State::Publishing => 19,
                _ => return Err(Refusal::WrongPhase),
            };
            result(c, q, row, Some(r), None, &[], vec![])
        }
        Action::Annotate { event } => {
            let cap = match event {
                Event::E081 | Event::E082 | Event::E253 | Event::E255 => Capability::Collect,
                Event::E244 | Event::E245 => Capability::Schedule,
                _ => return Err(Refusal::WrongScope),
            };
            q.authority(c, cap)?;
            r.annotations.push(c.original.clone());
            result(c, q, 20, Some(r), None, &[], vec![])
        }
    }
}
