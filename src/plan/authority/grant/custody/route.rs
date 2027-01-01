// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
use super::*;
use crate::{
    fleet::assign::AssignReport, program_registry::ProgramDefinition, program_store::ProgramStore,
};
use journal::{Fact, Journal};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Record(Action);
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
enum Action {
    Claimed(Claim),
    Spent(Spend),
}

#[derive(Eq, PartialEq)]
struct Reservation {
    planner: String,
    project: Original,
    claim: Claim,
}
struct Prepared {
    claim: Claim,
    assignment: Original,
    epoch: u64,
}
trait M12 {
    fn original(
        &self,
        p: &ProgramDefinition,
        ticket: &str,
        lane: &str,
    ) -> Result<Reservation, Hold>;
    fn prepared(&self, claim: &Claim) -> Result<Prepared, Hold>;
    fn report(&self, spent: &Spend) -> Result<AssignReport, Hold>;
}
impl M12 for journal::Unavailable {
    fn original(&self, _: &ProgramDefinition, _: &str, _: &str) -> Result<Reservation, Hold> {
        Err(Hold::Unverified("M12 original reservation"))
    }
    fn prepared(&self, _: &Claim) -> Result<Prepared, Hold> {
        Err(Hold::Unverified("M12 epoch"))
    }
    fn report(&self, _: &Spend) -> Result<AssignReport, Hold> {
        Err(Hold::Unverified("M12 committed assignment report"))
    }
}

#[implements("FR-061-AC-2")]
fn spend(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    actor: &str,
    ticket: &str,
    lane: &str,
    source: &impl M12,
) -> Result<Spend, Hold> {
    let mut j = Journal::open(store, p)?;
    if p.scope().assigner() != Some(actor) || !p.scope().lanes.iter().any(|l| l.address == lane) {
        return Err(Hold::Refused("named assignment roles"));
    }
    let reservation = source.original(p, ticket, lane)?;
    let claim = reservation.claim.clone();
    let grant = &claim.grant;
    let index = p
        .scope()
        .originals
        .as_ref()
        .ok_or(Hold::Unverified("M04 governing commit"))?;
    if reservation.project.issuer != "M03"
        || grant.approval.issuer != "M05"
        || grant.predecessor.issuer != "M04"
        || grant.program != p.name()
        || grant.plan.issuer != "M04"
        || grant.plan.id != index.governing_id()
        || claim.reservation.issuer != "M12"
        || claim.ticket != ticket
        || claim.lane != lane
        || Some(&reservation.planner) != p.scope().planner.as_ref()
        || !reservation.project.valid()
        || !p.scope().scope.as_ref().is_some_and(|s| {
            s.refs.iter().any(|r| {
                r.kind == crate::work_scope::ScopeRefKind::Project && r.id == reservation.project.id
            })
        })
        || grant
            .members
            .iter()
            .any(|t| p.scope().plan.change(t).is_none())
    {
        return Err(Hold::Stale);
    }
    let op = claim.reservation.clone();
    if let Some(Fact::Grant(Record(Action::Spent(old)))) = j.get(&op, "E036") {
        return if old.claim == claim {
            Ok(old.clone())
        } else {
            Err(Hold::Conflict)
        };
    }
    if index.finished() || p.scope().plan.change(ticket).is_none_or(|c| c.status.ended) {
        return Err(Hold::Stale);
    }
    let mut state = State {
        enabled: grant.clone(),
        claim: None,
        spent: BTreeMap::new(),
    };
    let mut prior_approval = false;
    for row in &j.rows {
        let Fact::Grant(Record(action)) = &row.fact else {
            continue;
        };
        match action {
            Action::Claimed(prior)
                if prior.grant.approval == grant.approval
                    || prior.ticket == ticket
                    || prior.lane == lane =>
            {
                state.claim = Some(prior.clone());
            }
            Action::Spent(old) => {
                if state.claim.as_ref() == Some(&old.claim) {
                    state.claim = None
                }
                if old.claim.grant.approval == grant.approval {
                    prior_approval = true;
                    if old.claim.grant != *grant {
                        return Err(Hold::Conflict);
                    }
                    state.spent.insert(old.claim.ticket.clone(), old.clone());
                }
            }
            _ => {}
        }
    }
    match state.reserve(&claim)? {
        Decision::Commit(_) => {
            if !prior_approval && grant.revision != p.revision() {
                return Err(Hold::Stale);
            }
            j.append(
                &op,
                "E035",
                Fact::Grant(Record(Action::Claimed(claim.clone()))),
            )?;
            state.claim = Some(claim.clone());
        }
        Decision::Replay(_)
            if j.get(&op, "E035") == Some(&Fact::Grant(Record(Action::Claimed(claim.clone())))) => {
        }
        _ => return Err(Hold::Conflict),
    }
    // M12 supplies the prepared epoch, not a second commit. The one protected
    // write installs both the assignment identity/epoch and immutable spend.
    let prepared = source.prepared(&claim)?;
    if prepared.claim != claim
        || prepared.assignment.issuer != "M12"
        || source.original(&j.program, ticket, lane)? != reservation
        || j.rows.iter().any(|row|matches!(&row.fact,Fact::Grant(Record(Action::Spent(old))) if old.assignment==prepared.assignment || (old.claim.lane==lane&&old.epoch>=prepared.epoch)))
    {
        return Err(Hold::Conflict);
    }
    let spent = Spend {
        claim,
        assignment: prepared.assignment,
        epoch: prepared.epoch,
        e036: journal::key("M05", &op)?,
    };
    state.consume(&spent)?;
    j.append(
        &op,
        "E036",
        Fact::Grant(Record(Action::Spent(spent.clone()))),
    )?;
    Ok(spent)
}
pub(crate) fn assign(
    store: &mut dyn ProgramStore,
    p: &ProgramDefinition,
    actor: &str,
    ticket: &str,
    lane: &str,
) -> Result<AssignReport, Hold> {
    let source = journal::Unavailable;
    let original = spend(store, p, actor, ticket, lane, &source)?;
    let report = source.report(&original)?;
    if report.lane != lane
        || report.tickets != [ticket]
        || report.sender_addr != actor
        || u64::try_from(report.scope_set_at_ms).ok() != Some(original.epoch)
    {
        return Err(Hold::Conflict);
    }
    Ok(report)
}

pub(crate) fn spent(
    rows: &[journal::Record],
    ticket: &str,
    epoch: u64,
    assignment: &Original,
    receipt: &Original,
    plan: &Original,
    eligible: &Original,
) -> bool {
    rows.iter().any(|row| match &row.fact {
        Fact::Grant(Record(Action::Spent(s))) => {
            s.claim.ticket == ticket
                && s.epoch == epoch
                && s.assignment == *assignment
                && s.e036 == *receipt
                && s.claim.grant.plan == *plan
                && s.claim.grant.predecessor == *eligible
        }
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{program_registry::fetch, program_store::MemoryStore};
    use ix_trace_rs::trace;
    const LANE: &str = "host:work:lane";
    const ACTOR: &str = "host:work:coord";
    struct Later {
        claim: Claim,
        ready: bool,
    }
    fn id(issuer: &str, id: &str) -> Original {
        Original {
            issuer: issuer.into(),
            id: id.into(),
        }
    }
    impl M12 for Later {
        fn original(&self, _: &ProgramDefinition, _: &str, _: &str) -> Result<Reservation, Hold> {
            Ok(Reservation {
                planner: "host:work:planner".into(),
                project: id("M03", "project-id"),
                claim: self.claim.clone(),
            })
        }
        fn prepared(&self, claim: &Claim) -> Result<Prepared, Hold> {
            if !self.ready {
                return Err(Hold::Unverified("M12 pending"));
            }
            Ok(Prepared {
                claim: claim.clone(),
                assignment: id("M12", "assignment"),
                epoch: 2,
            })
        }
        fn report(&self, _: &Spend) -> Result<AssignReport, Hold> {
            Err(Hold::Unverified("relay pending"))
        }
    }
    fn setup() -> (MemoryStore, ProgramDefinition, Later) {
        let (db, p) = governing::installed();
        let grant = Grant {
            program: p.name().into(),
            revision: p.revision(),
            plan: id("M04", p.scope().originals.as_ref().unwrap().governing_id()),
            approval: id("M05", "approval"),
            predecessor: id("M04", "eligible"),
            members: ["T-1".into(), "T-2".into()].into(),
            lanes: [LANE.into()].into(),
        };
        let claim = Claim {
            grant,
            ticket: "T-1".into(),
            lane: LANE.into(),
            reservation: id("M12", "reservation"),
        };
        (db, p, Later { claim, ready: true })
    }
    pub(crate) fn assigned() -> (MemoryStore, ProgramDefinition, Original, Original, Original) {
        let (mut db, p, source) = setup();
        let s = spend(&mut db, &p, ACTOR, "T-1", LANE, &source).unwrap();
        let p = fetch(&mut db, p.name()).unwrap();
        (db, p, s.assignment, s.e036, s.claim.grant.plan)
    }
    #[test]
    #[trace("FR-061-AC-2")]
    fn interrupted_claim_excludes_competitors_and_spends_one_epoch() {
        let (mut db, p, mut source) = setup();
        source.ready = false;
        assert!(spend(&mut db, &p, "other", "T-1", LANE, &source).is_err());
        assert_eq!(
            spend(&mut db, &p, ACTOR, "T-1", LANE, &source),
            Err(Hold::Unverified("M12 pending"))
        );
        let next = fetch(&mut db, p.name()).unwrap();
        assert_eq!(next.revision(), p.revision() + 1);
        source.ready = true;
        source.claim.reservation.id = "competing".into();
        assert_eq!(
            spend(&mut db, &next, ACTOR, "T-1", LANE, &source),
            Err(Hold::Conflict)
        );
        source.claim.reservation.id = "reservation".into();
        db.lose_owner_reply = true;
        let original = spend(&mut db, &next, ACTOR, "T-1", LANE, &source).unwrap();
        let next = fetch(&mut db, p.name()).unwrap();
        assert_eq!(next.revision(), p.revision() + 2);
        assert_eq!(
            spend(&mut db, &next, ACTOR, "T-1", LANE, &source).unwrap(),
            original
        );
        source.claim.reservation.id = "reuse".into();
        assert!(spend(&mut db, &next, ACTOR, "T-1", LANE, &source).is_err());
        let j = Journal::open(&mut db, &next).unwrap();
        assert!(spent(
            &j.rows,
            "T-1",
            2,
            &original.assignment,
            &original.e036,
            &original.claim.grant.plan,
            &original.claim.grant.predecessor
        ));
        assert!(!spent(
            &j.rows,
            "T-1",
            3,
            &original.assignment,
            &original.e036,
            &original.claim.grant.plan,
            &original.claim.grant.predecessor
        ));
    }
}
#[cfg(test)]
pub(crate) use tests::assigned;
