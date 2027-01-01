// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

use ix_factory_contracts::scope::CaseAuthorityCut;

use super::*;

#[cfg(test)]
#[path = "release_cases.rs"]
mod row_conformance;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Settlement {
    member: CaseAuthorityCut,
    tracker: Option<closure::Ticket>,
    children: BTreeSet<QualifiedRef>,
    resources: BTreeSet<QualifiedRef>,
    effects: BTreeSet<QualifiedRef>,
    waits: BTreeSet<QualifiedRef>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Duty {
    owner: QualifiedRef,
    session: Option<QualifiedRef>,
    original: OriginalEvidence,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Capacity {
    release: OriginalEvidence,
    scope: CaseAuthorityCut,
    measurement: OriginalEvidence,
    released: u32,
    remaining: u32,
    sibling_epochs: QualifiedMap<String>,
    lane_enabled: bool,
    #[serde(default)]
    duties: QualifiedMap<Duty>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum CapacityHold {
    LaneHeld,
    SessionDuty,
    NoRemainingCapacity,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CapacityProjection {
    measured: Capacity,
    held: Option<CapacityHold>,
}

impl Capacity {
    fn held(&self) -> Option<CapacityHold> {
        if !self.lane_enabled {
            Some(CapacityHold::LaneHeld)
        } else if self
            .duties
            .values()
            .any(|duty| duty.session.as_ref() == Some(&self.scope.native_session))
        {
            Some(CapacityHold::SessionDuty)
        } else if self.remaining == 0 {
            Some(CapacityHold::NoRemainingCapacity)
        } else {
            None
        }
    }
}

pub(super) fn capacity_projection(state: &State) -> Option<CapacityProjection> {
    let measured = state.capacity.clone()?;
    Some(CapacityProjection {
        held: measured.held(),
        measured,
    })
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct CaseSettlementRead {
    member: CaseAuthorityCut,
    outcome: OriginalEvidence,
    settlement: OriginalEvidence,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct State {
    scope: Settlement,
    outcome: Option<OriginalEvidence>,
    protected_closed: Option<OriginalEvidence>,
    child_settlement: Option<Inventory>,
    resource_settlement: Option<Inventory>,
    cleanup: Option<OriginalEvidence>,
    effect_settlement: Option<Inventory>,
    wake_settlement: Option<Inventory>,
    duties: QualifiedMap<Duty>,
    release: Option<OriginalEvidence>,
    capacity: Option<Capacity>,
    clock: Option<merge::Clock>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum Input {
    Adopt(Settlement),
    CaseOutcome {
        member: CaseAuthorityCut,
        original: OriginalEvidence,
        tracker_closed: Option<OriginalEvidence>,
    },
    Transferred {
        member: CaseAuthorityCut,
        fence: OriginalEvidence,
    },
    Withdrawn {
        member: CaseAuthorityCut,
        original: OriginalEvidence,
    },
    Proposed(CaseAuthorityCut),
    Start {
        original: OriginalEvidence,
        arm: Option<merge::Clock>,
    },
    Children {
        inventory: Inventory,
        arm: Option<merge::Clock>,
    },
    Generation {
        generation: QualifiedRef,
    },
    Cleanup {
        worktree: QualifiedRef,
        ordered: Vec<QualifiedRef>,
        exclusions: BTreeSet<QualifiedRef>,
    },
    Resources {
        inventory: Inventory,
        arm: Option<merge::Clock>,
    },
    ResourceNotice {
        resource: QualifiedRef,
    },
    Effects {
        inventory: Inventory,
        wakes: Inventory,
        arm: Option<merge::Clock>,
    },
    Commit {
        member: CaseAuthorityCut,
        settlement: OriginalEvidence,
        children: Inventory,
        resources: Inventory,
        effects: Inventory,
        wakes: Inventory,
        duties: QualifiedMap<Duty>,
        arm: Option<merge::Clock>,
    },
    Measure(Capacity),
    CapacityUnknown,
    Reopen(QualifiedRef),
    Deadline {
        clock: merge::Clock,
        observed_at: u64,
    },
}

pub(super) fn found(command: &super::Input, data: &Input) -> Result<Step, Refusal> {
    let Input::Adopt(scope) = data else {
        return Err(Refusal::NoTransition);
    };
    valid(&scope.member)?;
    if command.occurrence != scope.member.adoption
        || !adoption_issued(&command.occurrence)
        || command.scope.subject.subject != scope.member.case
        || command.scope.subject.revision != scope.member.assignment_epoch
        || command.actor != "assignment"
    {
        return Err(Refusal::Scope);
    }
    if let Some(tracker) = &scope.tracker {
        tracker.validate()?;
        if tracker.case.subject != scope.member.case
            || tracker.case.revision != scope.member.pre_revision
        {
            return Err(Refusal::Scope);
        }
    }
    scope
        .children
        .iter()
        .chain(&scope.resources)
        .chain(&scope.effects)
        .chain(&scope.waits)
        .try_for_each(valid)?;
    Ok(Step {
        next: super::State::Release(Box::new(State {
            scope: scope.clone(),
            outcome: None,
            protected_closed: None,
            child_settlement: None,
            resource_settlement: None,
            cleanup: None,
            effect_settlement: None,
            wake_settlement: None,
            duties: QualifiedMap::default(),
            release: None,
            capacity: None,
            clock: None,
        })),
        effects: vec![],
    })
}

pub(super) fn owners(input: &Input) -> Vec<&'static str> {
    match input {
        Input::Adopt(_) | Input::Proposed(_) => vec!["Case", "Seat", "Dispatch"],
        Input::CaseOutcome { tracker_closed, .. } => {
            let mut owners = vec!["Case", "Custody"];
            if tracker_closed.is_some() {
                owners.extend(["Tracker", "Delivery"]);
            }
            owners
        }
        Input::Transferred { .. } => vec!["Case", "Runtime", "Custody"],
        Input::Withdrawn { .. } => vec!["Case", "Custody"],
        Input::Start { .. } => vec!["Case", "Custody"],
        Input::Children { .. } | Input::Generation { .. } => vec!["Runtime", "Custody"],
        Input::Cleanup { .. } => vec!["Resource", "Custody", "Case"],
        Input::Resources { .. } | Input::ResourceNotice { .. } => vec!["Resource", "Custody"],
        Input::Effects { .. } => vec!["Runtime", "Custody", "Wake"],
        Input::Commit { .. } => vec![
            "Case",
            "Runtime",
            "Resource",
            "Custody",
            "Wake",
            "Declaration",
        ],
        Input::Measure(_) => vec!["Capacity", "Lane", "Custody", "Obligation"],
        Input::CapacityUnknown => vec!["Capacity"],
        Input::Reopen(_) => vec!["Case", "Tracker"],
        Input::Deadline { .. } => vec!["Clock", "Custody"],
    }
}

pub(in crate::plan::authority) fn release_member(record: &Record) -> Option<&CaseAuthorityCut> {
    match (&record.input.data, record.phase.as_str()) {
        (Data::Release(data), "Released") => match data.as_ref() {
            Input::Commit { member, .. } => Some(member),
            _ => None,
        },
        _ => None,
    }
}

pub(in crate::plan::authority) fn adopt_member(
    input: &super::Input,
) -> Option<(&CaseAuthorityCut, Option<&str>)> {
    match &input.data {
        Data::Release(data) => match data.as_ref() {
            Input::Adopt(scope) => Some((
                &scope.member,
                scope
                    .tracker
                    .as_ref()
                    .map(|ticket| ticket.identifier.as_str()),
            )),
            _ => None,
        },
        _ => None,
    }
}

#[implements("FR-1692-AC-1", "FR-1692-AC-2", "FR-1692-AC-3", "FR-1692-AC-4")]
pub(super) fn apply(
    state: &State,
    command: &super::Input,
    data: &Input,
    operation: &str,
) -> Result<Option<Step>, Refusal> {
    let mut next = state.clone();
    let mut effects = Vec::new();
    let subject = &command.scope.subject.subject;
    let mut entered_step = false;
    match (operation, data) {
        (
            "m49_t02" | "m49_t02_readback",
            Input::CaseOutcome {
                member,
                original,
                tracker_closed,
            },
        ) if member == &state.scope.member => {
            valid(original)?;
            if operation == "m49_t02" && original != &command.occurrence {
                return Err(Refusal::Scope);
            }
            if state.scope.tracker.is_some() {
                let Some(closed) = tracker_closed else {
                    return Err(Refusal::Unknown("M48 protected Closed"));
                };
                valid(closed)?;
                if closed.source.subject.kind != "M48-ClosureFinalized"
                    || original.source.subject.kind != "E205"
                {
                    return Err(Refusal::Scope);
                }
            } else if tracker_closed.is_some() || operation == "m49_t02" {
                return Ok(None);
            }
            next.outcome = Some(original.clone());
            next.protected_closed = tracker_closed.clone();
            entered_step = true;
        }
        ("m49_t04", Input::Transferred { member, fence })
        | (
            "m49_t05",
            Input::Withdrawn {
                member,
                original: fence,
            },
        ) if member == &state.scope.member => {
            valid(fence)?;
            next.outcome = Some(fence.clone());
            entered_step = true;
        }
        ("m49_t06", Input::Proposed(member)) if member == &state.scope.member => {}
        ("m49_t07", Input::Start { original, arm }) if state.outcome.as_ref() == Some(original) => {
            next.clock = arm.clone();
            entered_step = true;
        }
        (
            "m49_t08_evaluate" | "m49_t08_child" | "m49_t08_inventory" | "m49_t09",
            Input::Children { inventory, arm },
        ) => {
            let settled = inventory_matches(&state.scope.children, inventory)?;
            if (operation == "m49_t09") == settled {
                return Ok(None);
            }
            if settled {
                next.child_settlement = Some(inventory.clone());
                next.clock = arm.clone();
                entered_step = true;
            } else {
                effects.push(request(RequestKind::RetainChildCustody, subject));
            }
        }
        ("m49_t10_fence" | "m49_t10_close", Input::Generation { generation })
            if generation == &state.scope.member.native_generation =>
        {
            effects.push(request(RequestKind::ReadOriginalChildInventory, subject));
        }
        (
            "m49_t10_cleanup",
            Input::Cleanup {
                worktree,
                ordered,
                exclusions,
            },
        ) => {
            if state.cleanup.is_some()
                || state.child_settlement.is_none()
                || !ordered.contains(worktree)
                || ordered.iter().collect::<BTreeSet<_>>().len() != ordered.len()
                || ordered
                    .iter()
                    .any(|id| exclusions.contains(id) || !state.scope.resources.contains(id))
            {
                return Err(Refusal::Scope);
            }
            next.cleanup = Some(command.occurrence.clone());
            effects.push(publish("E206", subject));
        }
        (
            "m49_t11_evaluate" | "m49_t11_cleanup" | "m49_t11_artifact" | "m49_t11_resource"
            | "m49_t12",
            Input::Resources { inventory, arm },
        ) => {
            let settled = inventory_matches(&state.scope.resources, inventory)?;
            if (operation == "m49_t12") == settled {
                return Ok(None);
            }
            if settled {
                next.resource_settlement = Some(inventory.clone());
                next.clock = arm.clone();
                entered_step = true;
            } else {
                effects.push(request(RequestKind::RetainOwnedResource, subject));
            }
        }
        ("m49_t13_request" | "m49_t13_publication", Input::ResourceNotice { resource })
            if state.scope.resources.contains(resource) =>
        {
            effects.push(request(RequestKind::ReadOriginalArtifactCustody, resource));
        }
        (
            "m49_t14_evaluate" | "m49_t14_wait" | "m49_t15_evaluation",
            Input::Effects {
                inventory,
                wakes,
                arm,
            },
        ) => {
            let settled = inventory_matches(&state.scope.effects, inventory)?
                & inventory_matches(&state.scope.waits, wakes)?;
            if (operation == "m49_t15_evaluation") == settled {
                return Ok(None);
            }
            if settled {
                next.effect_settlement = Some(inventory.clone());
                next.wake_settlement = Some(wakes.clone());
                next.clock = arm.clone();
                entered_step = true;
            } else {
                effects.push(request(RequestKind::RetainOriginalEffectOrWake, subject));
            }
        }
        (
            "m49_t16_ticket" | "m49_t16_case",
            Input::Commit {
                member,
                settlement,
                children,
                resources,
                effects: pending,
                wakes,
                duties,
                arm,
            },
        ) => {
            if (operation == "m49_t16_ticket") != state.scope.tracker.is_some() {
                return Ok(None);
            }
            valid(settlement)?;
            if member != &state.scope.member
                || state.release.is_some()
                || !settles_current(&state.child_settlement, children)?
                || !settles_current(&state.resource_settlement, resources)?
                || !settles_current(&state.effect_settlement, pending)?
                || !settles_current(&state.wake_settlement, wakes)?
            {
                return Err(Refusal::Scope);
            }
            for (id, duty) in duties {
                valid(id)?;
                valid(&duty.owner)?;
                valid(&duty.original)?;
                if let Some(session) = &duty.session {
                    valid(session)?;
                }
            }
            next.release = Some(command.occurrence.clone());
            next.duties = duties.clone();
            next.clock = arm.clone();
            if state.scope.tracker.is_some() {
                effects.push(publish("E427", subject));
            }
            effects.push(publish("M49-ReleaseCommitted", subject));
        }
        ("m49_t17" | "m49_t18", Input::Measure(capacity)) => {
            valid(&capacity.measurement)?;
            if state.release.as_ref() != Some(&capacity.release)
                || capacity.scope != state.scope.member
                || capacity.sibling_epochs.contains_key(&capacity.scope.case)
                || capacity.released != 1
                || state.capacity.is_some()
            {
                return Err(Refusal::Scope);
            }
            let available = capacity.held().is_none();
            if (operation == "m49_t17") != available {
                return Ok(None);
            }
            next.capacity = Some(capacity.clone());
            effects.push(publish("E208", subject));
        }
        ("m49_t19", Input::CapacityUnknown) => {
            effects.push(request(RequestKind::ReadQualifiedCapacity, subject))
        }
        (
            "m49_t20_1" | "m49_t20_2" | "m49_t20_3" | "m49_t20_4" | "m49_t20_5",
            Input::Reopen(ticket),
        ) if state.scope.tracker.as_ref().map(|tracker| &tracker.issue) == Some(ticket)
            && state.release.is_none() =>
        {
            next.outcome = None;
            next.protected_closed = None;
            next.clock = None;
            effects.push(publish("M49-SettlementAbandoned", subject));
        }
        (
            "m49_t25_clock_1" | "m49_t25_clock_2" | "m49_t25_clock_3" | "m49_t25_clock_4",
            Input::Deadline { clock, observed_at },
        ) if state.clock.as_ref() == Some(clock) && *observed_at >= clock.expires => {
            effects.push(request(RequestKind::ReadOverdueSettlementOwner, subject));
        }
        _ => return Ok(None),
    }
    if entered_step {
        effects.push(publish("E428", subject));
    }
    Ok(Some(Step {
        next: super::State::Release(Box::new(next)),
        effects,
    }))
}

fn settles_current(prior: &Option<Inventory>, current: &Inventory) -> Result<bool, Refusal> {
    let Some(prior) = prior else {
        return Err(Refusal::Unknown("retained settlement inventory"));
    };
    let same_retained = prior
        .iter()
        .all(|(key, disposition)| current.get(key) == Some(disposition));
    Ok(same_retained && inventory_matches(&current.keys().cloned().collect(), current)?)
}

#[implements("FR-1692-AC-2", "FR-1692-AC-3")]
pub(super) fn qualify_current(
    journal: &mut journal::Journal<'_>,
    operation: &Original,
    command: &super::Input,
    input: &Input,
    current: Option<&Record>,
) -> Result<(), Hold> {
    use super::super::coordination::{delivery_route, ingress};
    let subject = &(operation, command);
    match input {
        Input::Commit {
            member,
            settlement,
            children,
            resources,
            effects,
            wakes,
            duties,
            ..
        } => {
            let Some(Record {
                next: super::State::Release(state),
                ..
            }) = current
            else {
                return Err(Hold::Stale);
            };
            let case: CaseSettlementRead = ingress::attestation(journal, "Case", subject)?;
            let runtime: (Inventory, Inventory) =
                ingress::attestation(journal, "Runtime", subject)?;
            let allocated: Inventory = ingress::attestation(journal, "Resource", subject)?;
            let active_wakes: Inventory = ingress::attestation(journal, "Wake", subject)?;
            let outstanding: QualifiedMap<Duty> =
                ingress::attestation(journal, "Custody", subject)?;
            if case.member != *member
                || case.settlement != *settlement
                || state.outcome.as_ref() != Some(&case.outcome)
                || runtime.0 != *children
                || runtime.1 != *effects
                || allocated != *resources
                || active_wakes != *wakes
                || outstanding != *duties
            {
                return Err(Hold::Unverified("M49 current case settlement and custody"));
            }
        }
        Input::Measure(capacity) => {
            let actual: Capacity = ingress::attestation(journal, "Capacity", subject)?;
            let duties: QualifiedMap<Duty> = ingress::attestation(journal, "Obligation", subject)?;
            if actual != *capacity || duties != capacity.duties {
                return Err(Hold::Unverified(
                    "M13 capacity inventory and original duties",
                ));
            }
            delivery_route::compare_release_capacity(
                journal,
                &capacity.scope,
                &capacity.sibling_epochs.0,
                capacity.lane_enabled,
            )?;
        }
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn capacity_fixture() {
    use super::tests::{original, reference, revision};
    let (_, member) = crate::plan::authority::coordination::assignment::tests::issued_fixture();
    let resource = reference("resource", "worktree");
    let scope = Settlement {
        member: member.clone(),
        tracker: None,
        children: BTreeSet::new(),
        resources: [resource.clone()].into(),
        effects: BTreeSet::new(),
        waits: BTreeSet::new(),
    };
    let subject = SubjectRevision {
        subject: member.case.clone(),
        revision: member.assignment_epoch.clone(),
    };
    let mut command = super::Input {
        scope: Scope {
            machine: Machine::Release,
            subject,
            revision: 0,
        },
        event: "ix://agent-ix/ix-board/E075".into(),
        actor: "assignment".into(),
        occurrence: member.adoption.clone(),
        data: Data::Release(Box::new(Input::Adopt(scope))),
    };
    let super::State::Release(mut state) = transition(None, &command, vec![]).unwrap().next else {
        panic!("expected release state");
    };
    assert!(matches!(
        apply(
            &state,
            &command,
            &Input::Resources {
                inventory: Inventory::default(),
                arm: None
            },
            "m49_t11_evaluate"
        ),
        Err(Refusal::Unknown(_))
    ));
    command.occurrence = original("M49-EvaluateRelease", "release");
    state.release = Some(command.occurrence.clone());
    state.duties.insert(
        reference("duty", "reconcile"),
        Duty {
            owner: reference("custodian", "lead"),
            session: Some(member.native_session.clone()),
            original: original("duty", "original"),
        },
    );
    let mut capacity = Capacity {
        release: command.occurrence.clone(),
        scope: member,
        measurement: original("measurement", "m13"),
        released: 1,
        remaining: 1,
        sibling_epochs: [(revision("case", "sibling").subject, "2".into())].into(),
        lane_enabled: true,
        duties: state.duties.clone(),
    };
    let measure = Input::Measure(capacity.clone());
    assert!(
        apply(&state, &command, &measure, "m49_t17")
            .unwrap()
            .is_none()
    );
    let held = apply(&state, &command, &measure, "m49_t18")
        .unwrap()
        .unwrap();
    assert_eq!(
        held.effects,
        [publish("E208", &command.scope.subject.subject)]
    );
    let super::State::Release(held) = held.next else {
        panic!("expected release state");
    };
    assert_eq!(
        capacity_projection(&held).unwrap().held,
        Some(CapacityHold::SessionDuty)
    );
    assert!(matches!(
        apply(&held, &command, &measure, "m49_t18"),
        Err(Refusal::Scope)
    ));
    capacity.duties.values_mut().next().unwrap().session = Some(reference("session", "elsewhere"));
    let measure = Input::Measure(capacity);
    assert_eq!(
        apply(&state, &command, &measure, "m49_t17")
            .unwrap()
            .unwrap()
            .effects,
        [publish("E208", &command.scope.subject.subject)]
    );
}

pub(super) fn tracker_basis<'a>(
    state: &'a State,
    input: &'a Input,
) -> Option<(
    &'a CaseAuthorityCut,
    &'a closure::Ticket,
    &'a OriginalEvidence,
    &'a OriginalEvidence,
)> {
    match input {
        Input::CaseOutcome {
            member,
            original,
            tracker_closed: Some(closed),
        } => Some((member, state.scope.tracker.as_ref()?, original, closed)),
        Input::Commit { member, .. } => Some((
            member,
            state.scope.tracker.as_ref()?,
            state.outcome.as_ref()?,
            state.protected_closed.as_ref()?,
        )),
        _ => None,
    }
}

pub(super) fn adoption_issued(original: &OriginalEvidence) -> bool {
    if original.source.subject.kind != "adoption" || original.source.subject.issuer != "Board" {
        return false;
    }
    let Ok((receipt, _, _)) =
        serde_json::from_slice::<(Original, serde_json::Value, serde_json::Value)>(&original.bytes)
    else {
        return false;
    };
    receipt.issuer == "E075" && receipt.id == original.source.subject.issued_id
}

pub(super) fn reopen_after_release(
    prior: &Record,
    command: &super::Input,
    data: &Input,
) -> Result<Option<Step>, Refusal> {
    let (super::State::Release(state), Input::Reopen(ticket)) = (&prior.next, data) else {
        return Ok(None);
    };
    if state.release.is_none() {
        return Ok(None);
    }
    if state.scope.tracker.as_ref().map(|tracker| &tracker.issue) != Some(ticket)
        || command.event != "ix://agent-ix/ix-board/E426"
        || !matches!(command.actor.as_str(), "linear" | "board")
    {
        return Err(Refusal::Scope);
    }
    Ok(Some(Step {
        next: super::State::Release(state.clone()),
        effects: vec![request(RequestKind::OpenSuccessorCase, ticket)],
    }))
}

#[cfg(test)]
pub(super) fn tracker_fixture(member: &CaseAuthorityCut) -> closure::Ticket {
    use super::tests::reference;
    closure::Ticket {
        workspace: reference("workspace", "linear"),
        issue: reference("issue", "01000000-0000-0000-0000-000000000001"),
        identifier: member.case.issued_id.clone(),
        case: SubjectRevision {
            subject: member.case.clone(),
            revision: member.pre_revision.clone(),
        },
    }
}

#[cfg(test)]
pub(super) fn opening_fixture(
    member: CaseAuthorityCut,
    tracker: Option<closure::Ticket>,
) -> super::Input {
    super::Input {
        scope: Scope {
            machine: Machine::Release,
            subject: SubjectRevision {
                subject: member.case.clone(),
                revision: member.assignment_epoch.clone(),
            },
            revision: 0,
        },
        event: "ix://agent-ix/ix-board/E075".into(),
        actor: "assignment".into(),
        occurrence: member.adoption.clone(),
        data: Data::Release(Box::new(Input::Adopt(Settlement {
            member,
            tracker,
            children: BTreeSet::new(),
            resources: BTreeSet::new(),
            effects: BTreeSet::new(),
            waits: BTreeSet::new(),
        }))),
    }
}

#[cfg(test)]
pub(super) fn joint_commit_fixture() {
    use super::super::coordination::{assignment, ingress};
    use super::tests::original;
    use crate::program_registry::{ProgramDefinition, fetch};
    use crate::program_store::{MemoryStore, ProgramStore};

    fn surviving_duties(member: &CaseAuthorityCut) -> QualifiedMap<Duty> {
        let owner = super::tests::reference("custodian", "retained effect owner");
        [(
            super::tests::reference("duty", "retained effect"),
            Duty {
                owner,
                session: Some(member.native_session.clone()),
                original: original("duty", "retained effect"),
            },
        )]
        .into()
    }

    fn drive(
        db: &mut MemoryStore,
        program: &ProgramDefinition,
        input: &super::Input,
    ) -> Result<u64, Hold> {
        let operation = journal::key("Controller", input).unwrap();
        ingress::stage_delivery(db, &operation, input.clone());
        ingress::witness(db, program.name(), &input.owners(), &(&operation, input));
        if let Data::Release(data) = &input.data
            && let Input::Commit { member, .. } = data.as_ref()
        {
            ingress::attest_fixture(
                db,
                "Case",
                &CaseSettlementRead {
                    member: member.clone(),
                    outcome: original("E205", "retained premature receipt"),
                    settlement: original("settlement", "declared case owner"),
                },
            );
            ingress::attest_fixture(db, "Runtime", &(Inventory::default(), Inventory::default()));
            ingress::attest_fixture(db, "Resource", &Inventory::default());
            ingress::attest_fixture(db, "Wake", &Inventory::default());
            ingress::attest_fixture(db, "Custody", &surviving_duties(member));
        }
        if let Data::Release(data) = &input.data
            && let Input::Measure(capacity) = data.as_ref()
        {
            ingress::attest_fixture(db, "Capacity", capacity);
            ingress::attest_fixture(db, "Obligation", &surviving_duties(&capacity.scope));
        }
        advance(
            db,
            program,
            Some(program.revision()),
            &operation.id,
            &[input.scope_machine()],
            None,
        )
    }

    let (mut db, member) = assignment::tests::issued_fixture();
    let expiry = effect::permission_tests::interrupt_before_claim(&mut db, &member);
    let base = fetch(&mut db, &member.program.subject.issued_id).unwrap();
    let tracker = tracker_fixture(&member);
    let generic = opening_fixture(member.clone(), None);
    assert_eq!(
        drive(&mut db, &base, &generic),
        Err(Hold::Unverified("M12 issued release profile"))
    );
    let adopted = opening_fixture(member.clone(), Some(tracker.clone()));
    drive(&mut db, &base, &adopted).unwrap();
    let [opened, early, evaluated, closed] = closure::finalization_fixture(tracker);
    let original_outcome = early.occurrence.clone();
    let evaluation = "M49-EvaluateRelease";
    let outcome = super::Input {
        scope: Scope {
            revision: 1,
            ..adopted.scope.clone()
        },
        event: format!("ix://agent-ix/ix-board/{evaluation}"),
        actor: "board".into(),
        occurrence: original(evaluation, "read back outcome"),
        data: Data::Release(Box::new(Input::CaseOutcome {
            member: member.clone(),
            original: original_outcome.clone(),
            tracker_closed: Some(original("M48-ClosureFinalized", "made-up publication")),
        })),
    };
    let program = fetch(&mut db, base.name()).unwrap();
    assert_eq!(
        drive(&mut db, &program, &outcome),
        Err(Hold::Unverified("M48 current tracker disposition"))
    );
    for input in [opened, early, evaluated, closed] {
        let program = fetch(&mut db, base.name()).unwrap();
        drive(&mut db, &program, &input).unwrap();
    }
    let publication = db
        .event_lines(base.name())
        .unwrap()
        .into_iter()
        .map(|line| serde_json::from_str::<serde_json::Value>(&line).unwrap())
        .find(|value| value["payload"]["event"] == "M48-ClosureFinalized")
        .expect("Board M48 finalization publication");
    let id = publication["id"].as_str().unwrap();
    let steps = [
        Input::CaseOutcome {
            member: member.clone(),
            original: original_outcome.clone(),
            tracker_closed: Some(original("M48-ClosureFinalized", id)),
        },
        Input::Start {
            original: original_outcome,
            arm: None,
        },
        Input::Children {
            inventory: Inventory::default(),
            arm: None,
        },
        Input::Resources {
            inventory: Inventory::default(),
            arm: None,
        },
        Input::Effects {
            inventory: Inventory::default(),
            wakes: Inventory::default(),
            arm: None,
        },
    ];
    for (index, data) in steps.into_iter().enumerate() {
        let revision = u64::try_from(index).unwrap() + 1;
        let input = super::Input {
            scope: Scope {
                revision,
                ..adopted.scope.clone()
            },
            event: format!("ix://agent-ix/ix-board/{evaluation}"),
            actor: "board".into(),
            occurrence: original(evaluation, &revision.to_string()),
            data: Data::Release(Box::new(data)),
        };
        let program = fetch(&mut db, base.name()).unwrap();
        drive(&mut db, &program, &input).unwrap();
    }
    let (members, returned_before) = assignment::release_inventory(&mut db, &member);
    assert_eq!(members.len(), 2);
    assert!(returned_before.is_empty());
    let commit = super::Input {
        scope: Scope {
            revision: 6,
            ..adopted.scope
        },
        event: format!("ix://agent-ix/ix-board/{evaluation}"),
        actor: "assignment".into(),
        occurrence: original(evaluation, "commit"),
        data: Data::Release(Box::new(Input::Commit {
            member: member.clone(),
            settlement: original("settlement", "declared case owner"),
            children: Inventory::default(),
            resources: Inventory::default(),
            effects: Inventory::default(),
            wakes: Inventory::default(),
            duties: surviving_duties(&member),
            arm: None,
        })),
    };
    let program = fetch(&mut db, base.name()).unwrap();
    let unresolved = db.event_lines(base.name()).unwrap();
    assert_eq!(
        drive(&mut db, &program, &commit),
        Err(Hold::Unverified("M12 member release custody")),
    );
    assert_eq!(db.event_lines(base.name()).unwrap(), unresolved);
    assert_eq!(
        assignment::release_inventory(&mut db, &member),
        (members.clone(), returned_before.clone())
    );
    effect::permission_tests::settle_unused(&mut db, base.name(), expiry);
    let program = fetch(&mut db, base.name()).unwrap();
    let before = db.event_lines(base.name()).unwrap();
    let mut foreign = commit.clone();
    let Data::Release(data) = &mut foreign.data else {
        panic!("release fixture");
    };
    let Input::Commit { settlement, .. } = data.as_mut() else {
        panic!("release commit fixture");
    };
    *settlement = original("settlement", "foreign but well-formed");
    assert_eq!(
        drive(&mut db, &program, &foreign),
        Err(Hold::Unverified("M49 current case settlement and custody"))
    );
    assert_eq!(db.event_lines(base.name()).unwrap(), before);
    db.conflicts = 1;
    assert!(drive(&mut db, &program, &commit).is_err());
    assert_eq!(db.event_lines(base.name()).unwrap(), before);
    assert_eq!(
        assignment::release_inventory(&mut db, &member),
        (members.clone(), returned_before)
    );
    let program = fetch(&mut db, base.name()).unwrap();
    let revision = drive(&mut db, &program, &commit).unwrap();
    assert_eq!(revision, program.revision() + 1);
    assert_eq!(
        assignment::release_inventory(&mut db, &member),
        (members.clone(), [member.case.issued_id.clone()].into())
    );
    let after = db.event_lines(base.name()).unwrap();
    assert_eq!(after.len(), before.len() + 3);
    let current = fetch(&mut db, base.name()).unwrap();
    assert_eq!(drive(&mut db, &current, &commit), Ok(revision));
    assert_eq!(db.event_lines(base.name()).unwrap(), after);
    let mut capacity = Capacity {
        release: commit.occurrence.clone(),
        scope: member.clone(),
        measurement: original("E208-measurement", "original M13 lane measurement"),
        released: 1,
        remaining: 1,
        sibling_epochs: QualifiedMap::default(),
        lane_enabled: true,
        duties: surviving_duties(&member),
    };
    let measurement = |capacity| super::Input {
        scope: Scope {
            revision: 7,
            ..commit.scope.clone()
        },
        event: format!("ix://agent-ix/ix-board/{evaluation}"),
        actor: "board".into(),
        occurrence: original(evaluation, "measure current release"),
        data: Data::Release(Box::new(Input::Measure(capacity))),
    };
    let p = fetch(&mut db, base.name()).unwrap();
    assert_eq!(
        drive(&mut db, &p, &measurement(capacity.clone())),
        Err(Hold::Unverified(
            "current M12 lane member epochs or control"
        ))
    );
    for (case, epoch) in members.into_iter().filter(|(case, _)| *case != member.case) {
        capacity.sibling_epochs.insert(case, epoch.to_string());
    }
    let measured = measurement(capacity);
    let measured_revision = drive(&mut db, &p, &measured).unwrap();
    let p = fetch(&mut db, base.name()).unwrap();
    assert_eq!(drive(&mut db, &p, &measured), Ok(measured_revision));
    let capacity_events = db
        .event_lines(base.name())
        .unwrap()
        .into_iter()
        .map(|line| serde_json::from_str::<serde_json::Value>(&line).unwrap())
        .filter(|value| value["payload"]["event"] == "E208")
        .collect::<Vec<_>>();
    assert_eq!(capacity_events.len(), 1);
    assert_eq!(
        capacity_events[0]["payload"]["capacity"]["held"],
        "session_duty"
    );
}
