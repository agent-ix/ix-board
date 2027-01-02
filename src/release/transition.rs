// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! M74 exact assessment/authority, ordered original effects and append-only custody.
use super::*;
use crate::cadence::owner::{
    self, Capability, Command, Decision, Effect, Fact, Qualified, Refusal,
};
use ix_factory_contracts::{
    Validate,
    operations::{Action as Operation, Record as OwnerRecord},
    protected_effect::{ClaimDisposition, ProviderOutcome},
};
use ix_trace_rs::implements;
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
        r.map(|record| OwnerRecord::Release(Box::new(record))),
        refusal,
        events,
        effects,
    )
}
#[implements("FR-1628-AC-1")]
fn valid(v: &Candidate) -> bool {
    v.revision.validate().is_ok()
        && v.project.validate().is_ok()
        && v.executor.validate().is_ok()
        && !v.entries.is_empty()
        && v.entries.len() <= 256
        && !v.reason_evidence.is_empty()
        && v.reason_evidence
            .iter()
            .all(|proof| proof.validate().is_ok())
        && (v.reason == Reason::ProjectFinished || v.ticket.is_some())
        && v.entries.iter().enumerate().all(|(i, e)| {
            e.repository.validate().is_ok()
                && e.commit.len() == 40
                && e.commit.bytes().all(|b| b.is_ascii_hexdigit())
                && !e.tag.trim().is_empty()
                && e.dependencies.iter().all(|d| *d < i)
                && e.pins.iter().all(|p| p.validate().is_ok())
        })
        && v.entries
            .iter()
            .map(|e| &e.repository)
            .collect::<BTreeSet<_>>()
            .len()
            == v.entries.len()
}
#[implements("FR-1628-AC-2")]
fn assessment(r: &Record, a: &Assessment) -> Result<(), Refusal> {
    if a.candidate != r.candidate {
        return Err(Refusal::WrongCandidate);
    }
    if a.assessor == r.candidate.executor || r.candidate.authors.contains(&a.assessor) {
        return Err(Refusal::NotIndependent);
    }
    a.method.validate().map_err(|_| Refusal::UnknownEvidence)?;
    a.acceptance
        .validate()
        .map_err(|_| Refusal::UnknownEvidence)?;
    a.evidence
        .validate()
        .map_err(|_| Refusal::UnknownEvidence)?;
    if a.delivered.len() != r.candidate.entries.len() {
        return Err(Refusal::IncompleteCoverage);
    }
    if a.delivered
        .iter()
        .any(|receipt| receipt.original.validate().is_err())
    {
        return Err(Refusal::UnknownEvidence);
    }
    if a.delivered.iter().enumerate().any(|(i, receipt)| {
        !r.candidate.entries.contains(&receipt.entry)
            || a.delivered[..i]
                .iter()
                .any(|prior| prior.entry == receipt.entry || prior.original == receipt.original)
    }) {
        return Err(Refusal::IncompleteCoverage);
    }
    Ok(())
}
#[implements("FR-1628-AC-2")]
fn authority(r: &Record, a: &Authorization) -> Result<(), Refusal> {
    let candidate = match a {
        Authorization::Standing {
            candidate,
            record,
            issuer,
            evaluator,
            valid_until,
            reason_evidence,
        } => {
            if candidate.reason == Reason::OwnerOrdered
                || !owner::clock_valid(valid_until)
                || valid_until.observed >= valid_until.deadline
                || record.validate().is_err()
                || issuer.validate().is_err()
                || evaluator.validate().is_err()
                || reason_evidence != &candidate.reason_evidence
            {
                return Err(Refusal::Unauthorized);
            }
            candidate
        }
        Authorization::OwnerOrder {
            candidate,
            owner,
            escalation,
            decision,
        } => {
            owner.validate().map_err(|_| Refusal::Unauthorized)?;
            escalation
                .validate()
                .map_err(|_| Refusal::UnknownEvidence)?;
            decision.validate().map_err(|_| Refusal::UnknownEvidence)?;
            candidate
        }
    };
    if candidate != &r.candidate {
        return Err(Refusal::WrongCandidate);
    }
    assessment(r, r.assessment.as_ref().ok_or(Refusal::UnknownEvidence)?)
}
#[implements("FR-1628-AC-2")]
fn current_assessment(r: &Record, q: &Qualified) -> Result<(), Refusal> {
    let current = q.fact(|f| {
        if let Fact::Assessment(v) = f {
            Some(v.as_ref())
        } else {
            None
        }
    })?;
    if r.assessment.as_ref() != Some(current) {
        return Err(Refusal::WrongCandidate);
    }
    assessment(r, current)
}
#[implements("FR-1628-AC-3", "FR-1628-AC-4")]
fn pins(p: &ProviderReceipt) -> bool {
    p.entry
        .pins
        .iter()
        .all(|pin| p.pins.iter().any(|receipt| &receipt.source == pin))
}
#[implements("FR-1628-AC-5")]
fn channels(p: &ProviderReceipt) -> bool {
    p.entry.channels.iter().all(|channel| {
        p.channels
            .iter()
            .any(|receipt| &receipt.source.subject == channel)
    })
}
#[implements("FR-1628-AC-3", "FR-1628-AC-5")]
fn complete(r: &Record) -> bool {
    r.candidate.entries.iter().enumerate().all(|(i, e)| {
        r.publications.iter().any(|p| {
            p.dispatch.index == i
                && &p.entry == e
                && p.outcome == ProviderOutcome::Applied
                && pins(p)
                && channels(p)
        })
    })
}
#[implements("FR-1628-AC-3", "FR-1628-AC-7")]
fn dispatch(r: &Record, d: &Dispatch) -> Result<(), Refusal> {
    if d.candidate != r.candidate.revision
        || d.executor != r.candidate.executor
        || d.index >= r.candidate.entries.len()
        || d.claim.binding != d.binding
        || d.claim.disposition != ClaimDisposition::Spent
        || d.claim.reservation.is_none()
        || d.claim.admission.is_none()
        || d.claim.permission.is_none()
        || d.claim.claimed_at.is_none()
        || d.clock.owner != d.claim.clock
        || !owner::clock_valid(&d.clock)
        || d.clock.arming != d.claim.original.source.subject
    {
        return Err(Refusal::WrongScope);
    }
    d.binding.validate().map_err(|_| Refusal::WrongScope)?;
    if d.claim.permission.as_ref().is_none_or(|p| {
        p.disposition != ix_factory_contracts::protected_effect::AuthorityDisposition::Allowed
    }) {
        return Err(Refusal::Unauthorized);
    }
    let permission = d
        .claim
        .permission
        .as_ref()
        .ok_or(Refusal::UnknownEvidence)?;
    permission.validate().map_err(|_| Refusal::WrongScope)?;
    if permission.scope.holder != d.executor
        || permission.scope.case != d.binding.case
        || permission.scope.pre_revision != d.binding.pre_revision
        || permission.scope.assignment_epoch != d.binding.assignment_epoch
        || permission.scope.native_generation != d.binding.native_generation
        || permission.selected_transition != d.binding.selected_transition
    {
        return Err(Refusal::WrongScope);
    }
    let first = r
        .candidate
        .entries
        .iter()
        .enumerate()
        .find(|(i, e)| {
            !r.publications.iter().any(|p| {
                p.dispatch.index == *i
                    && &p.entry == *e
                    && p.outcome == ProviderOutcome::Applied
                    && pins(p)
                    && channels(p)
            })
        })
        .map(|(i, _)| i);
    if first != Some(d.index) {
        return Err(Refusal::WrongScope);
    }
    let entry = &r.candidate.entries[d.index];
    if !entry.dependencies.iter().all(|i| {
        r.publications.iter().any(|p| {
            p.dispatch.index == *i
                && p.outcome == ProviderOutcome::Applied
                && pins(p)
                && channels(p)
        })
    }) {
        return Err(Refusal::UnsettledCustody);
    }
    d.latest_tag
        .validate()
        .map_err(|_| Refusal::UnknownEvidence)?;
    Ok(())
}
#[implements("FR-1628-AC-3", "FR-1628-AC-5")]
fn provider(r: &Record, p: &ProviderReceipt) -> Result<(), Refusal> {
    if p.dispatch.candidate != r.candidate.revision
        || r.dispatch.as_ref() != Some(&p.dispatch)
        || r.candidate.entries.get(p.dispatch.index) != Some(&p.entry)
    {
        return Err(Refusal::WrongScope);
    }
    p.original
        .validate()
        .map_err(|_| Refusal::UnknownEvidence)?;
    Ok(())
}
#[implements("FR-1628-AC-3", "FR-1628-AC-4")]
fn next_effect(r: &Record) -> Vec<Effect> {
    if r.dispatch.is_some() {
        return vec![];
    }
    r.candidate
        .entries
        .iter()
        .enumerate()
        .find(|(i, e)| {
            !r.publications.iter().any(|p| {
                p.dispatch.index == *i
                    && &p.entry == *e
                    && p.outcome == ProviderOutcome::Applied
                    && pins(p)
                    && channels(p)
            })
        })
        .map(|(index, _)| {
            vec![Effect::ReleaseOperation {
                candidate: r.candidate.clone(),
                index,
            }]
        })
        .unwrap_or_default()
}

#[implements(
    "FR-1628-AC-1",
    "FR-1628-AC-2",
    "FR-1628-AC-3",
    "FR-1628-AC-4",
    "FR-1628-AC-5",
    "FR-1628-AC-6",
    "FR-1628-AC-7"
)]
pub(crate) fn select(
    c: &Command,
    old: Option<&Record>,
    q: &Qualified,
) -> Result<Decision, Refusal> {
    let Operation::Release(action) = &c.action else {
        return Err(Refusal::WrongScope);
    };
    let action = action.as_ref();
    if let Action::Open { candidate, duty } = action {
        q.authority(c, Capability::OpenRelease)?;
        if old.is_some() {
            return result(c, q, 4, old.cloned(), Some(Refusal::Conflict), &[], vec![]);
        }
        if !valid(candidate)
            || candidate.revision.subject != c.subject
            || duty.candidate != *candidate
            || duty.opening != c.original
            || q.fact(|f| {
                if let Fact::Candidate(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })? != candidate
        {
            return result(
                c,
                q,
                3,
                None,
                Some(Refusal::InvalidDeclaration),
                &[],
                vec![],
            );
        }
        let effects = if duty.deadline.as_ref().is_some_and(owner::clock_valid) {
            vec![Effect::ReleaseDuty {
                request: duty.as_ref().clone(),
            }]
        } else {
            vec![]
        };
        return result(
            c,
            q,
            if candidate.reason == Reason::ProjectFinished {
                1
            } else {
                2
            },
            Some(Record {
                candidate: candidate.clone(),
                state: State::Open,
                assessment: None,
                authorization: None,
                dispatch: None,
                publications: vec![],
                confirmations: vec![],
                decisions: vec![],
                duty_request: duty.as_ref().clone(),
                duty: None,
                hold: None,
                terminal: None,
                observations: vec![],
            }),
            None,
            &[],
            effects,
        );
    }
    let mut r = old.cloned().ok_or(Refusal::WrongPhase)?;
    if matches!(r.state, State::Confirmed | State::Withdrawn) && !matches!(action, Action::ReadDuty)
    {
        q.authority(c, Capability::NativeHandle)?;
        return result(c, q, 29, Some(r), Some(Refusal::Terminal), &[], vec![]);
    }
    match action {
        Action::Open { .. } => Err(Refusal::WrongPhase),
        Action::Freeze { candidate } => {
            q.authority(c, Capability::FreezeRelease)?;
            if !matches!(
                r.state,
                State::Open | State::GatheringEvidence | State::Held
            ) {
                return Err(Refusal::WrongPhase);
            }
            if !valid(candidate)
                || candidate.project != r.candidate.project
                || candidate.revision.subject != r.candidate.revision.subject
                || q.fact(|f| {
                    if let Fact::Candidate(v) = f {
                        Some(v.as_ref())
                    } else {
                        None
                    }
                })? != candidate
            {
                return Err(Refusal::WrongCandidate);
            }
            if r.dispatch.is_some() && candidate != &r.candidate {
                return Err(Refusal::UnsettledCustody);
            }
            if r.publications
                .iter()
                .any(|p| candidate.entries.get(p.dispatch.index) != Some(&p.entry))
            {
                return Err(Refusal::Conflict);
            }
            if candidate != &r.candidate {
                r.assessment = None;
                r.authorization = None
            }
            r.candidate = candidate.clone();
            r.state = State::GatheringEvidence;
            result(c, q, 5, Some(r), None, &[], vec![])
        }
        Action::ObserveSource => {
            q.authority(c, Capability::NativeHandle)?;
            if !matches!(r.state, State::Open | State::GatheringEvidence) {
                return Err(Refusal::WrongPhase);
            }
            r.observations.push(c.original.clone());
            result(c, q, 6, Some(r), None, &[], vec![])
        }
        Action::Assess => {
            q.authority(c, Capability::AssessRelease)?;
            if r.state != State::GatheringEvidence {
                return Err(Refusal::WrongPhase);
            }
            let a = q.fact(|f| {
                if let Fact::Assessment(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if let Err(reason) = assessment(&r, a) {
                return result(c, q, 8, Some(r), Some(reason), &[], vec![]);
            }
            if c.actor != a.assessor {
                return Err(Refusal::Unauthorized);
            }
            r.assessment = Some(a.clone());
            r.state = State::Accepted;
            result(c, q, 7, Some(r), None, &[], vec![])
        }
        Action::Hold => {
            q.authority(c, Capability::AuthorizeRelease)?;
            if !matches!(
                r.state,
                State::GatheringEvidence | State::Accepted | State::Publishing | State::Authorized
            ) {
                return Err(Refusal::WrongPhase);
            }
            let row = if r.state == State::Publishing {
                19
            } else if r.state == State::Authorized {
                33
            } else {
                9
            };
            r.hold = Some(c.original.clone());
            r.state = State::Held;
            result(c, q, row, Some(r), None, &[], vec![])
        }
        Action::Authorize => {
            q.authority(c, Capability::AuthorizeRelease)?;
            if !matches!(r.state, State::Accepted | State::Held) {
                return Err(Refusal::WrongPhase);
            }
            let a = q.fact(|f| {
                if let Fact::ReleaseAuthority(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            authority(&r, a)?;
            current_assessment(&r, q)?;
            let row = if r.state == State::Held { 20 } else { 10 };
            if r.hold.is_some() {
                let resume = q.fact(|f| {
                    if let Fact::ReleaseResume(v) = f {
                        Some(v.as_ref())
                    } else {
                        None
                    }
                })?;
                if resume.candidate != r.candidate.revision
                    || r.hold.as_ref() != Some(&resume.hold)
                    || resume.clearance.validate().is_err()
                {
                    return Err(Refusal::UnknownEvidence);
                }
            }
            if r.dispatch.is_some() {
                return Err(Refusal::UnsettledCustody);
            }
            r.authorization = Some(a.clone());
            r.hold = None;
            r.state = if complete(&r) {
                State::Published
            } else {
                State::Authorized
            };
            let effects = next_effect(&r);
            result(c, q, row, Some(r), None, &[], effects)
        }
        Action::RequestOrder => {
            q.authority(c, Capability::NativeHandle)?;
            if !matches!(r.state, State::Accepted | State::Held) {
                return Err(Refusal::WrongPhase);
            }
            let row = if r.state == State::Held { 30 } else { 11 };
            let route = q.fact(|f| {
                if let Fact::DecisionRoute(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            });
            let Ok(route) = route else {
                r.state = State::Held;
                r.hold = Some(c.original.clone());
                return result(
                    c,
                    q,
                    row,
                    Some(r),
                    Some(Refusal::UnknownEvidence),
                    &[],
                    vec![],
                );
            };
            if route.candidate != r.candidate.revision
                || r.candidate.ticket.as_ref() != Some(&route.ticket)
            {
                return Err(Refusal::WrongScope);
            }
            route
                .absence
                .validate()
                .map_err(|_| Refusal::UnknownEvidence)?;
            route.route.validate().map_err(|_| Refusal::Unauthorized)?;
            if let Some(original) = r.decisions.iter().find(|d| d.candidate == route.candidate) {
                if original != route {
                    return Err(Refusal::Conflict);
                }
                return result(c, q, row, Some(r), None, &[], vec![]);
            }
            r.decisions.push(route.clone());
            result(
                c,
                q,
                row,
                Some(r),
                None,
                &[],
                vec![Effect::OwnerDecision {
                    route: route.clone(),
                }],
            )
        }
        Action::ObserveClaim => {
            q.authority(c, Capability::NativeHandle)?;
            if !matches!(r.state, State::Authorized | State::Publishing) {
                return Err(Refusal::WrongPhase);
            }
            let d = q.fact(|f| {
                if let Fact::ReleaseClaim(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if r.dispatch.as_ref() == Some(d) {
                return result(c, q, 12, Some(r), None, &[], vec![]);
            }
            if r.dispatch.is_some() {
                return Err(Refusal::UnsettledCustody);
            }
            let current_authority = q.fact(|f| {
                if let Fact::ReleaseAuthority(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            authority(&r, current_authority)?;
            current_assessment(&r, q)?;
            if r.authorization.as_ref() != Some(current_authority) {
                return Err(Refusal::WrongScope);
            }
            dispatch(&r, d)?;
            r.dispatch = Some(d.clone());
            r.state = State::Publishing;
            result(c, q, 12, Some(r), None, &[], vec![])
        }
        Action::ObserveDispatch => {
            q.authority(c, Capability::NativeHandle)?;
            let d = q.fact(|f| {
                if let Fact::ReleaseClaim(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if r.dispatch.as_ref() == Some(d) {
                return result(c, q, 28, Some(r), None, &[], vec![]);
            }
            result(
                c,
                q,
                13,
                Some(r),
                Some(Refusal::WrongScope),
                &[],
                vec![Effect::Divergence {
                    original: c.original.clone(),
                }],
            )
        }
        Action::ObservePublication | Action::ObservePins => {
            q.authority(c, Capability::NativeHandle)?;
            if !matches!(r.state, State::Publishing | State::Held) {
                return Err(Refusal::WrongPhase);
            }
            let p = q.fact(|f| {
                if let Fact::ReleaseProvider(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            provider(&r, p)?;
            if p.outcome != ProviderOutcome::Applied {
                return Err(Refusal::UnsettledCustody);
            }
            if let Some(old) = r
                .publications
                .iter_mut()
                .find(|old| old.dispatch == p.dispatch)
            {
                if old.entry != p.entry || old.original != p.original {
                    return Err(Refusal::Conflict);
                }
                *old = p.clone();
            } else {
                r.publications.push(p.clone())
            }
            let settled = pins(p) && channels(p);
            if settled {
                r.dispatch = None
            }
            if r.state == State::Held || !settled {
                return result(c, q, 31, Some(r), None, &[], vec![]);
            }
            let finished = complete(&r);
            r.state = if finished {
                State::Published
            } else {
                State::Publishing
            };
            let row = if matches!(action, Action::ObservePins) {
                32
            } else if finished {
                15
            } else {
                14
            };
            let effects = next_effect(&r);
            result(c, q, row, Some(r), None, &[], effects)
        }
        Action::Uncertain => {
            q.authority(c, Capability::NativeHandle)?;
            if !matches!(r.state, State::Authorized | State::Publishing | State::Held) {
                return Err(Refusal::WrongPhase);
            }
            let d = q.fact(|f| {
                if let Fact::ReleaseClaim(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if r.dispatch.as_ref() != Some(d) {
                return Err(Refusal::WrongScope);
            }
            let timer = q.fact(|f| {
                if let Fact::Clock(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if !owner::same_clock(&d.clock, timer) {
                return Err(Refusal::WrongScope);
            }
            if r.state != State::Held {
                r.state = State::Publishing
            }
            result(
                c,
                q,
                16,
                Some(r),
                None,
                &[],
                vec![Effect::Reconcile {
                    attempt: d.binding.attempt.clone(),
                }],
            )
        }
        Action::Reconcile => {
            q.authority(c, Capability::NativeHandle)?;
            if !matches!(r.state, State::Authorized | State::Publishing | State::Held) {
                return Err(Refusal::WrongPhase);
            }
            let p = q.fact(|f| {
                if let Fact::ReleaseProvider(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            provider(&r, p)?;
            match p.outcome {
                ProviderOutcome::Absent | ProviderOutcome::NotSent => {
                    r.dispatch = None;
                    let effects = if r.state == State::Held {
                        vec![]
                    } else {
                        next_effect(&r)
                    };
                    result(c, q, 18, Some(r), None, &[], effects)
                }
                ProviderOutcome::Applied => {
                    if r.state != State::Held {
                        r.state = State::Publishing
                    }
                    result(c, q, 17, Some(r), None, &[], vec![])
                }
                _ => {
                    let attempt = p.dispatch.binding.attempt.clone();
                    result(
                        c,
                        q,
                        16,
                        Some(r),
                        Some(Refusal::UnknownEvidence),
                        &[],
                        vec![Effect::Reconcile { attempt }],
                    )
                }
            }
        }
        Action::Refused => {
            q.authority(c, Capability::NativeHandle)?;
            if !matches!(r.state, State::Authorized | State::Publishing) {
                return Err(Refusal::WrongPhase);
            }
            let original = q.fact(|f| {
                if let Fact::ReleaseClaim(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if original.candidate != r.candidate.revision
                || original.executor != r.candidate.executor
                || r.dispatch.as_ref().is_some_and(|d| d != original)
            {
                return Err(Refusal::WrongScope);
            }
            let row = if r.state == State::Authorized { 33 } else { 19 };
            r.hold = Some(c.original.clone());
            r.state = State::Held;
            result(c, q, row, Some(r), None, &[], vec![])
        }
        Action::Confirm => {
            q.authority(c, Capability::NativeHandle)?;
            if r.state != State::Published {
                return Err(Refusal::WrongPhase);
            }
            let p = q.fact(|f| {
                if let Fact::ReleaseProvider(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if r.candidate.authors.contains(&p.observer) || p.observer == r.candidate.executor {
                return Err(Refusal::NotIndependent);
            }
            if c.actor != p.observer
                || r.publications.iter().any(|old| {
                    old.entry == p.entry
                        && old.dispatch == p.dispatch
                        && old.original == p.original
                })
            {
                return Err(Refusal::NotIndependent);
            }
            if !r
                .publications
                .iter()
                .any(|old| old.entry == p.entry && old.dispatch == p.dispatch)
                || p.outcome != ProviderOutcome::Applied
                || !pins(p)
                || !channels(p)
            {
                return result(
                    c,
                    q,
                    23,
                    Some(r),
                    Some(Refusal::WrongScope),
                    &[],
                    vec![Effect::Divergence {
                        original: c.original.clone(),
                    }],
                );
            }
            if !r.confirmations.iter().any(|old| old.entry == p.entry) {
                r.confirmations.push(p.clone())
            }
            let all = r
                .candidate
                .entries
                .iter()
                .all(|e| r.confirmations.iter().any(|p| &p.entry == e));
            if all {
                r.state = State::Confirmed;
                r.terminal = Some(c.original.clone());
            }
            let effects = if all {
                vec![Effect::SettleDuty {
                    request: r.duty_request.clone(),
                    terminal: c.id.clone(),
                }]
            } else {
                vec![]
            };
            result(c, q, if all { 22 } else { 21 }, Some(r), None, &[], effects)
        }
        Action::Withdraw => {
            q.authority(c, Capability::WithdrawRelease)?;
            if !r.publications.is_empty()
                || r.dispatch.is_some()
                || matches!(r.state, State::Publishing | State::Published)
            {
                return result(
                    c,
                    q,
                    26,
                    Some(r),
                    Some(Refusal::UnsettledCustody),
                    &[],
                    vec![],
                );
            }
            let current = q.fact(|f| {
                if let Fact::Candidate(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if current != &r.candidate {
                return Err(Refusal::WrongCandidate);
            }
            let absence = q.fact(|f| {
                if let Fact::ReleaseAbsence(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if absence.candidate != r.candidate.revision
                || absence.entries != r.candidate.entries
                || absence.original.validate().is_err()
            {
                return Err(Refusal::UnknownEvidence);
            }
            let row = if r.state == State::Held { 25 } else { 24 };
            r.state = State::Withdrawn;
            r.authorization = None;
            r.terminal = Some(c.original.clone());
            let request = r.duty_request.clone();
            result(
                c,
                q,
                row,
                Some(r),
                None,
                &[],
                vec![Effect::SettleDuty {
                    request,
                    terminal: c.id.clone(),
                }],
            )
        }
        Action::ObservePlugin => {
            q.authority(c, Capability::NativeHandle)?;
            if !matches!(r.state, State::Publishing | State::Published) {
                return Err(Refusal::WrongPhase);
            }
            r.observations.push(c.original.clone());
            result(c, q, 27, Some(r), None, &[], vec![])
        }
        Action::ReadDuty => {
            q.authority(c, Capability::NativeHandle)?;
            let duty = q.fact(|f| {
                if let Fact::Duty(v) = f {
                    Some(v.as_ref())
                } else {
                    None
                }
            })?;
            if duty.request != r.duty_request
                || duty
                    .request
                    .deadline
                    .as_ref()
                    .is_none_or(|clock| !owner::same_clock(clock, &duty.deadline))
                || !owner::clock_valid(&duty.deadline)
            {
                return Err(Refusal::WrongScope);
            }
            if duty.settlement.is_some()
                && (!matches!(r.state, State::Confirmed | State::Withdrawn)
                    || duty.terminal.as_ref() != r.terminal.as_ref())
            {
                return Err(Refusal::UnsettledCustody);
            }
            r.duty = Some(duty.clone());
            result(c, q, 28, Some(r), None, &[], vec![])
        }
    }
}
