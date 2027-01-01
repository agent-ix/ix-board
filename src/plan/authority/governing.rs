// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M04-CommitGoverningPlan. An ordinary plan edit is never an E029.
//! The owner supplies both the original request and a separately read E325.

use super::*;
use crate::plan::{delivery, document::Plan};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Member {
    case: Case,
    layer: u64,
    verification: Original,
    /// E001 observation for this exact member, including an explicit empty set.
    tracker: Original,
    blockers: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Candidate {
    program: String,
    revision: u64,
    plan: Plan,
    members: BTreeMap<String, Member>,
    layers: BTreeMap<u64, String>,
}

impl Candidate {
    fn valid(&self) -> bool {
        let plan = &self.plan;
        self.revision > 0
            && !self.members.is_empty()
            && self.members.len() == plan.changes.len()
            && plan.changes.iter().all(|change| {
                self.members.get(&change.ticket).is_some_and(|m| {
                    m.case.valid()
                        && m.case.ticket == change.ticket
                        && m.case.program == self.program
                        && m.verification.valid()
                        && m.tracker.valid()
                        && m.blockers.iter().all(|(reference, producer)| {
                            plan.delivery.dependency_edges.iter().any(|edge| {
                                edge.waiting_task.id == change.ticket
                                    && edge.producing_task.as_ref().is_some_and(|p| p.id == *producer)
                                    && matches!(&edge.source, crate::factory::model::dependency::EdgeSource::Tracker { reference: r } if reference == r)
                            })
                        })
                        && self.layers.contains_key(&m.layer)
                })
            })
            && self.layers.values().all(|owner| !owner.trim().is_empty())
            && delivery::valid_candidate(plan)
            && plan.delivery.dependency_edges.iter().all(|edge| {
                let Some(waiter) = self.members.get(&edge.waiting_task.id) else {
                    return false;
                };
                if let crate::factory::model::dependency::EdgeSource::Tracker { reference } = &edge.source
                    && waiter.blockers.get(reference) != edge.producing_task.as_ref().map(|t| &t.id)
                {
                    return false;
                }
                waiter.case.revision == edge.waiting_task.revision
                    && edge.producing_task.as_ref().is_none_or(|task| {
                        self.members.get(&task.id).is_some_and(|p| {
                            p.case.revision == task.revision && p.layer <= waiter.layer
                        })
                    })
            })
    }
}

/// Only Committed (empty holds) or Held predecessors are available from
/// this port. Preserve the original hold, outcome and spend references even
/// when a subsequent edit reorders work.
#[derive(Clone, Debug, Eq, PartialEq)]
struct Predecessor {
    program: String,
    revision: u64,
    e029: Original,
    holds: BTreeMap<Original, Original>,
    outcomes: BTreeMap<Case, Original>,
    consumed: BTreeMap<Original, Original>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Request {
    operation: Original,
    controller: Original,
    candidate: Candidate,
    e325: Original,
    expected: Option<Predecessor>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Receipt {
    request: Request,
    e029: Original,
    superseded: Option<Original>,
}

impl Receipt {
    /// T08/T13 may read this original pair, never a proposal or an E031
    /// correlated only by a revision number.
    fn project(&self, request: &Request) -> Result<(), Hold> {
        if self.request != *request
            || !self.e029.valid()
            || self.superseded.as_ref() != request.expected.as_ref().map(|p| &p.e029)
            || self.superseded.as_ref() == Some(&self.e029)
        {
            return Err(Hold::Conflict);
        }
        Ok(())
    }
}

trait Owner {
    fn request(&self, plan: &Plan) -> Result<Request, Hold>;
    fn original(&self, operation: &Original) -> Result<Option<Receipt>, Hold>;
    fn passing_validation(&self, e325: &Original) -> Result<Candidate, Hold>;
    /// Atomically compare the controller, passing validation, complete
    /// candidate and predecessor. Copy all retained records and seal E029
    /// with the predecessor disposition before exposing either result.
    fn compare_publish(&mut self, request: &Request) -> Result<Receipt, Hold>;
}

#[implements("FR-097-AC-11", "FR-097-AC-13")]
fn publish(plan: &Plan, owner: &mut impl Owner) -> Result<Decision<Receipt>, Hold> {
    let request = owner.request(plan)?;
    if !request.operation.valid() || !request.controller.valid() {
        return Err(Hold::Unverified("M04 authorized planning controller"));
    }
    if let Some(prior) = owner.original(&request.operation)? {
        prior.project(&request)?;
        return Ok(Decision::Replay(prior));
    }
    let candidate = &request.candidate;
    if !request.e325.valid() || !candidate.valid() {
        return Err(Hold::Unverified(
            "M04 validated membership, layers and delivery declarations",
        ));
    }
    if &candidate.plan != plan || owner.passing_validation(&request.e325)? != *candidate {
        return Err(Hold::Stale);
    }
    if let Some(p) = &request.expected {
        if p.program != candidate.program
            || p.revision == 0
            || p.revision >= candidate.revision
            || !p.e029.valid()
            || !p
                .holds
                .iter()
                .chain(&p.consumed)
                .all(|(a, b)| a.valid() && b.valid())
            || !p
                .outcomes
                .iter()
                .all(|(case, id)| case.valid() && case.program == p.program && id.valid())
        {
            return Err(Hold::Stale);
        }
    }
    let receipt = owner.compare_publish(&request)?;
    receipt.project(&request)?;
    Ok(Decision::Commit(receipt))
}

struct Unenrolled;
impl Owner for Unenrolled {
    fn request(&self, _: &Plan) -> Result<Request, Hold> {
        Err(Hold::Unverified(
            "M04 original planning-controller commit request",
        ))
    }
    fn original(&self, _: &Original) -> Result<Option<Receipt>, Hold> {
        Err(Hold::Unverified("M04 original E029"))
    }
    fn passing_validation(&self, _: &Original) -> Result<Candidate, Hold> {
        Err(Hold::Unverified("M04 passing E325"))
    }
    fn compare_publish(&mut self, _: &Request) -> Result<Receipt, Hold> {
        Err(Hold::Unverified("M04 protected predecessor compare"))
    }
}

pub(crate) fn pending(plan: &Plan) -> Option<String> {
    if plan.delivery.ticket_delivery.is_empty() {
        return None;
    }
    if !delivery::valid_candidate(plan) {
        return Some("M04 requires an acyclic delivery plan with exact declarations, owners and typed coverage of every declared dependency before E325".into());
    }
    publish(plan, &mut Unenrolled)
        .err()
        .map(|hold| format!("governing revision requires {hold:?}"))
}

#[cfg(test)]
mod tests;

mod route;
#[cfg(test)]
pub(super) use route::finish;
#[cfg(test)]
pub(crate) use route::installed;
pub(crate) use route::{Record, controller};
pub(super) use route::{covers_edges, includes};
pub(in crate::plan::authority) use route::{is_admission_order, planned_member};
