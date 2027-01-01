// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use super::*;

#[cfg(test)]
#[path = "merge_clock_cases.rs"]
mod clock_row_conformance;

#[cfg(test)]
#[path = "merge_cases.rs"]
mod row_conformance;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Candidate {
    member: Member,
    provider: QualifiedRef,
    target: String,
    design: SubjectRevision,
    freeze: OriginalEvidence,
    group: Option<GroupPin>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct GroupPin {
    pub(super) membership: SubjectRevision,
    pub(super) position: u32,
    pub(super) tree: String,
    pub(super) expected_base: String,
}

impl Candidate {
    fn validate(&self) -> Result<(), Refusal> {
        self.member.validate()?;
        valid(&self.provider)?;
        valid(&self.design)?;
        valid(&self.freeze)?;
        if !target(&self.target) || self.freeze.source.subject.kind != "E041" {
            return Err(Refusal::Scope);
        }
        if let Some(group) = &self.group {
            valid(&group.membership)?;
            if !git_oid(&group.tree) || !git_oid(&group.expected_base) {
                return Err(Refusal::Scope);
            }
        }
        Ok(())
    }

    fn matches(&self, merge: &MergeReceipt) -> bool {
        merge.candidate == self.member
            && merge.target == self.target
            && self
                .group
                .as_ref()
                .is_none_or(|group| group.expected_base == merge.base)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
enum Guard {
    Plan,
    Assignment,
    Generation,
    ReviewerGrant,
    Artifact,
    MemberCoverage,
    GroupTest,
    Assessment,
    Findings,
    Tests,
    Methods,
    Qualification,
    Repository,
    ProtectedEffect,
    ProviderBoundary,
}

const GUARD_OWNERS: &[(Guard, &str)] = &[
    (Guard::Plan, "Planner"),
    (Guard::Assignment, "Case"),
    (Guard::Generation, "Runtime"),
    (Guard::ReviewerGrant, "Seat"),
    (Guard::Artifact, "Build"),
    (Guard::MemberCoverage, "Review"),
    (Guard::GroupTest, "Landing"),
    (Guard::Assessment, "Review"),
    (Guard::Findings, "Finding"),
    (Guard::Tests, "Build"),
    (Guard::Methods, "Methods"),
    (Guard::Qualification, "Declaration"),
    (Guard::Repository, "Repository"),
    (Guard::ProtectedEffect, "Custody"),
    (Guard::ProviderBoundary, "Repository"),
];

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Source {
    revision: SubjectRevision,
    fence: OriginalEvidence,
    original: OriginalEvidence,
    disposition: GuardDisposition,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum GuardDisposition {
    Qualified,
    Refused,
    Unknown,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct GuardCut {
    candidate: Candidate,
    policy: SubjectRevision,
    plan: SubjectRevision,
    required_methods: QualifiedMap<String>,
    accepted_methods: QualifiedMap<Method>,
    author: QualifiedRef,
    lead: QualifiedRef,
    reviewer: QualifiedRef,
    sources: BTreeMap<Guard, Source>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Method {
    revision: String,
    member: Member,
    original: OriginalEvidence,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct MethodPolicy {
    original: OriginalEvidence,
    required: QualifiedMap<String>,
}

/// One owner supplies only its named proof coordinates and associated authoritative values.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct GuardRead {
    candidate: Candidate,
    policy: SubjectRevision,
    plan: SubjectRevision,
    proofs: BTreeMap<Guard, Source>,
    methods: Option<QualifiedMap<Method>>,
    declaration: Option<MethodPolicy>,
    actors: Option<(QualifiedRef, QualifiedRef, QualifiedRef)>,
    reservation: Option<ReservationRead>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct ReservationRead {
    candidate: Candidate,
    attempt: Attempt,
    original: OriginalEvidence,
}

impl ReservationRead {
    fn matches(&self, candidate: &Candidate, attempt: &Attempt) -> bool {
        &self.candidate == candidate
            && &self.attempt == attempt
            && self.original.validate().is_ok()
            && self.original.source == attempt.reservation
    }
}

impl GuardCut {
    #[implements("FR-1690-AC-1")]
    fn status(&self, candidate: &Candidate) -> Result<GuardDisposition, Refusal> {
        self.candidate.validate()?;
        if &self.candidate != candidate {
            return Err(Refusal::Scope);
        }
        valid(&self.policy)?;
        valid(&self.plan)?;
        valid(&self.author)?;
        valid(&self.lead)?;
        valid(&self.reviewer)?;
        if self.reviewer == self.author || self.reviewer == self.lead {
            return Ok(GuardDisposition::Refused);
        }
        let mut originals = BTreeSet::new();
        for record in self.sources.values() {
            valid(&record.revision)?;
            valid(&record.fence)?;
            valid(&record.original)?;
            if !originals.insert(&record.original.source.subject) {
                return Err(Refusal::Scope);
            }
        }
        if self
            .sources
            .values()
            .any(|fact| fact.disposition == GuardDisposition::Refused)
        {
            return Ok(GuardDisposition::Refused);
        }
        if GUARD_OWNERS
            .iter()
            .map(|(guard, _)| *guard)
            .filter(|guard| *guard != Guard::GroupTest || candidate.group.is_some())
            .any(|guard| {
                self.sources
                    .get(&guard)
                    .is_none_or(|source| source.disposition != GuardDisposition::Qualified)
            })
        {
            return Ok(GuardDisposition::Unknown);
        }
        for (id, revision) in &self.required_methods {
            valid(id)?;
            let Some(accepted) = self.accepted_methods.get(id) else {
                return Ok(GuardDisposition::Unknown);
            };
            valid(&accepted.original)?;
            if &accepted.revision != revision || accepted.member != candidate.member {
                return Ok(GuardDisposition::Refused);
            }
        }
        if !self
            .required_methods
            .keys()
            .eq(self.accepted_methods.keys())
        {
            return Ok(GuardDisposition::Refused);
        }
        Ok(GuardDisposition::Qualified)
    }
}

#[implements("FR-1690-AC-1", "FR-1690-AC-2")]
pub(super) fn qualify_cut(
    journal: &mut journal::Journal<'_>,
    subject: &impl Serialize,
    cut: &GuardCut,
    attempt: Option<&Attempt>,
) -> Result<(), Hold> {
    let owners: BTreeSet<_> = GUARD_OWNERS
        .iter()
        .filter(|(guard, _)| *guard != Guard::GroupTest || cut.candidate.group.is_some())
        .map(|(_, owner)| *owner)
        .collect();
    for owner in owners {
        let read: GuardRead =
            super::super::coordination::ingress::attestation(journal, owner, subject)?;
        let expected = GUARD_OWNERS
            .iter()
            .filter(|(guard, source)| {
                *source == owner && (*guard != Guard::GroupTest || cut.candidate.group.is_some())
            })
            .map(|(guard, _)| cut.sources.get(guard).cloned().map(|fact| (*guard, fact)))
            .collect::<Option<BTreeMap<_, _>>>()
            .ok_or(Hold::Unverified(owner))?;
        if read.candidate != cut.candidate
            || read.policy != cut.policy
            || read.plan != cut.plan
            || read.proofs != expected
        {
            return Err(Hold::Unverified(owner));
        }
        match owner {
            "Seat"
                if read.actors.as_ref()
                    != Some(&(cut.author.clone(), cut.lead.clone(), cut.reviewer.clone())) =>
            {
                return Err(Hold::Unverified("current actor grants"));
            }
            "Methods" if read.methods.as_ref() != Some(&cut.accepted_methods) => {
                return Err(Hold::Unverified("current scoped method acceptance"));
            }
            "Declaration"
                if read.declaration.is_none_or(|methods| {
                    methods.original.validate().is_err() || methods.required != cut.required_methods
                }) =>
            {
                return Err(Hold::Unverified("governing required methods"));
            }
            "Custody"
                if attempt.is_some_and(|attempt| {
                    read.reservation
                        .is_none_or(|r| !r.matches(&cut.candidate, attempt))
                }) =>
            {
                return Err(Hold::Unverified("exclusive original M31 reservation"));
            }
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn input_attempt(input: &Input) -> Option<&Attempt> {
    match input {
        Input::Reserve { attempt, .. } | Input::Admit { attempt, .. } => Some(attempt),
        _ => None,
    }
}

pub(super) fn qualify_reservation(
    journal: &mut journal::Journal<'_>,
    subject: &impl Serialize,
    state: &State,
    input: &Input,
) -> Result<(), Hold> {
    let Input::Reserve { attempt, .. } = input else {
        return Ok(());
    };
    let read: ReservationRead =
        super::super::coordination::ingress::attestation(journal, "Custody", subject)?;
    if !read.matches(&state.candidate, attempt) {
        return Err(Hold::Unverified("exclusive original M31 reservation"));
    }
    Ok(())
}

pub(super) fn input_cut(input: &Input) -> Option<&GuardCut> {
    match input {
        Input::Check(cut) | Input::Admit { cut, .. } => Some(cut),
        Input::Authorize(authorization) => Some(&authorization.cut),
        Input::RefMoved {
            current: Some(cut), ..
        } => Some(cut),
        _ => None,
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Clock {
    pub(super) instance: SubjectRevision,
    pub(super) owner: QualifiedRef,
    pub(super) armed_at: u64,
    pub(super) expires: u64,
}

impl Clock {
    fn validate(&self, duration: u64) -> Result<(), Refusal> {
        valid(&self.instance)?;
        valid(&self.owner)?;
        if duration == 0 || self.armed_at.checked_add(duration) != Some(self.expires) {
            return Err(Refusal::Scope);
        }
        Ok(())
    }

    pub(super) fn before(&self, now: u64) -> bool {
        self.armed_at <= now && now < self.expires
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Authorization {
    intent: SubjectRevision,
    clock: Clock,
    duration_override: Option<u64>,
    cut: GuardCut,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct State {
    candidate: Candidate,
    cut: Option<GuardCut>,
    authorization: Option<Authorization>,
    attempt: Option<Attempt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    admission: Option<OriginalEvidence>,
    dispatch: Option<OriginalEvidence>,
    merged: Option<MergeReceipt>,
    finality: Option<OriginalEvidence>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Input {
    Freeze(Candidate),
    Check(GuardCut),
    Authorize(Authorization),
    Hold {
        cut: GuardCut,
        duty: SubjectRevision,
    },
    Reserve {
        attempt: Attempt,
        observed_at: u64,
    },
    Admit {
        attempt: Attempt,
        cut: GuardCut,
        observed_at: u64,
    },
    PinMismatch(Candidate),
    Dispatched(Attempt),
    Merged(MergeReceipt),
    Outside {
        receipt: MergeReceipt,
        no_competitor: OriginalEvidence,
    },
    Refused {
        attempt: Attempt,
        finality: Option<OriginalEvidence>,
    },
    Recovered {
        attempt: Attempt,
        receipt: Option<MergeReceipt>,
        finality: Option<OriginalEvidence>,
    },
    Uncertain(Attempt),
    RefMoved {
        head: String,
        base: Option<String>,
        current: Option<GuardCut>,
        custody: Custody,
    },
    Withdraw {
        custody: Custody,
    },
    Fence {
        custody: Custody,
        observed_at: u64,
        #[serde(default)]
        source: Option<OriginalEvidence>,
    },
    Lapse {
        clock: Clock,
        observed_at: u64,
        custody: Custody,
    },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Custody {
    NoAdmission(OriginalEvidence),
    FinalUnused {
        attempt: Attempt,
        proof: OriginalEvidence,
    },
    Active(Attempt),
}

impl State {
    fn same_attempt(&self, attempt: &Attempt) -> bool {
        self.attempt.as_ref() == Some(attempt)
    }

    fn unused(&self, custody: &Custody) -> Result<bool, Refusal> {
        match custody {
            Custody::NoAdmission(proof) if self.attempt.is_none() && self.dispatch.is_none() => {
                valid(proof)?;
                Ok(proof.source.subject.kind == "merge_not_dispatched")
            }
            Custody::FinalUnused { attempt, proof }
                if self.same_attempt(attempt) && self.dispatch.is_none() =>
            {
                valid(proof)?;
                Ok(matches!(
                    proof.source.subject.kind.as_str(),
                    "E009" | "merge_not_dispatched"
                ))
            }
            _ => Ok(false),
        }
    }

    fn active(&self, custody: &Custody) -> bool {
        matches!(custody, Custody::Active(attempt) if self.same_attempt(attempt))
    }

    fn admit(&self, attempt: &Attempt, cut: &GuardCut, now: u64) -> Result<(), Refusal> {
        let authorization = self
            .authorization
            .as_ref()
            .ok_or(Refusal::Unknown("M47 E198"))?;
        if !self.same_attempt(attempt)
            || !authorization.clock.before(now)
            || &authorization.cut != cut
            || cut.status(&self.candidate)? != GuardDisposition::Qualified
            || self.dispatch.is_some()
            || self.admission.is_some()
            || self.finality.is_some()
            || self.merged.is_some()
        {
            return Err(Refusal::Scope);
        }
        Ok(())
    }
}

#[implements("FR-1690-AC-1")]
pub(super) fn found(command: &super::Input, data: &Input) -> Result<Step, Refusal> {
    let Input::Freeze(candidate) = data else {
        return Err(Refusal::NoTransition);
    };
    candidate.validate()?;
    if !matches!(
        command.event.as_str(),
        "ix://agent-ix/ix-board/E041" | "ix://agent-ix/ix-board/E043"
    ) || command.actor != "case_authority"
    {
        return Err(Refusal::Scope);
    }
    Ok(Step {
        next: super::State::Merge(Box::new(State {
            candidate: candidate.clone(),
            cut: None,
            authorization: None,
            attempt: None,
            admission: None,
            dispatch: None,
            merged: None,
            finality: None,
        })),
        effects: vec![],
    })
}

pub(super) fn owners(input: &Input) -> Vec<&'static str> {
    match input {
        Input::Freeze(_) => vec!["Case", "Repository"],
        Input::Check(cut)
        | Input::Authorize(Authorization { cut, .. })
        | Input::Admit { cut, .. } => {
            let mut owners = vec![
                "Case",
                "Seat",
                "Planner",
                "Declaration",
                "Runtime",
                "Review",
                "Finding",
                "Build",
                "Methods",
                "Custody",
                "Repository",
            ];
            if cut.candidate.group.is_some() {
                owners.push("Landing");
            }
            owners
        }
        Input::Hold { .. } => vec!["Case", "Declaration", "Custody"],
        Input::Reserve { .. } => vec!["Case", "Seat", "Custody"],
        Input::Outside { .. } | Input::Merged(_) | Input::Refused { .. } => {
            vec!["Repository", "Custody"]
        }
        Input::Dispatched(_) | Input::Recovered { .. } | Input::Uncertain(_) => {
            vec!["Reconciliation", "Custody"]
        }
        Input::PinMismatch(_) | Input::RefMoved { .. } => vec!["Repository", "Custody"],
        Input::Withdraw { .. } => vec!["Case", "Custody"],
        Input::Fence { .. } => vec!["Runtime", "Custody"],
        Input::Lapse { .. } => vec!["Clock", "Custody"],
    }
}

pub(super) fn exclusive(
    records: &[Record],
    input: &super::Input,
    prior: Option<&Record>,
) -> Result<(), Hold> {
    let Data::Merge(data) = &input.data else {
        return Ok(());
    };
    let Input::Reserve { .. } = data.as_ref() else {
        return Ok(());
    };
    let Some(Record {
        next: super::State::Merge(own),
        ..
    }) = prior
    else {
        return Err(Hold::Stale);
    };
    let mut seen = BTreeSet::new();
    for record in records.iter().rev() {
        let super::State::Merge(state) = &record.next else {
            continue;
        };
        if !seen.insert(&record.input.scope.subject.subject) || record.same_subject(input) {
            continue;
        }
        if state.candidate.member.repository == own.candidate.member.repository
            && state.candidate.member.pull == own.candidate.member.pull
            && state.attempt.is_some()
            && state.finality.is_none()
            && state.merged.is_none()
        {
            return Err(Hold::Refused("original merge attempt unsettled"));
        }
    }
    Ok(())
}

#[implements("FR-1690-AC-1", "FR-1690-AC-2", "FR-1690-AC-3")]
pub(super) fn apply(
    state: &State,
    command: &super::Input,
    data: &Input,
    operation: &str,
) -> Result<Option<Step>, Refusal> {
    let row: u16 = operation
        .strip_prefix("m47_t")
        .and_then(|x| x.parse().ok())
        .ok_or(Refusal::Model)?;
    let subject = &command.scope.subject.subject;
    let mut next = state.clone();
    let mut effects = Vec::new();
    match (row, data) {
        (1 | 5 | 61 | 63..=67, Input::Check(cut)) => {
            cut.status(&state.candidate)?;
            next.cut = Some(cut.clone());
        }
        (2, Input::Authorize(authorization)) => {
            valid(&authorization.intent)?;
            authorization
                .clock
                .validate(authorization.duration_override.unwrap_or(600_000))?;
            if !matches!(authorization.clock.owner.kind.as_str(), "board_merge_clock")
                || authorization.cut.status(&state.candidate)? != GuardDisposition::Qualified
                || state.cut.as_ref() != Some(&authorization.cut)
            {
                return Err(Refusal::Unknown("current merge guard cut"));
            }
            next.authorization = Some(authorization.clone());
        }
        (3 | 4, Input::Hold { cut, duty }) => {
            valid(duty)?;
            let expected = if row == 3 {
                GuardDisposition::Refused
            } else {
                GuardDisposition::Unknown
            };
            if cut.status(&state.candidate)? != expected {
                return Ok(None);
            }
            next.cut = Some(cut.clone());
        }
        (
            13,
            Input::Reserve {
                attempt,
                observed_at,
            },
        ) => {
            attempt.validate()?;
            let Some(authorization) = &state.authorization else {
                return Ok(None);
            };
            if !authorization.clock.before(*observed_at)
                || authorization.intent != attempt.intent
                || state.attempt.is_some()
            {
                return Err(Refusal::Scope);
            }
            next.attempt = Some(attempt.clone());
        }
        (
            16,
            Input::Admit {
                attempt,
                cut,
                observed_at,
            },
        ) => {
            state.admit(attempt, cut, *observed_at)?;
            next.admission = Some(command.occurrence.clone());
            effects.push(Effect::Invoke {
                attempt: Box::new(attempt.clone()),
            });
        }
        (17, Input::PinMismatch(candidate)) if state.candidate != *candidate => {
            candidate.validate()?;
        }
        (18, Input::Dispatched(attempt)) if state.same_attempt(attempt) => {
            next.dispatch = Some(command.occurrence.clone());
        }
        (20 | 24 | 160, Input::Merged(receipt)) => {
            receipt.validate()?;
            if !state.candidate.matches(receipt)
                || !receipt
                    .attempt
                    .as_ref()
                    .is_some_and(|a| state.same_attempt(a))
            {
                return Err(Refusal::Scope);
            }
            next.merged = Some(receipt.clone());
            effects.push(request(
                RequestKind::ObserveOriginalDelivery,
                &receipt.candidate.case.subject,
            ));
        }
        (
            21 | 25 | 150 | 151 | 164,
            Input::Recovered {
                attempt,
                receipt: Some(receipt),
                finality: None,
            },
        ) if state.same_attempt(attempt) => {
            receipt.validate()?;
            if !state.candidate.matches(receipt) || receipt.attempt.as_ref() != Some(attempt) {
                return Err(Refusal::Scope);
            }
            next.merged = Some(receipt.clone());
            effects.push(request(
                RequestKind::ObserveOriginalDelivery,
                &receipt.candidate.case.subject,
            ));
        }
        (
            26 | 152 | 165,
            Input::Recovered {
                attempt,
                receipt: None,
                finality: Some(finality),
            },
        )
        | (
            97 | 100 | 162,
            Input::Refused {
                attempt,
                finality: Some(finality),
            },
        ) if state.same_attempt(attempt) => {
            valid(finality)?;
            if finality.source.subject.kind != "E009" {
                return Err(Refusal::Scope);
            }
            next.finality = Some(finality.clone());
        }
        (22 | 103 | 104 | 154 | 161, Input::Uncertain(attempt))
        | (
            98 | 101 | 163,
            Input::Refused {
                attempt,
                finality: None,
            },
        )
        | (
            27 | 153 | 166,
            Input::Recovered {
                attempt,
                receipt: None,
                finality: None,
            },
        ) if state.same_attempt(attempt) => {
            effects.push(request(
                RequestKind::ReconcileOriginalMerge,
                &attempt.lookup,
            ));
        }
        (28 | 29, Input::RefMoved { custody, .. }) if state.active(custody) => {}
        (30..=34, Input::RefMoved { head, custody, .. })
            if head != &state.candidate.member.head
                && git_oid(head)
                && state.unused(custody)? =>
        {
            effects.push(publish("E424", subject));
            queue_revocation(&mut next, &mut effects);
        }
        (
            72 | 77 | 82 | 87 | 92,
            Input::RefMoved {
                head,
                base: Some(base),
                current: Some(cut),
                custody,
            },
        ) if state.candidate.group.is_none()
            && head == &state.candidate.member.head
            && git_oid(base)
            && state.unused(custody)?
            && cut.status(&state.candidate)? == GuardDisposition::Qualified => {}
        (
            73 | 78 | 83 | 88 | 93,
            Input::RefMoved {
                custody: Custody::Active(attempt),
                ..
            },
        )
        | (
            99 | 102,
            Input::Withdraw {
                custody: Custody::Active(attempt),
            },
        ) if state.same_attempt(attempt) => {
            effects.push(request(
                RequestKind::ReconcileOriginalMerge,
                &attempt.lookup,
            ));
        }
        (
            74 | 79 | 84 | 89 | 94,
            Input::Outside {
                receipt,
                no_competitor,
            },
        ) if receipt.attempt.is_none() && (row == 94 || state.attempt.is_none()) => {
            receipt.validate()?;
            valid(no_competitor)?;
            if receipt.candidate.repository != state.candidate.member.repository
                || receipt.candidate.pull != state.candidate.member.pull
                || receipt.target != state.candidate.target
                || no_competitor.source.subject.kind != "no_competing_merge"
                || (row == 94
                    && !state.attempt.as_ref().is_some_and(|attempt| {
                        no_competitor.bytes == serde_json::to_vec(attempt).unwrap_or_default()
                    }))
            {
                return Err(Refusal::Scope);
            }
            next.merged = Some(receipt.clone());
            effects.push(request(RequestKind::RecordExternalMergeDivergence, subject));
            effects.push(request(
                RequestKind::ObserveOriginalDelivery,
                &receipt.candidate.case.subject,
            ));
        }
        (75 | 76 | 80 | 81 | 85 | 86 | 90 | 91 | 95 | 96, Input::Withdraw { custody })
            if state.unused(custody)? =>
        {
            queue_revocation(&mut next, &mut effects);
        }
        (70 | 71, Input::Withdraw { custody }) if state.unused(custody)? => {
            revoke(&mut next);
        }
        (
            105 | 107,
            Input::Fence {
                custody,
                observed_at,
                source,
            },
        ) if fence_source(row, source.as_ref())?
            && state.unused(custody)?
            && state
                .authorization
                .as_ref()
                .is_some_and(|a| a.clock.before(*observed_at)) =>
        {
            next.attempt = None;
        }
        (
            106 | 108,
            Input::Fence {
                custody: Custody::Active(attempt),
                source,
                ..
            },
        ) if fence_source(row, source.as_ref())? && state.same_attempt(attempt) => {
            effects.push(request(
                RequestKind::ReconcileOriginalMerge,
                &attempt.lookup,
            ));
        }
        (
            130..=134,
            Input::RefMoved {
                head,
                base: Some(base),
                custody,
                ..
            },
        ) if state
            .candidate
            .group
            .as_ref()
            .is_some_and(|group| &group.expected_base != base)
            && head == &state.candidate.member.head
            && git_oid(base)
            && state.unused(custody)? =>
        {
            queue_revocation(&mut next, &mut effects);
            effects.push(request(RequestKind::RepinGroupTest, subject));
        }
        (
            155 | 156,
            Input::Lapse {
                clock,
                observed_at,
                custody,
            },
        ) if elapsed(state, clock, *observed_at) && state.unused(custody)? => {
            revoke(&mut next);
            effects.push(publish("E423", subject));
        }
        (
            157 | 158,
            Input::Lapse {
                clock,
                observed_at,
                custody: Custody::Active(attempt),
            },
        ) if elapsed(state, clock, *observed_at) && state.same_attempt(attempt) => {
            effects.push(request(
                RequestKind::ReconcileOriginalMerge,
                &attempt.lookup,
            ));
        }
        _ => return Ok(None),
    }
    Ok(Some(Step {
        next: super::State::Merge(Box::new(next)),
        effects,
    }))
}

fn revoke(state: &mut State) -> Option<Authorization> {
    state.attempt = None;
    state.admission = None;
    state.authorization.take()
}

fn queue_revocation(state: &mut State, effects: &mut Vec<Effect>) {
    if let Some(authorization) = revoke(state) {
        effects.push(request(
            RequestKind::RevokeOriginalAuthorization,
            &authorization.intent.subject,
        ));
    }
}

fn fence_source(row: u16, source: Option<&OriginalEvidence>) -> Result<bool, Refusal> {
    let source = source.ok_or(Refusal::Unknown("original Runtime generation event"))?;
    valid(source)?;
    let expected = if matches!(row, 105 | 106) {
        "E149"
    } else {
        "E162"
    };
    Ok(source.source.subject.kind == expected)
}

fn elapsed(state: &State, clock: &Clock, now: u64) -> bool {
    state
        .authorization
        .as_ref()
        .is_some_and(|a| &a.clock == clock && now >= clock.expires)
}

pub(in crate::plan::authority) fn invalidates(previous: &Record, record: &Record) -> bool {
    let (super::State::Merge(prior), super::State::Merge(next)) = (&previous.next, &record.next)
    else {
        return false;
    };
    let already_pended = previous.pend.is_some()
        && prior.authorization == next.authorization
        && prior.attempt == next.attempt;
    !already_pended
        && (prior.authorization.is_some() || prior.cut.is_some())
        && (prior.authorization.is_some() && prior.authorization != next.authorization
            || prior.authorization.is_some() && prior.cut != next.cut
            || prior.attempt.is_some() && next.attempt.is_none()
            || prior.merged.is_none() && next.merged.is_some()
            || previous.phase != record.phase
                && matches!(
                    record.phase.as_str(),
                    "Held" | "Superseded" | "CommitUnknown" | "Merged"
                ))
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum ClockKind {
    Authorization,
    Duty,
    Reconciliation,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ClockProjection {
    kind: ClockKind,
    arm: bool,
    clock: Clock,
    core: OriginalEvidence,
}

pub(super) fn clock_owners(data: &ClockProjection) -> Vec<&'static str> {
    let owner = match data.kind {
        ClockKind::Authorization => "Merge",
        ClockKind::Duty => "Obligation",
        ClockKind::Reconciliation => "Custody",
    };
    vec![owner, "Clock"]
}

pub(super) fn found_clock(command: &super::Input, data: &ClockProjection) -> Result<Step, Refusal> {
    valid(&data.core)?;
    valid(&data.clock.instance)?;
    valid(&data.clock.owner)?;
    if data.clock.expires <= data.clock.armed_at
        || command.scope.subject != data.clock.instance
        || command.event.rsplit('/').next() != Some("M47-MergeClockProjectionReadback")
    {
        return Err(Refusal::Scope);
    }
    Ok(Step {
        next: super::State::MergeClock(Box::new(data.clone())),
        effects: vec![],
    })
}

pub(super) fn apply_clock(
    state: &ClockProjection,
    command: &super::Input,
    data: &ClockProjection,
    operation: &str,
) -> Result<Option<Step>, Refusal> {
    if state != data {
        return Err(Refusal::Scope);
    }
    let (expected, emitted) = match (data.kind, data.arm) {
        (ClockKind::Authorization, true) => ("project_t01", "M47-AuthorizationClockArmed"),
        (ClockKind::Duty, true) => ("project_t02", "M47-MergeDutyArmed"),
        (ClockKind::Reconciliation, true) => ("project_t03", "M47-ReconciliationArmed"),
        (ClockKind::Authorization, false) => ("project_t04", "M47-MergeClockSettled"),
        (ClockKind::Duty, false) => ("project_t05", "M47-MergeClockSettled"),
        (ClockKind::Reconciliation, false) => ("project_t06", "M47-MergeClockSettled"),
    };
    if expected != operation {
        return Ok(None);
    }
    Ok(Some(Step {
        next: super::State::MergeClock(Box::new(data.clone())),
        effects: vec![publish(emitted, &command.scope.subject.subject)],
    }))
}

#[cfg(test)]
pub(super) fn guard_fixture() {
    use super::tests::{member, original, reference, revision};
    let candidate = Candidate {
        member: member(),
        provider: reference("provider", "GitHub"),
        target: "refs/heads/main".into(),
        design: revision("design", "d"),
        freeze: original("E041", "freeze"),
        group: None,
    };
    let method = reference("method", "code-review");
    let mut cut = GuardCut {
        candidate: candidate.clone(),
        policy: revision("policy", "p"),
        plan: revision("plan", "p"),
        required_methods: [(method.clone(), "v1".into())].into(),
        accepted_methods: QualifiedMap::default(),
        author: reference("principal", "author"),
        lead: reference("principal", "lead"),
        reviewer: reference("principal", "reviewer"),
        sources: [
            Guard::Plan,
            Guard::Assignment,
            Guard::Generation,
            Guard::ReviewerGrant,
            Guard::Artifact,
            Guard::MemberCoverage,
            Guard::Assessment,
            Guard::Findings,
            Guard::Tests,
            Guard::Methods,
            Guard::Qualification,
            Guard::Repository,
            Guard::ProtectedEffect,
            Guard::ProviderBoundary,
        ]
        .into_iter()
        .map(|guard| {
            (
                guard,
                Source {
                    revision: revision("owner", "own"),
                    fence: original("fence", "scoped"),
                    original: original("evidence", &format!("{guard:?}")),
                    disposition: GuardDisposition::Qualified,
                },
            )
        })
        .collect(),
    };
    assert_eq!(cut.status(&candidate), Ok(GuardDisposition::Unknown));
    cut.accepted_methods.insert(
        method,
        Method {
            revision: "v1".into(),
            member: candidate.member.clone(),
            original: original("assessment", "accepted"),
        },
    );
    assert_eq!(cut.status(&candidate), Ok(GuardDisposition::Qualified));
    cut.sources
        .get_mut(&Guard::ReviewerGrant)
        .unwrap()
        .disposition = GuardDisposition::Refused;
    assert_eq!(cut.status(&candidate), Ok(GuardDisposition::Refused));
    let clock = Clock {
        instance: revision("timer", "m47-intent"),
        owner: reference("board_merge_clock", "issuer"),
        armed_at: 100,
        expires: 600_100,
    };
    assert!(clock.validate(600_000).is_ok());
    assert!(clock.before(600_099));
    assert!(!clock.before(600_100));
}

pub(super) fn provider_arguments(state: &State, decision: &Original) -> Option<serde_json::Value> {
    let authorization = state.authorization.as_ref()?;
    let cut = journal::digest(&authorization.cut).ok()?;
    Some(serde_json::json!({
        "candidate": state.candidate,
        "attempt": state.attempt.as_ref()?,
        "intent": authorization.intent,
        "authorization_clock": authorization.clock,
        "qualified_guard_snapshot": {"decision": decision, "cut": cut},
    }))
}

pub(super) fn effect_scope(state: &State) -> Option<(&SubjectRevision, u64)> {
    Some((
        &state.candidate.member.case,
        state.authorization.as_ref()?.clock.expires,
    ))
}

pub(super) fn provider(state: &State) -> &QualifiedRef {
    &state.candidate.provider
}

#[implements("FR-1690-AC-3")]
pub(super) fn settled_attempt(input: &Input, wanted: &Attempt, expired_unused: bool) -> bool {
    match input {
        Input::Merged(receipt) => receipt.attempt.as_ref() == Some(wanted),
        Input::Refused { attempt, finality } => attempt == wanted && finality.is_some(),
        Input::Recovered {
            attempt,
            receipt,
            finality,
        } => attempt == wanted && (receipt.is_some() || finality.is_some()),
        Input::Lapse {
            custody: Custody::FinalUnused { attempt, .. },
            ..
        } => expired_unused && attempt == wanted,
        _ => false,
    }
}

pub(super) fn group_custody(state: &State) -> Option<(&GroupPin, &Member, &str, &Attempt)> {
    let group = state.candidate.group.as_ref()?;
    Some((
        group,
        &state.candidate.member,
        &state.candidate.target,
        state.attempt.as_ref()?,
    ))
}

impl ClockProjection {
    pub(super) fn slot(&self) -> (ClockKind, bool) {
        (self.kind, self.arm)
    }
}

#[cfg(test)]
pub(super) fn opening_fixture() -> super::Input {
    use super::tests::{member, original, reference, revision};
    let freeze = original("E041", "freeze");
    super::Input {
        scope: Scope {
            machine: Machine::Merge,
            subject: revision("candidate", "pull"),
            revision: 0,
        },
        event: "ix://agent-ix/ix-board/E041".into(),
        actor: "case_authority".into(),
        occurrence: freeze.clone(),
        data: Data::Merge(Box::new(Input::Freeze(Candidate {
            member: member(),
            provider: reference("provider", "GitHub"),
            target: "refs/heads/main".into(),
            design: revision("design", "d"),
            freeze,
            group: None,
        }))),
    }
}

#[cfg(test)]
pub(super) fn protected_fixture(
    case: &ix_factory_contracts::scope::CaseAuthorityCut,
    attempt: &Attempt,
) -> ([super::Input; 5], serde_json::Value) {
    use super::tests::{original, reference, revision};
    let mut open = opening_fixture();
    let Data::Merge(data) = &mut open.data else {
        panic!("M47 fixture");
    };
    let Input::Freeze(candidate) = data.as_mut() else {
        panic!("M47 freeze");
    };
    candidate.member.case = SubjectRevision {
        subject: case.case.clone(),
        revision: case.pre_revision.clone(),
    };
    let candidate = candidate.clone();
    let method = reference("method", "rust review");
    let cut = GuardCut {
        candidate: candidate.clone(),
        policy: revision("policy", "p"),
        plan: revision("plan", "approved"),
        required_methods: [(method.clone(), "1".into())].into(),
        accepted_methods: [(
            method,
            Method {
                revision: "1".into(),
                member: candidate.member.clone(),
                original: original("approved_method", "original method"),
            },
        )]
        .into(),
        author: reference("principal", "author"),
        lead: reference("principal", "lead"),
        reviewer: reference("principal", "reviewer"),
        sources: GUARD_OWNERS
            .iter()
            .filter(|(guard, _)| *guard != Guard::GroupTest)
            .map(|(guard, _)| {
                let key = format!("{guard:?}");
                (
                    *guard,
                    Source {
                        revision: revision("source", &key),
                        fence: original("fence", &key),
                        original: original("evidence", &key),
                        disposition: GuardDisposition::Qualified,
                    },
                )
            })
            .collect(),
    };
    let authorization = Authorization {
        intent: attempt.intent.clone(),
        clock: Clock {
            owner: reference("board_merge_clock", "owner"),
            instance: revision("clock", "merge"),
            armed_at: 1,
            expires: 81,
        },
        duration_override: Some(80),
        cut: cut.clone(),
    };
    let make = |revision, issuer: &str, event: &str, actor: &str, data| super::Input {
        scope: Scope {
            revision,
            ..open.scope.clone()
        },
        event: format!("ix://agent-ix/{issuer}/{event}"),
        actor: actor.into(),
        occurrence: original(event, &format!("merge operation {revision}")),
        data: Data::Merge(Box::new(data)),
    };
    let check = make(
        1,
        "ix-board",
        "E197",
        "request_authority",
        Input::Check(cut.clone()),
    );
    let authorize = make(
        2,
        "ix-board",
        "E198",
        "merge_controller",
        Input::Authorize(authorization.clone()),
    );
    let reserve = make(
        3,
        "dev-team",
        "E004",
        "effect_store",
        Input::Reserve {
            attempt: attempt.clone(),
            observed_at: 10,
        },
    );
    let admit = make(
        4,
        "ix-board",
        "E199",
        "provider_adapter",
        Input::Admit {
            attempt: attempt.clone(),
            cut,
            observed_at: 10,
        },
    );
    let arguments = serde_json::json!({
        "original": admit.occurrence,
        "decision": admit.scope,
        "row": "M47-T016",
        "arguments": {
            "candidate": candidate,
            "attempt": attempt,
            "intent": authorization.intent,
            "authorization_clock": authorization.clock,
            "qualified_guard_snapshot": {
                "decision": journal::key("Controller", &admit).unwrap(),
                "cut": journal::digest(&authorization.cut).unwrap(),
            },
        }
    });
    ([open, check, authorize, reserve, admit], arguments)
}

#[cfg(test)]
pub(super) fn unused_expiry_fixture(inputs: &[super::Input]) -> super::Input {
    use super::tests::original;

    let [_, _, authorized, _, admitted] = inputs else {
        panic!("M47 admission fixture");
    };
    let (Data::Merge(authorized), Data::Merge(admission)) = (&authorized.data, &admitted.data)
    else {
        panic!("M47 admission fixture");
    };
    let (Input::Authorize(authorization), Input::Admit { attempt, .. }) =
        (authorized.as_ref(), admission.as_ref())
    else {
        panic!("M47 authorized and admitted fixture");
    };
    let event = "M47-IntentExpiryElapsed";
    super::Input {
        scope: Scope {
            revision: 5,
            ..admitted.scope.clone()
        },
        event: format!("ix://agent-ix/ix-board/{event}"),
        actor: "authorization_clock".into(),
        occurrence: original(event, "original merge authorization expired"),
        data: Data::Merge(Box::new(Input::Lapse {
            clock: authorization.clock.clone(),
            observed_at: authorization.clock.expires,
            custody: Custody::FinalUnused {
                attempt: attempt.clone(),
                proof: original("E009", "native fence for exact unused allocation"),
            },
        })),
    }
}

#[cfg(test)]
pub(super) fn witness_cut(
    db: &mut crate::program_store::MemoryStore,
    input: &Input,
    candidate: Option<&Candidate>,
) {
    use super::super::coordination::ingress::attest_fixture;
    use super::tests::original;
    let reservation = |candidate: &Candidate, attempt: &Attempt| ReservationRead {
        candidate: candidate.clone(),
        attempt: attempt.clone(),
        original: OriginalEvidence {
            source: attempt.reservation.clone(),
            bytes: vec![1],
        },
    };
    if let Input::Reserve { attempt, .. } = input {
        attest_fixture(db, "Custody", &reservation(candidate.unwrap(), attempt));
    }
    let Some(cut) = input_cut(input) else {
        return;
    };
    for owner in GUARD_OWNERS
        .iter()
        .map(|(_, owner)| *owner)
        .collect::<BTreeSet<_>>()
    {
        let proofs: BTreeMap<_, _> = GUARD_OWNERS
            .iter()
            .filter_map(|(guard, source)| {
                (*source == owner)
                    .then(|| cut.sources.get(guard).map(|fact| (*guard, fact.clone())))
                    .flatten()
            })
            .collect();
        if proofs.is_empty() {
            continue;
        }
        let read = GuardRead {
            candidate: cut.candidate.clone(),
            policy: cut.policy.clone(),
            plan: cut.plan.clone(),
            proofs,
            methods: (owner == "Methods").then(|| cut.accepted_methods.clone()),
            declaration: (owner == "Declaration").then(|| MethodPolicy {
                original: original("required_method_set", "governing policy"),
                required: cut.required_methods.clone(),
            }),
            actors: (owner == "Seat")
                .then(|| (cut.author.clone(), cut.lead.clone(), cut.reviewer.clone())),
            reservation: (owner == "Custody")
                .then(|| input_attempt(input).map(|attempt| reservation(&cut.candidate, attempt)))
                .flatten(),
        };
        attest_fixture(db, owner, &read);
    }
}

#[cfg(test)]
pub(super) fn fixture_candidate(input: &super::Input) -> &Candidate {
    let Data::Merge(data) = &input.data else {
        panic!("M47 fixture");
    };
    let Input::Freeze(candidate) = data.as_ref() else {
        panic!("M47 freeze");
    };
    candidate
}
