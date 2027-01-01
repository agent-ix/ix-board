// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use super::*;

#[cfg(test)]
#[path = "closure_cases.rs"]
mod row_conformance;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ticket {
    pub(super) workspace: QualifiedRef,
    pub(super) issue: QualifiedRef,
    pub(super) identifier: String,
    pub(super) case: SubjectRevision,
}

impl Ticket {
    pub(super) fn validate(&self) -> Result<(), Refusal> {
        valid(&self.workspace)?;
        valid(&self.issue)?;
        valid(&self.case)?;
        if self.identifier.trim().is_empty()
            || !crate::tracker::valid_linear_issue_id(&self.issue.issued_id)
        {
            return Err(Refusal::Scope);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Part {
    member: Member,
    target: String,
    frozen_binding: OriginalEvidence,
    tickets: BTreeSet<QualifiedRef>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) enum PartProof {
    Merge {
        receipt: Box<MergeReceipt>,
        ancestry: OriginalEvidence,
    },
    Exception {
        approval: OriginalEvidence,
        part: QualifiedRef,
        ticket: QualifiedRef,
    },
    Missing(OriginalEvidence),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CloseReceipt {
    original: OriginalEvidence,
    ticket: Ticket,
    tracker_revision: SubjectRevision,
    attempt: Option<Attempt>,
}

impl CloseReceipt {
    fn validate(&self, ticket: &Ticket) -> Result<(), Refusal> {
        valid(&self.original)?;
        valid(&self.tracker_revision)?;
        if self.ticket != *ticket
            || self.tracker_revision.subject != ticket.issue
            || self.original.source.subject.kind != "E205"
        {
            return Err(Refusal::Scope);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CloseAuthorization {
    attempt: Attempt,
    revision: SubjectRevision,
    authority: OriginalEvidence,
    delivery: OriginalEvidence,
    deadline: merge::Clock,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct State {
    ticket: Ticket,
    parts: QualifiedMap<Part>,
    proofs: QualifiedMap<PartProof>,
    delivered: Option<OriginalEvidence>,
    authorization: Option<CloseAuthorization>,
    dispatched: Option<OriginalEvidence>,
    final_no_effect: Option<OriginalEvidence>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    previous_attempts: Vec<SettledAttempt>,
    premature: Option<CloseReceipt>,
    closed: Option<CloseReceipt>,
    clock: Option<merge::Clock>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct SettledAttempt {
    authorization: CloseAuthorization,
    dispatched: Option<OriginalEvidence>,
    no_effect: OriginalEvidence,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Input {
    Open {
        ticket: Ticket,
        parts: QualifiedMap<Part>,
        announcement: OriginalEvidence,
        original_merge: Option<(QualifiedRef, PartProof)>,
    },
    ObservePart {
        part: QualifiedRef,
        proof: PartProof,
    },
    Superseded(OriginalEvidence),
    Cancelled(OriginalEvidence),
    Evaluate {
        proofs: QualifiedMap<PartProof>,
        arm: Option<merge::Clock>,
    },
    PrematureRequest(QualifiedRef),
    Authorize(CloseAuthorization),
    RemainingDuty(SubjectRevision),
    Request {
        authorization: CloseAuthorization,
        observed_at: u64,
    },
    Dispatched(Attempt),
    ProviderClosed(CloseReceipt),
    Uncertain {
        attempt: Attempt,
        arm: Option<merge::Clock>,
    },
    NoEffect {
        attempt: Attempt,
        original: OriginalEvidence,
    },
    Recovered {
        attempt: Attempt,
        closed: Option<Box<CloseReceipt>>,
        final_no_effect: Option<OriginalEvidence>,
    },
    EarlyClosed(CloseReceipt),
    Reopened {
        prior: CloseReceipt,
        revision: SubjectRevision,
    },
    AcceptEarly(CloseReceipt),
    Rebind {
        attempt: Attempt,
        original: OriginalEvidence,
    },
    Deadline {
        clock: merge::Clock,
        observed_at: u64,
        unused: Option<OriginalEvidence>,
    },
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Delivery {
    Complete,
    Mixed,
    Missing,
    Unknown,
}

impl State {
    fn proof(&self, id: &QualifiedRef, proof: &PartProof) -> Result<(), Refusal> {
        let part = self.parts.get(id).ok_or(Refusal::Scope)?;
        match proof {
            PartProof::Merge { receipt, ancestry } => {
                receipt.validate()?;
                valid(ancestry)?;
                if receipt.candidate != part.member
                    || receipt.target != part.target
                    || !part.tickets.contains(&self.ticket.issue)
                {
                    return Err(Refusal::Scope);
                }
            }
            PartProof::Exception {
                approval,
                part,
                ticket,
            } => {
                valid(approval)?;
                if part != id || ticket != &self.ticket.issue {
                    return Err(Refusal::Scope);
                }
            }
            PartProof::Missing(original) => valid(original)?,
        }
        Ok(())
    }

    #[implements("FR-1691-AC-1")]
    fn evaluate(&mut self, proofs: &QualifiedMap<PartProof>) -> Result<Delivery, Refusal> {
        for (id, proof) in proofs {
            self.proof(id, proof)?;
            if let Some(retained) = self.proofs.get(id)
                && !matches!(retained, PartProof::Missing(_))
                && retained != proof
            {
                return Err(Refusal::Conflict);
            }
            self.proofs.insert(id.clone(), proof.clone());
        }
        if !self.proofs.keys().eq(self.parts.keys()) {
            return Ok(Delivery::Unknown);
        }
        let qualified = self
            .proofs
            .values()
            .filter(|proof| !matches!(proof, PartProof::Missing(_)))
            .count();
        Ok(if qualified == self.parts.len() {
            Delivery::Complete
        } else if qualified == 0 {
            Delivery::Missing
        } else {
            Delivery::Mixed
        })
    }

    fn attempt(&self, attempt: &Attempt) -> bool {
        self.authorization
            .as_ref()
            .is_some_and(|authorization| &authorization.attempt == attempt)
    }

    fn closed(&self, receipt: &CloseReceipt) -> Result<(), Refusal> {
        receipt.validate(&self.ticket)?;
        if self.delivered.is_none()
            || !receipt
                .attempt
                .as_ref()
                .is_some_and(|attempt| self.attempt(attempt))
        {
            return Err(Refusal::Scope);
        }
        Ok(())
    }
}

pub(super) fn found(command: &super::Input, input: &Input) -> Result<Step, Refusal> {
    let Input::Open {
        ticket,
        parts,
        announcement,
        original_merge,
    } = input
    else {
        return Err(Refusal::NoTransition);
    };
    ticket.validate()?;
    valid(announcement)?;
    if parts.is_empty()
        || parts.len() > 256
        || command.scope.subject != ticket.case
        || command.actor != "board"
        || !matches!(announcement.source.subject.kind.as_str(), "E198" | "E201")
        || command.occurrence != *announcement
    {
        return Err(Refusal::Scope);
    }
    for (id, part) in parts {
        valid(id)?;
        part.member.validate()?;
        valid(&part.frozen_binding)?;
        if !part.tickets.contains(&ticket.issue)
            || part.member.pull != *id
            || !target(&part.target)
            || part.frozen_binding.source.subject.kind != "E041"
        {
            return Err(Refusal::Scope);
        }
    }
    let mut state = State {
        ticket: ticket.clone(),
        parts: parts.clone(),
        proofs: QualifiedMap::default(),
        delivered: None,
        authorization: None,
        dispatched: None,
        final_no_effect: None,
        previous_attempts: Vec::new(),
        premature: None,
        closed: None,
        clock: None,
    };
    match (announcement.source.subject.kind.as_str(), original_merge) {
        ("E198", None) => {}
        ("E201", Some((part, proof @ PartProof::Merge { receipt, .. })))
            if &receipt.original == announcement =>
        {
            state.proof(part, proof)?;
            state.proofs.insert(part.clone(), proof.clone());
        }
        _ => return Err(Refusal::Scope),
    }
    Ok(Step {
        next: super::State::Closure(Box::new(state)),
        effects: vec![],
    })
}

pub(super) fn founding_row(input: &Input) -> Option<(&'static str, &'static str)> {
    match input {
        Input::Open {
            original_merge: Some(_),
            ..
        } => Some(("M48-T02/T03", "CheckingDelivery")),
        Input::Open { .. } => Some(("M48-T01", "AwaitingDelivery")),
        _ => None,
    }
}

pub(super) fn owners(input: &Input) -> Vec<&'static str> {
    match input {
        Input::Open { .. } => vec!["Case", "Merge", "Repository"],
        Input::ObservePart { .. } | Input::Evaluate { .. } => {
            vec!["Case", "Repository", "Delivery"]
        }
        Input::Superseded(_) | Input::Cancelled(_) => vec!["Case", "Custody"],
        Input::PrematureRequest(_) | Input::RemainingDuty(_) => vec!["Case", "Custody"],
        Input::Authorize(_) | Input::Request { .. } => {
            vec!["Case", "Seat", "Custody", "Tracker", "Delivery"]
        }
        Input::Dispatched(_) | Input::Uncertain { .. } => vec!["Reconciliation", "Custody"],
        Input::ProviderClosed(_) | Input::NoEffect { .. } | Input::Recovered { .. } => {
            vec!["Tracker", "Custody"]
        }
        Input::EarlyClosed(_) | Input::Reopened { .. } | Input::AcceptEarly(_) => {
            vec!["Case", "Tracker", "Delivery"]
        }
        Input::Rebind { .. } => vec!["Seat", "Custody"],
        Input::Deadline { .. } => vec!["Clock", "Custody"],
    }
}

#[implements("FR-1691-AC-2", "FR-1691-AC-3", "FR-1691-AC-4")]
pub(super) fn apply(
    state: &State,
    command: &super::Input,
    data: &Input,
    operation: &str,
) -> Result<Option<Step>, Refusal> {
    let subject = &command.scope.subject.subject;
    let mut next = state.clone();
    let mut effects = Vec::new();
    match (operation, data) {
        (
            "m48_t03" | "m48_t09_merge" | "m48_t23_latermerge",
            Input::ObservePart { part, proof },
        ) => {
            let PartProof::Merge { receipt, .. } = proof else {
                return Ok(None);
            };
            if receipt.original != command.occurrence
                || (operation == "m48_t23_latermerge" && state.premature.is_none())
            {
                return Err(Refusal::Scope);
            }
            next.evaluate(&[(part.clone(), proof.clone())].into())?;
        }
        ("m48_t04", Input::Superseded(proof)) => valid(proof)?,
        ("m48_t05", Input::Cancelled(proof))
            if state.authorization.is_none() && state.delivered.is_none() =>
        {
            valid(proof)?;
            if proof.source.subject.kind != "E048" {
                return Err(Refusal::Scope);
            }
            effects.push(publish("M48-ClosureFinalized", subject));
        }
        (
            "m48_t06"
            | "m48_t07"
            | "m48_t08"
            | "m48_t09_evidence"
            | "m48_t10"
            | "m48_t23_provedelivery",
            Input::Evaluate { proofs, arm },
        ) => {
            let delivery = next.evaluate(proofs)?;
            match operation {
                "m48_t06" | "m48_t10" | "m48_t23_provedelivery"
                    if delivery == Delivery::Complete
                        && state.delivered.is_none()
                        && (operation != "m48_t23_provedelivery" || state.premature.is_some()) =>
                {
                    next.delivered = Some(command.occurrence.clone());
                    next.clock = arm.clone();
                    effects.push(publish("E202", subject));
                }
                "m48_t07" if delivery == Delivery::Mixed => {
                    next.clock = arm.clone();
                    effects.push(publish("E425", subject));
                }
                "m48_t08" if matches!(delivery, Delivery::Unknown | Delivery::Missing) => {
                    effects.push(request(RequestKind::ReadMissingDelivery, subject));
                }
                "m48_t09_evidence"
                    if delivery != Delivery::Complete
                        && !proofs.is_empty()
                        && next.proofs != state.proofs => {}
                _ => return Ok(None),
            }
        }
        ("m48_t11", Input::PrematureRequest(part))
            if state.parts.contains_key(part)
                && state
                    .proofs
                    .get(part)
                    .is_none_or(|proof| matches!(proof, PartProof::Missing(_))) =>
        {
            effects.push(request(RequestKind::ReadMissingDelivery, part));
        }
        ("m48_t12" | "m48_t21", Input::Authorize(authorization))
            if state.delivered.as_ref() == Some(&authorization.delivery) =>
        {
            authorization.attempt.validate()?;
            valid(&authorization.revision)?;
            valid(&authorization.authority)?;
            if authorization.revision.subject != state.ticket.issue
                || !authorization
                    .deadline
                    .before(authorization.deadline.armed_at)
                || (operation == "m48_t21"
                    && (state.final_no_effect.is_none()
                        || state.authorization.as_ref().is_some_and(|prior| {
                            prior.attempt.attempt == authorization.attempt.attempt
                        })))
                || (operation == "m48_t12" && state.authorization.is_some())
            {
                return Err(Refusal::Scope);
            }
            if operation == "m48_t21" {
                let prior = state.authorization.as_ref().ok_or(Refusal::Scope)?;
                let no_effect = state.final_no_effect.as_ref().ok_or(Refusal::Scope)?;
                if state.previous_attempts.iter().any(|previous| {
                    previous.authorization.attempt.attempt == authorization.attempt.attempt
                }) {
                    return Err(Refusal::Scope);
                }
                next.previous_attempts.push(SettledAttempt {
                    authorization: prior.clone(),
                    dispatched: state.dispatched.clone(),
                    no_effect: no_effect.clone(),
                });
                next.dispatched = None;
                next.clock = None;
            }
            next.authorization = Some(authorization.clone());
            next.final_no_effect = None;
            effects.push(publish("E203", subject));
            effects.push(publish("E004", subject));
        }
        ("m48_t13", Input::RemainingDuty(duty)) => {
            valid(duty)?;
            effects.push(request(RequestKind::CompleteClosure, &duty.subject));
        }
        (
            "m48_t14",
            Input::Request {
                authorization,
                observed_at,
            },
        ) if state.authorization.as_ref() == Some(authorization)
            && authorization.deadline.before(*observed_at)
            && state.dispatched.is_none() =>
        {
            effects.push(Effect::Invoke {
                attempt: Box::new(authorization.attempt.clone()),
            });
        }
        ("m48_t14_dispatch", Input::Dispatched(attempt)) if state.attempt(attempt) => {
            next.dispatched = Some(command.occurrence.clone());
        }
        ("m48_t15" | "m48_t18_linear", Input::ProviderClosed(receipt)) => {
            state.closed(receipt)?;
            if receipt.original != command.occurrence {
                return Err(Refusal::Scope);
            }
            next.closed = Some(receipt.clone());
            next.clock = None;
            if operation == "m48_t18_linear" {
                effects.push(publish("M48-UnconfirmedResolved", subject));
            }
            effects.push(publish("M48-ClosureFinalized", subject));
        }
        ("m48_t16" | "m48_t27", Input::Uncertain { attempt, arm }) if state.attempt(attempt) => {
            next.clock = arm.clone();
            effects.push(publish("M48-UnconfirmedRecorded", subject));
            effects.push(request(
                RequestKind::ReconcileOriginalClose,
                &attempt.lookup,
            ));
        }
        ("m48_t17", Input::NoEffect { attempt, original }) if state.attempt(attempt) => {
            no_effect(original)?;
            next.final_no_effect = Some(original.clone());
        }
        (
            "m48_t18_reconcile" | "m48_t22",
            Input::Recovered {
                attempt,
                closed: Some(receipt),
                final_no_effect: None,
            },
        ) if state.attempt(attempt) => {
            state.closed(receipt)?;
            next.closed = Some(receipt.as_ref().clone());
            next.clock = None;
            if operation == "m48_t18_reconcile" {
                effects.push(publish("M48-UnconfirmedResolved", subject));
            }
            effects.push(publish("M48-ClosureFinalized", subject));
        }
        (
            "m48_t19",
            Input::Recovered {
                attempt,
                closed: None,
                final_no_effect: Some(original),
            },
        ) if state.attempt(attempt) => {
            no_effect(original)?;
            next.final_no_effect = Some(original.clone());
            next.clock = None;
            effects.push(publish("M48-UnconfirmedResolved", subject));
            effects.push(request(RequestKind::CompleteClosure, subject));
        }
        (
            "m48_t20",
            Input::Recovered {
                attempt,
                closed: None,
                final_no_effect: None,
            },
        ) if state.attempt(attempt) => {
            effects.push(request(
                RequestKind::ReconcileOriginalClose,
                &attempt.lookup,
            ));
        }
        (
            "m48_t23_1" | "m48_t23_2" | "m48_t23_3" | "m48_t23_4" | "m48_t23_5",
            Input::EarlyClosed(receipt),
        ) => {
            receipt.validate(&state.ticket)?;
            if receipt.attempt.is_some()
                || receipt.original != command.occurrence
                || state.dispatched.is_some()
            {
                return Err(Refusal::Scope);
            }
            next.premature = Some(receipt.clone());
            effects.push(request(RequestKind::RecordPrematureTrackerClose, subject));
        }
        ("m48_t24", Input::Reopened { prior, revision })
            if state.premature.as_ref() == Some(prior) =>
        {
            valid(revision)?;
            if revision.subject != state.ticket.issue || revision == &prior.tracker_revision {
                return Err(Refusal::Scope);
            }
            next.authorization = None;
            next.clock = None;
            effects.push(publish("M48-ClosureFinalized", subject));
        }
        ("m48_t25", Input::AcceptEarly(receipt))
            if state.premature.as_ref() == Some(receipt) && state.delivered.is_some() =>
        {
            receipt.validate(&state.ticket)?;
            next.closed = Some(receipt.clone());
            next.clock = None;
            effects.push(publish("M48-ClosureFinalized", subject));
        }
        ("m48_t26", Input::Rebind { attempt, original })
            if state.attempt(attempt) && state.dispatched.is_none() =>
        {
            no_effect(original)?;
            next.authorization = None;
        }
        (
            "m48_t28",
            Input::Deadline {
                clock,
                observed_at,
                unused: Some(proof),
            },
        ) => {
            if !state
                .authorization
                .as_ref()
                .is_some_and(|auth| &auth.deadline == clock)
                || clock.before(*observed_at)
                || *observed_at < clock.armed_at
                || state.dispatched.is_some()
            {
                return Ok(None);
            }
            no_effect(proof)?;
            next.authorization = None;
        }
        (
            "m48_t31_clock_1" | "m48_t31_clock_2" | "m48_t31_clock_3" | "m48_t31_clock_4",
            Input::Deadline {
                clock,
                observed_at,
                unused: None,
            },
        ) if state.clock.as_ref() == Some(clock) && *observed_at >= clock.expires => {
            effects.push(request(RequestKind::ClosureDue, subject));
        }
        _ => return Ok(None),
    }
    Ok(Some(Step {
        next: super::State::Closure(Box::new(next)),
        effects,
    }))
}

fn no_effect(original: &OriginalEvidence) -> Result<(), Refusal> {
    valid(original)?;
    if !matches!(
        original.source.subject.kind.as_str(),
        "E009" | "tracker_close_not_dispatched"
    ) {
        return Err(Refusal::Reconcile("original Linear attempt"));
    }
    Ok(())
}

pub(super) fn ticket(input: &Input, wanted: &str) -> bool {
    match input {
        Input::Open { ticket, .. } => ticket.identifier == wanted,
        Input::ProviderClosed(receipt)
        | Input::EarlyClosed(receipt)
        | Input::AcceptEarly(receipt) => receipt.ticket.identifier == wanted,
        _ => false,
    }
}

pub(super) fn state_ticket(state: &State, wanted: &str) -> bool {
    state.ticket.identifier == wanted
}

pub(super) fn settled_attempt(input: &Input, wanted: &QualifiedRef) -> bool {
    match input {
        Input::ProviderClosed(receipt) => receipt
            .attempt
            .as_ref()
            .is_some_and(|a| &a.attempt == wanted),
        Input::NoEffect { attempt, .. } => &attempt.attempt == wanted,
        Input::Recovered {
            attempt,
            closed,
            final_no_effect,
        } => &attempt.attempt == wanted && (closed.is_some() || final_no_effect.is_some()),
        _ => false,
    }
}

#[cfg(test)]
pub(super) fn premature_fixture() {
    use super::tests::{member, original, reference, revision};
    let candidate = member();
    let ticket = Ticket {
        workspace: reference("workspace", "linear"),
        issue: reference("issue", "01000000-0000-0000-0000-000000000001"),
        identifier: "SWM-1".into(),
        case: candidate.case.clone(),
    };
    let target = "refs/heads/main".to_owned();
    let parts = [(
        candidate.pull.clone(),
        Part {
            member: candidate.clone(),
            target: target.clone(),
            frozen_binding: original("E041", "freeze"),
            tickets: [ticket.issue.clone()].into(),
        },
    )]
    .into();
    let announcement = original("E198", "intent");
    let mut command = super::Input {
        scope: Scope {
            machine: Machine::Closure,
            subject: ticket.case.clone(),
            revision: 0,
        },
        event: "ix://agent-ix/ix-board/E198".into(),
        actor: "board".into(),
        occurrence: announcement.clone(),
        data: Data::Closure(Box::new(Input::Open {
            ticket: ticket.clone(),
            parts,
            announcement,
            original_merge: None,
        })),
    };
    let super::State::Closure(state) = transition(None, &command, vec![]).unwrap().next else {
        panic!("closure state");
    };
    let premature = CloseReceipt {
        original: original("E205", "early"),
        tracker_revision: SubjectRevision {
            subject: ticket.issue.clone(),
            revision: "completed".into(),
        },
        ticket: ticket.clone(),
        attempt: None,
    };
    assert!(
        apply(
            &state,
            &command,
            &Input::AcceptEarly(premature.clone()),
            "m48_t25"
        )
        .unwrap()
        .is_none()
    );
    command.occurrence = premature.original.clone();
    let Some(Step {
        next: super::State::Closure(early),
        effects,
    }) = apply(
        &state,
        &command,
        &Input::EarlyClosed(premature.clone()),
        "m48_t23_1",
    )
    .unwrap()
    else {
        panic!("retain early close");
    };
    assert!(
        effects
            .iter()
            .all(|effect| !matches!(effect, Effect::Invoke { .. }))
    );
    let mut receipt = MergeReceipt {
        original: original("E201", "merge"),
        candidate: candidate.clone(),
        target: "refs/heads/elsewhere".into(),
        base: "1".repeat(40),
        commit: "2".repeat(40),
        attempt: None,
    };
    let wrapped = |receipt| PartProof::Merge {
        receipt: Box::new(receipt),
        ancestry: original("ancestry", "main"),
    };
    assert!(matches!(
        early.proof(&candidate.pull, &wrapped(receipt.clone())),
        Err(Refusal::Scope)
    ));
    receipt.target = target;
    command.occurrence = original("M48-EvaluateDelivery", "evaluation");
    let Some(Step {
        next: super::State::Closure(delivered),
        ..
    }) = apply(
        &early,
        &command,
        &Input::Evaluate {
            proofs: [(candidate.pull, wrapped(receipt))].into(),
            arm: None,
        },
        "m48_t23_provedelivery",
    )
    .unwrap()
    else {
        panic!("qualified delivery");
    };
    let Some(Step {
        next: super::State::Closure(closed),
        effects,
    }) = apply(
        &delivered,
        &command,
        &Input::AcceptEarly(premature.clone()),
        "m48_t25",
    )
    .unwrap()
    else {
        panic!("settle retained early close");
    };
    assert_eq!(closed.premature, Some(premature.clone()));
    assert_eq!(closed.closed, Some(premature));
    assert_eq!(
        effects,
        [publish(
            "M48-ClosureFinalized",
            &revision("change", "SWM-1").subject
        )]
    );
}

pub(super) fn matches_closed(state: &State, ticket: &Ticket, tracker: &OriginalEvidence) -> bool {
    state.delivered.is_some()
        && state
            .closed
            .as_ref()
            .is_some_and(|closed| &closed.original == tracker && &closed.ticket == ticket)
}

pub(super) fn provider_arguments(state: &State) -> Option<serde_json::Value> {
    let authorization = state.authorization.as_ref()?;
    Some(serde_json::json!({
        "ticket": state.ticket,
        "tracker_revision": authorization.revision,
        "delivery": authorization.delivery,
        "attempt": authorization.attempt,
        "authorization": authorization.authority,
        "deadline": authorization.deadline,
    }))
}

pub(super) fn effect_scope(state: &State) -> Option<(&SubjectRevision, u64)> {
    Some((
        &state.ticket.case,
        state.authorization.as_ref()?.deadline.expires,
    ))
}

pub(super) fn provider(state: &State) -> &QualifiedRef {
    &state.ticket.workspace
}

#[cfg(test)]
pub(super) fn opening_fixture() -> super::Input {
    use super::tests::{member, reference};
    let candidate = member();
    let ticket = Ticket {
        workspace: reference("workspace", "linear"),
        issue: reference("issue", "01000000-0000-0000-0000-000000000001"),
        identifier: "SWM-1".into(),
        case: candidate.case.clone(),
    };
    open_fixture(ticket)
}

#[cfg(test)]
pub(super) fn open_fixture(ticket: Ticket) -> super::Input {
    use super::tests::{member, original};
    let candidate = Member {
        case: ticket.case.clone(),
        ..member()
    };
    let source = original("E201", "observed");
    let receipt = MergeReceipt {
        original: source.clone(),
        candidate: candidate.clone(),
        target: "refs/heads/main".into(),
        base: "1".repeat(40),
        commit: "2".repeat(40),
        attempt: None,
    };
    let parts = [(
        candidate.pull.clone(),
        Part {
            member: candidate.clone(),
            target: "refs/heads/main".into(),
            frozen_binding: original("E041", "freeze"),
            tickets: [ticket.issue.clone()].into(),
        },
    )]
    .into();
    super::Input {
        scope: Scope {
            machine: Machine::Closure,
            subject: ticket.case.clone(),
            revision: 0,
        },
        event: "ix://agent-ix/ix-board/E201".into(),
        actor: "board".into(),
        occurrence: source.clone(),
        data: Data::Closure(Box::new(Input::Open {
            ticket,
            parts,
            announcement: source,
            original_merge: Some((
                candidate.pull,
                PartProof::Merge {
                    receipt: Box::new(receipt),
                    ancestry: original("ancestry", "main"),
                },
            )),
        })),
    }
}

#[cfg(test)]
pub(super) fn finalization_fixture(ticket: Ticket) -> [super::Input; 4] {
    use super::tests::original;

    let opened = open_fixture(ticket.clone());
    let received = CloseReceipt {
        original: original("E205", "retained premature receipt"),
        tracker_revision: SubjectRevision {
            subject: ticket.issue.clone(),
            revision: "completed".into(),
        },
        ticket,
        attempt: None,
    };
    let command = |revision, actor: &str, occurrence: OriginalEvidence, data| super::Input {
        scope: Scope {
            revision,
            ..opened.scope.clone()
        },
        event: format!("ix://agent-ix/ix-board/{}", occurrence.source.subject.kind),
        actor: actor.into(),
        occurrence,
        data: Data::Closure(Box::new(data)),
    };
    let early = command(
        1,
        "linear",
        received.original.clone(),
        Input::EarlyClosed(received.clone()),
    );
    let evaluated = command(
        2,
        "board",
        original("M48-EvaluateDelivery", "prove delivery"),
        Input::Evaluate {
            proofs: QualifiedMap::default(),
            arm: None,
        },
    );
    let closed = command(
        3,
        "board",
        original("M48-EvaluateDelivery", "settle original receipt"),
        Input::AcceptEarly(received),
    );
    [opened, early, evaluated, closed]
}

#[cfg(test)]
pub(super) fn protected_fixture(
    case: &ix_factory_contracts::scope::CaseAuthorityCut,
    attempt: &Attempt,
) -> ([super::Input; 4], serde_json::Value) {
    use super::tests::{original, reference, revision};
    let ticket = super::release::tracker_fixture(case);
    let opened = open_fixture(ticket.clone());
    let command = |revision, event: &str, actor: &str, data| super::Input {
        scope: Scope {
            revision,
            ..opened.scope.clone()
        },
        event: format!("ix://agent-ix/ix-board/{event}"),
        actor: actor.into(),
        occurrence: original(event, &format!("closure operation {revision}")),
        data: Data::Closure(Box::new(data)),
    };
    let proved = command(
        1,
        "M48-EvaluateDelivery",
        "board",
        Input::Evaluate {
            proofs: QualifiedMap::default(),
            arm: None,
        },
    );
    let authorization = CloseAuthorization {
        attempt: attempt.clone(),
        revision: SubjectRevision {
            subject: ticket.issue,
            revision: "open-revision".into(),
        },
        authority: original("E203", "closure-authority"),
        delivery: proved.occurrence.clone(),
        deadline: merge::Clock {
            instance: revision("clock", "closure"),
            owner: reference("closure-clock", "owner"),
            armed_at: 1,
            expires: 80,
        },
    };
    let authorized = command(
        2,
        "M48-EvaluateDelivery",
        "board",
        Input::Authorize(authorization.clone()),
    );
    let admitted = command(
        3,
        "E204",
        "requester",
        Input::Request {
            authorization: authorization.clone(),
            observed_at: 10,
        },
    );
    let ticket = super::release::tracker_fixture(case);
    let arguments = serde_json::json!({
        "original": admitted.occurrence,
        "decision": admitted.scope,
        "row": "M48-T14",
        "arguments": {
            "ticket": ticket, "tracker_revision": authorization.revision,
            "delivery": authorization.delivery, "attempt": authorization.attempt,
            "authorization": authorization.authority, "deadline": authorization.deadline
        }
    });
    ([opened, proved, authorized, admitted], arguments)
}

#[cfg(test)]
pub(super) fn uncertainty_fixture() {
    use super::tests::{original, reference, revision};
    let (_, scope) = super::super::coordination::assignment::tests::issued_fixture();
    let attempt = |name| Attempt {
        intent: revision("intent", name),
        reservation: revision("E391", name),
        lookup: reference("lookup", name),
        attempt: reference("attempt", name),
    };
    let first = attempt("first");
    let (inputs, _) = protected_fixture(&scope, &first);
    let mut prior = None;
    for input in &inputs {
        prior = Some(transition(prior.as_ref(), input, Vec::new()).unwrap());
    }
    let admitted = prior.unwrap();
    let make = |revision, issuer: &str, event: &str, actor: &str, data| super::Input {
        scope: Scope {
            revision,
            ..admitted.input.scope.clone()
        },
        event: format!("ix://agent-ix/{issuer}/{event}"),
        actor: actor.into(),
        occurrence: original(event, &format!("closure evaluation {revision}")),
        data: Data::Closure(Box::new(data)),
    };
    let dispatch = make(
        4,
        "dev-team",
        "E005",
        "adapter",
        Input::Dispatched(first.clone()),
    );
    let dispatched = transition(Some(&admitted), &dispatch, Vec::new()).unwrap();
    let expiry = merge::Clock {
        instance: revision("clock", "original uncertainty"),
        owner: reference("closure-clock", "owner"),
        armed_at: 20,
        expires: 48,
    };
    let uncertain = make(
        5,
        "dev-team",
        "E008",
        "adapter",
        Input::Uncertain {
            attempt: first.clone(),
            arm: Some(expiry),
        },
    );
    let unconfirmed = transition(Some(&dispatched), &uncertain, Vec::new()).unwrap();
    let ticket = super::release::tracker_fixture(&scope);
    let mut linear = make(
        6,
        "ix-board",
        "E205",
        "linear",
        Input::ProviderClosed(CloseReceipt {
            original: original("E205", "provider outcome"),
            tracker_revision: SubjectRevision {
                subject: ticket.issue.clone(),
                revision: "closed".into(),
            },
            ticket: ticket.clone(),
            attempt: Some(first.clone()),
        }),
    );
    linear.occurrence = original("E205", "provider outcome");
    let closed = transition(Some(&unconfirmed), &linear, Vec::new()).unwrap();
    assert_eq!(closed.row, "M48-T18-Linear");
    assert_eq!(
        closed.effects,
        [
            publish("M48-UnconfirmedResolved", &linear.scope.subject.subject),
            publish("M48-ClosureFinalized", &linear.scope.subject.subject),
        ]
    );
    let mut successor = ticket;
    successor.case.revision = "successor".into();
    let reopened = open_fixture(successor);
    assert!(!closed.same_subject(&reopened));
    assert!(transition(None, &reopened, Vec::new()).is_ok());
    let proof = original("E009", "first-attempt proved unused");
    let reconciled = make(
        6,
        "dev-team",
        "E009",
        "reconciler",
        Input::Recovered {
            attempt: first.clone(),
            closed: None,
            final_no_effect: Some(proof.clone()),
        },
    );
    let settled = transition(Some(&unconfirmed), &reconciled, Vec::new()).unwrap();
    let super::State::Closure(state) = &settled.next else {
        panic!("closure fixture");
    };
    let mut authorization = state.authorization.clone().unwrap();
    authorization.attempt = attempt("second");
    let retry = make(
        7,
        "ix-board",
        "M48-EvaluateDelivery",
        "board",
        Input::Authorize(authorization.clone()),
    );
    let reauthorized = transition(Some(&settled), &retry, Vec::new()).unwrap();
    let super::State::Closure(current) = &reauthorized.next else {
        panic!("closure fixture");
    };
    assert!(current.dispatched.is_none() && current.clock.is_none());
    assert_eq!(current.previous_attempts[0].authorization.attempt, first);
    assert_eq!(current.previous_attempts[0].no_effect, proof);
    let next = make(
        8,
        "ix-board",
        "E204",
        "requester",
        Input::Request {
            authorization,
            observed_at: 12,
        },
    );
    assert_eq!(
        transition(Some(&reauthorized), &next, Vec::new())
            .unwrap()
            .row,
        "M48-T14"
    );
}
