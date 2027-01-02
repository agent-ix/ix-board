// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! M46 proposals, independent verification and durable carry.
use super::{transition::*, *};
use ix_trace_rs::implements;

#[implements("FR-1686-AC-2")]
fn proposed(k: ProposalKind) -> FindingState {
    match k {
        ProposalKind::Fix => FindingState::FixProposed,
        ProposalKind::Reject => FindingState::RejectionProposed,
        ProposalKind::Defer => FindingState::DeferralProposed,
        ProposalKind::NoChange => FindingState::NoChangeProposed,
    }
}
#[implements("FR-1686-AC-2")]
fn kind(s: FindingState) -> Option<ProposalKind> {
    match s {
        FindingState::FixProposed => Some(ProposalKind::Fix),
        FindingState::RejectionProposed => Some(ProposalKind::Reject),
        FindingState::DeferralProposed => Some(ProposalKind::Defer),
        FindingState::NoChangeProposed => Some(ProposalKind::NoChange),
        _ => None,
    }
}
#[implements("FR-1686-AC-3")]
fn carry_base(s: FindingState) -> Result<u16, Refusal> {
    match s {
        FindingState::Open => Ok(39),
        FindingState::StillOpen => Ok(43),
        FindingState::AwaitingVerification => Ok(47),
        FindingState::FixProposed => Ok(51),
        FindingState::RejectionProposed => Ok(55),
        FindingState::DeferralProposed => Ok(59),
        FindingState::NoChangeProposed => Ok(63),
        _ => Err(Refusal::Closed),
    }
}
#[implements("FR-1686-AC-2")]
fn proposal_row(s: FindingState, k: ProposalKind) -> Result<u16, Refusal> {
    let offset = match k {
        ProposalKind::Fix => 0,
        ProposalKind::Reject => 1,
        ProposalKind::Defer => 2,
        ProposalKind::NoChange => 3,
    };
    match s {
        FindingState::Open => Ok(1 + offset),
        FindingState::StillOpen => Ok(6 + offset),
        FindingState::FixProposed => match k {
            ProposalKind::Reject => Ok(11),
            ProposalKind::Defer => Ok(12),
            ProposalKind::NoChange => Ok(13),
            _ => Err(Refusal::WrongPhase),
        },
        FindingState::RejectionProposed => match k {
            ProposalKind::Fix => Ok(15),
            ProposalKind::Defer => Ok(16),
            ProposalKind::NoChange => Ok(17),
            _ => Err(Refusal::WrongPhase),
        },
        FindingState::DeferralProposed => match k {
            ProposalKind::Fix => Ok(19),
            ProposalKind::Reject => Ok(20),
            ProposalKind::NoChange => Ok(21),
            _ => Err(Refusal::WrongPhase),
        },
        FindingState::NoChangeProposed => match k {
            ProposalKind::Fix => Ok(23),
            ProposalKind::Reject => Ok(24),
            ProposalKind::Defer => Ok(25),
            _ => Err(Refusal::WrongPhase),
        },
        _ => Err(Refusal::WrongPhase),
    }
}
#[implements("FR-1686-AC-2")]
fn missing_link_row(s: FindingState) -> Result<u16, Refusal> {
    match s {
        FindingState::Open => Ok(5),
        FindingState::StillOpen => Ok(10),
        FindingState::FixProposed => Ok(14),
        FindingState::RejectionProposed => Ok(18),
        FindingState::DeferralProposed => Ok(22),
        FindingState::NoChangeProposed => Ok(26),
        _ => Err(Refusal::WrongPhase),
    }
}
#[implements("FR-1686-AC-2", "FR-1686-AC-3")]
pub(super) fn transition(r: &Record, c: &Command, q: &Qualified) -> Result<Decision, Refusal> {
    let id = c.finding.as_ref().ok_or(Refusal::WrongScope)?;
    let index = r
        .findings
        .iter()
        .position(|f| &f.original.id == id)
        .ok_or(Refusal::WrongScope)?;
    let f = &r.findings[index];
    if !f.exposed {
        return Err(Refusal::UnknownEvidence);
    }
    if f.state.terminal() {
        return Err(Refusal::Closed);
    }
    let mut next = r.clone();
    let mut refusal = None;
    let row = match &c.action {
        Action::Propose { proposal: p } => {
            let capability = if p.kind == ProposalKind::Fix {
                "propose_fix"
            } else {
                "propose_nonfix"
            };
            let a = actor(&r.scope, q, capability)?;
            if p.proposer != a.principal
                || q.facts.proposal.as_ref().ok_or(Refusal::UnknownEvidence)? != p
            {
                return Err(Refusal::WrongScope);
            }
            if p.revision
                != f.proposal
                    .as_ref()
                    .map_or(1, |old| old.revision.saturating_add(1))
            {
                return Err(Refusal::StaleRevision);
            }
            if p.evidence.is_empty() || (p.kind != ProposalKind::Fix && p.reason.trim().is_empty())
            {
                return Err(Refusal::UnknownEvidence);
            }
            if p.kind == ProposalKind::Defer {
                let linked = q
                    .facts
                    .linked_work
                    .as_ref()
                    .ok_or(Refusal::UnknownEvidence)?;
                if linked != &p.linked_work {
                    return Err(Refusal::WrongScope);
                }
            }
            if p.kind == ProposalKind::Defer && p.linked_work.is_none() {
                refusal = Some(Refusal::NoLinkedTicket);
                missing_link_row(f.state)?
            } else {
                let row = proposal_row(f.state, p.kind)?;
                let target = &mut next.findings[index];
                let prior_versions = target.history.len() + usize::from(target.proposal.is_some());
                if target.proposal_events.len() > prior_versions {
                    return Err(Refusal::Conflict);
                }
                target.proposal_events.resize(prior_versions, None);
                if let Some(old) = target.proposal.replace(p.clone()) {
                    target.history.push(old);
                }
                target.proposal_events.push(Some(c.id.clone()));
                target.state = proposed(p.kind);
                target.verification = None;
                target.verification_event = None;
                target.disposition = None;
                target.disposition_event = None;
                row
            }
        }
        Action::RequestVerification {} if kind(f.state).is_some() => {
            actor(&r.scope, q, "request_verification")?;
            let p = f.proposal.as_ref().ok_or(Refusal::UnknownEvidence)?;
            if q.facts.proposal.as_ref().ok_or(Refusal::UnknownEvidence)? != p {
                return Err(Refusal::StaleRevision);
            }
            let expected = subject(q)?;
            let head = q.facts.head.as_ref().ok_or(Refusal::UnknownEvidence)?;
            if !expected.members.iter().any(|m| {
                m.candidate.subject == f.original.member.candidate.subject && &m.head == head
            }) {
                if p.kind == ProposalKind::Fix {
                    refusal = Some(Refusal::NoCorrectionHead);
                    31
                } else {
                    return Err(Refusal::WrongScope);
                }
            } else {
                let tests = q.facts.tests.as_ref().ok_or(Refusal::UnknownEvidence)?;
                if q.facts.test_head.as_ref().ok_or(Refusal::UnknownEvidence)? != head {
                    return Err(Refusal::WrongScope);
                }
                if p.kind == ProposalKind::Defer
                    && q.facts.linked_work.as_ref() != Some(&p.linked_work)
                {
                    return Err(Refusal::UnknownEvidence);
                }
                if p.kind == ProposalKind::Fix && (tests.is_empty() || q.facts.correction.is_none())
                {
                    return Err(Refusal::UnknownEvidence);
                }
                // The authenticated current member above owns applicability. The opening
                // head remains immutable history after a correction was independently StillOpen.
                let target = &mut next.findings[index];
                target.verification = Some((p.revision, head.clone()));
                target.verification_event = Some(c.id.clone());
                target.state = FindingState::AwaitingVerification;
                match p.kind {
                    ProposalKind::Fix => 27,
                    ProposalKind::Reject => 28,
                    ProposalKind::Defer => 29,
                    ProposalKind::NoChange => 30,
                }
            }
        }
        Action::Dispose { outcome: d } if f.state == FindingState::AwaitingVerification => {
            let a = actor(&r.scope, q, "verify_finding")?;
            independent(&r.scope, a)?;
            let p = f.proposal.as_ref().ok_or(Refusal::UnknownEvidence)?;
            if a.principal == p.proposer || r.reviewer.as_ref().is_none_or(|bound| bound != a) {
                return Err(Refusal::ReviewerNotIndependent);
            }
            if q.facts.proposal.as_ref().ok_or(Refusal::UnknownEvidence)? != p {
                return Err(Refusal::StaleRevision);
            }
            let verification = f.verification.as_ref().ok_or(Refusal::UnknownEvidence)?;
            if verification.0 != p.revision
                || q.facts.head.as_ref() != Some(&verification.1)
                || !subject(q)?.members.iter().any(|m| {
                    m.candidate.subject == f.original.member.candidate.subject
                        && m.head == verification.1
                })
            {
                return Err(Refusal::WrongScope);
            }
            if p.evidence.is_empty()
                || q.facts.tests.is_none()
                || (p.kind == ProposalKind::Defer && p.linked_work.is_none())
            {
                return Err(Refusal::UnknownEvidence);
            }
            if q.facts.test_head.as_ref().ok_or(Refusal::UnknownEvidence)? != &verification.1 {
                return Err(Refusal::WrongScope);
            }
            if p.kind == ProposalKind::Defer && q.facts.linked_work.as_ref() != Some(&p.linked_work)
            {
                return Err(Refusal::UnknownEvidence);
            }
            let matching = matches!(
                (p.kind, d),
                (ProposalKind::Fix, Disposition::Fixed)
                    | (ProposalKind::Reject, Disposition::Rejected)
                    | (ProposalKind::Defer, Disposition::Deferred)
                    | (ProposalKind::NoChange, Disposition::AcceptedNoChange)
            );
            if !matching && *d != Disposition::StillOpen {
                refusal = Some(Refusal::OutcomeMismatch);
                37
            } else {
                let (row, state) = match d {
                    Disposition::Fixed => (32, FindingState::Fixed),
                    Disposition::Rejected => (33, FindingState::Rejected),
                    Disposition::Deferred => (34, FindingState::Deferred),
                    Disposition::AcceptedNoChange => (35, FindingState::AcceptedNoChange),
                    Disposition::StillOpen => (36, FindingState::StillOpen),
                };
                let target = &mut next.findings[index];
                target.state = state;
                target.disposition = Some(*d);
                target.disposition_event = Some(c.id.clone());
                row
            }
        }
        Action::MoveHead {} if f.state == FindingState::AwaitingVerification => {
            let p = f.proposal.as_ref().ok_or(Refusal::UnknownEvidence)?;
            if p.kind != ProposalKind::Fix {
                return Err(Refusal::WrongPhase);
            }
            let old = f.verification.as_ref().ok_or(Refusal::UnknownEvidence)?;
            if q.facts.head.as_ref().ok_or(Refusal::UnknownEvidence)? == &old.1 {
                return Err(Refusal::WrongScope);
            }
            next.findings[index].state = FindingState::FixProposed;
            next.findings[index].verification = None;
            next.findings[index].verification_event = None;
            38
        }
        Action::Carry { withdrawal } => {
            let kind = if *withdrawal {
                RetirementKind::Withdrawal
            } else {
                RetirementKind::Supersession
            };
            if q.facts.retirement_kind.ok_or(Refusal::UnknownEvidence)? != kind {
                return Err(Refusal::WrongScope);
            }
            if q.facts.retirement.is_none() {
                return Err(Refusal::UnknownEvidence);
            }
            let base = carry_base(f.state)? + if *withdrawal { 2 } else { 0 };
            let i = inventory(r, q)?;
            if i.carried.iter().any(|carry| &carry.finding == id) {
                next.findings[index].state = FindingState::Superseded;
                base
            } else {
                refusal = Some(Refusal::MissingCarry);
                base + 1
            }
        }
        Action::ReadReceipt {} => {
            actor(&r.scope, q, "read_finding")?;
            let target = &mut next.findings[index];
            if !target.receipts.contains(&c.original) {
                target.receipts.push(c.original.clone());
            }
            return Ok(Decision {
                row: "M46-ReadReceipt".into(),
                next,
                refusal: None,
                events: vec![],
                effects: vec![],
                evidence: q.evidence.clone(),
            });
        }
        _ => return Err(Refusal::WrongPhase),
    };
    outcome(row, "M46", next, q, refusal, vec![])
}
