// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::*;
use ix_trace_rs::trace;
use serde_json::json;

fn id(name: &str) -> Original {
    Original {
        issuer: "independent-owner".into(),
        id: name.into(),
    }
}
struct Fixture {
    cut: Cut,
    records: BTreeMap<Key, Receipt>,
    compares: usize,
}
impl Owner for Fixture {
    fn resolve(&self, _: &Plan, _: &DependencyEdge) -> Result<Request, Hold> {
        Ok(self.cut.request.clone())
    }
    fn original(&self, key: &Key) -> Result<Option<Receipt>, Hold> {
        Ok(self.records.get(key).cloned())
    }
    fn current(&self, _: &Request) -> Result<Cut, Hold> {
        Ok(self.cut.clone())
    }
    fn compare_publish(&mut self, cut: Cut, result: ResultKind) -> Result<Receipt, Hold> {
        self.compares += 1;
        if self.cut != cut || self.records.contains_key(&cut.request.key) {
            return Err(Hold::Stale);
        }
        let outbox = match result {
            ResultKind::Gain => Some(id("E038")),
            ResultKind::Loss(_) => Some(id("E329")),
            ResultKind::Unchanged => None,
        };
        let row = Receipt {
            cut,
            result,
            receipt: id("original"),
            outbox,
        };
        self.records
            .insert(row.cut.request.key.clone(), row.clone());
        Ok(row)
    }
}
fn fixture() -> (Plan, Fixture) {
    let mut plan = crate::factory::tests::plan();
    let ticket = plan.changes[0].ticket.clone();
    let edge:DependencyEdge=serde_json::from_value(json!({"id":"approval","source":{"type":"plan"},
        "waiting_task":{"kind":"change","id":ticket,"revision":3},
        "why":{"kind":"decision","kind_revision":1,"subject":{"decision":"d","disposition":"approved"}}})).unwrap();
    plan.delivery.dependency_edges.push(edge.clone());
    plan.delivery.ticket_delivery = plan
        .changes
        .iter()
        .map(|change| crate::plan::delivery::TicketDelivery {
            ticket: change.ticket.clone(),
            delivers: vec![],
            needs: vec![],
        })
        .collect();
    let key = Key {
        cause: id("E020"),
        program: "p".into(),
        ticket: ticket.clone(),
        revision: 3,
        governing: 9,
    };
    let request = Request {
        key,
        occurred_at: 7,
        operation: id("retirement-operation"),
        edge,
    };
    let members = BTreeMap::from([(
        ticket.clone(),
        Case {
            program: "p".into(),
            ticket,
            revision: 3,
            epoch: 1,
        },
    )]);
    let cut = Cut {
        request,
        owner: id("controller"),
        governing: id("E029"),
        members,
        cause: Direction::QuoinRetirement {
            event: id("E020"),
            retirement: id("M02 receipt"),
            formerly_approved: id("design-1"),
            disposition: "retired".into(),
        },
        phase: Phase::Ready,
        rules: Rules::NamedFalse("governing_design".into()),
        design: Some((id("design-1"), Coverage::NoSuccessor(id("lookup")))),
    };
    (
        plan,
        Fixture {
            cut,
            records: BTreeMap::new(),
            compares: 0,
        },
    )
}

#[test]
#[trace("FR-097-AC-11", "FR-098-AC-8")]
fn readiness_reuses_original_case_revision_and_trigger_without_republishing() {
    let (plan, mut owner) = fixture();
    let edge = &plan.delivery.dependency_edges[0];
    let mut missing = plan.clone();
    missing.delivery.ticket_delivery.clear();
    assert!(matches!(
        route(&missing, edge, &mut owner, true),
        Err(Hold::Unverified(_))
    ));
    let Decision::Commit(original) = route(&plan, edge, &mut owner, true).unwrap() else {
        panic!()
    };
    assert_eq!(original.outbox, Some(id("E329")));
    assert_eq!(
        route(&missing, edge, &mut owner, true),
        Ok(Decision::Replay(original.clone()))
    );
    owner.cut.phase = Phase::Other;
    owner.cut.rules = Rules::Unknown;
    owner.cut.design = None;
    assert_eq!(
        route(&plan, edge, &mut owner, false),
        Ok(Decision::Replay(original.clone()))
    );
    assert_eq!(
        route(&plan, edge, &mut owner, true),
        Ok(Decision::Replay(original))
    );
    owner.cut.request.occurred_at += 1;
    assert_eq!(route(&plan, edge, &mut owner, true), Err(Hold::Conflict));
    owner.cut.request.key.revision += 1;
    assert!(route(&plan, edge, &mut owner, true).is_err());
    assert_eq!(owner.compares, 1);
}

#[test]
#[trace("FR-097-AC-11")]
fn readiness_retirement_never_infers_loss_from_unknown_successor_or_unrelated_rule() {
    let (_, mut owner) = fixture();
    owner.cut.rules = Rules::NamedFalse("other".into());
    assert!(owner.cut.select().is_err());
    for proof in [
        Coverage::Successor(id("independent successor")),
        Coverage::StillApproved(id("scope")),
    ] {
        owner.cut.design = Some((id("design-1"), proof));
        assert_eq!(owner.cut.select(), Ok(ResultKind::Unchanged));
    }
    owner.cut.design = None;
    assert!(owner.cut.select().is_err());
    owner.cut.phase = Phase::Planned;
    owner.cut.cause = Direction::HoldSet;
    owner.cut.rules = Rules::AllTrue;
    assert_eq!(owner.cut.select(), Ok(ResultKind::Unchanged));
    for cause in [Direction::BlockerChange, Direction::Gain] {
        owner.cut.cause = cause;
        assert_eq!(owner.cut.select(), Ok(ResultKind::Gain));
    }
}
