// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Pinned semantic-table oracle and synthetic complete writer routes.
use super::*;
use ix_factory_contracts::{
    codec,
    error::{ContractError, ErrorCode},
    identity::SubjectRevision,
    permission::*,
    scope::OriginalEvidence,
};
use ix_trace_rs::trace;
use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

fn id(name: &str) -> QualifiedRef {
    QualifiedRef {
        issuer: "fixture-owner".into(),
        kind: "fixture".into(),
        issued_id: name.into(),
    }
}
fn event_id(name: &str) -> QualifiedRef {
    QualifiedRef {
        issuer: "ix://agent-ix/ix-board".into(),
        kind: "event".into(),
        issued_id: uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, name.as_bytes()).to_string(),
    }
}
fn rev(name: &str) -> SubjectRevision {
    SubjectRevision {
        subject: id(name),
        revision: "1".into(),
    }
}
fn evidence(name: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: rev(name),
        bytes: name.as_bytes().to_vec(),
    }
}

#[trace("FR-1685-AC-5", "FR-1686-AC-4")]
#[test]
fn board_event_identity_is_canonical_and_stable_for_the_original_key() {
    let review = QualifiedRef {
        issuer: "Board".into(),
        kind: "review".into(),
        issued_id: "review-1".into(),
    };
    let first = super::transition::event_ref("E191", &review, 1);
    let retry = super::transition::event_ref("E191", &review, 1);
    let next_round = super::transition::event_ref("E191", &review, 2);
    assert_eq!(first, retry);
    assert_ne!(first, next_round);
    assert_eq!(first.kind, "event");
    assert_eq!(first.issuer, "ix://agent-ix/ix-board");
    let parsed = uuid::Uuid::parse_str(&first.issued_id).expect("UUID event ID");
    assert!(!parsed.is_nil());
    assert_eq!(parsed.hyphenated().to_string(), first.issued_id);
}

#[trace("FR-1686-AC-1")]
#[test]
fn e192_non_uuid_identity_is_refused_before_intake_mutation() {
    let (r, mut c, _) = fixture();
    let mut f = finding(&r.scope);
    c.id = id("legacy-event-id");
    c.action = Action::OpenFinding {
        assertion: f.clone(),
    };
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("review.sqlite3");
    let mut store = store::Store::open(&path).unwrap();
    let mut owners = Synthetic::new(Qualified {
        facts: Facts::default(),
        evidence: vec![],
        sources: vec![],
    });
    let error = store
        .stage_finding(&c, &f, &mut owners)
        .expect_err("non-UUID E192 identity is unqualified");
    assert_eq!(error.code, ErrorCode::InvalidInput);
    assert!(store.outbox().unwrap().is_empty());
}

#[trace("FR-1685-AC-5", "FR-1686-AC-4")]
#[test]
fn quoin_owner_event_requires_exact_event_program_and_subject_revision() {
    let (mut record, _, _) = fixture();
    record.scope.review.issued_id =
        uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, b"quoin-review-owner-test").to_string();
    record.recorded = true;
    record.recorded_event = Some(event_id("owner-e191"));
    record.posting = Some(Posting {
        scope: record.scope.clone(),
        generation: record.reviewer.as_ref().unwrap().generation.clone(),
        intent: rev("intent"),
        key: id("key"),
        attempt: id("attempt"),
        operation: id("operation"),
        disposition: PostingDisposition::RecordedCurrent,
        custody: Custody::Settled,
        reviewer: record.reviewer.as_ref().unwrap().principal.clone(),
        method: "rust-review".into(),
        record: Some(evidence("provider-record")),
        dispatch: Some(evidence("dispatch")),
        findings: vec![],
        complete: true,
    });
    let event = event_id("owner-e191");
    let receipt = record
        .posting
        .as_ref()
        .unwrap()
        .record
        .as_ref()
        .unwrap()
        .source
        .subject
        .clone();
    let envelope = serde_json::json!({
        "event_id":{"issuer":event.issuer,"event_id":event.issued_id},
        "event_kind":"E191",
        "subject_kind":"review",
        "producer_identity":{"issuer":"ix://agent-ix/ix-board","id":"reviewer"},
        "subject_id":{"id":record.scope.review.issued_id},
        "subject_revision":{"id":record.scope.review.issued_id,"head":record.scope.subject.anchor},
        "program_revision":record.scope.program_revision,
        "payload":{
            "occurred_at":"2027-01-01T00:00:00Z",
            "review":{"id":record.scope.review.issued_id},
            "exact_head":{"hash":record.scope.subject.anchor},
            "method":{"id":"rust-review"},
            "author":{"issuer":"ix://agent-ix/ix-board","id":"author"},
            "record_id":receipt
        }
    });
    let store =
        store::Store::from_connection(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    let key = serde_json::to_vec(&(&record.scope.review, record.scope.round)).unwrap();
    let payload = serde_json::to_vec(&record).unwrap();
    let event_key = serde_json::to_vec(&event).unwrap();
    store
        .connection
        .execute(
            "INSERT INTO review_current(id,revision,payload,live) VALUES (?1,?2,?3,NULL)",
            rusqlite::params![key, record.revision, payload],
        )
        .unwrap();
    store
        .connection
        .execute(
            "INSERT INTO review_original_events(event,envelope) VALUES (?1,?2)",
            rusqlite::params![event_key, serde_json::to_vec(&envelope).unwrap()],
        )
        .unwrap();
    let candidate = &record.scope.subject.members[0].candidate;
    let query = quoin_core::runtime::design_approval::owners::OwnerQuery {
        revision: quoin_core::runtime::design_approval::owners::Revision {
            specification: quoin_core::runtime::design_approval::owners::SpecRef {
                repository: candidate.subject.issuer.clone(),
                specification_id: candidate.subject.issued_id.clone(),
            },
            revision: candidate.revision.clone(),
        },
        original: quoin_core::runtime::design_approval::owners::EventId {
            issuer: event.issuer.clone(),
            event_id: event.issued_id.clone(),
        },
        program_revision: record.scope.program_revision.clone().unwrap(),
    };
    use quoin_core::runtime::design_approval::owners::OwnerSource;
    let found = store.event(&query).unwrap().expect("exact original");
    assert_eq!(found.original, envelope);
    assert!(
        store
            .event(&quoin_core::runtime::design_approval::owners::OwnerQuery {
                revision: quoin_core::runtime::design_approval::owners::Revision {
                    revision: "wrong".into(),
                    ..query.revision.clone()
                },
                ..query.clone()
            })
            .unwrap()
            .is_none()
    );
    let source_key = serde_json::to_vec(&record.source()).unwrap();
    store
        .connection
        .execute(
            "INSERT INTO review_source_fence(source,operation,request) VALUES (?1,?2,?3)",
            rusqlite::params![source_key, serde_json::to_vec(&event).unwrap(), b"pending"],
        )
        .unwrap();
    let mut visits = 0;
    let fenced = store.compare(&query, &mut |_| {
        visits += 1;
        Ok(())
    });
    assert!(
        fenced.is_err(),
        "unsettled native invalidation holds the cut"
    );
    assert_eq!(visits, 0);
    store
        .connection
        .execute("DELETE FROM review_source_fence", [])
        .unwrap();
    let unavailable = store.compare(&query, &mut |_| {
        visits += 1;
        Ok(())
    });
    assert!(
        unavailable.is_err(),
        "no original E016 lineage is an explicit owner gap"
    );
    assert_eq!(visits, 0);
    assert!(
        store
            .event(&quoin_core::runtime::design_approval::owners::OwnerQuery {
                original: quoin_core::runtime::design_approval::owners::EventId {
                    issuer: event.issuer,
                    event_id: uuid::Uuid::new_v4().to_string(),
                },
                ..query
            })
            .unwrap()
            .is_none()
    );
}

#[trace("FR-1685-AC-4", "FR-1685-AC-5")]
#[test]
fn legacy_actor_and_event_body_remain_unavailable_to_quoin() {
    let (record, _, qualified) = fixture();
    let event = event_id("legacy-e191");
    let store = store::Store::from_connection(rusqlite::Connection::open_in_memory().unwrap())
        .unwrap();
    let mut legacy_record = serde_json::to_value(&record).unwrap();
    legacy_record["reviewer"]
        .as_object_mut()
        .unwrap()
        .remove("program_revision");
    let key = serde_json::to_vec(&(&record.scope.review, record.scope.round)).unwrap();
    store
        .connection
        .execute(
            "INSERT INTO review_current(id,revision,payload,live) VALUES (?1,?2,?3,NULL)",
            rusqlite::params![
                key,
                record.revision,
                serde_json::to_vec(&legacy_record).unwrap(),
            ],
        )
        .unwrap();
    let raw_event = serde_json::json!({
        "event_id":{"issuer":event.issuer,"event_id":event.issued_id},
        "event_kind":"E191",
        "subject_kind":"review",
        "subject_id":{"id":record.scope.review.issued_id},
        "payload":{
            "review":record.scope.review,
            "record_id":evidence("legacy-provider-receipt")
        }
    });
    store
        .connection
        .execute(
            "INSERT INTO review_original_events(event,envelope) VALUES (?1,?2)",
            rusqlite::params![
                serde_json::to_vec(&event).unwrap(),
                serde_json::to_vec(&raw_event).unwrap(),
            ],
        )
        .unwrap();
    let candidate = &record.scope.subject.members[0].candidate;
    let query = quoin_core::runtime::design_approval::owners::OwnerQuery {
        revision: quoin_core::runtime::design_approval::owners::Revision {
            specification: quoin_core::runtime::design_approval::owners::SpecRef {
                repository: candidate.subject.issuer.clone(),
                specification_id: candidate.subject.issued_id.clone(),
            },
            revision: candidate.revision.clone(),
        },
        original: quoin_core::runtime::design_approval::owners::EventId {
            issuer: event.issuer,
            event_id: event.issued_id,
        },
        program_revision: record.scope.program_revision.clone().unwrap(),
    };
    use quoin_core::runtime::design_approval::owners::OwnerSource;
    assert!(store.event(&query).is_err());

    // A legacy E191 body used the older flat QualifiedRef / OriginalEvidence
    // members. It remains an explicit unavailable original until a preserving
    // owner codec is added; it is never coerced into the v1 Quoin binding.
    let mut legacy_body_record = record.clone();
    legacy_body_record.scope.review.issued_id =
        uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, b"legacy-body-review").to_string();
    legacy_body_record.recorded = true;
    legacy_body_record.recorded_event = Some(event_id("legacy-e191-body"));
    legacy_body_record.posting = qualified.facts.posting.clone();
    let legacy_event = legacy_body_record.recorded_event.clone().unwrap();
    let legacy_store = store::Store::from_connection(
        rusqlite::Connection::open_in_memory().unwrap(),
    )
    .unwrap();
    legacy_store
        .connection
        .execute(
            "INSERT INTO review_current(id,revision,payload,live) VALUES (?1,?2,?3,NULL)",
            rusqlite::params![
                serde_json::to_vec(&(
                    &legacy_body_record.scope.review,
                    legacy_body_record.scope.round
                ))
                .unwrap(),
                legacy_body_record.revision,
                serde_json::to_vec(&legacy_body_record).unwrap(),
            ],
        )
        .unwrap();
    let old_body = serde_json::json!({
        "occurred_at":"2027-01-01T00:00:00Z",
        "review":legacy_body_record.scope.review,
        "exact_head":{"hash":legacy_body_record.scope.subject.anchor},
        "method":{"id":"rust-review"},
        "author":{"issuer":"ix://test/principals","kind":"principal","issued_id":"reviewer"},
        "record_id":evidence("legacy-provider-receipt")
    });
    let old_envelope = serde_json::json!({
        "event_id":{"issuer":legacy_event.issuer,"event_id":legacy_event.issued_id},
        "event_kind":"E191",
        "producer_identity":{"issuer":"ix://test/principals","id":"reviewer"},
        "subject_id":{"id":legacy_body_record.scope.review.issued_id},
        "subject_revision":{"id":legacy_body_record.scope.review.issued_id,"head":legacy_body_record.scope.subject.anchor},
        "payload":old_body
    });
    legacy_store
        .connection
        .execute(
            "INSERT INTO review_original_events(event,envelope) VALUES (?1,?2)",
            rusqlite::params![
                serde_json::to_vec(&legacy_event).unwrap(),
                serde_json::to_vec(&old_envelope).unwrap(),
            ],
        )
        .unwrap();
    let legacy_query = quoin_core::runtime::design_approval::owners::OwnerQuery {
        original: quoin_core::runtime::design_approval::owners::EventId {
            issuer: legacy_event.issuer,
            event_id: legacy_event.issued_id,
        },
        ..query
    };
    assert!(legacy_store.event(&legacy_query).is_err());
}

#[trace("FR-1686-AC-2")]
#[test]
fn e194_non_uuid_command_identity_is_refused_before_owner_read() {
    let (r, mut c, q) = fixture();
    c.id = id("legacy-operation-id");
    c.finding = Some(finding(&r.scope).id);
    c.action = Action::RequestVerification {};
    let directory = tempfile::tempdir().unwrap();
    let mut store = store::Store::open(&directory.path().join("review.sqlite3")).unwrap();
    let mut owners = Synthetic::new(q);
    let error = store
        .execute(&c, &mut owners)
        .expect_err("non-UUID E194 source must be refused");
    assert_eq!(error.code, ErrorCode::InvalidInput);
    assert!(owners.calls.is_empty());
}

#[trace("FR-1686-AC-2")]
#[test]
fn new_proposal_keeps_unknown_legacy_history_slots_aligned() {
    let (mut record, mut command, mut qualified) = fixture();
    record.recorded = true;
    record.applicable = true;
    record.review_state = ReviewState::FindingsOpen;
    let mut finding_record = f_record(&record.scope);
    finding_record.state = FindingState::FixProposed;
    finding_record.history = vec![proposal(ProposalKind::Fix, 1)];
    finding_record.proposal = Some(proposal(ProposalKind::Reject, 2));
    finding_record.proposal_events = vec![]; // Older owner data did not retain E193 IDs.
    record.findings = vec![finding_record];
    command.finding = Some(record.findings[0].original.id.clone());
    let mut next_proposal = proposal(ProposalKind::NoChange, 3);
    next_proposal.proposer = qualified.facts.actor.as_ref().unwrap().principal.clone();
    command.action = Action::Propose {
        proposal: next_proposal.clone(),
    };
    qualified.facts.proposal = Some(next_proposal);
    let decision = transition::transition(&record, &command, &qualified).unwrap();
    let updated = &decision.next.findings[0];
    assert_eq!(updated.history.len(), 3);
    assert_eq!(updated.proposal_events.len(), 4);
    assert_eq!(updated.proposal_events[..3], [None, None, None]);
    assert_eq!(updated.proposal_events[3], Some(command.id));
}

#[trace("FR-1685-AC-4", "FR-1686-AC-4")]
#[test]
fn legacy_command_replay_accepts_omitted_optional_program_revision() {
    let (record, mut command, qualified) = fixture();
    command.scope.program_revision = None;
    let mut legacy_request = serde_json::to_value(&command).unwrap();
    legacy_request["scope"]
        .as_object_mut()
        .unwrap()
        .remove("program_revision");
    let decision = Decision {
        row: "M45-T004".into(),
        next: record,
        refusal: None,
        events: vec![],
        effects: vec![],
        evidence: vec![],
    };
    let mut store =
        store::Store::from_connection(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    store
        .connection
        .execute(
            "INSERT INTO review_commands(id,request,result) VALUES (?1,?2,?3)",
            rusqlite::params![
                serde_json::to_vec(&command.id).unwrap(),
                serde_json::to_vec(&legacy_request).unwrap(),
                serde_json::to_vec(&decision).unwrap(),
            ],
        )
        .unwrap();
    let mut owners = Synthetic::new(qualified);
    assert_eq!(store.execute(&command, &mut owners).unwrap(), decision);
    assert!(
        owners.calls.is_empty(),
        "legacy replay must not reread owners"
    );
}
fn scope() -> ReviewScope {
    let member = Member {
        candidate: rev("candidate"),
        head: "a".repeat(40),
        freeze: evidence("freeze"),
        tests: vec![evidence("tests")],
    };
    ReviewScope {
        review: id("review"),
        program_revision: Some(rev("program")),
        round: 1,
        case: rev("case"),
        assignment: rev("assignment"),
        epoch: "epoch-1".into(),
        subject: Subject {
            revision: rev("subject"),
            anchor: member.head.clone(),
            members: vec![member],
        },
        design: rev("design"),
        author: id("author"),
        lead: id("lead"),
        methods: BTreeSet::from(["rust-review".into()]),
        prior: Some(rev("prior-review")),
    }
}
fn actor(s: &ReviewScope) -> Actor {
    Actor {
        principal: id("reviewer"),
        assignment: s.assignment.clone(),
        program_revision: s.program_revision.clone().unwrap(),
        epoch: s.epoch.clone(),
        generation: id("generation"),
        capabilities: [
            "request_review",
            "review",
            "propose_fix",
            "propose_nonfix",
            "request_verification",
            "verify_finding",
            "read_finding",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    }
}
fn finding(s: &ReviewScope) -> Finding {
    Finding {
        id: event_id("finding"),
        member: s.subject.members[0].clone(),
        author: id("reviewer"),
        severity: "low".into(),
        evidence: vec![evidence("problem")],
    }
}
fn proposal(k: ProposalKind, n: u64) -> Proposal {
    Proposal {
        revision: n,
        kind: k,
        proposer: id("proposer"),
        reason: "read exact evidence".into(),
        evidence: vec![evidence("support")],
        linked_work: Some(evidence("M01-Linear")),
    }
}
fn fixture() -> (Record, Command, Qualified) {
    let s = scope();
    let a = actor(&s);
    let f = finding(&s);
    let posting = Posting {
        scope: s.clone(),
        generation: a.generation.clone(),
        intent: rev("intent"),
        key: id("key"),
        attempt: id("attempt"),
        operation: id("operation"),
        disposition: PostingDisposition::RecordedCurrent,
        custody: Custody::Settled,
        reviewer: a.principal.clone(),
        method: "rust-review".into(),
        record: Some(evidence("linear-comment")),
        dispatch: Some(evidence("original-E005")),
        findings: vec![],
        complete: true,
    };
    let r = Record {
        scope: s.clone(),
        submission: Some(event_id("submission")),
        revision: 1,
        review_state: ReviewState::Requested,
        reviewer: Some(a.clone()),
        posting: None,
        verification_subject: None,
        findings: vec![],
        recorded: false,
        recorded_event: None,
        recording_cause: None,
        recording_authority: None,
        supersession: None,
        applicable: false,
    };
    let c = Command {
        id: event_id("command"),
        scope: s.clone(),
        revision: 1,
        finding: None,
        action: Action::Assign {},
        original: OriginalEvidence {
            source: SubjectRevision {
                subject: event_id("submission"),
                revision: "1".into(),
            },
            bytes: b"canonical-input".to_vec(),
        },
        occurred_at: "2027-01-01T00:00:00Z".into(),
    };
    let q = Qualified {
        facts: Facts {
            methods: Some(s.methods.clone()),
            actor: Some(a),
            subject: Some(s.subject.clone()),
            design: Some(s.design.clone()),
            native: Some(NativePhase::Reserved),
            posting: Some(posting),
            inventory: Some(Inventory {
                complete: true,
                findings: vec![],
                carried: vec![],
            }),
            retirement: Some(evidence("retirement")),
            retirement_kind: Some(RetirementKind::Supersession),
            supersession_disposition: Some(Supersession::Replaced {
                head: GitCommit {
                    hash: s.subject.anchor.clone(),
                },
            }),
            proposal: Some(proposal(ProposalKind::Fix, 1)),
            head: Some(f.member.head.clone()),
            tests: Some(vec![evidence("M36")]),
            test_head: Some(f.member.head.clone()),
            rule_unchanged: Some(true),
            rule_reviewer: Some(id("reviewer")),
            prior: Some(PriorReview {
                review: rev("prior-review"),
                state: ReviewState::Resolved,
                design: s.design.clone(),
            }),
            correction: Some(evidence("E194")),
            custody: Some(Custody::Settled),
            linked_work: Some(Some(evidence("M01-Linear"))),
        },
        evidence: vec![evidence("cut")],
        sources: vec![],
    };
    (r, c, q)
}
fn f_record(s: &ReviewScope) -> FindingRecord {
    FindingRecord {
        original: finding(s),
        original_event: Some(event_id("original-E192")),
        exposed: true,
        state: FindingState::Open,
        proposal: None,
        history: vec![],
        proposal_events: vec![],
        verification: None,
        verification_event: None,
        disposition: None,
        disposition_event: None,
        receipts: vec![],
    }
}
fn moved(s: &Subject) -> Subject {
    let mut n = s.clone();
    n.members[0].head = "b".repeat(40);
    n.anchor = n.members[0].head.clone();
    n.revision.revision = "2".into();
    n
}
fn review_case(n: u16, from: &str) -> (Record, Command, Qualified) {
    let (mut r, mut c, mut q) = fixture();
    r.review_state = serde_json::from_value(serde_json::Value::String(from.into())).unwrap();
    if r.review_state == ReviewState::Recording {
        r.posting = q.facts.posting.clone();
        let original = r.posting.as_mut().unwrap();
        original.disposition = PostingDisposition::DispatchObserved;
        original.custody = Custody::Unresolved;
        original.record = None;
    }
    c.action = match n {
        1 | 2 | 11 | 73 => Action::Assign {},
        3 => {
            q.facts.native = Some(NativePhase::Started);
            Action::Start {}
        }
        4 | 5 | 8 | 9 | 10 | 37 | 39 | 90 | 75 | 76 => Action::ObservePosting {},
        6 | 7 => Action::AcceptReview {},
        12 | 40 => Action::MoveHead {},
        13 | 14 => Action::Findings {},
        41..=64 => match (n - 41) % 4 {
            0 => Action::Retire { design: false },
            1 => Action::Retire { design: true },
            2 => Action::ApplySupersession {},
            _ => Action::Withdraw {},
        },
        65..=72 => Action::NativeEnded {
            interrupted: n % 2 == 0,
        },
        74 => Action::Withdraw {},
        _ => panic!("unhandled oracle row {n}"),
    };
    if n == 2 {
        q.facts.actor.as_mut().unwrap().principal = r.scope.author.clone();
    }
    if matches!(n, 5 | 76 | 90 | 12 | 40) {
        q.facts.subject = Some(moved(&r.scope.subject));
    }
    if let Action::Retire { design } = c.action {
        q.facts.retirement_kind = Some(if design {
            RetirementKind::DesignInvalidation
        } else {
            RetirementKind::SubjectInvalidation
        });
        if design {
            q.facts.design.as_mut().unwrap().revision = "2".into();
        } else {
            q.facts.subject = Some(moved(&r.scope.subject));
        }
        q.facts.supersession_disposition = Some(Supersession::Replaced {
            head: GitCommit {
                hash: q.facts.subject.as_ref().unwrap().anchor.clone(),
            },
        });
    }
    if matches!(c.action, Action::ApplySupersession {}) {
        r.supersession = q.facts.retirement.clone();
    }
    if matches!(c.action, Action::Withdraw {}) {
        q.facts.retirement_kind = Some(RetirementKind::Withdrawal);
    }
    if n >= 65 && n <= 72 {
        q.facts.native = Some(if n % 2 == 0 {
            NativePhase::Interrupted
        } else {
            NativePhase::Lost
        });
    }
    if matches!(n, 71 | 72 | 74) {
        q.facts.custody = Some(Custody::Unresolved);
    }
    if let Some(p) = &mut q.facts.posting {
        p.disposition = match n {
            4 | 5 => PostingDisposition::DispatchObserved,
            75 | 76 => PostingDisposition::AttemptRecovered,
            8 => PostingDisposition::FinalRefused,
            9 => PostingDisposition::Uncertain,
            10 => PostingDisposition::ReconciledAbsent,
            39 => PostingDisposition::ReconciliationPending,
            90 => PostingDisposition::RecordedStale,
            _ => PostingDisposition::RecordedCurrent,
        };
        if matches!(n, 8 | 10) {
            p.record = None;
        }
        if matches!(n, 9 | 39) {
            p.custody = Custody::Unresolved;
        }
        if matches!(n, 75 | 76) {
            p.dispatch = None;
        }
    }
    if matches!(n, 6 | 7) {
        r.recorded = true;
        r.applicable = true;
        r.posting = q.facts.posting.clone();
    }
    if matches!(n, 7 | 13 | 14) {
        r.findings = vec![f_record(&r.scope)];
        q.facts.posting.as_mut().unwrap().findings = vec![finding(&r.scope)];
        q.facts.inventory.as_mut().unwrap().findings = vec![(
            id("finding"),
            if n == 14 {
                Some(Disposition::Fixed)
            } else {
                None
            },
        )];
        if n == 14 {
            r.findings[0].state = FindingState::Fixed;
            r.findings[0].disposition = Some(Disposition::Fixed);
        }
    }
    (r, c, q)
}
fn finding_case(n: u16, from: &str) -> (Record, Command, Qualified) {
    let (mut r, mut c, mut q) = fixture();
    r.review_state = ReviewState::FindingsOpen;
    let mut f = f_record(&r.scope);
    f.state = serde_json::from_value(serde_json::Value::String(from.into())).unwrap();
    let old_kind = match f.state {
        FindingState::RejectionProposed => ProposalKind::Reject,
        FindingState::DeferralProposed => ProposalKind::Defer,
        FindingState::NoChangeProposed => ProposalKind::NoChange,
        _ => ProposalKind::Fix,
    };
    f.proposal = Some(proposal(old_kind, 1));
    f.proposal_events = vec![Some(event_id("original-E193"))];
    f.verification = Some((1, f.original.member.head.clone()));
    f.verification_event = Some(event_id("original-E194"));
    c.finding = Some(f.original.id.clone());
    q.facts.inventory = Some(Inventory {
        complete: true,
        findings: vec![(f.original.id.clone(), None)],
        carried: vec![FindingCarry {
            finding: f.original.id.clone(),
            original: evidence("successor-backlink"),
        }],
    });
    c.action = if n <= 26 {
        let k = match n {
            1 | 6 | 15 | 19 | 23 => ProposalKind::Fix,
            2 | 7 | 11 | 20 | 24 => ProposalKind::Reject,
            4 | 9 | 13 | 17 | 21 => ProposalKind::NoChange,
            _ => ProposalKind::Defer,
        };
        let mut p = proposal(k, 2);
        if matches!(n, 5 | 10 | 14 | 18 | 22 | 26) {
            p.linked_work = None;
        }
        q.facts.actor.as_mut().unwrap().principal = p.proposer.clone();
        q.facts.linked_work = Some(p.linked_work.clone());
        q.facts.proposal = Some(p.clone());
        Action::Propose { proposal: p }
    } else if n <= 31 {
        let k = match n {
            28 => ProposalKind::Reject,
            29 => ProposalKind::Defer,
            30 => ProposalKind::NoChange,
            _ => ProposalKind::Fix,
        };
        f.proposal = Some(proposal(k, 1));
        q.facts.proposal = f.proposal.clone();
        if n == 31 {
            q.facts.head = Some("c".repeat(40));
        }
        Action::RequestVerification {}
    } else if n <= 37 {
        let (k, d) = match n {
            32 => (ProposalKind::Fix, Disposition::Fixed),
            33 => (ProposalKind::Reject, Disposition::Rejected),
            34 => (ProposalKind::Defer, Disposition::Deferred),
            35 => (ProposalKind::NoChange, Disposition::AcceptedNoChange),
            36 => (ProposalKind::Fix, Disposition::StillOpen),
            _ => (ProposalKind::Fix, Disposition::Rejected),
        };
        f.proposal = Some(proposal(k, 1));
        q.facts.proposal = f.proposal.clone();
        Action::Dispose { outcome: d }
    } else if n == 38 {
        q.facts.head = Some("b".repeat(40));
        q.facts.subject = Some(moved(&r.scope.subject));
        Action::MoveHead {}
    } else {
        if n % 2 == 0 {
            q.facts.inventory.as_mut().unwrap().carried.clear();
        }
        Action::Carry {
            withdrawal: (n - 39) % 4 >= 2,
        }
    };
    r.findings = vec![f];
    if let Action::Carry { withdrawal } = c.action {
        q.facts.retirement_kind = Some(if withdrawal {
            RetirementKind::Withdrawal
        } else {
            RetirementKind::Supersession
        });
    }
    (r, c, q)
}
fn oracle(
    machine: &str,
    path: &str,
    raw: &[u8],
) -> crate::lead::declared_policy::operating_source::OperatingSource {
    use crate::lead::declared_policy::operating_source::{OperatingSource, test_machine_context};
    use quire_rs::semantic::RequiredSections;
    use sha2::{Digest, Sha256};
    let expected = match machine {
        "M45" => "9e9f89137f93c4a0a42125eba7c250ea259e67c5a40ac6172ad7f39796f1bbd0",
        "M46" => "b6d345e3858a5fe44116fb717eb5cb0bdd09f0141ca36f6cf29d9574cb3c74fa",
        _ => panic!("unapproved machine"),
    };
    assert_eq!(
        format!("{:x}", Sha256::digest(raw)),
        expected,
        "accepted #447 source content pin"
    );
    let source = SubjectRevision {
        subject: QualifiedRef {
            issuer: "agent-ix/ix-board".into(),
            kind: "state_machine".into(),
            issued_id: machine.into(),
        },
        revision: format!("{:x}", Sha256::digest(raw)),
    };
    OperatingSource::parse(
        &source,
        raw,
        &test_machine_context(path),
        &RequiredSections::default(),
    )
    .unwrap()
}
#[test]
#[trace("FR-1685-AC-2", "FR-1686-AC-2")]
fn every_pinned_semantic_row_has_an_independent_exact_state_event_and_refusal_oracle() {
    let sources = [
        (
            "M45",
            "spec/machines/review/machine.md",
            include_bytes!("../../../spec/machines/review/machine.md").as_slice(),
            54,
        ),
        (
            "M46",
            "spec/machines/finding/machine.md",
            include_bytes!("../../../spec/machines/finding/machine.md").as_slice(),
            66,
        ),
    ];
    for (machine, path, raw, count) in sources {
        let oracle = oracle(machine, path, raw);
        let mut visited = BTreeSet::new();
        for (binding, row) in oracle.test_rows() {
            let n = binding.id.rsplit('T').next().unwrap().parse().unwrap();
            let (r, c, q) = if machine == "M45" {
                review_case(n, &row.from)
            } else {
                finding_case(n, &row.from)
            };
            let d = transition::transition(&r, &c, &q)
                .unwrap_or_else(|e| panic!("{}: {e:?}", binding.id));
            assert_eq!(d.row, binding.id);
            if machine == "M45" {
                assert_eq!(
                    format!("{:?}", d.next.review_state),
                    row.to,
                    "{}",
                    binding.id
                );
            } else {
                assert_eq!(
                    format!("{:?}", d.next.findings[0].state),
                    row.to,
                    "{}",
                    binding.id
                );
            }
            let events: Vec<_> = d
                .events
                .iter()
                .map(|e| match e {
                    Publication::E191 { .. } => "ix://agent-ix/ix-board/E191",
                    Publication::E196 { .. } => "ix://agent-ix/ix-board/E196",
                    _ => panic!("core reducer reissued a canonical intake event"),
                })
                .collect();
            assert_eq!(events, binding.emitted_events, "{} events", binding.id);
            assert!(d.effects.is_empty());
            assert!(binding.permitted_effects.is_empty());
            assert_eq!(d.evidence, q.evidence);
            assert_eq!(d.next.revision, r.revision + u64::from(d.refusal.is_none()));
            let expected_refusal = if machine == "M45" {
                match n {
                    2 => Some(Refusal::ReviewerNotIndependent),
                    74 => Some(Refusal::UnsettledCustody),
                    _ => None,
                }
            } else {
                match n {
                    5 | 10 | 14 | 18 | 22 | 26 => Some(Refusal::NoLinkedTicket),
                    31 => Some(Refusal::NoCorrectionHead),
                    37 => Some(Refusal::OutcomeMismatch),
                    n if n >= 39 && n % 2 == 0 => Some(Refusal::MissingCarry),
                    _ => None,
                }
            };
            assert_eq!(d.refusal, expected_refusal, "{} refusal", binding.id);
            let mut stale = c.clone();
            stale.revision = 0;
            assert_eq!(
                transition::transition(&r, &stale, &q),
                Err(Refusal::StaleRevision)
            );
            let missing = Qualified {
                facts: Facts::default(),
                evidence: vec![],
                sources: vec![],
            };
            assert_eq!(
                transition::transition(&r, &c, &missing),
                Err(Refusal::UnknownEvidence),
                "{} missing owner",
                binding.id
            );
            assert!(visited.insert(binding.id.clone()));
        }
        assert_eq!(visited.len(), count);
    }
}

struct Synthetic {
    facts: Facts,
    domain: Option<SourcePermissionDomain>,
    pending: Option<OriginalGroupPermissionDisposition>,
    lose_reply: bool,
    calls: Vec<&'static str>,
    registered: Option<OriginalPermissionDisposition>,
    native_status: Option<PermissionStatus>,
    registrations: usize,
    lose_registration_reply: bool,
    lose_domain_reply: bool,
    on_domain: Option<Box<dyn FnOnce()>>,
    on_register: Option<Box<dyn FnOnce()>>,
}
impl Synthetic {
    fn new(q: Qualified) -> Self {
        Self {
            facts: q.facts,
            domain: None,
            pending: None,
            lose_reply: false,
            calls: vec![],
            registered: None,
            native_status: None,
            registrations: 0,
            lose_registration_reply: false,
            lose_domain_reply: false,
            on_domain: None,
            on_register: None,
        }
    }
}
impl ports::Owners for Synthetic {
    fn read(&mut self, c: &Command) -> Result<Readback, ContractError> {
        let mut r = Readback {
            scope: c.scope.clone(),
            revision: c.revision,
            facts: self.facts.clone(),
            sources: vec![],
        };
        for owner in [
            Source::Assignment,
            Source::Native,
            Source::Subject,
            Source::Design,
            Source::Posting,
            Source::Inventory,
            Source::Retirement,
            Source::Proposal,
            Source::Candidate,
            Source::Tests,
            Source::LinkedWork,
            Source::PriorReview,
            Source::Methods,
            Source::RuleAttestation,
        ] {
            r.sources.push(SourceFact {
                owner,
                original: OriginalEvidence {
                    source: rev(&format!("{owner:?}")),
                    bytes: serde_json::to_vec(&(&r.scope, r.revision, owner, &r.facts)).unwrap(),
                },
            });
        }
        Ok(r)
    }
    fn authenticate(&mut self, s: &SourceFact, r: &Readback) -> Result<(), ContractError> {
        if s.original.bytes
            != serde_json::to_vec(&(&r.scope, r.revision, s.owner, &r.facts)).unwrap()
        {
            return Err(ContractError::new(
                ErrorCode::Unauthorized,
                "synthetic source mismatch",
            ));
        }
        Ok(())
    }
    fn domain(&mut self, _: &Record) -> Result<Option<SourcePermissionDomain>, ContractError> {
        let domain = self.domain.clone();
        if let Some(interleave) = self.on_domain.take() {
            interleave();
        }
        if self.lose_domain_reply {
            self.lose_domain_reply = false;
            return Err(ContractError::new(
                ErrorCode::Unavailable,
                "synthetic lost domain reply",
            ));
        }
        Ok(domain)
    }
    fn register(&mut self, r: &SourcePermissionRegistration) -> Result<(), ContractError> {
        if let Some(interleave) = self.on_register.take() {
            interleave();
        }
        self.registrations += 1;
        self.native_status = Some(PermissionStatus::Valid);
        self.registered = Some(OriginalPermissionDisposition {
            operation: r.operation.clone(),
            request_bytes: codec::encode(r)?,
            native_commit: rev("native-registration-cas"),
            audit: evidence("native-registration-audit"),
            status: PermissionStatus::Valid,
            key: r.key.clone(),
        });
        Ok(())
    }
    fn registration(
        &mut self,
        q: &ReadOriginalPermissionDisposition,
    ) -> Result<OriginalPermissionDisposition, ContractError> {
        if self.registered.is_some() && self.lose_registration_reply {
            self.lose_registration_reply = false;
            return Err(ContractError::new(
                ErrorCode::Unavailable,
                "synthetic lost registration reply",
            ));
        }
        self.registered
            .clone()
            .filter(|r| r.operation == q.operation && r.key == q.key)
            .ok_or_else(|| ContractError::new(ErrorCode::NoRecord, "absent"))
    }
    fn pend(&mut self, r: &PendSourcePermissionDomain) -> Result<(), ContractError> {
        self.calls.push("pend");
        self.native_status = Some(PermissionStatus::PendingInvalidation);
        self.pending = Some(OriginalGroupPermissionDisposition {
            operation: r.operation.clone(),
            request_bytes: codec::encode(r)?,
            domain: r.domain.clone(),
            members: self
                .registered
                .as_ref()
                .map(|r| vec![r.key.clone()])
                .unwrap_or_default(),
            fence: evidence("native-fence"),
            native_commit: rev("native-cas"),
            audit: evidence("native-audit"),
        });
        if self.lose_reply {
            self.lose_reply = false;
            return Err(ContractError::new(
                ErrorCode::Unavailable,
                "synthetic lost reply",
            ));
        }
        Ok(())
    }
    fn original_pend(
        &mut self,
        q: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError> {
        self.calls.push("read");
        self.pending
            .clone()
            .filter(|r| r.operation == q.operation && r.domain == q.domain)
            .ok_or_else(|| ContractError::new(ErrorCode::NoRecord, "not pended"))
    }
}
fn command(r: &Record, n: &str, action: Action) -> Command {
    Command {
        id: event_id(n),
        scope: r.scope.clone(),
        revision: r.revision,
        finding: None,
        action,
        original: OriginalEvidence {
            source: SubjectRevision {
                subject: event_id(n),
                revision: "1".into(),
            },
            bytes: n.as_bytes().to_vec(),
        },
        occurred_at: "2027-01-01T00:00:00Z".into(),
    }
}
#[test]
#[trace("FR-1685-AC-1", "FR-1685-AC-3", "FR-1685-AC-4", "FR-1686-AC-1")]
fn durable_route_recovers_original_receipt_without_dispatch_notification_and_projects_both_intake_orders()
 {
    for early in [false, true] {
        let (_, mut admission, q) = fixture();
        admission.revision = 0;
        admission.action = Action::Admit { delta: false };
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("review.sqlite3");
        let mut s = store::Store::open(&path).unwrap();
        let mut p = Synthetic::new(q);
        let a = s.execute(&admission, &mut p).unwrap();
        let c = command(&a.next, "assign", Action::Assign {});
        let a = s.execute(&c, &mut p).unwrap();
        p.facts.native = Some(NativePhase::Started);
        let c = command(&a.next, "start", Action::Start {});
        let a = s.execute(&c, &mut p).unwrap();
        let f = finding(&a.next.scope);
        if early {
            s.stage_finding(
                &command(
                    &a.next,
                    "E192",
                    Action::OpenFinding {
                        assertion: f.clone(),
                    },
                ),
                &f,
                &mut p,
            )
            .unwrap();
        }
        p.facts.posting.as_mut().unwrap().disposition = PostingDisposition::AttemptRecovered;
        let c = command(&a.next, "recover", Action::ObservePosting {});
        let a = s.execute(&c, &mut p).unwrap();
        assert_eq!(a.row, "M45-T075");
        p.facts.posting.as_mut().unwrap().disposition = PostingDisposition::RecordedCurrent;
        p.facts.posting.as_mut().unwrap().findings = vec![f.clone()];
        let c = command(&a.next, "record", Action::ObservePosting {});
        let a = s.execute(&c, &mut p).unwrap();
        assert_eq!(a.events.len(), 1);
        assert_eq!(a.next.findings[0].exposed, early);
        if !early {
            s.stage_finding(
                &command(
                    &a.next,
                    "E192",
                    Action::OpenFinding {
                        assertion: f.clone(),
                    },
                ),
                &f,
                &mut p,
            )
            .unwrap();
        }
        drop(s);
        let mut s = store::Store::open(&path).unwrap();
        assert_eq!(s.execute(&c, &mut ports::Closed).unwrap(), a);
        assert_eq!(s.outbox().unwrap().len(), 2);
        let mut conflict = c.clone();
        conflict.action = Action::Withdraw {};
        assert_eq!(
            s.execute(&conflict, &mut p).unwrap_err().code,
            ErrorCode::ConflictingOriginals
        );
        p.facts.inventory.as_mut().unwrap().findings = vec![(f.id.clone(), None)];
        let current = s.read(&c).unwrap().unwrap();
        let accept = command(&current, "accept", Action::AcceptReview {});
        let accepted = s.execute(&accept, &mut p).unwrap();
        assert_eq!(accepted.next.review_state, ReviewState::FindingsOpen);
        assert!(accepted.next.findings[0].exposed);
    }
}
fn source_registration(r: &Record) -> (SourcePermissionDomain, SourcePermissionRegistration) {
    let domain = SourcePermissionDomain {
        native_authority: id("native"),
        tenant: id("tenant"),
        source_authority: rev("M45"),
        participant: id("board-writer"),
        participant_epoch: "1".into(),
        domain: rev("review-domain"),
        membership_rule: rev("native-membership"),
        source: r.source(),
        scope: evidence("scope"),
    };
    let registration = SourcePermissionRegistration {
        operation: id("register-original"),
        key: SourcePermissionKey {
            participant: domain.participant.clone(),
            participant_epoch: domain.participant_epoch.clone(),
            source: domain.source.clone(),
            guard: rev("review-source-guard"),
            scope: PermissionScope {
                native_authority: domain.native_authority.clone(),
                tenant: domain.tenant.clone(),
                case: r.scope.case.clone(),
                assignment: r.scope.assignment.clone(),
                assignment_epoch: r.scope.epoch.clone(),
                native_generation: id("generation"),
                first_e160: id("first-E160"),
                intent: id("M31-intent"),
                admission: id("M31-admission"),
                transition: rev("M31-transition"),
            },
        },
        authority: domain.source_authority.clone(),
        adapter: rev("M45-writer"),
        endpoint: rev("synthetic-protected-endpoint"),
        decoder: rev("shared-codec"),
        adoption: evidence("ordering-contract"),
    };
    (domain, registration)
}
#[test]
#[trace("FR-1685-AC-5", "FR-1686-AC-4")]
fn actual_writer_pends_before_effective_change_and_recovers_lost_native_ack_under_the_same_key() {
    let (_, mut c, q) = fixture();
    c.revision = 0;
    c.action = Action::Admit { delta: false };
    let mut p = Synthetic::new(q);
    let mut s =
        store::Store::from_connection(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    let admitted = s.execute(&c, &mut p).unwrap();
    let (domain, registration) = source_registration(&admitted.next);
    p.domain = Some(domain);
    s.enroll(&registration, &mut p).unwrap();
    s.enroll(&registration, &mut ports::Closed).unwrap();
    p.lose_reply = true;
    let assign = command(&admitted.next, "assign", Action::Assign {});
    assert_eq!(
        s.execute(&assign, &mut p).unwrap_err().code,
        ErrorCode::Unavailable
    );
    assert_eq!(s.read(&assign).unwrap().unwrap(), admitted.next);
    let result = s.execute(&assign, &mut p).unwrap();
    assert_eq!(result.next.review_state, ReviewState::Assigned);
    assert_eq!(p.calls, vec!["read", "pend", "read"]);
    assert_eq!(p.pending.as_ref().unwrap().members, vec![registration.key]);
    assert_eq!(s.execute(&assign, &mut ports::Closed).unwrap(), result);
}
#[test]
#[trace("FR-1685-AC-1", "FR-1685-AC-2", "FR-1686-AC-2", "FR-1686-AC-3")]
fn batch_anchor_independence_proposal_and_closed_state_adversaries_cannot_authorize() {
    let (r, c, mut q) = fixture();
    let mut batch = r.scope.subject.clone();
    let mut other = batch.members[0].clone();
    other.candidate = rev("other");
    batch.members.push(other);
    q.facts.subject = Some(batch);
    assert_eq!(transition::transition(&r, &c, &q), Err(Refusal::WrongScope));
    q.facts.subject = None;
    assert_eq!(
        transition::transition(&r, &c, &q),
        Err(Refusal::UnknownEvidence)
    );
    for severity in ["low", "medium", "high"] {
        let (mut r, c, mut q) = finding_case(33, "AwaitingVerification");
        r.findings[0].original.severity = severity.into();
        q.facts.actor.as_mut().unwrap().principal = id("proposer");
        assert_eq!(
            transition::transition(&r, &c, &q),
            Err(Refusal::ReviewerNotIndependent)
        );
        q.facts.actor = r.reviewer.clone();
        let d = transition::transition(&r, &c, &q).unwrap();
        assert_eq!(d.next.findings[0].state, FindingState::Rejected);
        let mut fresh = c.clone();
        fresh.revision = d.next.revision;
        assert_eq!(
            transition::transition(&d.next, &fresh, &q),
            Err(Refusal::Closed)
        );
    }
}

fn seed(s: &store::Store, r: &Record) {
    s.connection
        .execute(
            "INSERT INTO review_current VALUES (?1,?2,?3,?4)",
            rusqlite::params![
                serde_json::to_vec(&(&r.scope.review, r.scope.round)).unwrap(),
                r.revision,
                serde_json::to_vec(r).unwrap(),
                serde_json::to_vec(&r.scope.subject).unwrap()
            ],
        )
        .unwrap();
}
fn seeded(r: &Record) -> store::Store {
    let s = store::Store::from_connection(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    seed(&s, r);
    s
}
#[test]
#[trace("FR-1685-AC-5", "FR-1686-AC-4")]
fn invalidation_fence_excludes_late_enrollment_across_connections_and_reopen() {
    let (r, c, q) = fixture();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("owner.sqlite3");
    let mut writer = store::Store::open(&path).unwrap();
    seed(&writer, &r);
    let (_, registration) = source_registration(&r);
    let mut enroller = store::Store::open(&path).unwrap();
    let native = Rc::new(RefCell::new(Synthetic::new(fixture().2)));
    let attempted = Rc::new(RefCell::new(None));
    let mut p = Synthetic::new(q);
    p.on_domain = Some(Box::new({
        let registration = registration.clone();
        let native = Rc::clone(&native);
        let attempted = Rc::clone(&attempted);
        move || {
            *attempted.borrow_mut() = Some(
                enroller
                    .enroll(&registration, &mut *native.borrow_mut())
                    .unwrap_err()
                    .code,
            );
        }
    }));
    p.lose_domain_reply = true;
    assert_eq!(
        writer.execute(&c, &mut p).unwrap_err().code,
        ErrorCode::Unavailable
    );
    assert_eq!(*attempted.borrow(), Some(ErrorCode::Unavailable));
    assert_eq!(writer.read(&c).unwrap(), Some(r.clone()));
    assert_eq!(native.borrow().registrations, 0);
    drop(writer);
    let mut enroller = store::Store::open(&path).unwrap();
    assert_eq!(
        enroller
            .enroll(&registration, &mut *native.borrow_mut())
            .unwrap_err()
            .code,
        ErrorCode::Unavailable,
        "the uncertain original writer fence survives reopen"
    );
    let mut writer = store::Store::open(&path).unwrap();
    let committed = writer.execute(&c, &mut p).unwrap();
    assert_eq!(committed.next.review_state, ReviewState::Assigned);
    drop(writer);
    let mut enroller = store::Store::open(&path).unwrap();
    let stale = enroller
        .enroll(&registration, &mut *native.borrow_mut())
        .unwrap_err();
    assert_eq!(
        stale.context.get("reason").map(String::as_str),
        Some("wrong_scope")
    );
    assert_eq!(native.borrow().registrations, 0);
    assert_eq!(
        native.borrow().native_status,
        None,
        "stale source was never enrolled Valid"
    );
}
#[test]
#[trace("FR-1685-AC-5", "FR-1686-AC-4")]
fn enrollment_fence_holds_invalidation_until_original_native_registration_recovers() {
    let (r, c, q) = fixture();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("owner.sqlite3");
    let mut enroller = store::Store::open(&path).unwrap();
    seed(&enroller, &r);
    let (domain, registration) = source_registration(&r);
    let mut writer = store::Store::open(&path).unwrap();
    let attempted = Rc::new(RefCell::new(None));
    let mut p = Synthetic::new(q);
    p.domain = Some(domain);
    p.on_register = Some(Box::new({
        let c = c.clone();
        let attempted = Rc::clone(&attempted);
        move || {
            *attempted.borrow_mut() = Some(
                writer
                    .execute(&c, &mut Synthetic::new(fixture().2))
                    .unwrap_err()
                    .code,
            );
        }
    }));
    p.lose_registration_reply = true;
    assert_eq!(
        enroller.enroll(&registration, &mut p).unwrap_err().code,
        ErrorCode::Unavailable
    );
    assert_eq!(*attempted.borrow(), Some(ErrorCode::Unavailable));
    assert_eq!(p.native_status, Some(PermissionStatus::Valid));
    assert_eq!(enroller.read(&c).unwrap(), Some(r.clone()));
    drop(enroller);
    let mut writer = store::Store::open(&path).unwrap();
    assert_eq!(
        writer.execute(&c, &mut p).unwrap_err().code,
        ErrorCode::Unavailable
    );
    let mut enroller = store::Store::open(&path).unwrap();
    enroller.enroll(&registration, &mut p).unwrap();
    assert_eq!(
        p.registrations, 1,
        "recovery reads the original registration rather than reissuing it"
    );
    let committed = writer.execute(&c, &mut p).unwrap();
    assert_eq!(committed.next.review_state, ReviewState::Assigned);
    assert_eq!(p.native_status, Some(PermissionStatus::PendingInvalidation));
    assert_eq!(
        p.pending.as_ref().unwrap().members,
        vec![registration.key.clone()]
    );
    drop(writer);
    drop(enroller);
    let mut reopened = store::Store::open(&path).unwrap();
    assert_eq!(reopened.read(&c).unwrap(), Some(committed.next));
    let mut late = registration;
    late.operation = id("late-registration");
    assert!(reopened.enroll(&late, &mut p).is_err());
    assert_eq!(p.registrations, 1);
    assert_eq!(
        p.native_status,
        Some(PermissionStatus::PendingInvalidation),
        "reopen cannot revalidate the stale source"
    );
}
#[test]
#[trace("FR-1686-AC-2", "FR-1686-AC-3", "FR-1686-AC-4")]
fn correction_still_open_then_nonfix_verifies_current_head_without_another_push() {
    for (kind, disposition) in [
        (ProposalKind::Reject, Disposition::Rejected),
        (ProposalKind::Defer, Disposition::Deferred),
        (ProposalKind::NoChange, Disposition::AcceptedNoChange),
    ] {
        let (mut r, _, mut q) = finding_case(1, "Open");
        r.recorded = true;
        r.applicable = true;
        r.findings[0].proposal = None;
        r.findings[0].verification = None;
        let original = r.findings[0].original.clone();
        let mut s = seeded(&r);
        let current = moved(&r.scope.subject);
        q.facts.subject = Some(current.clone());
        q.facts.head = Some(current.anchor.clone());
        q.facts.test_head = q.facts.head.clone();
        let mut p = Synthetic::new(q);
        let c = command(&r, "correction-B", Action::MoveHead {});
        r = s.execute(&c, &mut p).unwrap().next;
        let fix = proposal(ProposalKind::Fix, 1);
        p.facts.actor.as_mut().unwrap().principal = fix.proposer.clone();
        p.facts.proposal = Some(fix.clone());
        let mut c = command(&r, "fix-proposal", Action::Propose { proposal: fix });
        c.finding = Some(original.id.clone());
        r = s.execute(&c, &mut p).unwrap().next;
        let mut c = command(&r, "verify-fix-B", Action::RequestVerification {});
        c.finding = Some(original.id.clone());
        r = s.execute(&c, &mut p).unwrap().next;
        p.facts.actor = r.reviewer.clone();
        let mut c = command(
            &r,
            "still-open-B",
            Action::Dispose {
                outcome: Disposition::StillOpen,
            },
        );
        c.finding = Some(original.id.clone());
        r = s.execute(&c, &mut p).unwrap().next;
        assert_eq!(r.findings[0].state, FindingState::StillOpen);
        let nonfix = proposal(kind, 2);
        p.facts.actor.as_mut().unwrap().principal = nonfix.proposer.clone();
        p.facts.proposal = Some(nonfix.clone());
        p.facts.linked_work = Some(nonfix.linked_work.clone());
        let mut c = command(&r, "nonfix-at-B", Action::Propose { proposal: nonfix });
        c.finding = Some(original.id.clone());
        r = s.execute(&c, &mut p).unwrap().next;
        p.facts.tests = Some(vec![]);
        let mut c = command(&r, "nonfix-stale-A", Action::RequestVerification {});
        c.finding = Some(original.id.clone());
        p.facts.head = Some(original.member.head.clone());
        p.facts.test_head = p.facts.head.clone();
        assert!(
            s.execute(&c, &mut p).is_err(),
            "opening head A is no longer applicable"
        );
        p.facts.head = Some(current.anchor.clone());
        p.facts.test_head = p.facts.head.clone();
        c.id = id("nonfix-current-B");
        r = s.execute(&c, &mut p).unwrap().next;
        let mut c = command(
            &r,
            "proposer-cannot-dispose",
            Action::Dispose {
                outcome: disposition,
            },
        );
        c.finding = Some(original.id.clone());
        assert!(s.execute(&c, &mut p).is_err());
        p.facts.actor = r.reviewer.clone();
        c.id = id("independent-nonfix-B");
        r = s.execute(&c, &mut p).unwrap().next;
        assert_eq!(r.findings[0].disposition, Some(disposition));
        assert_eq!(
            r.findings[0].original, original,
            "opening A remains immutable history"
        );
        assert_eq!(
            r.findings[0].verification,
            Some((2, current.anchor.clone()))
        );
        assert_eq!(r.verification_subject, Some(current));
        assert_eq!(r.findings[0].history[0].kind, ProposalKind::Fix);
    }
}
struct Clock(Option<clocks::ClockRead>);
impl clocks::ClockOwner for Clock {
    fn read(
        &mut self,
        _: &Command,
        _: clocks::ClockKind,
        _: clocks::ClockAction,
    ) -> Result<Option<clocks::ClockRead>, ContractError> {
        Ok(self.0.clone())
    }
}
fn clock_read(
    c: &Command,
    d: &Decision,
    kind: clocks::ClockKind,
    action: clocks::ClockAction,
    finding: Option<QualifiedRef>,
) -> clocks::ClockRead {
    clocks::ClockRead {
        owner: QualifiedRef {
            issuer: "Board".into(),
            kind: "clock-owner".into(),
            issued_id: "M14".into(),
        },
        domain: "original-M14-domain".into(),
        instance: rev(&format!("{kind:?}")),
        deadline: 100,
        kind,
        action,
        source_command: c.id.clone(),
        source_revision: d.next.revision,
        scope: c.scope.clone(),
        finding,
        proposal: Some(1),
        original: evidence("original-M14-applied-disposition"),
    }
}
#[test]
#[trace("FR-1685-AC-6", "FR-1686-AC-5")]
fn four_clock_rows_require_original_commits_preserve_deadlines_and_replay_once() {
    use clocks::{ClockAction as A, ClockKind as K};
    for (n, from, kind, action, expected) in [
        (
            28,
            "RejectionProposed",
            K::Verification,
            A::Arm,
            "M46-FindingClockProjection-T02",
        ),
        (
            32,
            "AwaitingVerification",
            K::Unanswered,
            A::Settle,
            "M46-FindingClockProjection-T03",
        ),
        (
            32,
            "AwaitingVerification",
            K::Verification,
            A::Settle,
            "M46-FindingClockProjection-T04",
        ),
    ] {
        let (r, c, q) = finding_case(n, from);
        let mut s = seeded(&r);
        let mut p = Synthetic::new(q);
        let d = s.execute(&c, &mut p).unwrap();
        let read = clock_read(&c, &d, kind, action, c.finding.clone());
        let mut owner = Clock(Some(read.clone()));
        let count = s.outbox().unwrap().len();
        let receipt = s
            .project_clock(&c, kind, action, &mut owner)
            .unwrap()
            .unwrap();
        assert_eq!(receipt.row, expected);
        assert_eq!(receipt.original.deadline, 100);
        assert_eq!(
            s.project_clock(&c, kind, action, &mut owner).unwrap(),
            Some(receipt)
        );
        assert_eq!(s.outbox().unwrap().len(), count + 1);
        owner.0.as_mut().unwrap().source_revision += 1;
        assert_eq!(
            s.project_clock(&c, kind, action, &mut owner)
                .unwrap_err()
                .code,
            ErrorCode::ConflictingOriginals
        );
    }
    let (mut r, _, q) = fixture();
    r.recorded = true;
    r.applicable = true;
    r.findings = vec![f_record(&r.scope)];
    r.findings[0].exposed = false;
    let f = r.findings[0].original.clone();
    let mut c = command(
        &r,
        "original-E192",
        Action::OpenFinding {
            assertion: f.clone(),
        },
    );
    let mut p = Synthetic::new(q);
    let mut s = seeded(&r);
    s.stage_finding(&c, &f, &mut p).unwrap();
    let d = s.execute(&c, &mut ports::Closed).unwrap();
    let mut owner = Clock(Some(clock_read(
        &c,
        &d,
        K::Unanswered,
        A::Arm,
        Some(f.id.clone()),
    )));
    let receipt = s
        .project_clock(&c, K::Unanswered, A::Arm, &mut owner)
        .unwrap()
        .unwrap();
    assert_eq!(receipt.row, "M46-FindingClockProjection-T01");
    c.id = id("lead-read");
    c.revision = d.next.revision;
    c.finding = Some(f.id);
    c.action = Action::ReadReceipt {};
    let read = s.execute(&c, &mut p).unwrap();
    assert_eq!(read.next.findings[0].state, FindingState::Open);
    assert_eq!(read.next.revision, d.next.revision);
    let mut unrelated = Clock(Some(clock_read(
        &c,
        &read,
        K::Unanswered,
        A::Arm,
        c.finding.clone(),
    )));
    unrelated.0.as_mut().unwrap().instance = rev("another-clock");
    assert!(
        s.project_clock(&c, K::Unanswered, A::Arm, &mut unrelated)
            .is_err()
    );
}
#[test]
#[trace("FR-1685-AC-6", "FR-1686-AC-5")]
fn unset_or_foreign_clock_readback_cannot_create_or_reset_an_instance() {
    use clocks::{ClockAction as A, ClockKind as K};
    let (_, mut c, q) = fixture();
    c.revision = 0;
    c.action = Action::Admit { delta: false };
    let mut p = Synthetic::new(q);
    let mut s =
        store::Store::from_connection(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    let d = s.execute(&c, &mut p).unwrap();
    assert_eq!(
        s.project_clock(&c, K::ReviewDue, A::Arm, &mut Clock(None))
            .unwrap(),
        None
    );
    assert!(s.outbox().unwrap().is_empty());
    let mut wrong = clock_read(&c, &d, K::ReviewDue, A::Arm, None);
    wrong.scope.round += 1;
    assert!(
        s.project_clock(&c, K::ReviewDue, A::Arm, &mut Clock(Some(wrong)))
            .is_err()
    );
    let read = clock_read(&c, &d, K::ReviewDue, A::Arm, None);
    let armed = s
        .project_clock(&c, K::ReviewDue, A::Arm, &mut Clock(Some(read)))
        .unwrap()
        .unwrap();
    assert_eq!(armed.row, "M45-ReviewDueOpened");
    let (r, c, q) = finding_case(36, "AwaitingVerification");
    let mut s = seeded(&r);
    let mut p = Synthetic::new(q);
    let d = s.execute(&c, &mut p).unwrap();
    let read = clock_read(&c, &d, K::Verification, A::Settle, c.finding.clone());
    assert!(
        s.project_clock(&c, K::Verification, A::Settle, &mut Clock(Some(read)))
            .is_err()
    );
}

#[test]
#[trace("FR-1685-AC-1", "FR-1685-AC-3", "FR-1686-AC-2")]
fn exact_guard_adversaries_refuse_membership_reservations_inventory_methods_and_test_heads() {
    let (mut r, mut c, mut q) = fixture();
    let mut second = r.scope.subject.members[0].clone();
    second.candidate = rev("second-member");
    second.head = "b".repeat(40);
    r.scope.subject.members.push(second);
    c.scope = r.scope.clone();
    let mut changed = r.scope.subject.clone();
    changed.members[1].head = "c".repeat(40);
    assert_eq!(changed.anchor, r.scope.subject.anchor);
    q.facts.subject = Some(changed);
    assert_eq!(transition::transition(&r, &c, &q), Err(Refusal::WrongScope));
    let (r, c, mut q) = review_case(75, "Examining");
    let p = q.facts.posting.as_mut().unwrap();
    p.record = None;
    p.dispatch = None;
    p.custody = Custody::Unresolved;
    assert_eq!(
        transition::transition(&r, &c, &q),
        Err(Refusal::UnknownEvidence),
        "a reservation cannot recover dispatch"
    );
    let (r, c, mut q) = review_case(37, "Recording");
    q.facts.posting.as_mut().unwrap().complete = false;
    assert_eq!(
        transition::transition(&r, &c, &q),
        Err(Refusal::IncompleteInventory)
    );
    q.facts.posting.as_mut().unwrap().complete = true;
    q.facts.posting.as_mut().unwrap().method = "foreign-method".into();
    assert_eq!(transition::transition(&r, &c, &q), Err(Refusal::WrongScope));
    let (r, c, mut q) = review_case(37, "Recording");
    q.facts.actor = None;
    assert_eq!(
        transition::transition(&r, &c, &q),
        Err(Refusal::UnknownEvidence)
    );
    let (r, c, mut q) = finding_case(32, "AwaitingVerification");
    q.facts.test_head = Some("b".repeat(40));
    assert_eq!(transition::transition(&r, &c, &q), Err(Refusal::WrongScope));
    let (_, mut c, mut q) = fixture();
    c.action = Action::Admit { delta: true };
    q.facts.prior.as_mut().unwrap().state = ReviewState::FindingsOpen;
    assert_eq!(transition::admit(&c, &q), Err(Refusal::InvalidDelta));
    q.facts.prior.as_mut().unwrap().state = ReviewState::Resolved;
    q.facts.design.as_mut().unwrap().revision = "new-rule".into();
    assert_eq!(transition::admit(&c, &q), Err(Refusal::InvalidDelta));
}
