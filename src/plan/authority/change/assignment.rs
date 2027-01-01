// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Original E039 delivery and M06-T05 acceptance share one idempotency
//! key. A rejection is an original diagnostic and never unwinds M05.
use super::super::coordination::{
    self,
    assignment::{self, Member},
};
use super::*;
use ix_trace_rs::implements;
use journal::Journal;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Request {
    key: Original,
    predecessor: Case,
    lane: String,
    spend: grant::Spend,
    binding: Member,
}
impl Request {
    pub(in crate::plan::authority) fn ticket(&self) -> &str {
        &self.predecessor.ticket
    }
    #[implements("FR-1572-AC-2", "FR-1572-AC-5")]
    pub(in crate::plan::authority) fn new(
        case: &Case,
        lane: &str,
        spend: &grant::Spend,
        member: &Member,
    ) -> Result<Self, Hold> {
        Ok(Self {
            key: journal::key("E039", &(case, lane, spend, member))?,
            predecessor: case.clone(),
            lane: lane.into(),
            spend: spend.clone(),
            binding: member.clone(),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Outcome {
    request: Request,
    successor: Option<Case>,
    status: Status,
}

#[implements("FR-1572-AC-2", "FR-1572-AC-5")]
fn original<'a>(j: &'a Journal<'_>, req: &Request) -> Result<Option<&'a Outcome>, Hold> {
    let mut matches = coordination::change_outcomes(&j.rows).filter(|o| o.request.key == req.key);
    let found = matches.next();
    if matches.next().is_some() || found.is_some_and(|o| o.request != *req) {
        return Err(Hold::Conflict);
    }
    Ok(found)
}

#[implements("FR-1572-AC-2", "FR-1572-AC-5")]
pub(in crate::plan::authority) fn apply(j: &mut Journal<'_>, req: &Request) -> Result<(), Hold> {
    if let Some(result) = original(j, req)? {
        return if result.successor.is_some() {
            Ok(())
        } else {
            Err(Hold::Refused("M06-T06"))
        };
    }
    let case = &req.predecessor;
    let spend = &req.spend;
    let grant = &spend.claim.grant;
    let plan = &j.program.scope().plan;
    let transfer = assignment::transfer_predecessor(j, req, case)?;
    if !assignment::issued_change(&j.rows, req)
        || (!transfer && !governing::includes(&j.rows, &grant.plan, case))
        || !governing::covers_edges(&j.rows, &grant.plan, plan)?
        || !grant::spent(
            &j.rows,
            &case.ticket,
            spend.epoch,
            &spend.assignment,
            &spend.e036,
            &grant.plan,
            &grant.predecessor,
            &req.lane,
        )
        || req.binding.epoch != spend.epoch
        || req.binding.eligibility.issuer != "E038"
        || req.binding.change.as_ref() != Some(&(case.clone(), spend.claim.clone()))
    {
        return Err(Hold::Unverified(
            "M06 original issuance, readiness or joint grant",
        ));
    }
    spend.claim.qualify(&j.program, &j.rows)?;
    let mut status = plan.change(&case.ticket).ok_or(Hold::Stale)?.status.clone();
    if status.state != (if transfer { "Assigned" } else { "Ready" }) || status.ended {
        return Err(Hold::Stale);
    }
    let allowed = (transfer || status.lane.as_ref().is_none_or(|l| l == &req.lane))
        && status.wait.is_none()
        && !coordination::change_outcomes(&j.rows)
            .any(|o| o.request.predecessor == *case && o.successor.is_some());
    let successor = if allowed {
        status.state = "Assigned".into();
        status.lane = Some(req.lane.clone());
        status.since_ms = crate::work_scope::now_ms();
        Some(Case {
            revision: case.revision.checked_add(1).ok_or(Hold::Stale)?,
            epoch: spend.epoch,
            ..case.clone()
        })
    } else {
        None
    };
    let outcome = Outcome {
        request: req.clone(),
        successor,
        status: status.clone(),
    };
    let fact = coordination::change_fact(&j.program, outcome)?;
    j.commit(&req.key, "E039", fact, |scope, _| {
        if allowed {
            scope
                .plan
                .changes
                .iter_mut()
                .find(|c| c.ticket == case.ticket)
                .ok_or(Hold::Stale)?
                .status = status;
        }
        Ok(vec![])
    })?;
    if allowed {
        Ok(())
    } else {
        Err(Hold::Refused("M06-T06"))
    }
}

#[implements("FR-1572-AC-2", "FR-1572-AC-5")]
pub(in crate::plan::authority) fn successor(j: &Journal<'_>, req: &Request) -> Result<Case, Hold> {
    if !assignment::issued_change(&j.rows, req) {
        return Err(Hold::Stale);
    }
    retained(j, req)
}

/// A transfer fences the old epoch before the owner installs its successor.
/// Only a known prior issue can use this read without current dispatch authority.
pub(in crate::plan::authority) fn retained(j: &Journal<'_>, req: &Request) -> Result<Case, Hold> {
    let outcome = original(j, req)?.ok_or(Hold::Unverified("M06 original E039"))?;
    let case = outcome.successor.as_ref().ok_or(Hold::Refused("M06-T06"))?;
    if case.revision != req.predecessor.revision.checked_add(1).ok_or(Hold::Stale)?
        || case.epoch != req.binding.epoch
        || outcome.status.state != "Assigned"
        || outcome.status.lane.as_deref() != Some(&req.lane)
        || j.program
            .scope()
            .plan
            .change(&case.ticket)
            .is_none_or(|change| change.status != outcome.status)
        || coordination::change_outcomes(&j.rows)
            .rev()
            .find(|o| o.request.predecessor.ticket == case.ticket)
            != Some(outcome)
    {
        return Err(Hold::Stale);
    }
    Ok(case.clone())
}
