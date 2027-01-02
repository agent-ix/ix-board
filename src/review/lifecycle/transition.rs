// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Pure M45 selection; no clocks, storage or provider calls.
use super::*;
use ix_trace_rs::implements;

/// Stable producer-issued UUID for one original event key. The owner persists it with the event.
#[implements("FR-1685-AC-5", "FR-1686-AC-4")]
pub(super) fn event_ref(kind: &str, review: &QualifiedRef, round: u64) -> QualifiedRef {
    let name = format!(
        "ix://agent-ix/ix-board/{kind}/{}/{}/{}/{}",
        review.issuer, review.kind, review.issued_id, round
    );
    QualifiedRef {
        kind: "event".into(),
        issuer: "ix://agent-ix/ix-board".into(),
        issued_id: uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, name.as_bytes()).to_string(),
    }
}
use std::collections::BTreeSet;

#[implements("FR-1685-AC-2", "FR-1686-AC-2")]
pub(super) fn actor<'a>(
    scope: &ReviewScope,
    q: &'a Qualified,
    capability: &str,
) -> Result<&'a Actor, Refusal> {
    let a = q.facts.actor.as_ref().ok_or(Refusal::UnknownEvidence)?;
    if a.assignment != scope.assignment
        || Some(&a.program_revision) != scope.program_revision.as_ref()
        || a.epoch != scope.epoch
    {
        return Err(Refusal::StaleRevision);
    }
    if !a.capabilities.contains(capability) {
        return Err(if capability == "review" {
            Refusal::ReviewerNotQualified
        } else {
            Refusal::Unauthorized
        });
    }
    Ok(a)
}
#[implements("FR-1685-AC-1", "FR-1686-AC-2")]
pub(super) fn independent(scope: &ReviewScope, a: &Actor) -> Result<(), Refusal> {
    if a.principal == scope.author || a.principal == scope.lead {
        return Err(Refusal::ReviewerNotIndependent);
    }
    Ok(())
}
#[implements("FR-1685-AC-1", "FR-1685-AC-2")]
fn current_reviewer(r: &Record, q: &Qualified) -> Result<(), Refusal> {
    let a = actor(&r.scope, q, "review")?;
    independent(&r.scope, a)?;
    if r.reviewer.as_ref() != Some(a) {
        return Err(Refusal::WrongScope);
    }
    Ok(())
}
#[implements("FR-1685-AC-1")]
fn rule_statement(scope: &ReviewScope, q: &Qualified) -> Result<bool, Refusal> {
    let principal = q
        .facts
        .rule_reviewer
        .as_ref()
        .ok_or(Refusal::UnknownEvidence)?;
    if principal == &scope.author || principal == &scope.lead {
        return Err(Refusal::ReviewerNotIndependent);
    }
    q.facts.rule_unchanged.ok_or(Refusal::UnknownEvidence)
}
#[implements("FR-1685-AC-1")]
pub(super) fn subject(q: &Qualified) -> Result<&Subject, Refusal> {
    q.facts.subject.as_ref().ok_or(Refusal::UnknownEvidence)
}
#[implements("FR-1685-AC-4")]
pub(super) fn settled(r: &Record, q: &Qualified) -> Result<(), Refusal> {
    let c = q
        .facts
        .custody
        .or_else(|| q.facts.posting.as_ref().map(|p| p.custody))
        .ok_or(Refusal::UnknownEvidence)?;
    if c == Custody::Unresolved {
        return Err(Refusal::UnsettledCustody);
    }
    if r.posting.is_some() && c == Custody::Absent {
        return Err(Refusal::WrongScope);
    }
    Ok(())
}
#[implements("FR-1685-AC-3")]
pub(super) fn inventory<'a>(r: &Record, q: &'a Qualified) -> Result<&'a Inventory, Refusal> {
    let i = q.facts.inventory.as_ref().ok_or(Refusal::UnknownEvidence)?;
    let ids: BTreeSet<_> = i.findings.iter().map(|(id, _)| id).collect();
    let expected: BTreeSet<_> = r.findings.iter().map(|f| &f.original.id).collect();
    if !i.complete || ids.len() != i.findings.len() || ids != expected {
        return Err(Refusal::IncompleteInventory);
    }
    let carried: BTreeSet<_> = i.carried.iter().map(|c| &c.finding).collect();
    if carried.len() != i.carried.len() || !carried.is_subset(&ids) {
        return Err(Refusal::IncompleteInventory);
    }
    if r.findings.iter().any(|f| {
        i.findings
            .iter()
            .find(|(id, _)| id == &f.original.id)
            .is_none_or(|(_, d)| d != &f.disposition)
    }) {
        return Err(Refusal::WrongScope);
    }
    Ok(i)
}
#[implements("FR-1685-AC-4", "FR-1686-AC-3")]
pub(super) fn carry(r: &Record, q: &Qualified) -> Result<(), Refusal> {
    let i = inventory(r, q)?;
    if i.findings.iter().any(|(id, d)| {
        matches!(d, None | Some(Disposition::StillOpen))
            && !i.carried.iter().any(|carry| &carry.finding == id)
    }) {
        return Err(Refusal::MissingCarry);
    }
    Ok(())
}
#[implements("FR-1685-AC-2", "FR-1686-AC-2")]
pub(super) fn outcome(
    row: u16,
    prefix: &str,
    mut next: Record,
    q: &Qualified,
    refusal: Option<Refusal>,
    events: Vec<Publication>,
) -> Result<Decision, Refusal> {
    if refusal.is_none() {
        next.revision = next.revision.checked_add(1).ok_or(Refusal::Conflict)?;
    }
    Ok(Decision {
        row: format!("{prefix}-T{row:03}"),
        next,
        refusal,
        events,
        effects: vec![],
        evidence: q.evidence.clone(),
    })
}
#[implements("FR-1685-AC-1")]
pub(super) fn admit(c: &Command, q: &Qualified) -> Result<Decision, Refusal> {
    let Action::Admit { delta } = c.action else {
        return Err(Refusal::WrongPhase);
    };
    actor(&c.scope, q, "request_review")?;
    if q.facts.methods.as_ref().ok_or(Refusal::UnknownEvidence)? != &c.scope.methods {
        return Err(Refusal::WrongScope);
    }
    if subject(q)? != &c.scope.subject {
        return Err(Refusal::WrongScope);
    }
    if q.facts.design.as_ref().ok_or(Refusal::UnknownEvidence)? != &c.scope.design {
        return Err(Refusal::InvalidDelta);
    }
    if delta {
        let prior = q.facts.prior.as_ref().ok_or(Refusal::UnknownEvidence)?;
        if c.scope.prior.as_ref() != Some(&prior.review)
            || prior.state != ReviewState::Resolved
            || prior.design != c.scope.design
            || !rule_statement(&c.scope, q)?
        {
            return Err(Refusal::InvalidDelta);
        }
    }
    Ok(Decision {
        row: "M45-Admission".into(),
        next: Record {
            scope: c.scope.clone(),
            submission: Some(c.original.source.subject.clone()),
            revision: 1,
            review_state: ReviewState::Requested,
            reviewer: None,
            posting: None,
            verification_subject: None,
            findings: vec![],
            recorded: false,
            recorded_event: None,
            recording_cause: None,
            recording_authority: None,
            supersession: None,
            applicable: false,
        },
        refusal: None,
        events: vec![],
        effects: vec![],
        evidence: q.evidence.clone(),
    })
}
#[implements("FR-1685-AC-3")]
fn posting<'a>(r: &Record, q: &'a Qualified) -> Result<&'a Posting, Refusal> {
    let p = q.facts.posting.as_ref().ok_or(Refusal::UnknownEvidence)?;
    let reviewer = r.reviewer.as_ref().ok_or(Refusal::UnknownEvidence)?;
    if p.scope != r.scope
        || p.generation != reviewer.generation
        || p.reviewer != reviewer.principal
        || !r.scope.methods.contains(&p.method)
    {
        return Err(Refusal::WrongScope);
    }
    if p.custody == Custody::Absent {
        return Err(Refusal::WrongScope);
    }
    if let Some(old) = &r.posting {
        if old.intent != p.intent || old.key != p.key || old.attempt != p.attempt {
            return Err(Refusal::Conflict);
        }
        if old.operation != p.operation {
            return Err(Refusal::Conflict);
        }
    }
    Ok(p)
}
#[implements("FR-1685-AC-3")]
fn complete(p: &Posting) -> Result<(), Refusal> {
    let ids: BTreeSet<_> = p.findings.iter().map(|f| &f.id).collect();
    if !p.complete
        || ids.len() != p.findings.len()
        || p.findings
            .iter()
            .any(|f| !p.scope.subject.members.contains(&f.member) || f.author != p.reviewer)
    {
        return Err(Refusal::IncompleteInventory);
    }
    Ok(())
}
#[implements("FR-1685-AC-2")]
fn exit_base(s: ReviewState) -> Result<u16, Refusal> {
    match s {
        ReviewState::Requested => Ok(41),
        ReviewState::Assigned => Ok(45),
        ReviewState::Examining => Ok(49),
        ReviewState::Recording => Ok(53),
        ReviewState::Interrupted => Ok(57),
        ReviewState::FindingsOpen => Ok(61),
        _ => Err(Refusal::ReviewClosed),
    }
}
#[implements("FR-1685-AC-2", "FR-1685-AC-3", "FR-1685-AC-4")]
pub(super) fn transition(r: &Record, c: &Command, q: &Qualified) -> Result<Decision, Refusal> {
    if c.scope != r.scope {
        return Err(Refusal::WrongScope);
    }
    if c.revision != r.revision {
        return Err(Refusal::StaleRevision);
    }
    if c.finding.is_some() {
        return super::finding::transition(r, c, q);
    }
    let mut next = r.clone();
    let mut events = vec![];
    let mut refusal = None;
    let row = match &c.action {
        Action::Assign {}
            if matches!(
                r.review_state,
                ReviewState::Requested | ReviewState::Interrupted | ReviewState::FindingsOpen
            ) =>
        {
            if q.facts.methods.as_ref().ok_or(Refusal::UnknownEvidence)? != &r.scope.methods {
                return Err(Refusal::WrongScope);
            }
            let base = match r.review_state {
                ReviewState::Requested => 1,
                ReviewState::Interrupted => 73,
                _ => 11,
            };
            let a = match actor(&r.scope, q, "review") {
                Ok(a) => a,
                Err(Refusal::ReviewerNotQualified) if base == 1 => {
                    return outcome(
                        2,
                        "M45",
                        next,
                        q,
                        Some(Refusal::ReviewerNotQualified),
                        events,
                    );
                }
                Err(e) => return Err(e),
            };
            if let Err(e) = independent(&r.scope, a) {
                if base == 1 {
                    return outcome(2, "M45", next, q, Some(e), events);
                }
                return Err(e);
            }
            if q.facts.native != Some(NativePhase::Reserved) {
                return Err(Refusal::UnknownEvidence);
            }
            if subject(q)? != r.verification_subject.as_ref().unwrap_or(&r.scope.subject) {
                return Err(Refusal::WrongScope);
            }
            next.reviewer = Some(a.clone());
            if base != 11 {
                next.review_state = ReviewState::Assigned;
            }
            base
        }
        Action::Start {} if r.review_state == ReviewState::Assigned => {
            let a = actor(&r.scope, q, "review")?;
            if r.reviewer.as_ref() != Some(a)
                || q.facts.native.ok_or(Refusal::UnknownEvidence)? != NativePhase::Started
            {
                return Err(Refusal::WrongScope);
            }
            next.review_state = ReviewState::Examining;
            3
        }
        Action::ObservePosting {}
            if matches!(
                r.review_state,
                ReviewState::Examining | ReviewState::Recording
            ) =>
        {
            let p = posting(r, q)?;
            let current = subject(q)? == &r.scope.subject;
            let row = match (r.review_state, p.disposition) {
                (ReviewState::Examining, PostingDisposition::DispatchObserved) => {
                    if current {
                        4
                    } else {
                        5
                    }
                }
                (ReviewState::Examining, PostingDisposition::AttemptRecovered) => {
                    if current {
                        75
                    } else {
                        76
                    }
                }
                (ReviewState::Recording, PostingDisposition::FinalRefused) => 8,
                (ReviewState::Recording, PostingDisposition::Uncertain) => 9,
                (ReviewState::Recording, PostingDisposition::ReconciledAbsent) => 10,
                (ReviewState::Recording, PostingDisposition::ReconciliationPending) => 39,
                (ReviewState::Recording, PostingDisposition::RecordedCurrent) if current => 37,
                (ReviewState::Recording, PostingDisposition::RecordedStale) if !current => 90,
                _ => return Err(Refusal::WrongPhase),
            };
            if matches!(row, 4 | 5) && p.dispatch.is_none() {
                return Err(Refusal::UnknownEvidence);
            }
            if matches!(row, 4 | 37 | 75) {
                current_reviewer(r, q)?;
            }
            if matches!(row, 8 | 10 | 37 | 90) && p.custody != Custody::Settled {
                return Err(Refusal::UnsettledCustody);
            }
            if matches!(row, 8 | 10) && p.record.is_some() {
                return Err(Refusal::WrongScope);
            }
            if matches!(row, 9 | 39) && p.custody != Custody::Unresolved {
                return Err(Refusal::WrongScope);
            }
            if matches!(row, 75 | 76) && p.record.is_none() && p.dispatch.is_none() {
                return Err(Refusal::UnknownEvidence);
            }
            if matches!(row, 37 | 90) {
                complete(p)?;
                if r.recorded {
                    return Err(Refusal::Conflict);
                }
                let record = p.record.clone().ok_or(Refusal::UnknownEvidence)?;
                if r.findings.iter().any(|f| !p.findings.contains(&f.original)) {
                    return Err(Refusal::IncompleteInventory);
                }
                next.findings = p
                    .findings
                    .iter()
                    .map(|f| {
                        r.findings
                            .iter()
                            .find(|old| old.original == *f)
                            .cloned()
                            .unwrap_or(FindingRecord {
                                original: f.clone(),
                                original_event: None,
                                exposed: false,
                                state: FindingState::Open,
                                proposal: None,
                                history: vec![],
                                proposal_events: vec![],
                                verification: None,
                                verification_event: None,
                                disposition: None,
                                disposition_event: None,
                                receipts: vec![],
                            })
                    })
                    .collect();
                next.recorded = true;
                next.applicable = current;
                next.recorded_event = Some(event_ref("E191", &r.scope.review, r.scope.round));
                events.push(Publication::E191 {
                    body: ReviewRecorded {
                        occurred_at: c.occurred_at.clone(),
                        review: ReviewIdentity {
                            id: r.scope.review.issued_id.clone(),
                        },
                        exact_head: GitCommit {
                            hash: r.scope.subject.anchor.clone(),
                        },
                        method: ReviewMethod {
                            id: p.method.clone(),
                        },
                        author: PrincipalIdentity {
                            issuer: p.reviewer.issuer.clone(),
                            id: p.reviewer.issued_id.clone(),
                        },
                        record_id: record.source.subject,
                    },
                });
            }
            next.posting = Some(p.clone());
            next.review_state = if matches!(row, 8 | 10) {
                ReviewState::Examining
            } else {
                ReviewState::Recording
            };
            if matches!(row, 8 | 10) {
                next.posting = None;
            }
            row
        }
        Action::AcceptReview {} if r.review_state == ReviewState::Recording => {
            current_reviewer(r, q)?;
            if q.facts.methods.as_ref().ok_or(Refusal::UnknownEvidence)? != &r.scope.methods {
                return Err(Refusal::WrongScope);
            }
            if !r.recorded || !r.applicable || subject(q)? != &r.scope.subject {
                return Err(Refusal::WrongScope);
            }
            let p = posting(r, q)?;
            if p.disposition != PostingDisposition::RecordedCurrent
                || r.posting.as_ref().and_then(|old| old.record.as_ref()) != p.record.as_ref()
            {
                return Err(Refusal::WrongScope);
            }
            complete(p)?;
            settled(r, q)?;
            let i = inventory(r, q)?;
            if i.findings.len() != p.findings.len() {
                return Err(Refusal::IncompleteInventory);
            }
            for f in &mut next.findings {
                f.exposed = true;
            }
            next.review_state = if p.findings.is_empty() {
                ReviewState::Resolved
            } else {
                ReviewState::FindingsOpen
            };
            if p.findings.is_empty() { 6 } else { 7 }
        }
        Action::Findings {} if r.review_state == ReviewState::FindingsOpen => {
            if subject(q)? != r.verification_subject.as_ref().unwrap_or(&r.scope.subject) {
                return Err(Refusal::WrongScope);
            }
            let i = inventory(r, q)?;
            if i.findings
                .iter()
                .all(|(_, d)| d.is_some_and(|v| v != Disposition::StillOpen))
            {
                next.review_state = ReviewState::Resolved;
                14
            } else {
                13
            }
        }
        Action::MoveHead {} if r.review_state == ReviewState::FindingsOpen => {
            if subject(q)? == &r.scope.subject || q.facts.correction.is_none() {
                return Err(Refusal::WrongScope);
            }
            if !rule_statement(&r.scope, q)?
                || q.facts.design.as_ref().ok_or(Refusal::UnknownEvidence)? != &r.scope.design
            {
                return Err(Refusal::InvalidDelta);
            }
            next.verification_subject = Some(subject(q)?.clone());
            12
        }
        Action::MoveHead {} if r.review_state == ReviewState::Resolved => {
            if subject(q)? == &r.scope.subject {
                return Err(Refusal::WrongScope);
            }
            next.applicable = false;
            40
        }
        Action::Retire { design } => {
            let base = exit_base(r.review_state)?;
            let kind = if *design {
                RetirementKind::DesignInvalidation
            } else {
                RetirementKind::SubjectInvalidation
            };
            if q.facts.retirement_kind.ok_or(Refusal::UnknownEvidence)? != kind {
                return Err(Refusal::WrongScope);
            }
            if *design {
                if q.facts.design.as_ref().ok_or(Refusal::UnknownEvidence)? == &r.scope.design {
                    return Err(Refusal::WrongScope);
                }
            } else if subject(q)? == r.verification_subject.as_ref().unwrap_or(&r.scope.subject) {
                return Err(Refusal::WrongScope);
            }
            settled(r, q)?;
            carry(r, q)?;
            q.facts
                .retirement
                .as_ref()
                .ok_or(Refusal::UnknownEvidence)?;
            if r.supersession.is_some() {
                return Err(Refusal::Conflict);
            }
            next.applicable = false;
            let disposition = q
                .facts
                .supersession_disposition
                .clone()
                .ok_or(Refusal::UnknownEvidence)?;
            match &disposition {
                Supersession::Replaced { head } if head.hash != subject(q)?.anchor => {
                    return Err(Refusal::WrongScope);
                }
                Supersession::Withdrawn { reason } if !*design || reason.trim().is_empty() => {
                    return Err(Refusal::WrongScope);
                }
                _ => {}
            }
            let body = ReviewSuperseded {
                occurred_at: c.occurred_at.clone(),
                review: ReviewIdentity {
                    id: r.scope.review.issued_id.clone(),
                },
                disposition,
            };
            let event_id = event_ref("E196", &r.scope.review, r.scope.round);
            next.supersession = Some(OriginalEvidence {
                source: ix_factory_contracts::identity::SubjectRevision {
                    subject: event_id,
                    revision: "1".into(),
                },
                bytes: serde_json::to_vec(&body).map_err(|_| Refusal::Conflict)?,
            });
            events.push(Publication::E196 { body });
            base + u16::from(*design)
        }
        Action::ApplySupersession {} => {
            let base = exit_base(r.review_state)?;
            if q.facts.retirement_kind.ok_or(Refusal::UnknownEvidence)?
                != RetirementKind::Supersession
            {
                return Err(Refusal::WrongScope);
            }
            settled(r, q)?;
            carry(r, q)?;
            if r.supersession.as_ref() != q.facts.retirement.as_ref() || r.supersession.is_none() {
                return Err(Refusal::WrongScope);
            }
            next.review_state = ReviewState::Superseded;
            next.applicable = false;
            base + 2
        }
        Action::Withdraw {} => {
            if r.review_state == ReviewState::Recording
                && settled(r, q) == Err(Refusal::UnsettledCustody)
            {
                return outcome(74, "M45", next, q, Some(Refusal::UnsettledCustody), events);
            }
            let base = exit_base(r.review_state)?;
            if q.facts.retirement_kind.ok_or(Refusal::UnknownEvidence)?
                != RetirementKind::Withdrawal
            {
                return Err(Refusal::WrongScope);
            }
            settled(r, q)?;
            carry(r, q)?;
            if q.facts.retirement.is_none() {
                return Err(Refusal::UnknownEvidence);
            }
            next.review_state = ReviewState::Withdrawn;
            next.applicable = false;
            base + 3
        }
        Action::NativeEnded { interrupted }
            if matches!(
                r.review_state,
                ReviewState::Assigned | ReviewState::Examining | ReviewState::Recording
            ) =>
        {
            let expected = if *interrupted {
                NativePhase::Interrupted
            } else {
                NativePhase::Lost
            };
            if q.facts.native.ok_or(Refusal::UnknownEvidence)? != expected
                || r.reviewer.as_ref()
                    != Some(q.facts.actor.as_ref().ok_or(Refusal::UnknownEvidence)?)
            {
                return Err(Refusal::WrongScope);
            }
            let offset = u16::from(*interrupted);
            match settled(r, q) {
                Ok(()) => {
                    if r.recorded {
                        return Err(Refusal::WrongPhase);
                    }
                    let row = match r.review_state {
                        ReviewState::Assigned => 65,
                        ReviewState::Examining => 67,
                        _ => 69,
                    };
                    next.review_state = ReviewState::Interrupted;
                    row + offset
                }
                Err(Refusal::UnsettledCustody) if r.review_state == ReviewState::Recording => {
                    71 + offset
                }
                Err(e) => return Err(e),
            }
        }
        _ => {
            return Err(if r.review_state.terminal() {
                Refusal::ReviewClosed
            } else {
                Refusal::WrongPhase
            });
        }
    };
    outcome(row, "M45", next, q, refusal.take(), events)
}
