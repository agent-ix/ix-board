// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use ix_trace_rs::trace;

fn id(name: &str) -> Original {
    Original {
        issuer: "fixture".into(),
        id: name.into(),
    }
}

struct Fixture {
    request: Request,
    current: Option<Predecessor>,
    passed: Candidate,
    sealed: Option<Receipt>,
    commits: usize,
}

impl Owner for Fixture {
    fn request(&self, _: &Plan) -> Result<Request, Hold> {
        Ok(self.request.clone())
    }
    fn original(&self, _: &Original) -> Result<Option<Receipt>, Hold> {
        Ok(self.sealed.clone())
    }
    fn passing_validation(&self, _: &Original) -> Result<Candidate, Hold> {
        Ok(self.passed.clone())
    }
    fn compare_publish(&mut self, request: &Request) -> Result<Receipt, Hold> {
        if self.current != request.expected || request.candidate != self.passed {
            return Err(Hold::Stale);
        }
        let result = Receipt {
            request: request.clone(),
            e029: id("successor"),
            superseded: self.current.as_ref().map(|p| p.e029.clone()),
        };
        let previous = self.current.as_mut().unwrap();
        previous.revision = request.candidate.revision;
        previous.e029 = result.e029.clone();
        self.sealed = Some(result.clone());
        self.commits += 1;
        Ok(result)
    }
}

fn fixture() -> (Plan, Fixture) {
    let mut plan = crate::factory::tests::plan();
    let mut members = BTreeMap::new();
    for change in &plan.changes {
        let ticket = change.ticket.clone();
        plan.delivery
            .ticket_delivery
            .push(delivery::TicketDelivery {
                ticket: ticket.clone(),
                delivers: vec![],
                needs: vec![],
            });
        members.insert(
            ticket.clone(),
            Member {
                case: Case {
                    program: "p".into(),
                    ticket: ticket.clone(),
                    revision: 3,
                    epoch: 1,
                },
                verification: id(&ticket),
                tracker: id(&format!("tracker-{ticket}")),
                blockers: BTreeMap::new(),
                layer: 1,
            },
        );
    }
    let current = Some(Predecessor {
        program: "p".into(),
        revision: 4,
        e029: id("prior"),
        holds: BTreeMap::from([(id("due"), id("authorized release"))]),
        outcomes: BTreeMap::from([(members["T-1"].case.clone(), id("cancelled"))]),
        consumed: BTreeMap::from([(id("grant"), id("spent"))]),
    });
    let passed = Candidate {
        program: "p".into(),
        revision: 5,
        plan: plan.clone(),
        members,
        layers: BTreeMap::from([(1, "team".into())]),
    };
    let request = Request {
        operation: id("commit"),
        controller: id("controller"),
        candidate: passed.clone(),
        e325: id("pass"),
        expected: current.clone(),
    };
    (
        plan,
        Fixture {
            request,
            current,
            passed,
            sealed: None,
            commits: 0,
        },
    )
}

#[test]
#[trace("FR-097-AC-11", "FR-097-AC-13")]
fn governing_compares_the_entire_predecessor_and_replays_its_disposition() {
    let (plan, mut owner) = fixture();
    let previous = owner.current.clone().unwrap();
    owner.current.as_mut().unwrap().consumed.clear();
    assert_eq!(publish(&plan, &mut owner), Err(Hold::Stale));
    owner.current = Some(previous.clone());
    let Decision::Commit(receipt) = publish(&plan, &mut owner).unwrap() else {
        panic!()
    };
    assert_eq!(receipt.superseded, Some(previous.e029));
    let installed = owner.current.as_ref().unwrap();
    assert_eq!(installed.holds, previous.holds);
    assert_eq!(installed.outcomes, previous.outcomes);
    assert_eq!(installed.consumed, previous.consumed);
    owner.passed.members.clear();
    assert_eq!(
        publish(&Plan::default(), &mut owner),
        Ok(Decision::Replay(receipt))
    );
    owner.request.candidate.revision += 1;
    assert_eq!(publish(&plan, &mut owner), Err(Hold::Conflict));
    assert_eq!(owner.commits, 1);
}

#[test]
#[trace("FR-097-AC-11", "FR-097-AC-13")]
fn governing_never_promotes_an_edit_or_unverified_declaration() {
    let (mut plan, mut owner) = fixture();
    assert!(pending(&plan).unwrap().contains("planning-controller"));
    owner.passed.plan.changes.reverse();
    assert_eq!(publish(&plan, &mut owner), Err(Hold::Stale));
    plan.delivery.ticket_delivery.pop();
    owner.request.candidate.plan = plan.clone();
    owner.passed = owner.request.candidate.clone();
    assert!(matches!(
        publish(&plan, &mut owner),
        Err(Hold::Unverified(_))
    ));
    assert_eq!(owner.commits, 0);
}

#[test]
#[trace("FR-097-AC-11")]
fn missing_edges_cannot_hide_batch_radius_or_tracker_waits() {
    let (_, f) = fixture();
    let mut candidate = f.passed.clone();
    assert!(candidate.valid());
    let mut second = candidate.plan.batches[0].clone();
    second.name = "B-2".into();
    second.members = vec!["T-3".into()];
    second.waits_on = vec!["B-1".into()];
    candidate.plan.batches.push(second);
    assert!(!candidate.valid());
    assert!(pending(&candidate.plan).unwrap().contains("typed coverage"));
    candidate = f.passed.clone();
    candidate
        .members
        .get_mut("T-1")
        .unwrap()
        .blockers
        .insert("E001-link".into(), "T-3".into());
    assert!(!candidate.valid());
    candidate = f.passed;
    candidate.plan.changes[0].radius =
        Some(serde_json::from_value(serde_json::json!({"depends_on":["T-3"]})).unwrap());
    assert!(!candidate.valid());
}
