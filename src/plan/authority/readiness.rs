// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M04 owner lookup. The controller may request a decision, while ordinary
//! plan and forecast readers can only project its original protected result.
use super::*;
use crate::plan::{
    delivery::{DependencyEdge, edges},
    document::Plan,
};
use ix_trace_rs::implements;

/// Stable identity across M04 and M06 delivery of the same cause. An ingress
/// route, attempted outcome or retry is never an identity component.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Key {
    cause: Original,
    program: String,
    ticket: String,
    revision: u64,
    governing: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Request {
    key: Key,
    occurred_at: i64,
    operation: Original,
    edge: DependencyEdge,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Direction {
    HoldSet,
    Gain,
    BlockerChange,
    QuoinRetirement {
        event: Original,
        retirement: Original,
        formerly_approved: Original,
        disposition: String,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Planned,
    Ready,
    Other,
}
#[derive(Clone, Debug, Eq, PartialEq)]
enum Rules {
    AllTrue,
    NamedFalse(String),
    Unknown,
}
#[derive(Clone, Debug, Eq, PartialEq)]
enum Coverage {
    StillApproved(Original),
    Successor(Original),
    NoSuccessor(Original),
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Cut {
    request: Request,
    owner: Original,
    cause: Direction,
    governing: Original,
    members: BTreeMap<String, Case>,
    phase: Phase,
    rules: Rules,
    design: Option<(Original, Coverage)>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
enum ResultKind {
    Gain,
    Loss(String),
    Unchanged,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Receipt {
    cut: Cut,
    result: ResultKind,
    receipt: Original,
    outbox: Option<Original>,
}

impl Cut {
    #[implements("FR-097-AC-11", "FR-098-AC-8")]
    fn select(&self) -> Result<ResultKind, Hold> {
        let key = &self.request.key;
        let edge = &self.request.edge;
        let unresolved = Hold::Unverified("M04 governing membership and M06 case revision");
        if !key.cause.valid()
            || !self.request.operation.valid()
            || !self.owner.valid()
            || !self.governing.valid()
            || key.governing == 0
            || self.request.occurred_at < 0
            || key.ticket != edge.waiting_task.id
            || key.revision != edge.waiting_task.revision
        {
            return Err(unresolved);
        }
        for task in std::iter::once(&edge.waiting_task).chain(edge.producing_task.iter()) {
            let case = self.members.get(&task.id).ok_or(unresolved)?;
            if !case.valid()
                || case.program != key.program
                || case.ticket != task.id
                || case.revision != task.revision
            {
                return Err(Hold::Stale);
            }
        }
        if let Direction::QuoinRetirement {
            event,
            retirement,
            formerly_approved,
            disposition,
        } = &self.cause
        {
            let missing = Hold::Unverified("M02 original E020 and M06 governing design coverage");
            if event != &key.cause
                || !retirement.valid()
                || !formerly_approved.valid()
                || disposition.trim().is_empty()
            {
                return Err(missing);
            }
            let (pinned, coverage) = self.design.as_ref().ok_or(missing)?;
            if pinned != formerly_approved {
                return Err(missing);
            }
            if self.phase != Phase::Ready {
                return Ok(ResultKind::Unchanged);
            }
            return match coverage {
                Coverage::StillApproved(read) | Coverage::Successor(read) if read.valid() => {
                    Ok(ResultKind::Unchanged)
                }
                Coverage::NoSuccessor(read)
                    if read.valid()
                        && self.rules == Rules::NamedFalse("governing_design".into()) =>
                {
                    Ok(ResultKind::Loss("governing_design".into()))
                }
                _ => Err(missing),
            };
        }
        match (&self.phase, &self.cause, &self.rules) {
            (Phase::Other, _, _)
            | (Phase::Planned, Direction::HoldSet, _)
            | (Phase::Ready, Direction::Gain, _) => Ok(ResultKind::Unchanged),
            (_, _, Rules::Unknown) => Err(Hold::Unverified("M06 applicable G06-start proof")),
            (Phase::Planned, _, Rules::AllTrue) => Ok(ResultKind::Gain),
            (Phase::Ready, _, Rules::NamedFalse(rule)) if !rule.trim().is_empty() => {
                Ok(ResultKind::Loss(rule.clone()))
            }
            (_, _, Rules::NamedFalse(rule)) if rule.trim().is_empty() => {
                Err(Hold::Unverified("M06 named prerequisite"))
            }
            _ => Ok(ResultKind::Unchanged),
        }
    }
}

impl Receipt {
    fn project(&self, request: &Request) -> Result<&ResultKind, Hold> {
        if &self.cut.request != request
            || !self.receipt.valid()
            || self.result != self.cut.select()?
        {
            return Err(Hold::Conflict);
        }
        match (&self.result, &self.outbox) {
            (ResultKind::Unchanged, None) => Ok(&self.result),
            (ResultKind::Gain | ResultKind::Loss(_), Some(event))
                if event.valid() && *event != self.receipt =>
            {
                Ok(&self.result)
            }
            _ => Err(Hold::Conflict),
        }
    }
}

/// The single M04 transaction compares the owner, governing revision,
/// membership, case state and proof before recording the receipt and outbox.
trait Owner {
    fn resolve(&self, plan: &Plan, edge: &DependencyEdge) -> Result<Request, Hold>;
    fn original(&self, key: &Key) -> Result<Option<Receipt>, Hold>;
    fn current(&self, request: &Request) -> Result<Cut, Hold>;
    fn compare_publish(&mut self, cut: Cut, decision: ResultKind) -> Result<Receipt, Hold>;
}

struct Unenrolled;
impl Owner for Unenrolled {
    fn resolve(&self, _: &Plan, _: &DependencyEdge) -> Result<Request, Hold> {
        Err(Hold::Unverified(
            "M04 affected case, governing revision and original cause",
        ))
    }
    fn original(&self, _: &Key) -> Result<Option<Receipt>, Hold> {
        Err(Hold::Unverified("M04 original disposition"))
    }
    fn current(&self, _: &Request) -> Result<Cut, Hold> {
        Err(Hold::Unverified("M06 current prerequisites"))
    }
    fn compare_publish(&mut self, _: Cut, _: ResultKind) -> Result<Receipt, Hold> {
        Err(Hold::Unverified("M04 protected compare and publication"))
    }
}

fn route(
    plan: &Plan,
    edge: &DependencyEdge,
    owner: &mut impl Owner,
    controller: bool,
) -> Result<Decision<Receipt>, Hold> {
    let request = owner.resolve(plan, edge)?;
    if request.edge != *edge {
        return Err(Hold::Conflict);
    }
    if let Some(prior) = owner.original(&request.key)? {
        prior.project(&request)?;
        return Ok(Decision::Replay(prior));
    }
    if !controller {
        return Err(Hold::Unverified("M04 original readiness decision"));
    }
    if !edges::valid(plan, edge) || !crate::plan::delivery::anchored(plan) {
        return Err(Hold::Unverified(
            "M04 typed dependency endpoints and ticket declarations",
        ));
    }
    let cut = owner.current(&request)?;
    if cut.request != request {
        return Err(Hold::Stale);
    }
    let decision = cut.select()?;
    let result = owner.compare_publish(cut.clone(), decision)?;
    if result.cut != cut {
        return Err(Hold::Conflict);
    }
    result.project(&request)?;
    Ok(Decision::Commit(result))
}

/// Ordinary callers cannot provide their own cause, terminal evidence, case
/// revision, outbox or approval. A proposed dependency therefore holds until
/// the protected original reader is enrolled.
pub(crate) fn unresolved(plan: &Plan, edge: &DependencyEdge) -> Option<&'static str> {
    match route(plan, edge, &mut Unenrolled, false) {
        Ok(Decision::Replay(receipt)) if receipt.result == ResultKind::Gain => None,
        Err(Hold::Unverified(reason)) => Some(reason),
        _ => Some("M04 dependency not verified ready"),
    }
}

#[implements("FR-097-AC-11")]
pub(crate) fn reassess(plan: &Plan) -> Vec<(String, String)> {
    let mut owner = Unenrolled;
    plan.delivery
        .dependency_edges
        .iter()
        .filter_map(|edge| {
            let hold = route(plan, edge, &mut owner, true).err()?;
            Some((
                edge.waiting_task.id.clone(),
                format!("{} requires {hold:?}", edge.id),
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests;
