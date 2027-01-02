// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Complete public owner routes with synthetic source originals and no provider credentials.
use ix_board::review::lifecycle::clocks::{ClockAction, ClockKind, ClockOwner, ClockRead};
use ix_board::review::lifecycle::{
    Record,
    ports::{Closed, Owners},
    store::Store,
};
use ix_factory_contracts::{
    error::{ContractError, ErrorCode},
    identity::{QualifiedRef, SubjectRevision},
    permission::*,
    review::*,
    scope::OriginalEvidence,
};
use ix_trace_rs::trace;
use std::collections::BTreeSet;
fn id(s: &str) -> QualifiedRef {
    QualifiedRef {
        issuer: "synthetic-owner".into(),
        kind: "reference".into(),
        issued_id: s.into(),
    }
}
fn event_id(s: &str) -> QualifiedRef {
    QualifiedRef {
        issuer: "ix://agent-ix/ix-board".into(),
        kind: "event".into(),
        issued_id: uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, s.as_bytes()).to_string(),
    }
}
fn rev(s: &str) -> SubjectRevision {
    SubjectRevision {
        subject: id(s),
        revision: "1".into(),
    }
}
fn original(s: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: rev(s),
        bytes: s.as_bytes().to_vec(),
    }
}
fn original_event(s: &str) -> OriginalEvidence {
    OriginalEvidence {
        source: SubjectRevision {
            subject: event_id(s),
            revision: "1".into(),
        },
        bytes: s.as_bytes().to_vec(),
    }
}
fn absent() -> ContractError {
    ContractError::new(ErrorCode::UnsupportedBoundary, "synthetic not enrolled")
}
struct Sources {
    facts: Facts,
}
struct DutyRead(ClockRead);
impl ClockOwner for DutyRead {
    fn read(
        &mut self,
        _: &Command,
        _: ClockKind,
        _: ClockAction,
    ) -> Result<Option<ClockRead>, ContractError> {
        Ok(Some(self.0.clone()))
    }
}
impl Owners for Sources {
    fn read(&mut self, c: &Command) -> Result<Readback, ContractError> {
        let mut r = Readback {
            scope: c.scope.clone(),
            revision: c.revision,
            facts: self.facts.clone(),
            sources: vec![],
        };
        for owner in [
            Source::Assignment,
            Source::Subject,
            Source::Design,
            Source::Native,
            Source::Posting,
            Source::Inventory,
            Source::Retirement,
            Source::Proposal,
            Source::Candidate,
            Source::Tests,
            Source::LinkedWork,
            Source::Methods,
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
            == serde_json::to_vec(&(&r.scope, r.revision, s.owner, &r.facts)).unwrap()
        {
            Ok(())
        } else {
            Err(absent())
        }
    }
    fn domain(&mut self, _: &Record) -> Result<Option<SourcePermissionDomain>, ContractError> {
        Ok(None)
    }
    fn register(&mut self, _: &SourcePermissionRegistration) -> Result<(), ContractError> {
        Err(absent())
    }
    fn registration(
        &mut self,
        _: &ReadOriginalPermissionDisposition,
    ) -> Result<OriginalPermissionDisposition, ContractError> {
        Err(absent())
    }
    fn pend(&mut self, _: &PendSourcePermissionDomain) -> Result<(), ContractError> {
        Err(absent())
    }
    fn original_pend(
        &mut self,
        _: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError> {
        Err(absent())
    }
}
fn fixture() -> (Command, Sources) {
    let m = Member {
        candidate: rev("candidate"),
        head: "a".repeat(40),
        freeze: original("M06-freeze"),
        tests: vec![original("M36-tests")],
    };
    let scope = ReviewScope {
        review: QualifiedRef {
            issuer: "ix://agent-ix/ix-board".into(),
            kind: "review".into(),
            issued_id: uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_URL, b"review").to_string(),
        },
        program_revision: Some(rev("program")),
        round: 1,
        case: rev("case"),
        assignment: rev("assignment"),
        epoch: "1".into(),
        subject: Subject {
            revision: rev("subject"),
            anchor: m.head.clone(),
            members: vec![m],
        },
        design: rev("M02"),
        author: id("work-author"),
        lead: id("case-lead"),
        methods: BTreeSet::from(["rust-review".into()]),
        prior: None,
    };
    let actor = Actor {
        principal: id("reviewer"),
        assignment: scope.assignment.clone(),
        program_revision: scope.program_revision.clone().unwrap(),
        epoch: scope.epoch.clone(),
        generation: id("generation"),
        capabilities: [
            "request_review",
            "review",
            "propose_nonfix",
            "request_verification",
            "verify_finding",
            "read_finding",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    };
    let facts = Facts {
        methods: Some(scope.methods.clone()),
        actor: Some(actor),
        subject: Some(scope.subject.clone()),
        design: Some(scope.design.clone()),
        native: Some(NativePhase::Reserved),
        inventory: Some(Inventory {
            complete: true,
            findings: vec![],
            carried: vec![],
        }),
        custody: Some(Custody::Absent),
        ..Facts::default()
    };
    (
        Command {
            id: event_id("admission"),
            scope,
            revision: 0,
            finding: None,
            action: Action::Admit { delta: false },
            original: original_event("E189"),
            occurred_at: "2027-01-01T00:00:00Z".into(),
        },
        Sources { facts },
    )
}
fn next(r: &Record, label: &str, action: Action) -> Command {
    Command {
        id: event_id(label),
        scope: r.scope.clone(),
        revision: r.revision,
        finding: None,
        action,
        original: original_event(label),
        occurred_at: "2027-01-01T00:00:00Z".into(),
    }
}
fn owner_query(
    record: &Record,
    event: &QualifiedRef,
) -> quoin_core::runtime::design_approval::owners::OwnerQuery {
    let candidate = &record.scope.subject.members[0].candidate;
    quoin_core::runtime::design_approval::owners::OwnerQuery {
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
    }
}
#[test]
#[trace(
    "FR-1685-AC-1",
    "FR-1685-AC-3",
    "FR-1685-AC-4",
    "FR-1686-AC-1",
    "FR-1686-AC-2",
    "FR-1686-AC-3",
    "FR-1686-AC-4"
)]
fn review_publication_and_independent_nonfix_disposition_complete_without_a_push() {
    let (admission, mut p) = fixture();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("reviews.sqlite3");
    let mut s = Store::open(&path).unwrap();
    let d = s.execute(&admission, &mut p).unwrap();
    let c = next(&d.next, "assign", Action::Assign {});
    let d = s.execute(&c, &mut p).unwrap();
    p.facts.native = Some(NativePhase::Started);
    let c = next(&d.next, "start", Action::Start {});
    let d = s.execute(&c, &mut p).unwrap();
    let f = Finding {
        id: id("FND-001"),
        member: d.next.scope.subject.members[0].clone(),
        author: id("reviewer"),
        severity: "low".into(),
        evidence: vec![original("supporting-original")],
    };
    p.facts.posting = Some(Posting {
        scope: d.next.scope.clone(),
        generation: id("generation"),
        intent: rev("M31-intent"),
        key: id("stable-key"),
        attempt: id("original-attempt"),
        operation: id("original-operation"),
        disposition: PostingDisposition::AttemptRecovered,
        custody: Custody::Settled,
        reviewer: id("reviewer"),
        method: "rust-review".into(),
        record: Some(original("attributable-Linear-comment")),
        dispatch: None,
        findings: vec![f.clone()],
        complete: true,
    });
    p.facts.custody = Some(Custody::Settled);
    let c = next(&d.next, "recover-without-E005", Action::ObservePosting {});
    let d = s.execute(&c, &mut p).unwrap();
    p.facts.posting.as_mut().unwrap().disposition = PostingDisposition::RecordedCurrent;
    let record = next(&d.next, "record-original", Action::ObservePosting {});
    let d = s.execute(&record, &mut p).unwrap();
    assert_eq!(d.events.len(), 1);
    let recorded_event = d.next.recorded_event.clone().unwrap();
    let review_query = owner_query(&d.next, &recorded_event);
    use quoin_core::runtime::design_approval::owners::OwnerSource;
    let original_envelope = s.event(&review_query).unwrap().unwrap().original;
    let original_value: serde_json::Value =
        serde_json::from_value(original_envelope.clone()).unwrap();
    assert_eq!(original_value["event_kind"], "E191");
    assert_eq!(
        original_value["assignment_epoch"],
        serde_json::json!({
            "subject": d.next.scope.assignment.subject,
            "revision": d.next.scope.epoch,
        })
    );
    let outbox = s.outbox().unwrap();
    assert_eq!(s.execute(&record, &mut p).unwrap(), d);
    assert_eq!(s.outbox().unwrap(), outbox, "replay does not publish again");
    drop(s);
    let mut s = Store::open(&path).unwrap();
    assert_eq!(
        s.event(&review_query).unwrap().unwrap().original,
        original_envelope,
        "reopen preserves the exact original envelope bytes"
    );

    // E191 can precede E192; the late original is attached by stage_finding.
    let opened = next(
        &d.next,
        "finding-opened-after-e191",
        Action::OpenFinding {
            assertion: f.clone(),
        },
    );
    s.stage_finding(&opened, &f, &mut p).unwrap();
    let exposed = s.read(&opened).unwrap().unwrap();
    let finding_event = exposed.findings[0].original_event.clone().unwrap();
    let finding_query = owner_query(&exposed, &finding_event);
    let finding_original = s.event(&finding_query).unwrap().unwrap();
    assert!(matches!(
        finding_original.binding,
        quoin_core::runtime::design_approval::owners::BoardBinding::Finding { .. }
    ));
    p.facts.inventory.as_mut().unwrap().findings = vec![(f.id.clone(), None)];
    let c = next(&exposed, "accept", Action::AcceptReview {});
    let d = s.execute(&c, &mut p).unwrap();
    assert_eq!(d.next.review_state, ReviewState::FindingsOpen);
    let due = ClockRead {
        owner: QualifiedRef {
            issuer: "Board".into(),
            kind: "clock-owner".into(),
            issued_id: "M14".into(),
        },
        domain: "synthetic-original-duty-domain".into(),
        instance: rev("original-review-due-instance"),
        deadline: 100,
        kind: ClockKind::ReviewDue,
        action: ClockAction::Settle,
        source_command: c.id.clone(),
        source_revision: d.next.revision,
        scope: c.scope.clone(),
        finding: None,
        proposal: None,
        original: original("M14-exact-same-duty-closure"),
    };
    let receipt = s
        .project_clock(
            &c,
            ClockKind::ReviewDue,
            ClockAction::Settle,
            &mut DutyRead(due.clone()),
        )
        .unwrap()
        .unwrap();
    assert_eq!(receipt.row, "M45-ReviewDueClosed");
    assert_eq!(
        s.project_clock(
            &c,
            ClockKind::ReviewDue,
            ClockAction::Settle,
            &mut DutyRead(due.clone())
        )
        .unwrap(),
        Some(receipt)
    );
    let mut foreign = due;
    foreign.scope.round += 1;
    assert!(
        s.project_clock(
            &c,
            ClockKind::ReviewDue,
            ClockAction::Settle,
            &mut DutyRead(foreign)
        )
        .is_err()
    );
    let proposal = Proposal {
        revision: 1,
        kind: ProposalKind::Reject,
        proposer: id("coder"),
        reason: "independently inspect the exact unchanged subject".into(),
        evidence: vec![original("nonfix-evidence")],
        linked_work: None,
    };
    p.facts.actor.as_mut().unwrap().principal = proposal.proposer.clone();
    p.facts.proposal = Some(proposal.clone());
    let mut c = next(&d.next, "propose", Action::Propose { proposal });
    c.finding = Some(f.id.clone());
    let d = s.execute(&c, &mut p).unwrap();
    p.facts.head = Some(f.member.head.clone());
    p.facts.test_head = p.facts.head.clone();
    p.facts.tests = Some(vec![]);
    let mut c = next(
        &d.next,
        "request-independent-verification",
        Action::RequestVerification {},
    );
    c.finding = Some(f.id.clone());
    let d = s.execute(&c, &mut p).unwrap();
    assert_eq!(d.next.findings[0].state, FindingState::AwaitingVerification);
    let verification_event = d.next.findings[0].verification_event.clone().unwrap();
    let verification_query = owner_query(&d.next, &verification_event);
    assert!(matches!(
        s.event(&verification_query).unwrap().unwrap().binding,
        quoin_core::runtime::design_approval::owners::BoardBinding::Verification { .. }
    ));
    p.facts.actor.as_mut().unwrap().principal = id("reviewer");
    let mut c = next(
        &d.next,
        "independent-disposition",
        Action::Dispose {
            outcome: Disposition::Rejected,
        },
    );
    c.finding = Some(f.id.clone());
    let d = s.execute(&c, &mut p).unwrap();
    assert_eq!(d.next.findings[0].state, FindingState::Rejected);
    assert_eq!(
        d.next.scope.subject.members[0].head, f.member.head,
        "non-fix route does not require or invent a push"
    );
    p.facts.inventory.as_mut().unwrap().findings =
        vec![(f.id.clone(), Some(Disposition::Rejected))];
    let c = next(&d.next, "complete-inventory", Action::Findings {});
    let done = s.execute(&c, &mut p).unwrap();
    assert_eq!(done.next.review_state, ReviewState::Resolved);
    let outbox = s.outbox().unwrap();
    assert_eq!(
        outbox.len(),
        6,
        "one E192, E191, E193, E194, E195 and exact same-duty clock closure"
    );
    drop(s);
    let mut s = Store::open(&path).unwrap();
    assert_eq!(s.execute(&c, &mut Closed).unwrap(), done);
    s.stage_finding(&opened, &f, &mut Closed).unwrap();
    assert_eq!(s.outbox().unwrap(), outbox);
}
#[test]
#[trace("FR-1685-AC-7", "FR-1686-AC-4")]
fn unsupported_owner_ports_cannot_create_operating_state_or_outbox() {
    let (c, _) = fixture();
    let mut s = Store::from_connection(rusqlite::Connection::open_in_memory().unwrap()).unwrap();
    assert_eq!(
        s.execute(&c, &mut Closed).unwrap_err().code,
        ErrorCode::UnsupportedBoundary
    );
    assert!(s.read(&c).unwrap().is_none());
    assert!(s.outbox().unwrap().is_empty());
}
