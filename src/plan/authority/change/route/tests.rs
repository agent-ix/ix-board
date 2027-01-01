// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
use super::*;
use crate::program_registry::fetch;
use ix_trace_rs::trace;
use std::cell::Cell;
fn id(issuer: &str, id: &str) -> Original {
    Original {
        issuer: issuer.into(),
        id: id.into(),
    }
}
struct Later {
    request_id: Original,
    evidence: Dependencies,
    flip: Cell<Option<u8>>,
    cut: StartCut,
    governing: Original,
    accepted: Cell<usize>,
    review: ReviewCut,
    operation: Original,
    permission: Option<Permission>,
    sent: usize,
    delivery: Option<Delivery>,
    readable: bool,
}
impl Sources for Later {
    fn request_id(&self, _: &str, _: &str, _: &Managed) -> Result<Original, Hold> {
        Ok(self.request_id.clone())
    }
    fn dependencies(&self, _: &Case) -> Result<Dependencies, Hold> {
        let mut evidence = self.evidence.clone();
        match self.flip.get() {
            Some(0) => evidence.fence.id = "changed".into(),
            Some(n) => self.flip.set(Some(n - 1)),
            None => {}
        }
        Ok(evidence)
    }
    fn pending_review(&self, _: &ProgramDefinition) -> Result<Option<Original>, Hold> {
        Ok(Some(self.operation.clone()))
    }
    fn approval(&self, decision: &Original) -> Result<Approval, Hold> {
        Ok(Approval {
            input: id("M02", "input"),
            decision: decision.clone(),
            revision: id("M02", "revision"),
            case: self.cut.case.clone(),
        })
    }
    fn governing(&self, _: &Case) -> Result<Original, Hold> {
        Ok(self.governing.clone())
    }
    fn acceptance(&self, _: &Original) -> Result<StartCut, Hold> {
        self.accepted.set(self.accepted.get() + 1);
        Ok(self.cut.clone())
    }
    fn current(&self, _: &Case) -> Result<StartCut, Hold> {
        Ok(self.cut.clone())
    }
    fn review(&self, _: &Original) -> Result<ReviewCut, Hold> {
        Ok(self.review.clone())
    }
    fn policy(&self, _: &Case) -> Result<TestPolicy, Hold> {
        Ok(self.review.policy.clone())
    }
    fn execution(&self, case: &str, candidate: &Candidate) -> Result<Option<Merged>, Hold> {
        assert_eq!(case, "case-1");
        assert_eq!(self.sent, 0, "recovery must read E201");
        if candidate.repository == "b" && self.operation.id != "both" {
            return Ok(None);
        }
        Ok(Some(Merged {
            case: self.review.policy.case.clone(),
            candidate: candidate.clone(),
            attempt: id("M31", &candidate.repository),
            github: id("GitHub", &candidate.repository),
        }))
    }
    fn authority(&self, fact: &Merged) -> Result<Option<Judgment>, Hold> {
        Ok(self.permission.map(|permission| Judgment {
            original: id("M47", &fact.candidate.repository),
            execution: fact.clone(),
            permission,
        }))
    }
    fn request(&mut self, key: &Original, review: &Review) -> Result<(), Hold> {
        self.sent += 1;
        self.delivery = Some(Delivery {
            key: key.clone(),
            case: review.case.clone(),
            receipt: id("M48", "accepted"),
        });
        Err(Hold::Unverified("lost response"))
    }
    fn delivery(&self, _: &Original) -> Result<Option<Delivery>, Hold> {
        Ok(if self.readable {
            self.delivery.clone()
        } else {
            None
        })
    }
}

fn review(case: &Case, head: &str) -> ReviewCut {
    let candidate = Candidate {
        repository: "a".into(),
        head: head.into(),
        target: "main".into(),
        pull: 1,
    };
    let other = Candidate {
        repository: "b".into(),
        head: "b-head".into(),
        target: "main".into(),
        pull: 2,
    };
    let policy = TestPolicy {
        case: case.clone(),
        candidate: candidate.clone(),
        environment: "lab".into(),
        revision: id("M36", head),
        required: [("test".into(), ["out".into()].into())].into(),
    };
    let result = ResultRecord {
        case: case.clone(),
        candidate: candidate.clone(),
        environment: "lab".into(),
        policy: policy.revision.clone(),
        test: "test".into(),
        run: id("M36", head),
        success: true,
        outputs: [("out".into(), id("M36", &format!("{head}-output")))].into(),
    };
    ReviewCut {
        policy,
        publication: Publication::Ready(id("GitHub", head)),
        author: id("Relay", "coder"),
        reviewer: id("Relay", "reviewer"),
        findings: Some(vec![Finding::Terminal]),
        verification: id("M70", head),
        results: vec![result],
        required: [("a".into(), candidate), ("b".into(), other)].into(),
    }
}

#[test]
#[trace("FR-057-AC-29", "FR-075-AC-21")]
fn original_start_refreezes_and_delivers_once_across_lost_replies() {
    let (mut db, p, assignment, spent_grant, plan) = grant::assigned();
    let case = Case {
        program: p.name().into(),
        ticket: "T-1".into(),
        epoch: 2,
        revision: 5,
    };
    let op = id("M36", "request");
    let cut = StartCut {
        case: case.clone(),
        program: id("M03", p.name()),
        plan,
        eligible: id("M04", "eligible"),
        assignment,
        spent_grant,
        approved_design: id("M02", "approved"),
        adoption: id("M21", "adopt"),
        generation: id("Board", "native"),
        provider: Binding::Accepted {
            case: case.clone(),
            source: "git".into(),
            path: "fixture".into(),
            request: op.clone(),
            e163: id("M36", "accepted"),
            phase: Phase::Running,
        },
        target: Resume::Building,
    };
    let managed = Managed {
        case_id: "case-1".into(),
        lane: "host:work:lane".into(),
        class: "block".into(),
        command: vec!["cargo".into(), "test".into()],
        assignment: cut.assignment.id.clone(),
        epoch: case.epoch,
    };
    let edge = p.scope().plan.delivery.dependency_edges[0].clone();
    let observation = Observation {
        original: id("M02", "original"),
        observed: Some(edge.why.subject.clone()),
        edge,
    };
    let evidence = Dependencies {
        case: case.clone(),
        plan: cut.plan.clone(),
        fence: id("M04", "cut"),
        stream_len: db.event_lines(p.name()).unwrap().len(),
        observations: [("approve".into(), observation.clone())].into(),
    };
    let mut source = Later {
        request_id: op.clone(),
        evidence,
        flip: Cell::new(None),
        cut,
        governing: id("M02", "retired"),
        accepted: Cell::new(0),
        review: review(&case, "h1"),
        operation: id("M06", "T13"),
        permission: None,
        sent: 0,
        delivery: None,
        readable: false,
    };
    assert_eq!(
        begin(
            &mut Journal::open(&mut db, &p).unwrap(),
            &managed,
            "T-1",
            &source
        ),
        Err(Hold::Stale)
    );
    source.governing = id("M02", "revision");
    source.cut.eligible.id = "wrong".into();
    assert!(
        begin(
            &mut Journal::open(&mut db, &p).unwrap(),
            &managed,
            "T-1",
            &source
        )
        .is_err()
    );
    source.cut.eligible.id = "eligible".into();
    for observed in [
        None,
        Some(Subject::Decision {
            decision: "release".into(),
            disposition: "open".into(),
        }),
    ] {
        source
            .evidence
            .observations
            .get_mut("approve")
            .unwrap()
            .observed = observed;
        assert!(
            begin(
                &mut Journal::open(&mut db, &p).unwrap(),
                &managed,
                "T-1",
                &source
            )
            .is_err()
        );
    }
    source
        .evidence
        .observations
        .insert("approve".into(), observation);
    source.flip.set(Some(1));
    assert_eq!(
        begin(
            &mut Journal::open(&mut db, &p).unwrap(),
            &managed,
            "T-1",
            &source
        ),
        Err(Hold::Stale)
    );
    assert_eq!(fetch(&mut db, p.name()).unwrap().revision(), p.revision());
    source.flip.set(None);
    db.lose_owner_reply = true;
    let receipt = begin(
        &mut Journal::open(&mut db, &p).unwrap(),
        &managed,
        "T-1",
        &source,
    )
    .unwrap();
    let p = fetch(&mut db, p.name()).unwrap();
    source.governing = id("M02", "retired");
    let before = source.accepted.get();
    assert_eq!(
        begin(
            &mut Journal::open(&mut db, &p).unwrap(),
            &managed,
            "T-1",
            &source
        )
        .unwrap(),
        receipt
    );
    assert_eq!(source.accepted.get(), before);
    let next = Managed {
        assignment: "new-assignment".into(),
        epoch: managed.epoch + 1,
        ..managed.clone()
    };
    assert!(
        begin(
            &mut Journal::open(&mut db, &p).unwrap(),
            &next,
            "T-1",
            &source
        )
        .is_err()
    );
    source.request_id = id("M36", "new-original");
    assert!(
        begin(
            &mut Journal::open(&mut db, &p).unwrap(),
            &managed,
            "T-1",
            &source
        )
        .is_err()
    );
    assert_eq!(fetch(&mut db, p.name()).unwrap().revision(), p.revision());
    let case = Case {
        revision: receipt.revision,
        ..case
    };
    source.review = review(&case, "h1");
    source.review.results[0].success = false;
    assert!(scheduled(&mut db, &p, &source).is_err());
    source.review.results[0].success = true;
    let p = scheduled(&mut db, &p, &source).unwrap().unwrap();
    source.review = review(&case, "h2");
    source.operation = id("M06", "T23");
    let full = source.review.clone();
    source.review.required.remove("b");
    assert!(scheduled(&mut db, &p, &source).is_err());
    source.review = full.clone();
    source.review.required.get_mut("b").unwrap().target = "other".into();
    assert!(scheduled(&mut db, &p, &source).is_err());
    source.review = full.clone();
    source.review.required.get_mut("b").unwrap().pull += 1;
    assert!(scheduled(&mut db, &p, &source).is_err());
    source.review = full;
    let p = scheduled(&mut db, &p, &source).unwrap().unwrap();
    source.operation = id("M06", "T24");
    assert!(scheduled(&mut db, &p, &source).is_err());
    source.review.results.clear();
    let p = scheduled(&mut db, &p, &source).unwrap().unwrap();
    let mut j = Journal::open(&mut db, &p).unwrap();
    let stages: Vec<_> = j
        .rows
        .iter()
        .filter_map(|r| match &r.fact {
            Fact::Change(Record(Action::Frozen(_, s))) => Some(*s),
            _ => None,
        })
        .collect();
    assert_eq!(
        stages,
        [Freeze::Initial, Freeze::NewHead, Freeze::Unchanged]
    );
    let replay = |j: &mut Journal<'_>, source: &mut Later| {
        recover(j, "T-1", "case-1", case.revision, source)
    };
    assert_eq!(replay(&mut j, &mut source), Ok(vec![Route::AwaitM47]));
    assert!(allow_cancellation(&j.rows, &case).is_err());
    source.permission = Some(Permission::Authorized);
    assert_eq!(replay(&mut j, &mut source), Ok(vec![Route::Partial]));
    assert_eq!(source.sent, 0);
    source.operation.id = "both".into();
    assert!(replay(&mut j, &mut source).is_err());
    assert_eq!(source.sent, 1);
    let p = fetch(&mut db, p.name()).unwrap();
    let mut j = Journal::open(&mut db, &p).unwrap();
    source.readable = true;
    assert_eq!(
        replay(&mut j, &mut source),
        Ok(vec![Route::Partial, Route::RequestDelivery])
    );
    assert_eq!(
        replay(&mut j, &mut source),
        Ok(vec![Route::Partial, Route::RequestDelivery])
    );
    assert_eq!(j.rows.iter().filter(|r| r.stage == "E201").count(), 2);
    assert_eq!(j.rows.iter().filter(|r| r.stage == "delivered").count(), 1);
    assert_eq!(source.sent, 1);
    let p = fetch(&mut db, p.name()).unwrap();
    governing::finish(
        &mut db,
        &p,
        satisfaction::Lineage {
            start: receipt.e040,
            terminal: case,
        },
    );
}
