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
    observation.provider = reference("provider", "Linear", &case.ticket).subject;
    investigation.condition = source;
    investigation.scope = scope;
    request
}

pub(in crate::plan::authority::coordination) fn admission() -> Request {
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
                original_read: Some(id("Source", "initial-read")),
                read_clock: Some(reference("clock", "Board", "unix-ms").subject),
                provider: reference("provider", "GitHub", "exact-subject").subject,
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

fn qualified_control(state: &Occurrence) -> Control {
    let subject = reference("control", "M26", "hold");
    let qualification = OriginalEvidence {
        source: reference("qualification", "M76", "qualified-control"),
        bytes: serde_json::to_vec(&ControlQualification {
            occurrence: state.observation.occurrence.clone(),
            scope: state.observation.scope.clone(),
            control: subject.clone(),
            kind: Kind::State,
            producer: reference("producer", "M26", "runtime"),
            build: reference("build", "Runtime", "build"),
            policy: reference("policy", "M76", "qualified-policy"),
        })
        .unwrap(),
    };
    let receipt = OriginalEvidence {
        source: reference("control_receipt", "M26", "hold"),
        bytes: serde_json::to_vec(&ControlReceipt {
            occurrence: state.observation.occurrence.clone(),
            scope: state.observation.scope.clone(),
            control: subject.clone(),
            qualification: qualification.source.clone(),
        })
        .unwrap(),
    };
    Control {
        kind: Kind::State,
        subject,
        qualification,
        receipt,
    }
}

fn authorization(state: &Occurrence, read: &Read) -> OriginalEvidence {
    OriginalEvidence {
        source: reference(
            "read_authorization",
            &read.source.subject.issuer,
            "permission",
        ),
        bytes: serde_json::to_vec(&ReadAuthorization {
            occurrence: state.observation.occurrence.clone(),
            scope: state.observation.scope.clone(),
            source: read.source.clone(),
            principal: read.principal.clone(),
            claim: read.claim.source.clone(),
            attempt: read.attempt.clone(),
            clock: reference("clock", "Board", "unix-ms").subject,
            controls: state
                .controls
                .iter()
                .map(|c| c.receipt.source.clone())
                .collect(),
        })
        .unwrap(),
    }
}

fn release_receipt(
    state: &Occurrence,
    control: &Control,
    revision: u64,
    remaining: BTreeSet<Original>,
) -> OriginalEvidence {
    let operation = journal::key(
        "ScopedRelease",
        &(
            &state.observation.occurrence,
            &state.observation.scope,
            &control.subject,
            revision,
        ),
    )
    .unwrap();
    let mut source = reference(
        "scoped_release",
        &control.subject.subject.issuer,
        &operation.id,
    );
    source.revision = (revision + 1).to_string();
    OriginalEvidence {
        source,
        bytes: serde_json::to_vec(&ScopedRelease {
            occurrence: state.observation.occurrence.clone(),
            scope: state.observation.scope.clone(),
            control: control.subject.clone(),
            expected_revision: revision,
            committed_revision: revision + 1,
            operation,
            remaining,
        })
        .unwrap(),
    }
}

fn cut_on(p: &ProgramDefinition, scopes: Vec<intervention::InvestigationScope>) -> StopCut {
    StopCut {
        program: p.name().into(),
        revision: p.revision(),
        owner_tip: p.scope().owner_tip.clone(),
        lane: "lane".into(),
        session: "session".into(),
        generation: reference("generation", "Runtime", "generation"),
        scopes,
    }
}

fn fixture_cut(state: &Occurrence) -> StopCut {
    StopCut {
        program: "fixture".into(),
        revision: 1,
        owner_tip: None,
        lane: "lane".into(),
        session: "session".into(),
        generation: reference("generation", "Runtime", "generation"),
        scopes: vec![state.observation.scope.clone()],
    }
}

fn retained_for_fixture(
    db: &mut crate::program_store::MemoryStore,
    p: &ProgramDefinition,
) -> Result<u64, Hold> {
    let j = Journal::recover(db, p)?;
    let scopes = originals(&j.rows)
        .map(|(_, t)| t.state.observation.scope.clone())
        .collect();
    drop(j);
    ingress::witness(
        db,
        p.name(),
        &["Case", "Runtime", "Custody", "Declaration"],
        &cut_on(p, scopes),
    );
    stop_membership_on(db, p, "lane", "session")
}

fn expiry(state: &Occurrence) -> OriginalEvidence {
    let (attempt, source) = if let Some(read) = &state.read {
        (read.attempt.clone(), read.source.clone())
    } else {
        (
            state.observation.original_read.clone().unwrap(),
            state.observation.original.source.clone(),
        )
    };
    OriginalEvidence {
        source: reference("E002", "Board", "expired"),
        bytes: serde_json::to_vec(&ReadExpiry {
            occurrence: state.observation.occurrence.clone(),
            attempt,
            source,
            clock: reference("clock", "Board", "unix-ms").subject,
            expired_at: 105,
            observed_at: 106,
        })
        .unwrap(),
    }
}

fn state() -> Occurrence {
    let mut state = reduce(None, &admission(), &mut TestOwners::default())
        .unwrap()
        .state;
    state.kinds.insert(Kind::State);
    state.controls.push(qualified_control(&state));
    state.read = Some(Read {
        claim: OriginalEvidence {
            source: reference("E086", "Board", "claim"),
            bytes: vec![1],
        },
        principal: reference("principal", "Board", "independent"),
        source: reference("provider", "GitHub", "exact-subject"),
        obligation: id("M14", "independent-read"),
        attempt: id("M14", "attempt-1"),
        ordinal: 1,
        maximum: 3,
        containment: state.controls.iter().map(|c| c.receipt.clone()).collect(),
        authorization: proof("placeholder"),
    });
    let mut read = state.read.take().unwrap();
    read.authorization = authorization(&state, &read);
    state.read = Some(read);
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
    if state.phase == Phase::Detected {
        state.read = None;
    }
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
            read.authorization = authorization(&state, &read);
            Evidence::Read(Box::new(read))
        }
        5 | 10 | 23 if binding.event == "E002" => Evidence::Expired(expiry(&state)),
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
                releases: vec![release_receipt(
                    &state,
                    &state.controls[0],
                    1,
                    BTreeSet::new(),
                )],
            }))
        }
        25 => Evidence::Membership {
            cut: Box::new(fixture_cut(&state)),
            investigations: vec![state.investigation.clone()],
        },
        17 | 20 | 21 | 23 => Evidence::Retain(proof(&binding.event)),
        _ => unreachable!(),
    };
    let event_id = match &evidence {
        Evidence::Due { proof, .. } => proof.source.subject.issued_id.clone(),
        Evidence::Expired(proof) => proof.source.subject.issued_id.clone(),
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
    reads: usize,
    contained: usize,
}
impl Owners for TestOwners {
    fn contain(&mut self, _: &[Control], _: &BTreeSet<Kind>) -> Result<(), Hold> {
        self.contained += 1;
        Ok(())
    }
    fn read(&mut self, _: &Read) -> Result<(), Hold> {
        self.reads += 1;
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
        receipt: &OriginalEvidence,
    ) -> Result<OriginalEvidence, Hold> {
        self.released.push(occurrence.clone());
        Ok(receipt.clone())
    }
}

#[test]
#[trace("FR-1593-AC-1", "FR-1593-AC-2", "FR-1593-AC-3", "FR-1593-AC-4")]
fn every_pinned_actor_event_state_row_has_exact_state_effect_and_event_evidence() {
    // Decode the accepted artifact independently of the production binding selector.
    let header: serde_yaml::Value = serde_yaml::from_str(
        MODEL
            .split_once("---\n")
            .unwrap()
            .1
            .split_once("\n---")
            .unwrap()
            .0,
    )
    .unwrap();
    let mut rows = BTreeMap::new();
    for line in MODEL.lines().filter(|line| line.starts_with("| ")) {
        let cols: Vec<_> = line.split('|').map(str::trim).collect();
        if cols.len() != 7 || !cols[3].starts_with("m32_t") {
            continue;
        }
        let operation = cols[3];
        let metadata = header["operating_contract"]["transitions"]
            .as_sequence()
            .unwrap()
            .iter()
            .find(|r| r["id"].as_str() == Some(operation))
            .unwrap();
        rows.insert(
            operation.to_owned(),
            Binding {
                row: operation[5..7].parse().unwrap(),
                from: serde_json::from_value(serde_json::json!(cols[1])).unwrap(),
                to: serde_json::from_value(serde_json::json!(cols[2])).unwrap(),
                actor: metadata["actor"].as_str().unwrap().into(),
                event: metadata["event"]
                    .as_str()
                    .unwrap()
                    .rsplit('/')
                    .next()
                    .unwrap()
                    .into(),
            },
        );
    }
    assert!(rows.len() > 100);
    let mut families = BTreeSet::new();
    for (name, binding) in &rows {
        let (state, request) = request_for(name, binding);
        let result = reduce(Some(&state), &request, &mut TestOwners::default())
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        let mut expected_state = state.clone();
        expected_state.phase = binding.to;
        expected_state.revision += 1;
        let mut expected_effects = Vec::new();
        let mut expected_events = Vec::new();
        let mut expected_closure = None;
        let mut expected_membership = None;
        match &request.evidence {
            Evidence::Classify { kinds, proof } => {
                expected_state.kinds.extend(kinds);
                expected_state.reconciled.clear();
                expected_state.retained.push(proof.clone());
            }
            Evidence::Contain {
                controls,
                observe_only,
            } => {
                for c in controls {
                    if !expected_state.controls.contains(c) {
                        expected_state.controls.push(c.clone());
                    }
                }
                expected_state.observe_only.extend(observe_only);
            }
            Evidence::Read(read) => {
                expected_state.read = Some(*read.clone());
                expected_effects.push(Effect::ReadProvider(read.clone()));
            }
            Evidence::Provider { proof, .. } | Evidence::Retain(proof) => {
                expected_state.retained.push(proof.clone())
            }
            Evidence::Expired(proof) => {
                expected_state.retained.push(proof.clone());
                expected_effects.push(Effect::RetainInvestigation(state.investigation.id.clone()));
            }
            Evidence::Due { .. } => {
                expected_effects.push(Effect::RetainInvestigation(state.investigation.id.clone()))
            }
            Evidence::Route(route) => {
                let key =
                    journal::key("E393", &(&request.occurrence, request.revision, route)).unwrap();
                expected_events.push(key.clone());
                expected_effects.push(Effect::PublishRoute {
                    key,
                    bytes: serde_json::to_vec(route).unwrap(),
                });
            }
            Evidence::Outcome(outcome) => {
                expected_state.reconciled.extend(&outcome.reconciled);
                expected_effects.push(Effect::RecordOutcome(outcome.clone()));
            }
            Evidence::Close(closure) => {
                if binding.row == 24 {
                    expected_effects
                        .push(Effect::RetainInvestigation(state.investigation.id.clone()));
                }
                expected_closure = Some(OriginalEvidence {
                    source: reference("E394", "Board", "closure"),
                    bytes: serde_json::to_vec(closure).unwrap(),
                });
            }
            Evidence::Membership {
                cut,
                investigations,
            } => {
                expected_membership = Some(ProtectedMembership {
                    cut: *cut.clone(),
                    retained: investigations.clone(),
                })
            }
            Evidence::Admit { .. } => panic!("T01 is an admission rule"),
        }
        let expected = Transition {
            request: request.clone(),
            state: expected_state,
            effects: expected_effects,
            events: expected_events,
            closure_receipt: expected_closure,
            membership: expected_membership,
        };
        assert_eq!(result, expected, "complete contract result for {name}");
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
        if binding.row == 25 {
            let mut missing = result.clone();
            missing.membership = None;
            assert_ne!(missing, expected);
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
        retained_for_fixture(&mut db, &p),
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
            Evidence::Membership {
                cut: Box::new(cut_on(&p, vec![closed.observation.scope.clone()])),
                investigations: vec![closed.investigation.clone()],
            }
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
        retained_for_fixture(&mut db, &p),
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
    assert_eq!(retained_for_fixture(&mut db, &p), Ok(p.revision()));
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
        completed: BTreeMap<Original, OriginalEvidence>,
        calls: usize,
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
            control: &Control,
            receipt: &OriginalEvidence,
        ) -> Result<OriginalEvidence, Hold> {
            self.calls += 1;
            let claim: ScopedRelease = serde_json::from_slice(&receipt.bytes).unwrap();
            assert_eq!(&claim.occurrence, occurrence);
            assert_eq!(&claim.control, &control.subject);
            if let Some(original) = self.completed.get(&claim.operation) {
                return Ok(original.clone());
            }
            if claim.expected_revision != self.revision {
                return Err(Hold::Stale);
            }
            let mut after = self.members.clone();
            after.remove(occurrence);
            if after != claim.remaining {
                return Err(Hold::Conflict);
            }
            self.members = after;
            self.revision += 1;
            assert_eq!(self.revision, claim.committed_revision);
            self.completed.insert(claim.operation, receipt.clone());
            Ok(receipt.clone())
        }
    }
    impl ControlOwner {
        fn acquire(&mut self, owner: Original) {
            self.members.insert(owner);
            self.revision += 1;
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
    releases[0] = release_receipt(&state, &state.controls[0], prepared, BTreeSet::new());
    owner.acquire(b.clone());
    for variant in 0..6 {
        let mut foreign = request.clone();
        let Evidence::Close(closure) = &mut foreign.evidence else {
            unreachable!()
        };
        let Closure::Resolved { releases } = closure.as_mut() else {
            unreachable!()
        };
        let mut foreign_state = state.clone();
        let mut foreign_control = state.controls[0].clone();
        match variant {
            0 => foreign_state.observation.occurrence = b.clone(),
            1 => foreign_control
                .subject
                .subject
                .issued_id
                .push_str("-foreign"),
            2 => {
                foreign_state.observation.scope = intervention::InvestigationScope::Source(
                    reference("source", "foreign", "foreign"),
                )
            }
            3..=5 => {}
            _ => unreachable!(),
        }
        releases[0] = release_receipt(&foreign_state, &foreign_control, prepared, BTreeSet::new());
        if variant == 3 {
            let mut claim: ScopedRelease = serde_json::from_slice(&releases[0].bytes).unwrap();
            claim.committed_revision += 1;
            releases[0].source.revision = claim.committed_revision.to_string();
            releases[0].bytes = serde_json::to_vec(&claim).unwrap();
        }
        if variant == 4 {
            releases[0].source.subject.issuer = "foreign".into();
        }
        if variant == 5 {
            releases[0].source.revision = "stale".into();
        }
        assert!(reduce(Some(&state), &foreign, &mut owner).is_err());
        assert!(
            owner.completed.is_empty(),
            "Board rejects foreign receipts before owner execution"
        );
        assert_eq!(
            owner.calls, 0,
            "foreign evidence must not reach the scoped owner"
        );
    }
    assert_eq!(reduce(Some(&state), &request, &mut owner), Err(Hold::Stale));
    assert_eq!(owner.members, [a.clone(), b.clone()].into());
    let Evidence::Close(closure) = &mut request.evidence else {
        unreachable!()
    };
    let Closure::Resolved { releases } = closure.as_mut() else {
        unreachable!()
    };
    releases[0] = release_receipt(
        &state,
        &state.controls[0],
        owner.revision,
        [b.clone()].into(),
    );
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
        .filter(|(_, b)| matches!(b.row, 5 | 26) && b.event == "E085")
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
fn stop_decision_keeps_its_cut_through_ordinary_and_declared_child_append() {
    use crate::halt::{Context, Facts, Input, fence_stop_allow};
    use crate::program_store::ProgramStore;

    for child in [None, Some("declared-child")] {
        for change in [
            "unchanged",
            "scope",
            "generation",
            "custody",
            "tip",
            "revision",
            "assignment",
        ] {
            let (mut db, p) = enrolled();
            let mut cut = cut_on(
                &p,
                vec![intervention::InvestigationScope::Source(reference(
                    "repository",
                    "GitHub",
                    "case-A",
                ))],
            );
            ingress::witness(
                &mut db,
                p.name(),
                &["Case", "Runtime", "Custody", "Declaration"],
                &cut,
            );
            let mut journal = Journal::recover(&mut db, &p).unwrap();
            let (membership, decision) = stop_read_on(&mut journal, "lane", "session").unwrap();
            assert!(membership.retained.is_empty());
            drop(journal);
            let context = Context {
                program: p.name(),
                lane: "lane",
                session: "session",
                child,
            };
            let facts = Facts::default();
            let mut committed = false;
            let mut computed_allow = false;
            let mut append_error = None;
            let reason =
                Input::default().check_membership(
                    &context,
                    Ok(&facts),
                    None,
                    Some(p.revision() + u64::from(change == "assignment")),
                    Ok(decision.clone()),
                    |events, carried| {
                        computed_allow = events.last().unwrap()["action"] == "allow";
                        if change == "assignment" {
                            assert!(carried.is_none());
                            assert!(!computed_allow);
                            return Ok(());
                        }
                        assert!(computed_allow);
                        assert_eq!(carried, Some(&decision));
                        match change {
                            "scope" => {
                                cut.scopes = vec![intervention::InvestigationScope::Source(
                                    reference("repository", "GitHub", "case-B"),
                                )]
                            }
                            "generation" => cut.generation.revision = "2".into(),
                            _ => {}
                        }
                        if matches!(change, "scope" | "generation") {
                            ingress::witness(
                                &mut db,
                                p.name(),
                                &["Case", "Runtime", "Custody", "Declaration"],
                                &cut,
                            );
                            let mut replacement = Journal::recover(&mut db, &p).unwrap();
                            let (membership, replacement_fence) =
                                stop_read_on(&mut replacement, "lane", "session").unwrap();
                            assert!(
                                membership.retained.is_empty(),
                                "the replacement is independently qualified to allow"
                            );
                            assert_ne!(replacement_fence, decision);
                        }
                        if change == "custody" {
                            db.custody_index = Some("changed-custody-index".into());
                        }
                        let snapshot = db.coordination_snapshot(p.name()).unwrap();
                        let mut scope = p.scope().clone();
                        if change == "tip" {
                            scope.owner_tip = Some("replacement-tip".into());
                        }
                        let body = serde_json::to_string(&scope.to_body().unwrap()).unwrap();
                        let result = fence_stop_allow(&events, carried, |sealed| {
                            sealed.verify_sources(&snapshot, crate::work_scope::now_ms())?;
                            sealed.verify(
                                Some(p.revision() + u64::from(change == "revision")),
                                Some(&body),
                            )
                        });
                        append_error = result.as_ref().err().copied();
                        result.map(|authorized| {
                            committed = authorized;
                        })
                    },
                );
            if change == "unchanged" {
                assert!(committed);
                assert!(reason.is_none());
            } else {
                assert!(!committed, "{child:?}: {change}");
                assert!(reason.is_some());
                if change != "assignment" {
                    assert!(
                        computed_allow,
                        "the original decision allowed, but append must reject the changed cut"
                    );
                    assert!(append_error.is_some());
                }
            }
        }
    }
}

#[test]
#[trace("FR-1593-AC-3")]
fn stop_append_requires_decision_proof_even_for_previously_unprotected_programs() {
    use crate::halt::{Context, Facts, Input, fence_stop_allow};
    let (_, protected) = enrolled();
    let mut scope = protected.scope().clone();
    scope.lifecycle = None;
    scope.originals = None;
    scope.owner_tip = None;
    assert!(!scope.protected());
    let p = ProgramDefinition::new(protected.revision(), scope);
    for child in [None, Some("declared-child")] {
        for changed in [false, true] {
            let context = Context {
                program: p.name(),
                lane: "lane",
                session: "session",
                child,
            };
            let fence = MembershipFence::unprotected(&p);
            let facts = Facts::default();
            let mut committed = false;
            let reason = Input::default().check_membership(
                &context,
                Ok(&facts),
                None,
                Some(p.revision()),
                Ok(fence.clone()),
                |events, carried| {
                    assert_eq!(carried, Some(&fence));
                    assert_eq!(
                        fence_stop_allow(&events, None, |_| panic!(
                            "missing proof must not authorize append"
                        )),
                        Err("M32 Stop decision proof is missing")
                    );
                    let current = if changed { &protected } else { &p };
                    let body = serde_json::to_string(&current.scope().to_body().unwrap()).unwrap();
                    fence_stop_allow(&events, carried, |sealed| {
                        sealed.verify(Some(current.revision()), Some(&body))
                    })
                    .map(|authorized| {
                        committed = authorized;
                    })
                },
            );
            assert_eq!(committed, !changed);
            assert_eq!(reason.is_some(), changed);
        }
    }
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
    let cut = cut_on(&j.program, vec![scope.clone()]);
    let membership = membership_on(&j, &cut).unwrap();
    assert_eq!(membership.retained.len(), 1);
    assert_eq!(membership.retained[0].due_at, 120);
    let body = serde_json::to_string(&j.program.scope().to_body().unwrap()).unwrap();
    let p = j.program.clone();
    drop(j);
    let legacy = ("legacy-case-input", p.revision());
    ingress::witness(&mut db, p.name(), &["Case"], &legacy);
    let legacy_raw = db.owner_sources["Case"].clone();
    assert!(
        serde_json::from_str::<serde_json::Value>(&legacy_raw)
            .unwrap()
            .get("payload")
            .is_none()
    );
    let mut legacy_j = Journal::recover(&mut db, &p).unwrap();
    ingress::require(&mut legacy_j, "Case", &legacy).unwrap();
    drop(legacy_j);
    assert_eq!(
        stop_membership_on(&mut db, &p, "lane", "session"),
        Err(Hold::Unverified("Case")),
        "a digest-only record cannot erase the active relevant investigation"
    );
    ingress::witness(
        &mut db,
        p.name(),
        &["Case", "Runtime", "Custody", "Declaration"],
        &cut,
    );
    let retained_case = db.owner_sources["Case"].clone();
    let mut tampered: serde_json::Value = serde_json::from_str(&retained_case).unwrap();
    tampered["payload"]["scopes"] = serde_json::json!([]);
    db.owner_sources
        .insert("Case".into(), serde_json::to_string(&tampered).unwrap());
    assert_eq!(
        stop_membership_on(&mut db, &p, "lane", "session"),
        Err(Hold::Unverified("Case")),
        "retained data must match its original authenticated digest"
    );
    db.owner_sources.insert("Case".into(), retained_case);
    let mut j = Journal::recover(&mut db, &p).unwrap();
    let (actual, fence) = stop_read_on(&mut j, "lane", "session").unwrap();
    assert_eq!(actual, membership);
    assert!(
        fence
            .verify(Some(j.program.revision()), Some(&body))
            .is_ok()
    );
    assert!(
        fence
            .verify(Some(j.program.revision() + 1), Some(&body))
            .is_err()
    );
    assert!(fence.verify(Some(j.program.revision()), None).is_err());
    assert!(
        fence
            .verify_sources(
                fence.snapshot.as_ref().unwrap(),
                crate::work_scope::now_ms()
            )
            .is_ok()
    );
    let mut changed = fence.snapshot.clone().unwrap();
    changed.sources.remove("Runtime");
    assert!(
        fence
            .verify_sources(&changed, crate::work_scope::now_ms())
            .is_err()
    );
    assert!(stop_read_on(&mut j, "lane", "foreign-session").is_err());
    let foreign =
        intervention::InvestigationScope::Source(reference("repository", "GitHub", "foreign"));
    let other = cut_on(&j.program, vec![foreign]);
    assert!(
        membership_on(&j, &other).unwrap().retained.is_empty(),
        "case B must not inherit case A's duty"
    );
    let p = j.program.clone();
    drop(j);
    ingress::witness(
        &mut db,
        p.name(),
        &["Case", "Runtime", "Custody", "Declaration"],
        &other,
    );
    assert_eq!(
        stop_membership_on(&mut db, &p, "lane", "session"),
        Ok(p.revision())
    );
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
    let next = membership_on(&j, &cut_on(&j.program, vec![scope])).unwrap();
    assert_eq!(
        next.retained.len(),
        1,
        "adoption transfers custody, not resolution"
    );
    assert_eq!(next.retained[0].due_at, 120);
    let body = serde_json::to_string(&j.program.scope().to_body().unwrap()).unwrap();
    assert!(
        fence
            .verify(Some(j.program.revision()), Some(&body))
            .is_err()
    );
}

#[test]
#[trace("FR-1593-AC-1", "FR-1593-AC-3")]
fn m06_rejects_a_duty_id_already_owned_by_another_observation() {
    let (mut db, p) = enrolled();
    let original = admission();
    let op = id("Board", "a");
    authorize(&mut db, &p, &op, &original);
    let mut j = Journal::recover(&mut db, &p).unwrap();
    accept(&mut j, &op, original).unwrap();
    let first = current(&j.rows, &id("M32", "occurrence"))
        .unwrap()
        .investigation
        .clone();
    let p = j.program.clone();
    drop(j);
    let case = super::super::super::Case {
        program: p.name().into(),
        ticket: "B".into(),
        revision: 1,
        epoch: 1,
    };
    let mut request = closure_fixture(&case, &id("Linear", "second-observation"));
    request.occurrence = id("M32", "second");
    let Evidence::Admit {
        observation,
        investigation,
    } = &mut request.evidence
    else {
        unreachable!()
    };
    observation.occurrence = request.occurrence.clone();
    investigation.occurrence = request.occurrence.clone();
    let closure = super::super::super::change::assignment::PrematureClosure {
        current: case.clone(),
        prior: id("M06", "before"),
        tracker_receipt: id("Linear", "second-observation"),
        investigation: Some(Box::new(request)),
    };
    let op = id("E205", "second");
    ingress::witness(&mut db, p.name(), &["Seat"], &(&op, &closure));
    let mut j = Journal::recover(&mut db, &p).unwrap();
    assert_eq!(
        prepare_change(&mut j, &op, &closure, &case),
        Err(Hold::Conflict)
    );
    assert_eq!(
        intervention::read_investigation(&j.rows, &first.id),
        Ok(&first)
    );
    assert!(first.active());
    assert_eq!(originals(&j.rows).count(), 1);
}

#[test]
#[trace("FR-1593-AC-4")]
fn authentic_read_expiry_before_the_m14_deadline_retains_the_original_clock_and_controls() {
    let (name, row) = bindings()
        .unwrap()
        .iter()
        .find(|(_, b)| b.row == 5 && b.event == "E002")
        .unwrap();
    let (state, request) = request_for(name, row);
    let result = reduce(Some(&state), &request, &mut TestOwners::default()).unwrap();
    assert_eq!(result.state.phase, Phase::Detected);
    assert_eq!(result.state.investigation, state.investigation);
    assert_eq!(result.state.controls, state.controls);
    assert!(result.events.is_empty());
    for variant in 0..3 {
        let mut foreign = request.clone();
        let Evidence::Expired(proof) = &mut foreign.evidence else {
            unreachable!()
        };
        let mut expired: ReadExpiry = serde_json::from_slice(&proof.bytes).unwrap();
        assert!(expired.observed_at < state.investigation.due_at);
        match variant {
            0 => expired.attempt.id.push_str("-foreign"),
            1 => expired.source.revision.push_str("-foreign"),
            2 => expired.clock.issued_id.push_str("-foreign"),
            _ => unreachable!(),
        }
        proof.bytes = serde_json::to_vec(&expired).unwrap();
        assert_eq!(
            reduce(Some(&state), &foreign, &mut TestOwners::default()),
            Err(Hold::Conflict)
        );
    }
}

#[test]
#[trace("FR-1593-AC-2")]
fn authenticated_board_guards_verify_provider_scope_and_current_qualified_receipts() {
    for read_route in [false, true] {
        let (mut db, p) = enrolled();
        let mut fixture = reduce(None, &admission(), &mut TestOwners::default()).unwrap();
        fixture.state = state();
        fixture.state.phase = if read_route {
            Phase::Contained
        } else {
            Phase::Classified
        };
        fixture.state.read = None;
        let control = fixture.state.controls[0].clone();
        if !read_route {
            fixture.state.controls.clear();
        }
        let mut j = Journal::recover(&mut db, &p).unwrap();
        commit(
            &mut j,
            &id("Board", "owned-fixture"),
            Movement::Divergence(Box::new(fixture.clone())),
        )
        .unwrap();
        let mut p = j.program.clone();
        drop(j);
        let mut read = state().read.unwrap();
        if read_route {
            intervention::tests::divergence_claim_fixture(
                &mut db,
                &p,
                &fixture.request.occurrence,
                &mut read,
            );
            p = crate::program_registry::fetch(&mut db, p.name()).unwrap();
            read.authorization = authorization(&fixture.state, &read);
        }
        let (_, row) = bindings()
            .unwrap()
            .iter()
            .find(|(_, b)| b.row == if read_route { 8 } else { 6 })
            .unwrap();
        let operation = if read_route {
            "m32_t08_contained_1_1"
        } else {
            "m32_t06_classified_1_1"
        };
        let request = Request {
            occurrence: fixture.request.occurrence.clone(),
            revision: fixture.state.revision,
            operation: operation.into(),
            actor: row.actor.clone(),
            event: id(&row.event, "authorized"),
            evidence: if read_route {
                Evidence::Read(Box::new(read.clone()))
            } else {
                Evidence::Contain {
                    controls: vec![control.clone()],
                    observe_only: BTreeSet::new(),
                }
            },
        };
        for variant in 0..3 {
            let mut foreign = request.clone();
            match &mut foreign.evidence {
                Evidence::Read(read) => match variant {
                    0 => {
                        read.source.subject.issued_id.push_str("-foreign");
                        read.authorization = authorization(&fixture.state, read);
                    }
                    1 => {
                        let mut a: ReadAuthorization =
                            serde_json::from_slice(&read.authorization.bytes).unwrap();
                        a.scope = intervention::InvestigationScope::Source(reference(
                            "source", "Foreign", "foreign",
                        ));
                        read.authorization.bytes = serde_json::to_vec(&a).unwrap();
                    }
                    2 => read.containment[0].source.revision.push_str("-foreign"),
                    _ => unreachable!(),
                },
                Evidence::Contain { controls, .. } => match variant {
                    0 => controls[0].receipt.source.subject.issuer = "Foreign".into(),
                    1 => controls[0].receipt.source.revision.push_str("-stale"),
                    2 => {
                        let mut r: ControlReceipt =
                            serde_json::from_slice(&controls[0].receipt.bytes).unwrap();
                        r.occurrence.id.push_str("-foreign");
                        controls[0].receipt.bytes = serde_json::to_vec(&r).unwrap();
                    }
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }
            let op = id("Board", &format!("foreign-{variant}"));
            authorize(&mut db, &p, &op, &foreign);
            ingress::witness(
                &mut db,
                p.name(),
                &["Runtime", "Declaration"],
                &(&op, &foreign),
            );
            let mut j = Journal::recover(&mut db, &p).unwrap();
            let mut ports = TestOwners::default();
            assert_eq!(
                accept_on(&mut j, &op, foreign, &mut ports),
                Err(Hold::Conflict)
            );
            assert_eq!(ports.reads + ports.contained, 0);
            assert_eq!(j.program.revision(), p.revision());
        }
        let op = id("Board", "valid");
        authorize(&mut db, &p, &op, &request);
        ingress::witness(
            &mut db,
            p.name(),
            &["Runtime", "Declaration"],
            &(&op, &request),
        );
        let mut j = Journal::recover(&mut db, &p).unwrap();
        assert!(
            matches!(
                accept(&mut j, &op, request.clone()),
                Err(Hold::Unverified(_))
            ),
            "external execution remains unqualified"
        );
        let mut ports = TestOwners::default();
        accept_on(&mut j, &op, request, &mut ports).unwrap();
        assert_eq!(ports.reads + ports.contained, 1);
        assert!(!records(&j.rows).any(|(_, r)| matches!(r.movement, Movement::Protection(_))));
    }
}

#[test]
#[trace("FR-1593-AC-3")]
fn production_stop_selection_rejects_foreign_assignment_epoch_revision_and_generation() {
    let (mut db, assigned) = assignment::tests::issued_fixture();
    let p = crate::program_registry::fetch(&mut db, &assigned.program.subject.issued_id).unwrap();
    for variant in 0..4 {
        let mut cut = cut_on(
            &p,
            vec![intervention::InvestigationScope::Assigned(Box::new(
                assigned.clone(),
            ))],
        );
        cut.session = assigned.native_session.issued_id.clone();
        cut.generation.subject = assigned.native_generation.clone();
        if variant == 1 {
            cut.generation.subject.issued_id.push_str("-foreign");
        }
        if let intervention::InvestigationScope::Assigned(scope) = &mut cut.scopes[0] {
            if variant == 2 {
                scope.assignment_epoch.push_str("-foreign");
            }
            if variant == 3 {
                scope.pre_revision.push_str("-foreign");
            }
        }
        ingress::witness(
            &mut db,
            p.name(),
            &["Case", "Runtime", "Custody", "Declaration"],
            &cut,
        );
        let result = stop_membership_on(&mut db, &p, &cut.lane, &cut.session);
        if variant == 0 {
            assert_eq!(result, Ok(p.revision()));
        } else {
            assert!(result.is_err());
        }
    }
}

#[test]
#[trace("FR-1593-AC-3")]
fn t25_returns_only_the_live_authenticated_membership_on_the_exact_sealed_cut() {
    let (mut db, p) = enrolled();
    let initial = admission();
    let op = id("Board", "admit");
    authorize(&mut db, &p, &op, &initial);
    let mut j = Journal::recover(&mut db, &p).unwrap();
    accept(&mut j, &op, initial).unwrap();
    let original = current(&j.rows, &id("M32", "occurrence")).unwrap().clone();
    let p = j.program.clone();
    drop(j);
    let (name, binding) = bindings()
        .unwrap()
        .iter()
        .find(|(_, b)| b.row == 24)
        .unwrap();
    let close = Request {
        occurrence: original.observation.occurrence.clone(),
        revision: original.revision,
        operation: name.clone(),
        actor: binding.actor.clone(),
        event: id("E394", "closure"),
        evidence: Evidence::Close(Box::new(Closure::Administrative {
            authorization: proof("authorized-inquiry"),
            investigation: Box::new(original.investigation.clone()),
        })),
    };
    let op = id("Board", "close");
    authorize(&mut db, &p, &op, &close);
    let mut j = Journal::recover(&mut db, &p).unwrap();
    accept_on(&mut j, &op, close, &mut TestOwners::default()).unwrap();
    let closed = current(&j.rows, &original.observation.occurrence)
        .unwrap()
        .clone();
    let p = j.program.clone();
    drop(j);
    let cut = cut_on(&p, vec![closed.observation.scope.clone()]);
    let (name, binding) = bindings()
        .unwrap()
        .iter()
        .find(|(_, b)| b.row == 25 && b.event == "m32_obligation_read")
        .unwrap();
    let request = Request {
        occurrence: original.observation.occurrence.clone(),
        revision: closed.revision,
        operation: name.clone(),
        actor: binding.actor.clone(),
        event: id(&binding.event, "exact-read"),
        evidence: Evidence::Membership {
            cut: Box::new(cut.clone()),
            investigations: vec![closed.investigation.clone()],
        },
    };
    for variant in 0..3 {
        let mut foreign = request.clone();
        let Evidence::Membership {
            cut,
            investigations,
        } = &mut foreign.evidence
        else {
            unreachable!()
        };
        match variant {
            0 => cut.revision += 1,
            1 => investigations[0].id.id.push_str("-foreign"),
            2 => cut.scopes.clear(),
            _ => unreachable!(),
        }
        let op = id("Board", &format!("foreign-{variant}"));
        authorize(&mut db, &p, &op, &foreign);
        ingress::witness(
            &mut db,
            p.name(),
            &["Runtime", "Declaration"],
            &(&op, &foreign),
        );
        let mut j = Journal::recover(&mut db, &p).unwrap();
        assert!(accept(&mut j, &op, foreign).is_err());
        assert_eq!(j.program.revision(), p.revision());
    }
    let op = id("Board", "exact-membership");
    authorize(&mut db, &p, &op, &request);
    ingress::witness(
        &mut db,
        p.name(),
        &["Runtime", "Declaration"],
        &(&op, &request),
    );
    let mut j = Journal::recover(&mut db, &p).unwrap();
    accept(&mut j, &op, request).unwrap();
    let (_, result) = originals(&j.rows).last().unwrap();
    assert_eq!(
        result.membership,
        Some(ProtectedMembership {
            cut,
            retained: vec![closed.investigation.clone()]
        })
    );
    assert!(result.effects.is_empty());
    assert!(result.events.is_empty());
    assert_eq!(result.state.investigation, closed.investigation);
}
