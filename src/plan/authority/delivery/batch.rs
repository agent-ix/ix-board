// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use super::*;

#[cfg(test)]
#[path = "batch_cases.rs"]
mod row_conformance;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Definition {
    plan: SubjectRevision,
    membership: SubjectRevision,
    boundary: SubjectRevision,
    members: Vec<Member>,
    designs: QualifiedMap<SubjectRevision>,
    verification: QualifiedMap<String>,
}

impl Definition {
    fn validate(&self) -> Result<(), Refusal> {
        valid(&self.plan)?;
        valid(&self.membership)?;
        valid(&self.boundary)?;
        members(&self.members)?;
        let expected: BTreeSet<_> = self.members.iter().map(|m| &m.case.subject).collect();
        if !self.designs.keys().eq(expected) || self.verification.is_empty() {
            return Err(Refusal::Scope);
        }
        self.designs.values().try_for_each(valid)?;
        self.verification.iter().try_for_each(|(id, revision)| {
            valid(id)?;
            if revision.trim().is_empty() {
                Err(Refusal::Scope)
            } else {
                Ok(())
            }
        })
    }

    fn scope(&self) -> Result<String, Refusal> {
        journal::digest(&self.members).map_err(|_| Refusal::Conflict)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReviewSubject {
    reference: SubjectRevision,
    membership: SubjectRevision,
    anchor: QualifiedRef,
    ordered: Vec<Member>,
}

impl ReviewSubject {
    fn matches(&self, definition: &Definition, head: &str) -> bool {
        self.membership == definition.membership
            && self.ordered == definition.members
            && self
                .ordered
                .iter()
                .any(|m| m.case.subject == self.anchor && m.head == head)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReviewEvidence {
    subject: ReviewSubject,
    anchor_head: String,
    assessment: OriginalEvidence,
    coverage: QualifiedMap<String>,
    findings: QualifiedMap<Member>,
    #[serde(default)]
    corrected: QualifiedMap<OriginalEvidence>,
}

impl ReviewEvidence {
    fn validate(&self, definition: &Definition) -> Result<(), Refusal> {
        valid(&self.subject.reference)?;
        valid(&self.assessment)?;
        if !self.subject.matches(definition, &self.anchor_head)
            || self
                .findings
                .iter()
                .any(|(id, member)| id.validate().is_err() || !definition.members.contains(member))
            || self.coverage.iter().any(|(case, head)| {
                !definition
                    .members
                    .iter()
                    .any(|member| &member.case.subject == case && &member.head == head)
            })
            || self.corrected.iter().any(|(id, original)| {
                !self.findings.contains_key(id) || original.validate().is_err()
            })
        {
            return Err(Refusal::Scope);
        }
        Ok(())
    }

    fn complete(&self, definition: &Definition) -> bool {
        definition
            .members
            .iter()
            .all(|m| self.coverage.get(&m.case.subject) == Some(&m.head))
            && self.findings.keys().eq(self.corrected.keys())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct HoldState {
    phase: String,
    original: OriginalEvidence,
    condition: QualifiedRef,
    release: Option<OriginalEvidence>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct State {
    definition: Definition,
    test: Option<Verification>,
    held: Option<HoldState>,
    review: Option<ReviewEvidence>,
    merged: QualifiedMap<MergeReceipt>,
    historical: Vec<OriginalEvidence>,
    terminal: Option<OriginalEvidence>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Input {
    Form(Definition),
    DesignMissing(QualifiedRef),
    Dispatch {
        membership: SubjectRevision,
        approved: QualifiedMap<SubjectRevision>,
    },
    Amend(Definition),
    Test(Verification),
    MemberTest(QualifiedRef),
    Review(Box<ReviewEvidence>),
    MissingPass,
    HeadChanged {
        old: Member,
        head: String,
        correction_delta: bool,
        no_dispatch: Option<OriginalEvidence>,
    },
    BeginLanding {
        review: Box<ReviewEvidence>,
        admission: OriginalEvidence,
    },
    Merge {
        receipt: Box<MergeReceipt>,
        delivery: OriginalEvidence,
        final_delivery: QualifiedMap<OriginalEvidence>,
    },
    Refusal {
        current: Member,
        original: OriginalEvidence,
    },
    GroupReturned {
        retained: BTreeSet<QualifiedRef>,
    },
    Hold {
        condition: QualifiedRef,
        pending_merge: Option<Attempt>,
    },
    PendingRelease {
        hold: OriginalEvidence,
        condition: QualifiedRef,
    },
    Resume {
        hold: OriginalEvidence,
        condition: QualifiedRef,
        heads: Vec<Member>,
        readback: Option<Verification>,
    },
    ResolveHold {
        original: OriginalEvidence,
        settlement: OriginalEvidence,
    },
    Terminal {
        disposition: String,
        proof: OriginalEvidence,
    },
    Cancel {
        inventory: QualifiedMap<OriginalEvidence>,
    },
}

#[implements("FR-1688-AC-1")]
pub(super) fn found(command: &super::Input, data: &Input) -> Result<Step, Refusal> {
    let Input::Form(definition) = data else {
        return Err(Refusal::NoTransition);
    };
    definition.validate()?;
    if command.event != "ix://agent-ix/ix-board/M43-FormBatch"
        || command.actor != "planner"
        || command.scope.subject != definition.membership
    {
        return Err(Refusal::Scope);
    }
    Ok(Step {
        next: super::State::Batch(Box::new(State {
            definition: definition.clone(),
            test: None,
            held: None,
            review: None,
            merged: QualifiedMap::default(),
            historical: Vec::new(),
            terminal: None,
        })),
        effects: vec![publish("E216", &command.scope.subject.subject)],
    })
}

pub(super) fn owners(input: &Input) -> Vec<&'static str> {
    match input {
        Input::Form(_) | Input::DesignMissing(_) | Input::Amend(_) => {
            vec!["Planner", "Declaration"]
        }
        Input::Dispatch { .. } => vec!["Planner", "Dispatch", "Case", "Declaration"],
        Input::Test(_) | Input::MemberTest(_) => vec!["Build"],
        Input::Review(_) | Input::MissingPass => vec!["Review", "Case", "Build"],
        Input::HeadChanged { .. } => vec!["Repository", "Custody"],
        Input::BeginLanding { .. } => vec!["Review", "Custody", "Merge", "Landing"],
        Input::Merge { .. } => vec!["Repository", "Custody", "Delivery"],
        Input::Refusal { .. } | Input::ResolveHold { .. } => vec!["Custody", "Planner"],
        Input::GroupReturned { .. } => vec!["Landing"],
        Input::Hold { .. } | Input::PendingRelease { .. } | Input::Resume { .. } => {
            vec!["Planner", "Custody"]
        }
        Input::Terminal { .. } | Input::Cancel { .. } => vec!["Planner", "Custody", "Delivery"],
    }
}

pub(super) fn exclusive(
    records: &[Record],
    input: &super::Input,
    prior: Option<&Record>,
) -> Result<(), Hold> {
    let Data::Batch(data) = &input.data else {
        return Ok(());
    };
    let (Input::Form(definition) | Input::Amend(definition)) = data.as_ref() else {
        return Ok(());
    };
    if let Some(record) = prior
        && let super::State::Batch(state) = &record.next
        && definition.membership == state.definition.membership
    {
        return Err(Hold::Stale);
    }
    let mut seen = BTreeSet::new();
    for record in records.iter().rev() {
        let super::State::Batch(state) = &record.next else {
            continue;
        };
        let subject = &record.input.scope.subject.subject;
        if !seen.insert(subject)
            || record.same_subject(input)
            || matches!(record.phase.as_str(), "Cancelled" | "Landed")
        {
            continue;
        }
        if state.definition.members.iter().any(|member| {
            definition
                .members
                .iter()
                .any(|new| new.case.subject == member.case.subject)
        }) {
            return Err(Hold::Refused("member already has an open batch"));
        }
    }
    Ok(())
}

fn bucket(operation: &str) -> Result<u8, Refusal> {
    operation
        .strip_prefix("m43_b")
        .and_then(|x| x.parse().ok())
        .ok_or(Refusal::Model)
}

#[cfg(test)]
pub(super) fn dispatch_and_hold_fixture(form: &super::Input) -> [super::Input; 2] {
    use super::tests::{original, reference};

    let Data::Batch(data) = &form.data else {
        panic!("M43 fixture");
    };
    let Input::Form(definition) = data.as_ref() else {
        panic!("M43 formation fixture");
    };
    let command = |revision, event, actor: &str, data| super::Input {
        scope: Scope {
            revision,
            ..form.scope.clone()
        },
        event: format!("ix://agent-ix/ix-board/{event}"),
        actor: actor.into(),
        occurrence: original(event, "exact batch operation"),
        data: Data::Batch(Box::new(data)),
    };
    [
        command(
            1,
            "E217",
            "dispatch_lead",
            Input::Dispatch {
                membership: definition.membership.clone(),
                approved: definition.designs.clone(),
            },
        ),
        command(
            2,
            "E218",
            "delivery_controller",
            Input::Hold {
                condition: reference("condition", "exact planned obligation"),
                pending_merge: None,
            },
        ),
    ]
}

#[implements("FR-1688-AC-2", "FR-1688-AC-3", "FR-1688-AC-4")]
pub(super) fn apply(
    prior: &Record,
    state: &State,
    command: &super::Input,
    data: &Input,
    operation: &str,
) -> Result<Option<Step>, Refusal> {
    let mut next = state.clone();
    let mut effects = Vec::new();
    let subject = &command.scope.subject.subject;
    let row = bucket(operation)?;
    match (row, data) {
        (1 | 3, Input::DesignMissing(case)) if state.definition.designs.contains_key(case) => {
            effects.push(request(RequestKind::ApproveMemberDesign, case));
        }
        (
            2 | 4,
            Input::Dispatch {
                membership,
                approved,
            },
        ) if membership == &state.definition.membership
            && approved == &state.definition.designs => {}
        (5..=9, Input::Amend(definition)) => {
            definition.validate()?;
            if definition.membership.subject != state.definition.membership.subject
                || definition.membership.revision == state.definition.membership.revision
                || next
                    .merged
                    .keys()
                    .any(|id| !definition.members.iter().any(|m| &m.case.subject == id))
            {
                return Err(Refusal::Scope);
            }
            for former in state.definition.members.iter().filter(|m| {
                !definition
                    .members
                    .iter()
                    .any(|n| n.case.subject == m.case.subject)
            }) {
                effects.push(request(RequestKind::ReturnMember, &former.case.subject));
            }
            if let Some(test) = &state.test
                && test.verdict == TestOutcome::Live
            {
                effects.push(request(RequestKind::CancelOriginalTest, &test.request));
            }
            next.definition = definition.clone();
            next.test = None;
            next.review = None;
        }
        (10, Input::Test(test)) if test.verdict == TestOutcome::Live => {
            test.validate(&state.definition.membership, &state.definition.scope()?)?;
            if test.commands != state.definition.verification
                || state.test.as_ref().is_some_and(|prior| {
                    matches!(prior.verdict, TestOutcome::Live | TestOutcome::Passed)
                        || prior.request == test.request
                })
            {
                return Err(Refusal::Scope);
            }
            next.test = Some(test.clone());
        }
        (11, Input::MemberTest(case)) if state.definition.designs.contains_key(case) => {}
        (12..=14 | 78 | 79, Input::Test(result)) => {
            let Some(test) = &state.test else {
                return Err(Refusal::Unknown("M36 original batch request"));
            };
            if !test.same_request(result) {
                return Err(Refusal::Scope);
            }
            match (row, result.verdict) {
                (12, TestOutcome::Passed) if test.verdict == TestOutcome::Live => {
                    effects.push(request(RequestKind::ObtainReview, subject))
                }
                (13, TestOutcome::Failed) if test.verdict == TestOutcome::Live => {
                    effects.push(request(RequestKind::CorrectBatch, subject))
                }
                (14, TestOutcome::NoVerdict) if test.verdict == TestOutcome::Live => {
                    effects.push(request(RequestKind::EvaluateNewVerification, subject))
                }
                (78, TestOutcome::Failed) if test == result => {
                    effects.push(request(RequestKind::CorrectBatch, subject))
                }
                (79, TestOutcome::NoVerdict) if test == result => {
                    effects.push(request(RequestKind::EvaluateNewVerification, subject))
                }
                _ => return Ok(None),
            }
            next.test = Some(result.clone());
        }
        (
            15 | 19 | 27 | 28,
            Input::HeadChanged {
                old,
                head,
                correction_delta,
                no_dispatch,
            },
        ) if old.head != *head && git_oid(head) && state.definition.members.contains(old) => {
            match row {
                19 if *correction_delta => return Ok(None),
                27 if !state.merged.is_empty() || no_dispatch.is_none() => return Ok(None),
                28 if state.merged.is_empty() => return Ok(None),
                _ => {}
            }
            if row == 28 {
                effects.push(request(
                    RequestKind::QualifyChangedMemberRevision,
                    &old.case.subject,
                ));
            } else {
                if let Some(test) = &state.test
                    && test.verdict == TestOutcome::Live
                {
                    effects.push(request(RequestKind::CancelOriginalTest, &test.request));
                }
                next.test = None;
                let member = next
                    .definition
                    .members
                    .iter_mut()
                    .find(|member| &**member == old)
                    .ok_or(Refusal::Scope)?;
                member.head.clone_from(head);
                next.review = None;
            }
        }
        (16 | 18 | 20 | 21, Input::Review(review)) => {
            review.validate(&state.definition)?;
            if let Some(prior) = &state.review
                && (prior.subject != review.subject
                    || prior
                        .findings
                        .iter()
                        .any(|(id, member)| review.findings.get(id) != Some(member))
                    || prior
                        .corrected
                        .iter()
                        .any(|(id, proof)| review.corrected.get(id) != Some(proof)))
            {
                return Err(Refusal::Scope);
            }
            if row == 16
                && !state
                    .test
                    .as_ref()
                    .is_some_and(|test| test.verdict == TestOutcome::Passed)
            {
                return Err(Refusal::Unknown("exact batch pass"));
            }
            if row == 18 && review.findings.is_empty() {
                return Ok(None);
            }
            if row == 16 {
                effects.push(request(
                    RequestKind::RecordJointReview,
                    &review.subject.reference.subject,
                ));
            }
            next.review = Some(review.as_ref().clone());
        }
        (17, Input::MissingPass)
            if !state
                .test
                .as_ref()
                .is_some_and(|test| test.verdict == TestOutcome::Passed) => {}
        (22, Input::BeginLanding { review, admission }) => {
            review.validate(&state.definition)?;
            valid(admission)?;
            if !review.complete(&state.definition)
                || state.review.as_ref() != Some(review.as_ref())
                || !matches!(admission.source.subject.kind.as_str(), "E198" | "E220")
            {
                return Err(Refusal::Scope);
            }
            next.review = Some(review.as_ref().clone());
        }
        (
            23 | 24,
            Input::Merge {
                receipt,
                delivery,
                final_delivery,
            },
        ) => {
            receipt.validate()?;
            valid(delivery)?;
            let case = &receipt.candidate.case.subject;
            if !state.definition.members.contains(&receipt.candidate)
                || receipt.attempt.is_none()
                || delivery.source.subject.kind != "E202"
                || state.merged.contains_key(case)
            {
                return Err(Refusal::Scope);
            }
            next.merged.insert(case.clone(), receipt.as_ref().clone());
            let all = next.merged.len() == state.definition.members.len();
            if (row == 24) != all {
                return Ok(None);
            }
            if all {
                if !final_delivery.keys().eq(next.merged.keys()) {
                    return Err(Refusal::Unknown("M48 member deliveries"));
                }
                for delivered in final_delivery.values() {
                    valid(delivered)?;
                    if delivered.source.subject.kind != "E202" {
                        return Err(Refusal::Scope);
                    }
                }
                next.terminal = Some(command.occurrence.clone());
                effects.push(publish("E219", subject));
            }
        }
        (26, Input::Refusal { current, original })
            if state.definition.members.contains(current)
                && original.source.subject.kind == "E200" =>
        {
            valid(original)?;
            effects.push(request(
                RequestKind::RetainMemberMergeDuty,
                &current.case.subject,
            ));
        }
        (29 | 30, Input::GroupReturned { retained })
            if retained.iter().eq(state.merged.keys()) && (row == 29) == retained.is_empty() => {}
        (
            31..=44,
            Input::Hold {
                condition,
                pending_merge,
            },
        ) => {
            valid(condition)?;
            if matches!(row, 43 | 44) != pending_merge.is_some() {
                return Ok(None);
            }
            if let Some(attempt) = pending_merge {
                attempt.validate()?;
            }
            next.held = Some(HoldState {
                phase: prior.phase.clone(),
                original: command.occurrence.clone(),
                condition: condition.clone(),
                release: None,
            });
        }
        (
            45..=54 | 61..=77,
            Input::Resume {
                hold,
                condition,
                heads,
                readback,
            },
        ) => {
            let Some(saved) = &state.held else {
                return Ok(None);
            };
            if saved.original != *hold || saved.condition != *condition {
                return Err(Refusal::Scope);
            }
            if matches!(row, 67..=74 | 77) && saved.release.is_none() {
                return Err(Refusal::Unknown("original pending batch hold release"));
            }
            if !heads
                .iter()
                .zip(&state.definition.members)
                .all(|(now, old)| {
                    now.case == old.case && now.repository == old.repository && now.pull == old.pull
                })
                || heads.len() != state.definition.members.len()
            {
                return Err(Refusal::Scope);
            }
            let changed = heads != &state.definition.members;
            if matches!(row, 75..=77) {
                if saved.phase != "Testing" || !changed {
                    return Ok(None);
                }
                members(heads)?;
                if let Some(test) = state
                    .test
                    .as_ref()
                    .filter(|test| test.verdict == TestOutcome::Live)
                {
                    effects.push(request(RequestKind::CancelOriginalTest, &test.request));
                }
                next.definition.members.clone_from(heads);
                next.test = None;
                next.review = None;
            } else if matches!(row, 61..=66 | 72..=74) {
                if saved.phase != "Testing" || changed {
                    return Ok(None);
                }
                let test = state
                    .test
                    .as_ref()
                    .ok_or(Refusal::Unknown("M36 retained test"))?;
                let read = readback
                    .as_ref()
                    .ok_or(Refusal::Unknown("M36 original test readback"))?;
                if !test.same_request(read) {
                    return Err(Refusal::Scope);
                }
                let qualifies = match row {
                    61 | 62 | 72 => read.verdict == TestOutcome::Live,
                    63 | 64 | 73 => read.verdict == TestOutcome::Passed,
                    _ => matches!(read.verdict, TestOutcome::Failed | TestOutcome::NoVerdict),
                };
                if !qualifies {
                    return Ok(None);
                }
                next.test = Some(read.clone());
            } else {
                let phase = match row {
                    45 | 50 | 67 => "Planned",
                    46 | 51 | 68 => "Speccing",
                    47 | 52 | 69 => "Coding",
                    48 | 53 | 70 => "InReview",
                    _ => "Landing",
                };
                if saved.phase != phase || changed {
                    return Ok(None);
                }
            }
            next.held = None;
        }
        (25 | 55..=60, Input::Terminal { disposition, proof }) => {
            valid(proof)?;
            let wanted = if row == 25 { "landed" } else { "cancelled" };
            if state.terminal.as_ref() != Some(proof) || disposition != wanted {
                return Ok(None);
            }
        }
        (
            80,
            Input::ResolveHold {
                original,
                settlement,
            },
        ) => {
            valid(settlement)?;
            if !next
                .held
                .as_ref()
                .is_some_and(|held| held.original == *original)
            {
                return Ok(None);
            }
        }
        (81..=86, Input::Cancel { inventory }) => {
            let expected: BTreeSet<_> = state
                .definition
                .members
                .iter()
                .map(|m| &m.case.subject)
                .collect();
            if !state.merged.is_empty()
                || !inventory.keys().eq(expected)
                || state.terminal.is_some()
            {
                return Err(Refusal::Reconcile("M47 batch merge inventory"));
            }
            for (member, absence) in inventory {
                valid(absence)?;
                if absence.source.subject.kind != "merge_not_dispatched" {
                    return Err(Refusal::Scope);
                }
                effects.push(request(RequestKind::AccountCancelledMember, member));
            }
            next.terminal = Some(command.occurrence.clone());
            effects.push(publish("E219", subject));
        }
        _ => return Ok(None),
    }
    next.historical.push(command.occurrence.clone());
    Ok(Some(Step {
        next: super::State::Batch(Box::new(next)),
        effects,
    }))
}

/// A verified release can wait on independent evidence without reissuing the original.
pub(super) fn pending_release(
    prior: &Record,
    command: &super::Input,
    data: &Input,
) -> Result<Option<Step>, Refusal> {
    let (super::State::Batch(state), Input::PendingRelease { hold, condition }) =
        (&prior.next, data)
    else {
        return Ok(None);
    };
    if prior.phase != "Held"
        || !matches!(
            command.occurrence.source.subject.kind.as_str(),
            "E030" | "E045"
        )
        || !matches!(command.actor.as_str(), "plan_reader" | "receipt_reader")
    {
        return Err(Refusal::Scope);
    }
    let mut next = state.clone();
    let saved = next.held.as_mut().ok_or(Refusal::Scope)?;
    if &saved.original != hold || &saved.condition != condition || saved.release.is_some() {
        return Err(Refusal::Conflict);
    }
    saved.release = Some(command.occurrence.clone());
    Ok(Some(Step {
        next: super::State::Batch(next),
        effects: vec![request(
            RequestKind::ReconcileBatchHoldRelease,
            &command.scope.subject.subject,
        )],
    }))
}

#[cfg(test)]
pub(super) fn definition_fixture(
    plan: SubjectRevision,
    membership: SubjectRevision,
    boundary: SubjectRevision,
    members: Vec<Member>,
    designs: QualifiedMap<SubjectRevision>,
    verification: QualifiedMap<String>,
) -> Definition {
    Definition {
        plan,
        membership,
        boundary,
        members,
        designs,
        verification,
    }
}

#[cfg(test)]
pub(super) fn hold_fixture() {
    use super::tests::{original, reference};
    let mut command = super::tests::batch();
    let mut opened = transition(None, &command, vec![]).unwrap();
    let super::State::Batch(state) = &mut opened.next else {
        panic!("expected Batch");
    };
    let mut test = Verification {
        request: reference("request", "build"),
        pin: state.definition.membership.clone(),
        scope: state.definition.scope().unwrap(),
        commands: state.definition.verification.clone(),
        verdict: TestOutcome::Live,
    };
    state.test = Some(test.clone());
    let hold = original("E218", "hold");
    let condition = reference("condition", "spec");
    state.held = Some(HoldState {
        phase: "Testing".into(),
        original: hold.clone(),
        condition: condition.clone(),
        release: None,
    });
    let heads = state.definition.members.clone();
    opened.phase = "Held".into();
    command.scope.revision = 1;
    command.event = "ix://agent-ix/ix-board/E045".into();
    command.occurrence = original("E045", "release");
    command.actor = model::get(Machine::Batch)
        .unwrap()
        .rows
        .iter()
        .find(|row| row.binding.id == "M43-B66")
        .unwrap()
        .binding
        .actor
        .clone();
    test.verdict = TestOutcome::Failed;
    command.data = Data::Batch(Box::new(Input::Resume {
        hold,
        condition,
        heads,
        readback: Some(test.clone()),
    }));
    let resumed = transition(Some(&opened), &command, vec![]).unwrap();
    let super::State::Batch(state) = resumed.next else {
        panic!("expected Batch");
    };
    assert_eq!(resumed.phase, "Testing");
    assert_eq!(state.test, Some(test));
    assert!(resumed.effects.is_empty());
}

pub(super) fn formation(input: &Input) -> Option<(&SubjectRevision, &[Member], String)> {
    match input {
        Input::Form(definition) | Input::Amend(definition) => Some((
            &definition.plan,
            &definition.members,
            journal::digest(definition).ok()?,
        )),
        _ => None,
    }
}

pub(super) fn verify_landing_admission(
    journal: &mut journal::Journal<'_>,
    operation: &Original,
    command: &super::Input,
    input: &Input,
) -> Result<(), Hold> {
    let Input::BeginLanding { review, admission } = input else {
        return Ok(());
    };
    let owner = match admission.source.subject.kind.as_str() {
        "E198" => "Merge",
        "E220" => "Landing",
        _ => return Err(Hold::Refused("M43 exact landing admission")),
    };
    let retained: (OriginalEvidence, ReviewSubject, SubjectRevision) =
        super::super::coordination::ingress::attestation(journal, owner, &(operation, command))?;
    if retained.0 != *admission
        || retained.1 != review.subject
        || retained.2 != review.assessment.source
    {
        return Err(Hold::Unverified("M43 admission and original review"));
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn governed_fixture(input: &mut Input, plan: &str, case: &str) {
    if let Input::Form(definition) = input {
        definition.plan.subject.issuer = "M04".into();
        definition.plan.subject.issued_id = plan.into();
        let first = &mut definition.members[0];
        let design = definition.designs.remove(&first.case.subject).unwrap();
        first.case.subject.issued_id = case.into();
        first.case.revision = "5".into();
        definition
            .designs
            .insert(first.case.subject.clone(), design);
    }
}

#[cfg(test)]
pub(super) fn review_and_terminal_fixture() {
    use super::tests::{member_two, original, reference, revision};
    let formed = super::tests::batch();
    let mut retained = transition(None, &formed, Vec::new()).unwrap();
    let super::State::Batch(state) = &mut retained.next else {
        panic!("batch fixture");
    };
    let sibling = member_two();
    state
        .definition
        .designs
        .insert(sibling.case.subject.clone(), revision("design", "sibling"));
    state.definition.members.push(sibling);
    let definition = state.definition.clone();
    let primary = definition.members[0].clone();
    let finding = reference("finding", "original finding");
    let mut review = ReviewEvidence {
        subject: ReviewSubject {
            reference: revision("review", "original"),
            membership: definition.membership.clone(),
            anchor: primary.case.subject.clone(),
            ordered: definition.members.clone(),
        },
        anchor_head: primary.head.clone(),
        assessment: original("E191", "attributed assessment"),
        coverage: QualifiedMap::default(),
        findings: [(finding.clone(), primary.clone())].into(),
        corrected: QualifiedMap::default(),
    };
    for member in &definition.members {
        review
            .coverage
            .insert(member.case.subject.clone(), member.head.clone());
    }
    review
        .corrected
        .insert(finding.clone(), original("E195", "accepted correction"));
    state.review = Some(review.clone());
    retained.phase = "InReview".into();
    let make = |revision, event: &str, actor: &str, data| super::Input {
        scope: Scope {
            revision,
            ..formed.scope.clone()
        },
        event: format!("ix://agent-ix/ix-board/{event}"),
        actor: actor.into(),
        occurrence: original(event, &format!("batch command {revision}")),
        data: Data::Batch(Box::new(data)),
    };
    let admission = original("E198", "bound admission");
    let mut substitute = review.clone();
    substitute.subject.reference = revision("review", "different subject");
    let start = |review| {
        make(
            1,
            "M43-EvidenceReadback",
            "receipt_reader",
            Input::BeginLanding {
                review: Box::new(review),
                admission: admission.clone(),
            },
        )
    };
    assert_eq!(
        transition(Some(&retained), &start(substitute), Vec::new()),
        Err(Refusal::Scope)
    );
    let mut uncorrected = review.clone();
    uncorrected.corrected.remove(&finding);
    assert_eq!(
        transition(Some(&retained), &start(uncorrected), Vec::new()),
        Err(Refusal::Scope)
    );
    let landing = transition(Some(&retained), &start(review), Vec::new()).unwrap();
    assert_eq!(landing.row, "M43-B22");
    let landed = |revision, member: &Member, final_delivery| {
        make(
            revision,
            "E201",
            "repository_adapter",
            Input::Merge {
                receipt: Box::new(MergeReceipt {
                    original: original("E201", &member.case.subject.issued_id),
                    candidate: member.clone(),
                    target: "refs/heads/main".into(),
                    base: "1".repeat(40),
                    commit: "2".repeat(40),
                    attempt: Some(Attempt {
                        intent: super::tests::revision("intent", "exact"),
                        reservation: super::tests::revision("reservation", "exact"),
                        lookup: reference("lookup", "exact"),
                        attempt: reference("attempt", &member.case.subject.issued_id),
                    }),
                }),
                delivery: original("E202", &member.case.subject.issued_id),
                final_delivery,
            },
        )
    };
    let partial = transition(
        Some(&landing),
        &landed(2, &primary, QualifiedMap::default()),
        Vec::new(),
    )
    .unwrap();
    assert_eq!(partial.row, "M43-B23");
    assert!(partial.effects.is_empty());
    let cancel = make(
        3,
        "M43-CancellationAuthorized",
        "delivery_controller",
        Input::Cancel {
            inventory: QualifiedMap::default(),
        },
    );
    assert!(matches!(
        transition(Some(&partial), &cancel, Vec::new()),
        Err(Refusal::NoTransition)
    ));
    let mut held = partial.clone();
    held.phase = "Held".into();
    assert!(matches!(
        transition(Some(&held), &cancel, Vec::new()),
        Err(Refusal::Reconcile(_))
    ));
    let mut complete = QualifiedMap::default();
    for member in &definition.members {
        complete.insert(
            member.case.subject.clone(),
            original("E202", &member.case.subject.issued_id),
        );
    }
    let terminal = landed(3, &definition.members[1], complete);
    let finished = transition(Some(&partial), &terminal, Vec::new()).unwrap();
    assert_eq!(finished.row, "M43-B24");
    assert_eq!(
        finished.effects,
        [publish("E219", &formed.scope.subject.subject)]
    );
    assert!(finished.same_occurrence(&terminal));
    assert_eq!(
        transition(Some(&finished), &terminal, Vec::new()),
        Err(Refusal::Stale)
    );
}
