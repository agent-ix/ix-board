// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

//! Deterministic owner ports exercise M32; none are installed in production.
use super::*;
use ix_factory_contracts::identity::QualifiedRef;
use ix_trace_rs::trace;

fn id(issuer: &str, name: &str) -> Original {
    Original {
        issuer: issuer.into(),
        id: name.into(),
    }
}
fn reference(kind: &str, issuer: &str, name: &str) -> SubjectRevision {
    SubjectRevision {
        subject: QualifiedRef {
            kind: kind.into(),
            issuer: issuer.into(),
            issued_id: name.into(),
        },
        revision: "1".into(),
    }
}
fn proof(kind: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: reference(kind, "Owner", kind),
        bytes: vec![1],
    }
}

pub(crate) fn closure_fixture(case: &super::super::super::Case, tracker: &Original) -> Request {
    let mut request = admission();
    let Evidence::Admit {
        observation,
        investigation,
    } = &mut request.evidence
    else {
        unreachable!()
    };
    let source = reference("tracker_receipt", &tracker.issuer, &tracker.id);
    let scope = intervention::InvestigationScope::Change(case.clone());
    observation.original.source = source.clone();
    observation.scope = scope.clone();
    investigation.condition = source;
    investigation.scope = scope;
    request
}

fn admission() -> Request {
    let occurrence = id("M32", "occurrence");
    let duty = id("M14", "investigation");
    let original = proof("observation");
    let scope = intervention::InvestigationScope::Source(reference("repository", "GitHub", "repo"));
    Request {
        occurrence: occurrence.clone(),
        revision: 0,
        operation: "M32-T01".into(),
        actor: "board".into(),
        event: id("E211", "observed"),
        evidence: Evidence::Admit {
            observation: Box::new(Observation {
                occurrence: occurrence.clone(),
                original: original.clone(),
                scope: scope.clone(),
                mutator: reference("principal", "Runtime", "mutator"),
                obligation: duty.clone(),
                protected_effect: Some(proof("original-effect")),
            }),
            investigation: Box::new(intervention::Investigation {
                id: duty,
                occurrence,
                condition: original.source,
                admission: proof("E084"),
                scope,
                owner: reference("principal", "Board", "investigator"),
                missing: vec![reference("read", "GitHub", "missing")],
                policy: reference("policy", "M14", "original-policy"),
                clock: reference("clock", "Board", "unix-ms").subject,
                started_at: 100,
                duration_ms: 20,
                due_at: 120,
                revision: 1,
                disposition: None,
            }),
        },
    }
}

fn state() -> Occurrence {
    let mut state = reduce(None, &admission(), &mut TestOwners::default())
        .unwrap()
        .state;
    state.kinds.insert(Kind::State);
    state.controls.push(Control {
        kind: Kind::State,
        subject: reference("control", "M26", "hold"),
        qualification: proof("qualification"),
        receipt: proof("containment"),
    });
    state.read = Some(Read {
        claim: proof("E086"),
        principal: reference("principal", "Board", "independent"),
        source: reference("provider", "GitHub", "exact-subject"),
        obligation: id("M14", "independent-read"),
        attempt: id("M14", "attempt-1"),
        ordinal: 1,
        maximum: 3,
        containment: state.controls.iter().map(|c| c.receipt.clone()).collect(),
    });
    state
}

fn due(state: &Occurrence) -> OriginalEvidence {
    let i = &state.investigation;
    OriginalEvidence {
        source: reference("E085", "Board", "due"),
        bytes: serde_json::to_vec(&intervention::InvestigationDue {
            investigation: i.id.clone(),
            revision: i.revision,
            policy: i.policy.clone(),
            clock: i.clock.clone(),
            due_at: i.due_at,
            evaluated_at: i.due_at,
        })
        .unwrap(),
    }
}

fn outcome(state: &Occurrence) -> Outcome {
    let read = state.read.as_ref().unwrap();
    Outcome {
        source: read.source.clone(),
        claim: read.claim.clone(),
        effect: proof("original-effect"),
        proof: proof("E009"),
        reconciled: state.kinds.clone(),
    }
}

fn request_for(operation: &str, binding: &Binding) -> (Occurrence, Request) {
    let mut state = state();
    state.phase = binding.from;
    let read = state.read.clone().unwrap();
    let evidence = match binding.row {
        3 | 7 | 19 => Evidence::Classify {
            kinds: [Kind::State, Kind::Evidence].into(),
            proof: proof("E211"),
        },
        6 => Evidence::Contain {
            controls: state.controls.clone(),
            observe_only: BTreeSet::new(),
        },
        8 | 11 => {
            let mut read = read;
            if binding.row == 8 {
                state.read = None;
            } else {
                read.ordinal += 1;
                read.attempt = id("M14", "attempt-2");
            }
            Evidence::Read(Box::new(read))
        }
        9 | 10 => Evidence::Provider {
            source: read.source,
            claim: read.claim,
            proof: proof(&binding.event),
        },
        5 | 26 => Evidence::Due {
            investigation: Box::new(state.investigation.clone()),
            proof: {
                let mut proof = due(&state);
                proof.source.subject.kind = binding.event.clone();
                proof
            },
        },
        12 | 14 | 15 => {
            let cause = match binding.row {
                12 => RouteCause::Deadline {
                    due: due(&state),
                    investigation: Box::new(state.investigation.clone()),
                },
                14 => RouteCause::Correction {
                    outcome: outcome(&state),
                    authorization: proof("corrective-authorization"),
                },
                15 => RouteCause::Refusal {
                    source: read.source.clone(),
                    claim: read.claim.clone(),
                    refusal: proof("m32_read_authorization_refusal"),
                    no_dispatch: OriginalEvidence {
                        source: reference("no_dispatch", "Provider", "absence"),
                        bytes: serde_json::to_vec(&NoDispatch {
                            source: read.source,
                            claim: read.claim,
                            attempt: read.attempt,
                            observation: state.observation.original.source.clone(),
                        })
                        .unwrap(),
                    },
                },
                _ => unreachable!(),
            };
            Evidence::Route(Box::new(Route {
                cause,
                recipient: reference("principal", "Board", "recipient"),
                eligibility: proof("registration"),
                duty: state.investigation.id.clone(),
            }))
        }
        13 | 16 => Evidence::Outcome(Box::new(outcome(&state))),
        4 => {
            let mut p = proof("negative");
            p.source = state.observation.original.source.clone();
            p.source.revision = "2".into();
            Evidence::Close(Box::new(Closure::Negative {
                source: state.observation.original.source.clone(),
                proof: p,
            }))
        }
        24 => Evidence::Close(Box::new(Closure::Administrative {
            authorization: proof("inquiry-closure"),
            investigation: Box::new(state.investigation.clone()),
        })),
        18 => {
            state.reconciled = state.kinds.clone();
            Evidence::Close(Box::new(Closure::Resolved {
                releases: vec![proof("scoped-release")],
            }))
        }
        17 | 20 | 21 | 23 | 25 => Evidence::Retain(proof(&binding.event)),
        _ => unreachable!(),
    };
    let event_id = match &evidence {
        Evidence::Due { proof, .. } => proof.source.subject.issued_id.clone(),
        Evidence::Route(route) => match &route.cause {
            RouteCause::Deadline { due, .. } => due.source.subject.issued_id.clone(),
            RouteCause::Correction { outcome, .. } => {
                outcome.proof.source.subject.issued_id.clone()
            }
            RouteCause::Refusal { refusal, .. } => refusal.source.subject.issued_id.clone(),
        },
        _ => binding.event.clone(),
    };
    let request = Request {
        occurrence: state.observation.occurrence.clone(),
        revision: state.revision,
        operation: operation.into(),
        actor: binding.actor.clone(),
        event: id(&binding.event, &event_id),
        evidence,
    };
    (state, request)
}

#[derive(Default)]
struct TestOwners {
    publications: BTreeMap<Original, Vec<u8>>,
    released: Vec<Original>,
}
impl Owners for TestOwners {
    fn contain(&mut self, _: &[Control], _: &BTreeSet<Kind>) -> Result<(), Hold> {
        Ok(())
    }
    fn read(&mut self, _: &Read) -> Result<(), Hold> {
        Ok(())
    }
    fn outcome(&mut self, _: &Outcome) -> Result<(), Hold> {
        Ok(())
    }
    fn route(&mut self, key: &Original, route: &Route) -> Result<Vec<u8>, Hold> {
        let bytes = serde_json::to_vec(route).map_err(|_| Hold::Conflict)?;
        if self.publications.get(key).is_some_and(|old| old != &bytes) {
            return Err(Hold::Conflict);
        }
        self.publications.insert(key.clone(), bytes.clone());
        Ok(bytes)
    }
    fn closure(&mut self, _: &Occurrence, closure: &Closure) -> Result<OriginalEvidence, Hold> {
        Ok(OriginalEvidence {
            source: reference("E394", "Board", "closure"),
            bytes: serde_json::to_vec(closure).unwrap(),
        })
    }
    fn release(
        &mut self,
        occurrence: &Original,
        _: &Control,
        _: &OriginalEvidence,
    ) -> Result<(), Hold> {
        self.released.push(occurrence.clone());
        Ok(())
    }
}

#[test]
#[trace("FR-1593-AC-1", "FR-1593-AC-2", "FR-1593-AC-3", "FR-1593-AC-4")]
fn every_pinned_actor_event_state_row_has_exact_state_effect_and_event_evidence() {
    let rows = bindings().unwrap();
    assert!(rows.len() > 100);
    let mut families = BTreeSet::new();
    for (name, binding) in rows {
        let (state, request) = request_for(name, binding);
        let result = reduce(Some(&state), &request, &mut TestOwners::default())
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        assert_eq!(result.state.phase, binding.to, "{name}");
        assert_eq!(result.state.revision, state.revision + 1, "{name}");
        assert_eq!(result.state.observation, state.observation, "{name}");
        assert_eq!(result.state.investigation, state.investigation, "{name}");
        assert!(state.kinds.is_subset(&result.state.kinds), "{name}");
        assert_eq!(
            result.events.len(),
            usize::from(matches!(binding.row, 12 | 14 | 15)),
            "{name}"
        );
        assert_eq!(
            result.closure_receipt.is_some(),
            matches!(binding.row, 4 | 18 | 24),
            "{name}"
        );
        let effects = &result.effects;
        match binding.row {
            8 | 11 => assert!(matches!(effects.as_slice(), [Effect::ReadProvider(_)])),
            5 | 26 | 24 => assert_eq!(
                effects,
                &[Effect::RetainInvestigation(state.investigation.id.clone())]
            ),
            12 | 14 | 15 => assert!(matches!(effects.as_slice(), [Effect::PublishRoute { .. }])),
            13 | 16 => assert!(matches!(effects.as_slice(), [Effect::RecordOutcome(_)])),
            _ => assert!(effects.is_empty(), "{name}"),
        }
        families.insert(binding.row);
        let mut foreign = request.clone();
        foreign.actor.push_str("-foreign");
        assert!(
            reduce(Some(&state), &foreign, &mut TestOwners::default()).is_err(),
            "{name}"
        );
        let mut stale = request.clone();
        stale.revision += 1;
        assert_eq!(
            reduce(Some(&state), &stale, &mut TestOwners::default()),
            Err(Hold::Stale),
            "{name}"
        );
        let mut unknown = request.clone();
        unknown.evidence = Evidence::Retain(OriginalEvidence {
            source: reference("unknown", "Owner", "unknown"),
            bytes: Vec::new(),
        });
        assert!(
            reduce(Some(&state), &unknown, &mut TestOwners::default()).is_err(),
            "{name}"
        );
    }
    assert_eq!(families, (3..=26).filter(|r| *r != 22).collect());
}

#[test]
#[trace("FR-1593-AC-2", "FR-1593-AC-3")]
fn production_missing_event_codecs_and_scoped_release_never_admit_route_or_close() {
    for (name, binding) in bindings()
        .unwrap()
        .iter()
        .filter(|(_, b)| matches!(b.row, 4 | 6 | 8 | 11 | 12 | 13 | 14 | 15 | 16 | 18 | 24))
    {
        let (state, request) = request_for(name, binding);
        let before = state.clone();
        assert!(
            matches!(
                reduce(Some(&state), &request, &mut Unqualified),
                Err(Hold::Unverified(_))
            ),
            "{name}"
        );
        assert_eq!(state, before);
    }
}

fn authorize(
    db: &mut crate::program_store::MemoryStore,
    p: &ProgramDefinition,
    op: &Original,
    request: &Request,
) {
    ingress::witness(
        db,
        p.name(),
        &["Case", "Seat", "Custody", "Reconciliation"],
        &(op, request),
    );
}

#[test]
#[trace("FR-1593-AC-1", "FR-1593-AC-3", "FR-1593-AC-4")]
fn board_admits_one_real_duty_and_replays_original_observation_after_restart() {
    let (mut db, p) = enrolled();
    let request = admission();
    let op = id("Board", "admit");
    authorize(&mut db, &p, &op, &request);
    let mut j = Journal::open(&mut db, &p).unwrap();
    accept(&mut j, &op, request.clone()).unwrap();
    let committed = j.program.clone();
    assert_eq!(originals(&j.rows).count(), 1);
    assert_eq!(
        intervention::read_investigation(&j.rows, &id("M14", "investigation"))
            .unwrap()
            .due_at,
        120
    );
    drop(j);
    let mut j = Journal::recover(&mut db, &committed).unwrap();
    accept(&mut j, &op, request.clone()).unwrap();
    accept(
        &mut j,
        &id("Runtime", "duplicate-delivery"),
        request.clone(),
    )
    .unwrap();
    assert_eq!(originals(&j.rows).count(), 1);
    let mut conflict = request;
    conflict.actor = "runtime".into();
    assert_eq!(accept(&mut j, &op, conflict), Err(Hold::Conflict));
    assert_eq!(j.program.revision(), committed.revision());
}

#[test]
#[trace("FR-1593-AC-1", "FR-1593-AC-3")]
fn missing_or_changed_authenticated_admission_does_not_partially_record_a_duty() {
    let (mut db, p) = enrolled();
    let request = admission();
    let op = id("Board", "admit");
    let mut j = Journal::open(&mut db, &p).unwrap();
    assert!(matches!(
        accept(&mut j, &op, request.clone()),
        Err(Hold::Unverified(_))
    ));
    assert!(originals(&j.rows).next().is_none());
    drop(j);
    authorize(&mut db, &p, &op, &request);
    db.conflicts = 1;
    let mut j = Journal::open(&mut db, &p).unwrap();
    assert_eq!(accept(&mut j, &op, request), Err(Hold::Stale));
    assert!(originals(&j.rows).next().is_none());
}

#[test]
#[trace("FR-1593-AC-2", "FR-1593-AC-4")]
fn distinct_route_triggers_cannot_borrow_another_claim_deadline_or_dispatch_absence() {
    for row in [12, 14, 15] {
        let (name, b) = bindings()
            .unwrap()
            .iter()
            .find(|(_, b)| b.row == row)
            .unwrap();
        let (state, mut request) = request_for(name, b);
        let Evidence::Route(route) = &mut request.evidence else {
            unreachable!()
        };
        match &mut route.cause {
            RouteCause::Deadline { investigation, .. } => investigation.due_at += 1,
            RouteCause::Correction { outcome, .. } => {
                outcome.claim.source.revision = "foreign".into()
            }
            RouteCause::Refusal { no_dispatch, .. } => {
                no_dispatch.source.subject.kind = "dispatched".into()
            }
        }
        assert!(reduce(Some(&state), &request, &mut TestOwners::default()).is_err());
    }
}

#[test]
#[trace("FR-1593-AC-2")]
fn independent_read_requires_exact_claim_budget_and_every_containment_receipt() {
    let (name, b) = bindings()
        .unwrap()
        .iter()
        .find(|(_, b)| b.row == 8)
        .unwrap();
    let (state, request) = request_for(name, b);
    for variant in 0..4 {
        let mut request = request.clone();
        let Evidence::Read(read) = &mut request.evidence else {
            unreachable!()
        };
        match variant {
            0 => read.principal = state.observation.mutator.clone(),
            1 => read.claim.source.subject.kind = "E004".into(),
            2 => read.ordinal = read.maximum + 1,
            3 => read.containment.clear(),
            _ => unreachable!(),
        }
        assert!(reduce(Some(&state), &request, &mut TestOwners::default()).is_err());
    }
    let mut owners = TestOwners::default();
    let result = reduce(Some(&state), &request, &mut owners).unwrap();
    assert!(matches!(
        result.effects.as_slice(),
        [Effect::ReadProvider(_)]
    ));
    assert!(owners.released.is_empty());
}

#[test]
#[trace("FR-1593-AC-3", "FR-1593-AC-4")]
fn administrative_closure_keeps_the_original_duty_before_due_and_after_due() {
    let (mut db, p) = enrolled();
    let admit = admission();
    let op = id("Board", "admit");
    authorize(&mut db, &p, &op, &admit);
    let mut j = Journal::open(&mut db, &p).unwrap();
    accept(&mut j, &op, admit).unwrap();
    let state = current(&j.rows, &id("M32", "occurrence")).unwrap().clone();
    let (name, row) = bindings()
        .unwrap()
        .iter()
        .find(|(_, b)| b.row == 24)
        .unwrap();
    let request = Request {
        occurrence: state.observation.occurrence.clone(),
        revision: state.revision,
        operation: name.clone(),
        actor: row.actor.clone(),
        event: id("E394", "closure"),
        evidence: Evidence::Close(Box::new(Closure::Administrative {
            authorization: proof("independent-inquiry-closure"),
            investigation: Box::new(state.investigation.clone()),
        })),
    };
    let p = j.program.clone();
    drop(j);
    authorize(&mut db, &p, &id("Board", "close"), &request);
    let mut j = Journal::recover(&mut db, &p).unwrap();
    accept_on(
        &mut j,
        &id("Board", "close"),
        request,
        &mut TestOwners::default(),
    )
    .unwrap();
    let closed = current(&j.rows, &id("M32", "occurrence")).unwrap().clone();
    assert_eq!(closed.phase, Phase::Closed);
    assert_eq!(closed.investigation, state.investigation);
    let p = j.program.clone();
    drop(j);
    assert_eq!(
        stop_membership_on(&mut db, &p),
        Err(Hold::Refused("M32 active investigation membership"))
    );
    for (name, binding) in bindings()
        .unwrap()
        .iter()
        .filter(|(_, b)| matches!(b.row, 25 | 26))
    {
        let evidence = if binding.row == 26 {
            Evidence::Due {
                investigation: Box::new(closed.investigation.clone()),
                proof: due(&closed),
            }
        } else {
            Evidence::Retain(proof(&binding.event))
        };
        let request = Request {
            occurrence: closed.observation.occurrence.clone(),
            revision: closed.revision,
            operation: name.clone(),
            actor: binding.actor.clone(),
            event: id(
                &binding.event,
                if binding.row == 26 { "due" } else { "retained" },
            ),
            evidence,
        };
        let result = reduce(Some(&closed), &request, &mut TestOwners::default()).unwrap();
        assert_eq!(result.state.phase, Phase::Closed);
        assert_eq!(result.state.investigation.id, state.investigation.id);
    }
    let investigation = &closed.investigation;
    let deadline_op = journal::key(
        "E085",
        &(
            &investigation.id,
            &investigation.policy,
            &investigation.clock,
            investigation.due_at,
        ),
    )
    .unwrap();
    ingress::witness(
        &mut db,
        p.name(),
        &["Case", "Custody"],
        &(
            &deadline_op,
            &investigation.id,
            &investigation.policy,
            &investigation.clock,
            investigation.due_at,
        ),
    );
    let mut j = Journal::recover(&mut db, &p).unwrap();
    assert_eq!(
        intervention::record_deadline_at(
            &mut j,
            &deadline_op,
            &investigation.id,
            investigation.due_at - 1
        ),
        Err(Hold::Unverified("M14 original investigation not due"))
    );
    let original_due = intervention::record_deadline_at(
        &mut j,
        &deadline_op,
        &investigation.id,
        investigation.due_at,
    )
    .unwrap();
    let replay_due = intervention::record_deadline_at(
        &mut j,
        &deadline_op,
        &investigation.id,
        investigation.due_at + 10_000,
    )
    .unwrap();
    assert_eq!(
        original_due, replay_due,
        "a replay keeps the original evaluation and policy"
    );
    let p = j.program.clone();
    drop(j);
    let (operation, binding) = bindings()
        .unwrap()
        .iter()
        .find(|(_, b)| b.row == 26)
        .unwrap();
    let request = Request {
        occurrence: closed.observation.occurrence.clone(),
        revision: closed.revision,
        operation: operation.clone(),
        actor: binding.actor.clone(),
        event: id("E085", &original_due.source.subject.issued_id),
        evidence: Evidence::Due {
            investigation: Box::new(investigation.clone()),
            proof: original_due,
        },
    };
    let retained = id("Board", "closed-original-due");
    authorize(&mut db, &p, &retained, &request);
    let mut j = Journal::recover(&mut db, &p).unwrap();
    accept(&mut j, &retained, request).unwrap();
    assert_eq!(
        current(&j.rows, &closed.observation.occurrence)
            .unwrap()
            .phase,
        Phase::Closed
    );
    let p = j.program.clone();
    drop(j);
    assert_eq!(
        stop_membership_on(&mut db, &p),
        Err(Hold::Refused("M32 active investigation membership"))
    );
    let disposition = intervention::InvestigationDisposition {
        investigation: closed.investigation.id.clone(),
        revision: 1,
        receipt: proof("exact-settlement"),
        outcome: intervention::InvestigationOutcome::Settled,
    };
    let settle = id("M14", "settle");
    ingress::witness(
        &mut db,
        p.name(),
        &["Case", "Custody", "Reconciliation"],
        &(&settle, &disposition),
    );
    let mut j = Journal::recover(&mut db, &p).unwrap();
    intervention::apply_investigation_disposition(&mut j, &settle, disposition).unwrap();
    let p = j.program.clone();
    drop(j);
    assert_eq!(stop_membership_on(&mut db, &p), Ok(p.revision()));
}

#[test]
#[trace("FR-1593-AC-2", "FR-1593-AC-3")]
fn durable_route_outbox_recovers_exact_bytes_without_duplicate_event_identity() {
    let (name, b) = bindings()
        .unwrap()
        .iter()
        .find(|(_, b)| b.row == 14)
        .unwrap();
    let (state, request) = request_for(name, b);
    let mut owners = TestOwners::default();
    let first = reduce(Some(&state), &request, &mut owners).unwrap();
    let recovered = reduce(Some(&state), &request, &mut owners).unwrap();
    assert_eq!(first, recovered);
    assert_eq!(owners.publications.len(), 1);
    let restored: Transition =
        serde_json::from_slice(&serde_json::to_vec(&first).unwrap()).unwrap();
    assert_eq!(restored, first);
    #[derive(Default)]
    struct Publisher {
        receipts: BTreeMap<Original, OriginalEvidence>,
        sends: usize,
        lose_reply: bool,
    }
    impl Delivery for Publisher {
        fn readback(&mut self, key: &Original) -> Result<Option<OriginalEvidence>, Hold> {
            Ok(self.receipts.get(key).cloned())
        }
        fn publish(&mut self, key: &Original, bytes: &[u8]) -> Result<OriginalEvidence, Hold> {
            self.sends += 1;
            let receipt = OriginalEvidence {
                source: reference("E393", "Board", &key.id),
                bytes: bytes.to_vec(),
            };
            self.receipts.insert(key.clone(), receipt.clone());
            if std::mem::take(&mut self.lose_reply) {
                return Err(Hold::Stale);
            }
            Ok(receipt)
        }
    }
    let (mut db, p) = enrolled();
    let mut j = Journal::open(&mut db, &p).unwrap();
    commit(
        &mut j,
        &id("Board", "route-decision"),
        Movement::Divergence(Box::new(first.clone())),
    )
    .unwrap();
    let route = &first.events[0];
    let publication = journal::key("Board", &("E393-published", route)).unwrap();
    assert!(matches!(
        publish(&mut j, &publication, route),
        Err(Hold::Unverified(_))
    ));
    let mut delivery = Publisher {
        lose_reply: true,
        ..Publisher::default()
    };
    assert_eq!(
        publish_on(&mut j, &publication, route, &mut delivery),
        Err(Hold::Stale)
    );
    let p = j.program.clone();
    drop(j);
    let mut j = Journal::recover(&mut db, &p).unwrap();
    publish_on(&mut j, &publication, route, &mut delivery).unwrap();
    publish_on(&mut j, &publication, route, &mut delivery).unwrap();
    assert_eq!(delivery.sends, 1);
    assert_eq!(
        records(&j.rows)
            .filter(|(_, r)| matches!(r.movement, Movement::DivergenceDelivery { .. }))
            .count(),
        1
    );
}

#[test]
#[trace("FR-1593-AC-3")]
fn delayed_scoped_release_never_removes_a_new_occurrences_shared_hold() {
    #[derive(Default)]
    struct ControlOwner {
        revision: u64,
        members: BTreeSet<Original>,
        completed: BTreeSet<Original>,
        codec: TestOwners,
    }
    impl Owners for ControlOwner {
        fn contain(&mut self, c: &[Control], o: &BTreeSet<Kind>) -> Result<(), Hold> {
            self.codec.contain(c, o)
        }
        fn read(&mut self, r: &Read) -> Result<(), Hold> {
            self.codec.read(r)
        }
        fn outcome(&mut self, o: &Outcome) -> Result<(), Hold> {
            self.codec.outcome(o)
        }
        fn route(&mut self, k: &Original, r: &Route) -> Result<Vec<u8>, Hold> {
            self.codec.route(k, r)
        }
        fn closure(&mut self, s: &Occurrence, c: &Closure) -> Result<OriginalEvidence, Hold> {
            self.codec.closure(s, c)
        }
        fn release(
            &mut self,
            occurrence: &Original,
            _: &Control,
            receipt: &OriginalEvidence,
        ) -> Result<(), Hold> {
            let revision = serde_json::from_slice(&receipt.bytes)
                .map_err(|_| Hold::Unverified("scoped owner revision"))?;
            ControlOwner::release(self, occurrence, revision)
        }
    }
    impl ControlOwner {
        fn acquire(&mut self, owner: Original) {
            self.members.insert(owner);
            self.revision += 1;
        }
        fn release(&mut self, owner: &Original, revision: u64) -> Result<(), Hold> {
            if self.completed.contains(owner) {
                return Ok(());
            }
            if revision != self.revision {
                return Err(Hold::Stale);
            }
            if !self.members.remove(owner) {
                return Err(Hold::Conflict);
            }
            self.revision += 1;
            self.completed.insert(owner.clone());
            Ok(())
        }
    }
    let mut owner = ControlOwner::default();
    let (name, binding) = bindings()
        .unwrap()
        .iter()
        .find(|(_, b)| b.row == 18)
        .unwrap();
    let (state, mut request) = request_for(name, binding);
    let a = state.observation.occurrence.clone();
    let b = id("M32", "b");
    owner.acquire(a.clone());
    let prepared = owner.revision;
    let Evidence::Close(closure) = &mut request.evidence else {
        unreachable!()
    };
    let Closure::Resolved { releases } = closure.as_mut() else {
        unreachable!()
    };
    releases[0].bytes = serde_json::to_vec(&prepared).unwrap();
    owner.acquire(b.clone());
    assert_eq!(reduce(Some(&state), &request, &mut owner), Err(Hold::Stale));
    assert_eq!(owner.members, [a.clone(), b.clone()].into());
    let Evidence::Close(closure) = &mut request.evidence else {
        unreachable!()
    };
    let Closure::Resolved { releases } = closure.as_mut() else {
        unreachable!()
    };
    releases[0].bytes = serde_json::to_vec(&owner.revision).unwrap();
    assert_eq!(
        reduce(Some(&state), &request, &mut owner)
            .unwrap()
            .state
            .phase,
        Phase::Closed
    );
    reduce(Some(&state), &request, &mut owner).unwrap();
    assert_eq!(
        owner.members,
        [b].into(),
        "physical hold stays active while any occurrence owns it"
    );
}

#[test]
#[trace("FR-1593-AC-1")]
fn original_observation_cannot_be_readmitted_under_another_occurrence_identity() {
    let (mut db, p) = enrolled();
    let op = id("Board", "admit");
    let request = admission();
    authorize(&mut db, &p, &op, &request);
    let mut j = Journal::open(&mut db, &p).unwrap();
    accept(&mut j, &op, request.clone()).unwrap();
    let p = j.program.clone();
    drop(j);
    let mut changed = request;
    changed.occurrence = id("M32", "other");
    let Evidence::Admit {
        observation,
        investigation,
    } = &mut changed.evidence
    else {
        unreachable!()
    };
    observation.occurrence = changed.occurrence.clone();
    investigation.occurrence = changed.occurrence.clone();
    let op = id("Board", "duplicate");
    authorize(&mut db, &p, &op, &changed);
    let mut j = Journal::recover(&mut db, &p).unwrap();
    assert_eq!(accept(&mut j, &op, changed), Err(Hold::Conflict));
    assert_eq!(originals(&j.rows).count(), 1);
}

#[test]
#[trace("FR-1593-AC-4")]
fn deadline_rows_refuse_a_foreign_event_identity_or_an_amended_original_due_instant() {
    for (name, binding) in bindings()
        .unwrap()
        .iter()
        .filter(|(_, b)| matches!(b.row, 5 | 26))
    {
        let (state, request) = request_for(name, binding);
        let mut foreign = request.clone();
        foreign.event.id.push_str("-foreign");
        assert_eq!(
            reduce(Some(&state), &foreign, &mut TestOwners::default()),
            Err(Hold::Conflict)
        );
        let mut amended = request;
        let Evidence::Due { proof, .. } = &mut amended.evidence else {
            unreachable!()
        };
        let mut original: intervention::InvestigationDue =
            serde_json::from_slice(&proof.bytes).unwrap();
        original.due_at += 1;
        proof.bytes = serde_json::to_vec(&original).unwrap();
        assert_eq!(
            reduce(Some(&state), &amended, &mut TestOwners::default()),
            Err(Hold::Conflict)
        );
    }
}

#[test]
#[trace("FR-1593-AC-4")]
fn unknown_original_clock_cannot_be_replaced_with_the_local_clock() {
    let (mut db, p) = enrolled();
    let mut request = admission();
    let Evidence::Admit { investigation, .. } = &mut request.evidence else {
        unreachable!()
    };
    investigation.clock.issuer = "External".into();
    let original = *investigation.clone();
    let op = id("Board", "admit");
    authorize(&mut db, &p, &op, &request);
    let mut j = Journal::open(&mut db, &p).unwrap();
    accept(&mut j, &op, request).unwrap();
    let deadline = journal::key(
        "E085",
        &(
            &original.id,
            &original.policy,
            &original.clock,
            original.due_at,
        ),
    )
    .unwrap();
    assert_eq!(
        intervention::record_deadline_at(&mut j, &deadline, &original.id, original.due_at),
        Err(Hold::Unverified("M14 original deadline clock adapter"))
    );
    assert!(intervention::investigation_deadline(&j.rows, &original.id).is_none());
}

#[test]
#[trace("FR-1593-AC-1", "FR-1593-AC-3")]
fn m06_cannot_recreate_an_observation_or_admit_a_legacy_key_only_investigation() {
    let (mut db, p) = enrolled();
    let tracker = id("Linear", "tracker-receipt");
    let case = super::super::super::Case {
        program: p.name().into(),
        ticket: "T-1".into(),
        revision: 1,
        epoch: 1,
    };
    let successor = super::super::super::Case {
        revision: 2,
        ..case.clone()
    };
    let mut initial = closure_fixture(&successor, &tracker);
    let Evidence::Admit {
        observation,
        investigation,
    } = &mut initial.evidence
    else {
        unreachable!()
    };
    let scope = intervention::InvestigationScope::Source(reference("source", "Linear", "tracker"));
    observation.scope = scope.clone();
    investigation.scope = scope;
    let op = id("Board", "admit");
    authorize(&mut db, &p, &op, &initial);
    let mut j = Journal::open(&mut db, &p).unwrap();
    accept(&mut j, &op, initial).unwrap();
    let mut fresh = closure_fixture(&successor, &tracker);
    fresh.occurrence = id("M32", "other-occurrence");
    let Evidence::Admit {
        observation,
        investigation,
    } = &mut fresh.evidence
    else {
        unreachable!()
    };
    observation.occurrence = fresh.occurrence.clone();
    investigation.occurrence = fresh.occurrence.clone();
    let mut closure = super::super::super::change::assignment::PrematureClosure {
        current: case,
        prior: id("M06", "prior"),
        tracker_receipt: tracker,
        investigation: Some(Box::new(fresh)),
    };
    assert_eq!(
        prepare_change(&mut j, &id("E205", "close"), &closure, &successor),
        Err(Hold::Conflict)
    );
    closure.investigation = None;
    let bytes = serde_json::to_vec(&closure).unwrap();
    let restored: super::super::super::change::assignment::PrematureClosure =
        serde_json::from_slice(&bytes).unwrap();
    assert!(restored.investigation.is_none());
    assert_eq!(
        prepare_change(&mut j, &id("E205", "close"), &restored, &successor),
        Err(Hold::Unverified("M14 premature closure investigation"))
    );
}

#[test]
#[trace("FR-1593-AC-3", "FR-1593-AC-4")]
fn exact_membership_and_stop_fence_reject_foreign_scope_and_interleaved_owner_changes() {
    let (mut db, p) = enrolled();
    let op = id("Board", "admit");
    let request = admission();
    authorize(&mut db, &p, &op, &request);
    let mut j = Journal::open(&mut db, &p).unwrap();
    accept(&mut j, &op, request).unwrap();
    let scope = current(&j.rows, &id("M32", "occurrence"))
        .unwrap()
        .investigation
        .scope
        .clone();
    let membership = membership_on(&j, Some(&scope)).unwrap();
    assert_eq!(membership.retained.len(), 1);
    assert_eq!(membership.retained[0].due_at, 120);
    let body = serde_json::to_string(&j.program.scope().to_body().unwrap()).unwrap();
    assert!(
        membership
            .fence
            .verify(Some(j.program.revision()), Some(&body))
            .is_ok()
    );
    assert!(
        membership
            .fence
            .verify(Some(j.program.revision() + 1), Some(&body))
            .is_err()
    );
    assert!(
        membership
            .fence
            .verify(Some(j.program.revision()), None)
            .is_err()
    );
    let foreign =
        intervention::InvestigationScope::Source(reference("repository", "GitHub", "foreign"));
    assert_eq!(
        membership_on(&j, Some(&foreign)),
        Err(Hold::Unverified("M32 exact protected membership scope"))
    );
    let p = j.program.clone();
    drop(j);
    let disposition = intervention::InvestigationDisposition {
        investigation: id("M14", "investigation"),
        revision: 1,
        receipt: proof("exact-adoption"),
        outcome: intervention::InvestigationOutcome::Adopted(reference(
            "principal",
            "Board",
            "successor",
        )),
    };
    let op = id("M14", "adopt");
    ingress::witness(
        &mut db,
        p.name(),
        &["Case", "Custody", "Reconciliation"],
        &(&op, &disposition),
    );
    let mut j = Journal::recover(&mut db, &p).unwrap();
    intervention::apply_investigation_disposition(&mut j, &op, disposition).unwrap();
    let next = membership_on(&j, Some(&scope)).unwrap();
    assert_eq!(
        next.retained.len(),
        1,
        "adoption transfers custody, not resolution"
    );
    assert_eq!(next.retained[0].due_at, 120);
    let body = serde_json::to_string(&j.program.scope().to_body().unwrap()).unwrap();
    assert!(
        membership
            .fence
            .verify(Some(j.program.revision()), Some(&body))
            .is_err()
    );
}
