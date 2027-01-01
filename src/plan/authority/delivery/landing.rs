// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use super::*;

#[cfg(test)]
#[path = "landing_cases.rs"]
mod row_conformance;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Definition {
    membership: SubjectRevision,
    plan: SubjectRevision,
    ordered: Vec<Member>,
    contributors: QualifiedMap<QualifiedMap<String>>,
    target: String,
    base: String,
    tree: String,
}

impl Definition {
    fn union(&self) -> Result<QualifiedMap<String>, Refusal> {
        let mut commands = QualifiedMap::default();
        for contribution in self.contributors.values() {
            for (command, revision) in contribution {
                valid(command)?;
                if revision.trim().is_empty() {
                    return Err(Refusal::Scope);
                }
                if commands
                    .insert(command.clone(), revision.clone())
                    .is_some_and(|old| old != *revision)
                {
                    return Err(Refusal::Conflict);
                }
            }
        }
        if commands.is_empty() {
            return Err(Refusal::Unknown("declared combined verification"));
        }
        Ok(commands)
    }

    fn test_scope(&self) -> Result<String, Refusal> {
        journal::digest(&(&self.ordered, &self.target, &self.base, &self.tree))
            .map_err(|_| Refusal::Conflict)
    }

    fn validate(&self) -> Result<(), Refusal> {
        valid(&self.membership)?;
        valid(&self.plan)?;
        members(&self.ordered)?;
        let expected: BTreeSet<_> = self
            .ordered
            .iter()
            .map(|member| &member.case.subject)
            .collect();
        if !self.contributors.keys().eq(expected)
            || !target(&self.target)
            || !git_oid(&self.base)
            || !git_oid(&self.tree)
        {
            return Err(Refusal::Scope);
        }
        self.union().map(drop)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct State {
    definition: Definition,
    expected_base: String,
    test: Option<Verification>,
    inflight: Option<Attempt>,
    landed: Vec<MergeReceipt>,
    partition: Option<Partition>,
    pending_dissolution: Option<OriginalEvidence>,
    terminal: Option<OriginalEvidence>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Partition {
    landed: Vec<QualifiedRef>,
    returning: Vec<QualifiedRef>,
}

impl State {
    fn next_member(&self) -> Option<&Member> {
        self.definition.ordered.get(self.landed.len())
    }

    fn partition(&self) -> Partition {
        Partition {
            landed: self
                .landed
                .iter()
                .map(|receipt| receipt.candidate.case.subject.clone())
                .collect(),
            returning: self
                .definition
                .ordered
                .iter()
                .skip(self.landed.len())
                .map(|member| member.case.subject.clone())
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Input {
    Form(Definition),
    Test(Verification),
    Repin {
        membership: SubjectRevision,
        base: String,
        tree: String,
        heads: Vec<Member>,
    },
    MemberChanged {
        member: Member,
        head: String,
        unused: OriginalEvidence,
    },
    BatchHeld {
        affected: Vec<QualifiedRef>,
        unused: OriginalEvidence,
    },
    Dissolve {
        cause: OriginalEvidence,
        unused: OriginalEvidence,
        partition: Partition,
    },
    ProjectDissolution(Partition),
    PendingDissolution {
        attempt: Attempt,
        authority: OriginalEvidence,
    },
    Begin {
        candidate: Member,
        expected_base: String,
        attempt: Attempt,
        test: QualifiedRef,
    },
    Merged(MergeReceipt),
    NotApplied {
        attempt: Attempt,
        finality: OriginalEvidence,
        current_pins: bool,
    },
    Uncertain(Attempt),
    Account {
        returned: QualifiedMap<OriginalEvidence>,
    },
    ProjectTerminal(OriginalEvidence),
}

#[implements("FR-1689-AC-1")]
pub(super) fn found(command: &super::Input, data: &Input) -> Result<Step, Refusal> {
    let Input::Form(definition) = data else {
        return Err(Refusal::NoTransition);
    };
    definition.validate()?;
    if command.event != "ix://agent-ix/ix-board/M44-FormLandingGroup"
        || command.actor != "planner"
        || command.scope.subject != definition.membership
    {
        return Err(Refusal::Scope);
    }
    Ok(Step {
        next: super::State::Landing(Box::new(State {
            definition: definition.clone(),
            expected_base: definition.base.clone(),
            test: None,
            inflight: None,
            landed: Vec::new(),
            partition: None,
            pending_dissolution: None,
            terminal: None,
        })),
        effects: vec![publish("E220", &command.scope.subject.subject)],
    })
}

pub(super) fn owners(input: &Input) -> Vec<&'static str> {
    match input {
        Input::Form(_) => vec!["Planner", "Batch", "Review", "Repository"],
        Input::Test(_) => vec!["Build", "Repository"],
        Input::Repin { .. } | Input::MemberChanged { .. } => vec!["Repository", "Custody"],
        Input::BatchHeld { .. } => vec!["Batch", "Custody"],
        Input::Begin { .. } => vec!["Merge", "Custody", "Repository"],
        Input::Merged(_) => vec!["Repository", "Merge", "Custody"],
        Input::Dissolve { .. } | Input::PendingDissolution { .. } => vec!["Planner", "Custody"],
        Input::ProjectDissolution(_) | Input::ProjectTerminal(_) => vec!["Landing"],
        Input::NotApplied { .. } | Input::Uncertain(_) => vec!["Merge", "Custody"],
        Input::Account { .. } => vec!["Batch", "Custody"],
    }
}

pub(super) fn exclusive(
    records: &[Record],
    input: &super::Input,
    _: Option<&Record>,
) -> Result<(), Hold> {
    let Data::Landing(data) = &input.data else {
        return Ok(());
    };
    let Input::Form(definition) = data.as_ref() else {
        return Ok(());
    };
    let mut seen = BTreeSet::new();
    for record in records.iter().rev() {
        let super::State::Landing(state) = &record.next else {
            continue;
        };
        let subject = &record.input.scope.subject.subject;
        if !seen.insert(subject) || matches!(record.phase.as_str(), "Dissolved" | "Landed") {
            continue;
        }
        if state.definition.ordered.iter().any(|member| {
            definition
                .ordered
                .iter()
                .any(|new| new.case.subject == member.case.subject)
        }) {
            return Err(Hold::Refused("member already has an open landing group"));
        }
    }
    Ok(())
}

fn dissolve(
    state: &mut State,
    effects: &mut Vec<Effect>,
    subject: &QualifiedRef,
) -> Result<(), Refusal> {
    if state.inflight.is_some() {
        return Err(Refusal::Reconcile("original group merge"));
    }
    if state.partition.is_some() {
        return Err(Refusal::Conflict);
    }
    if let Some(test) = &state.test
        && test.verdict == TestOutcome::Live
    {
        effects.push(request(
            RequestKind::CancelOriginalCombinedTest,
            &test.request,
        ));
    }
    let partition = state.partition();
    for member in &partition.returning {
        effects.push(request(RequestKind::AccountReturnedGroupMember, member));
    }
    state.partition = Some(partition);
    effects.push(publish("E429", subject));
    Ok(())
}

#[implements("FR-1689-AC-2", "FR-1689-AC-3", "FR-1689-AC-4")]
pub(super) fn apply(
    state: &State,
    command: &super::Input,
    data: &Input,
    operation: &str,
) -> Result<Option<Step>, Refusal> {
    let row: u8 = operation
        .strip_prefix("m44_b")
        .and_then(|x| x.parse().ok())
        .ok_or(Refusal::Model)?;
    let mut next = state.clone();
    let mut effects = Vec::new();
    let subject = &command.scope.subject.subject;
    match (row, data) {
        (1, Input::Test(test)) if test.verdict == TestOutcome::Live => {
            test.validate(
                &state.definition.membership,
                &state.definition.test_scope()?,
            )?;
            if state.test.as_ref().is_some_and(|prior| {
                prior.verdict != TestOutcome::NoVerdict || prior.request == test.request
            }) || test.commands != state.definition.union()?
            {
                return Err(Refusal::Conflict);
            }
            next.test = Some(test.clone());
        }
        (2..=4, Input::Test(result)) => {
            let Some(test) = &state.test else {
                return Err(Refusal::Unknown("original combined test"));
            };
            if !test.same_request(result) {
                return Err(Refusal::Scope);
            }
            match (row, result.verdict) {
                (2, TestOutcome::Passed) => {
                    effects.push(request(RequestKind::QualifyNextOrderedMerge, subject))
                }
                (3, TestOutcome::Failed) => {
                    effects.push(request(RequestKind::DissolveFailedGroup, subject))
                }
                (4, TestOutcome::NoVerdict) => {
                    effects.push(request(RequestKind::QualifyNewCombinedTest, subject))
                }
                _ => return Ok(None),
            }
            next.test = Some(result.clone());
        }
        (
            5 | 6,
            Input::Repin {
                membership,
                base,
                tree,
                heads,
            },
        ) => {
            valid(membership)?;
            if state.inflight.is_some()
                || !state.landed.is_empty()
                || heads != &state.definition.ordered
                || membership.subject != state.definition.membership.subject
                || membership == &state.definition.membership
                || base == &state.definition.base
                || !git_oid(base)
                || !git_oid(tree)
            {
                return Err(Refusal::Scope);
            }
            if let Some(test) = &state.test
                && test.verdict == TestOutcome::Live
            {
                effects.push(request(
                    RequestKind::CancelOriginalCombinedTest,
                    &test.request,
                ));
            }
            next.test = None;
            next.definition.membership = membership.clone();
            next.definition.base = base.clone();
            next.definition.tree = tree.clone();
            next.expected_base = base.clone();
        }
        (
            7..=12,
            Input::MemberChanged {
                member,
                head,
                unused,
            },
        ) if state.definition.ordered.contains(member) && member.head != *head && git_oid(head) => {
            require_unused(unused)?;
            dissolve(&mut next, &mut effects, subject)?;
        }
        (13..=18, Input::BatchHeld { affected, unused })
            if !affected.is_empty()
                && affected.iter().all(|id| {
                    state
                        .definition
                        .ordered
                        .iter()
                        .any(|m| &m.case.subject == id)
                }) =>
        {
            require_unused(unused)?;
            dissolve(&mut next, &mut effects, subject)?;
        }
        (19..=23, Input::ProjectDissolution(partition))
            if state.partition.as_ref() == Some(partition) && state.inflight.is_none() => {}
        (24, Input::PendingDissolution { attempt, authority })
            if state.inflight.as_ref() == Some(attempt) =>
        {
            valid(authority)?;
            next.pending_dissolution = Some(authority.clone());
        }
        (
            25 | 26,
            Input::Begin {
                candidate,
                expected_base,
                attempt,
                test,
            },
        ) => {
            attempt.validate()?;
            if state.next_member() != Some(candidate)
                || &state.expected_base != expected_base
                || state.pending_dissolution.is_some()
                || state.inflight.is_some()
                || !state.test.as_ref().is_some_and(|original| {
                    original.verdict == TestOutcome::Passed && &original.request == test
                })
            {
                return Err(Refusal::Scope);
            }
            next.inflight = Some(attempt.clone());
        }
        (27..=32, Input::Merged(receipt)) => {
            receipt.validate()?;
            if receipt.attempt.as_ref() != state.inflight.as_ref()
                || state.inflight.is_none()
                || state.next_member() != Some(&receipt.candidate)
                || state.expected_base != receipt.base
                || state.definition.target != receipt.target
            {
                return Err(Refusal::Scope);
            }
            next.inflight = None;
            next.expected_base = receipt.commit.clone();
            next.landed.push(receipt.clone());
            let last = next.next_member().is_none();
            match row {
                27 | 28 if !last && state.pending_dissolution.is_none() => {}
                29 | 30 if last => {
                    next.terminal = Some(command.occurrence.clone());
                    effects.push(publish("E221", subject));
                }
                31 | 32 if !last && state.pending_dissolution.is_some() => {
                    dissolve(&mut next, &mut effects, subject)?
                }
                _ => return Ok(None),
            }
        }
        (
            33..=38,
            Input::NotApplied {
                attempt,
                finality,
                current_pins,
            },
        ) => {
            require_unused(finality)?;
            if state.inflight.as_ref() != Some(attempt) {
                return Err(Refusal::Scope);
            }
            next.inflight = None;
            let retain = *current_pins && state.pending_dissolution.is_none();
            match row {
                33 | 34 if retain && state.landed.is_empty() => {}
                35 | 36 if retain && !state.landed.is_empty() => {}
                37 | 38 if !retain => dissolve(&mut next, &mut effects, subject)?,
                _ => return Ok(None),
            }
        }
        (39, Input::Uncertain(attempt)) if state.inflight.as_ref() == Some(attempt) => {
            effects.push(request(
                RequestKind::ReconcileOriginalMerge,
                &attempt.lookup,
            ));
        }
        (40 | 41, Input::ProjectTerminal(original))
            if state.terminal.as_ref() == Some(original) => {}
        (
            42 | 44..=47,
            Input::Dissolve {
                cause,
                unused,
                partition,
            },
        ) => {
            valid(cause)?;
            require_unused(unused)?;
            if &state.partition() != partition {
                return Err(Refusal::Scope);
            }
            dissolve(&mut next, &mut effects, subject)?;
        }
        (43, Input::Account { returned })
            if state.inflight.is_none() && state.terminal.is_none() =>
        {
            let Some(partition) = &state.partition else {
                return Err(Refusal::Scope);
            };
            let expected: BTreeSet<_> = partition.returning.iter().collect();
            if !returned.keys().eq(expected) {
                return Err(Refusal::Unknown("M43 returned members"));
            }
            returned.values().try_for_each(valid)?;
            next.terminal = Some(command.occurrence.clone());
            effects.push(publish("E221", subject));
        }
        _ => return Ok(None),
    }
    Ok(Some(Step {
        next: super::State::Landing(Box::new(next)),
        effects,
    }))
}

fn require_unused(proof: &OriginalEvidence) -> Result<(), Refusal> {
    valid(proof)?;
    if !matches!(
        proof.source.subject.kind.as_str(),
        "E009" | "merge_not_dispatched"
    ) {
        return Err(Refusal::Reconcile("original merge nonapplication"));
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn partial_fixture() {
    use super::tests::{member, member_two, original, reference, revision};
    let first = member();
    let second = member_two();
    let wanted: QualifiedMap<_> = [(reference("verify", "suite"), "r1".into())].into();
    let definition = Definition {
        membership: revision("group", "g"),
        plan: revision("plan", "p"),
        ordered: vec![first.clone(), second.clone()],
        contributors: [
            (first.case.subject.clone(), wanted.clone()),
            (second.case.subject.clone(), wanted),
        ]
        .into(),
        target: "refs/heads/main".into(),
        base: "1".repeat(40),
        tree: "2".repeat(40),
    };
    assert_eq!(definition.union().unwrap().len(), 1);
    let mut command = super::Input {
        scope: Scope {
            machine: Machine::Landing,
            subject: definition.membership.clone(),
            revision: 0,
        },
        event: "ix://agent-ix/ix-board/M44-FormLandingGroup".into(),
        actor: "planner".into(),
        occurrence: original("M44-FormLandingGroup", "g"),
        data: Data::Landing(Box::new(Input::Form(definition.clone()))),
    };
    let opened = transition(None, &command, vec![]).unwrap();
    let super::State::Landing(mut state) = opened.next else {
        panic!("expected landing");
    };
    let request = reference("request", "group");
    state.test = Some(Verification {
        request: request.clone(),
        pin: definition.membership.clone(),
        scope: definition.test_scope().unwrap(),
        commands: definition.union().unwrap(),
        verdict: TestOutcome::Passed,
    });
    let attempt = Attempt {
        intent: revision("intent", "merge"),
        reservation: revision("reservation", "m31"),
        lookup: reference("lookup", "merge"),
        attempt: reference("attempt", "merge"),
    };
    let out_of_order = Input::Begin {
        candidate: second.clone(),
        expected_base: definition.base.clone(),
        attempt: attempt.clone(),
        test: request.clone(),
    };
    assert!(matches!(
        apply(&state, &command, &out_of_order, "m44_b25"),
        Err(Refusal::Scope)
    ));
    let begin = Input::Begin {
        candidate: first.clone(),
        expected_base: definition.base.clone(),
        attempt: attempt.clone(),
        test: request,
    };
    let Some(Step {
        next: super::State::Landing(mut landing),
        ..
    }) = apply(&state, &command, &begin, "m44_b25").unwrap()
    else {
        panic!("missing original slot");
    };
    landing.pending_dissolution = Some(original("M44-DissolutionAuthorized", "pending"));
    let result = MergeReceipt {
        original: original("E201", "first-merge"),
        candidate: first.clone(),
        target: definition.target,
        base: definition.base,
        commit: "c".repeat(40),
        attempt: Some(attempt),
    };
    command.occurrence = result.original.clone();
    let Some(Step {
        next: super::State::Landing(dissolving),
        effects,
    }) = apply(
        &landing,
        &command,
        &Input::Merged(result.clone()),
        "m44_b31",
    )
    .unwrap()
    else {
        panic!("missing dissolution");
    };
    assert_eq!(dissolving.landed, [result]);
    assert_eq!(
        dissolving.partition.unwrap().returning,
        [second.case.subject]
    );
    assert!(effects.contains(&publish("E429", &command.scope.subject.subject)));
}

pub(super) fn holds_member(
    state: &State,
    group: &merge::GroupPin,
    candidate: &Member,
    target: &str,
    attempt: &Attempt,
    in_flight: bool,
) -> bool {
    state.definition.membership == group.membership
        && state.definition.target == target
        && state.definition.tree == group.tree
        && state.expected_base == group.expected_base
        && usize::try_from(group.position).ok() == Some(state.landed.len())
        && !state.pending_dissolution.is_some()
        && state.partition.is_none()
        && (state.inflight.as_ref() == Some(attempt) || !in_flight && state.inflight.is_none())
        && state.next_member() == Some(candidate)
        && state
            .test
            .as_ref()
            .is_some_and(|test| test.verdict == TestOutcome::Passed)
}

/// Apply the pinned E199 landing-slot transition as part of the M47 commit.
pub(super) fn admit_merge(
    current: &Record,
    merge: &super::Input,
    attempt: &Attempt,
) -> Result<Option<Record>, Refusal> {
    let super::State::Landing(state) = &current.next else {
        return Err(Refusal::Scope);
    };
    if state.inflight.as_ref() == Some(attempt) {
        return Ok(None);
    }
    let test = state
        .test
        .as_ref()
        .ok_or(Refusal::Unknown("M44 original test"))?;
    let candidate = state.next_member().ok_or(Refusal::Stale)?.clone();
    let input = super::Input {
        scope: Scope {
            revision: current.revision()?,
            ..current.input.scope.clone()
        },
        event: merge.event.clone(),
        actor: "merge_authority".into(),
        occurrence: merge.occurrence.clone(),
        data: Data::Landing(Box::new(Input::Begin {
            candidate,
            expected_base: state.expected_base.clone(),
            attempt: attempt.clone(),
            test: test.request.clone(),
        })),
    };
    transition(Some(current), &input, Vec::new()).map(Some)
}

pub(super) fn formation(input: &Input) -> Option<(&SubjectRevision, &[Member], String)> {
    match input {
        Input::Form(definition) => Some((
            &definition.plan,
            &definition.ordered,
            journal::digest(definition).ok()?,
        )),
        _ => None,
    }
}

#[cfg(test)]
pub(super) fn opening_fixture(plan_id: &str) -> super::Input {
    use super::tests::{member, original, reference, revision};
    let mut candidate = member();
    candidate.case.subject.issued_id = "T-2".into();
    candidate.case.revision = "5".into();
    let mut plan = revision("E029", plan_id);
    plan.subject.issuer = "M04".into();
    let membership = revision("group", "example");
    let verification = [(reference("operation", "test"), "r1".into())].into();
    super::Input {
        scope: Scope {
            machine: Machine::Landing,
            subject: membership.clone(),
            revision: 0,
        },
        event: "ix://agent-ix/ix-board/M44-FormLandingGroup".into(),
        actor: "planner".into(),
        occurrence: original("M44-FormLandingGroup", "formation"),
        data: Data::Landing(Box::new(Input::Form(Definition {
            membership,
            plan,
            contributors: [(candidate.case.subject.clone(), verification)].into(),
            ordered: vec![candidate],
            target: "refs/heads/main".into(),
            base: "1".repeat(40),
            tree: "2".repeat(40),
        }))),
    }
}

#[cfg(test)]
pub(super) fn combined_test_fixture(open: &super::Input, substituted: bool) -> super::Input {
    use super::tests::{original, reference};
    let Data::Landing(data) = &open.data else {
        panic!("M44 fixture");
    };
    let Input::Form(definition) = data.as_ref() else {
        panic!("M44 formation fixture");
    };
    let mut commands = definition.union().unwrap();
    if substituted {
        commands.insert(reference("operation", "unapproved"), "1".into());
    }
    super::Input {
        scope: Scope {
            revision: 1,
            ..open.scope.clone()
        },
        event: "ix://agent-ix/ix-build/E163".into(),
        actor: "build_reader".into(),
        occurrence: original(
            "E163",
            if substituted {
                "substituted union"
            } else {
                "original union"
            },
        ),
        data: Data::Landing(Box::new(Input::Test(Verification {
            request: reference("build", "combined"),
            pin: definition.membership.clone(),
            scope: definition.test_scope().unwrap(),
            commands,
            verdict: TestOutcome::Live,
        }))),
    }
}

#[cfg(test)]
pub(super) fn dissolution_fixture(open: &super::Input) -> [super::Input; 4] {
    use super::tests::original;

    let Data::Landing(data) = &open.data else {
        panic!("M44 fixture");
    };
    let Input::Form(definition) = data.as_ref() else {
        panic!("M44 formation fixture");
    };
    let member = &definition.ordered[0];
    let input = |revision, event, actor: &str, id, data| super::Input {
        scope: Scope {
            revision,
            ..open.scope.clone()
        },
        event: format!("ix://agent-ix/ix-board/{event}"),
        actor: actor.into(),
        occurrence: original(event, id),
        data: Data::Landing(Box::new(data)),
    };
    let drift = |unchanged: bool| {
        input(
            2,
            "E424",
            "receipt_reader",
            if unchanged { "unchanged" } else { "new head" },
            Input::MemberChanged {
                member: member.clone(),
                head: if unchanged {
                    member.head.clone()
                } else {
                    "f".repeat(40)
                },
                unused: original("E009", "no original group dispatch"),
            },
        )
    };
    let account = |qualified| {
        input(
            3,
            "M44-EvidenceReadback",
            "landing_controller",
            if qualified {
                "original member return"
            } else {
                "missing member return"
            },
            Input::Account {
                returned: if qualified {
                    [(
                        member.case.subject.clone(),
                        original("M43-ReturnMember", "qualified return"),
                    )]
                    .into()
                } else {
                    QualifiedMap::default()
                },
            },
        )
    };
    [drift(true), drift(false), account(false), account(true)]
}
