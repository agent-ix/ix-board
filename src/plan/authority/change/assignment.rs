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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offered_issue: Option<Original>,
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
            offered_issue: None,
        })
    }

    #[implements("FR-1584-AC-6")]
    pub(in crate::plan::authority) fn offered(
        case: &Case,
        lane: &str,
        spend: &grant::Spend,
        member: &Member,
        issue: &Original,
    ) -> Result<Self, Hold> {
        let mut request = Self::new(case, lane, spend, member)?;
        request.key = journal::key("E039", &(case, lane, spend, member, issue))?;
        request.offered_issue = Some(issue.clone());
        Ok(request)
    }

    pub(in crate::plan::authority) fn retained_spend(&self) -> &grant::Spend {
        &self.spend
    }

    pub(in crate::plan::authority) fn offered_issue(&self) -> Option<&Original> {
        self.offered_issue.as_ref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Outcome {
    request: Request,
    successor: Option<Case>,
    status: Status,
}

impl Outcome {
    pub(in crate::plan::authority) fn uses_handoff_codec(&self) -> bool {
        self.request.offered_issue.is_some()
    }
}

/// Exact M06-T31-03 observation and its authenticated tracker source.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct PrematureClosure {
    pub(in crate::plan::authority) current: Case,
    pub(in crate::plan::authority) prior: Original,
    pub(in crate::plan::authority) tracker_receipt: Original,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(in crate::plan::authority) investigation: Option<Box<coordination::divergence::Request>>,
}

/// An Assigned-to-Assigned owner revision preserves the assignment epoch.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct Revision {
    event: Original,
    before: PrematureClosure,
    successor: Case,
    tracker: Original,
    incomplete_delivery: Original,
    divergence: Original,
    reconciliation: Original,
}

impl Revision {
    pub(in crate::plan::authority) fn custody(&self) -> (&Original, &Original, &Case) {
        (&self.divergence, &self.reconciliation, &self.successor)
    }
}

/// Commit the exact M06 premature-closure disposition before it can supply
/// current case evidence. The independently qualified delivery comparison
/// authorizes reconciliation, while case state and epoch stay Assigned.
#[implements("FR-1584-AC-5", "FR-1593-AC-1", "FR-1593-AC-3", "FR-1593-AC-4")]
pub(in crate::plan::authority) fn retain_closure(
    j: &mut Journal<'_>,
    op: &Original,
    request: PrematureClosure,
) -> Result<(), Hold> {
    if let Some(original) = coordination::change_revisions(&j.rows).find(|r| r.event == *op) {
        return if original.before == request {
            Ok(())
        } else {
            Err(Hold::Conflict)
        };
    }
    let (current, prior) = current_case(j, &request.current)?;
    if op.issuer != "E205"
        || !op.valid()
        || current != request.current
        || prior != request.prior
        || request.tracker_receipt.issuer != "Linear"
        || !request.tracker_receipt.valid()
    {
        return Err(Hold::Unverified("M06 exact scoped premature closure"));
    }
    let tracker = coordination::ingress::require(j, "Case", &(op, &request))?;
    let incomplete_delivery = coordination::ingress::require(
        j,
        "Reconciliation",
        &("M06-T31-03.incomplete_delivery", op, &request),
    )?;
    let successor = Case {
        revision: current.revision.checked_add(1).ok_or(Hold::Stale)?,
        ..current
    };
    let divergence = coordination::divergence::prepare_change(j, op, &request, &successor)?;
    let (occurrence, investigation) = divergence.identities();
    let revision = Revision {
        event: op.clone(),
        before: request,
        successor,
        tracker,
        incomplete_delivery,
        divergence: occurrence,
        reconciliation: investigation,
    };
    coordination::change_with_divergence(j, op, revision, divergence)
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

#[implements("FR-1572-AC-2", "FR-1572-AC-5", "FR-1584-AC-6")]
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
    let offered = req.offered_issue.is_some();
    if !assignment::issued_change(&j.rows, req)
        || (offered && !transfer)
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
            if offered {
                &spend.claim.lane
            } else {
                &req.lane
            },
        )
        || !offered && req.binding.epoch != spend.epoch
        || req.binding.eligibility.issuer != "E038"
        || req.binding.change.as_ref() != Some(&(case.clone(), spend.claim.clone()))
    {
        return Err(Hold::Unverified(
            "M06 original issuance, readiness or joint grant",
        ));
    }
    if !offered {
        spend.claim.qualify(&j.program, &j.rows)?;
    }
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
            epoch: req.binding.epoch,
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
    let (case, _) = historical(j, req)?;
    let (current, _) = current_case(j, &case)?;
    if current != case {
        return Err(Hold::Stale);
    }
    Ok(case)
}

/// Read the original committed E039 result independently of current case state.
pub(in crate::plan::authority) fn historical(
    j: &Journal<'_>,
    req: &Request,
) -> Result<(Case, Original), Hold> {
    let outcome = original(j, req)?.ok_or(Hold::Unverified("M06 original E039"))?;
    let case = outcome.successor.as_ref().ok_or(Hold::Refused("M06-T06"))?;
    if case.revision != req.predecessor.revision.checked_add(1).ok_or(Hold::Stale)?
        || case.epoch != req.binding.epoch
        || outcome.status.state != "Assigned"
        || outcome.status.lane.as_deref() != Some(&req.lane)
    {
        return Err(Hold::Stale);
    }
    Ok((case.clone(), req.key.clone()))
}

/// Read the exact current M06 revision on the same Board journal cut.
#[implements("FR-1584-AC-5")]
pub(in crate::plan::authority) fn current_case(
    j: &Journal<'_>,
    expected: &Case,
) -> Result<(Case, Original), Hold> {
    let outcome = coordination::change_outcomes(&j.rows)
        .rev()
        .find(|o| o.request.predecessor.ticket == expected.ticket)
        .ok_or(Hold::Unverified("M06 current case"))?;
    let observed = outcome.successor.as_ref().ok_or(Hold::Stale)?;
    if observed.program != expected.program
        || observed.epoch != expected.epoch
        || j.program
            .scope()
            .plan
            .change(&observed.ticket)
            .is_none_or(|change| change.status != outcome.status)
    {
        return Err(Hold::Unverified("exact M06 current case"));
    }
    if let Some(current) = coordination::change_revisions(&j.rows)
        .rev()
        .find(|revision| {
            revision.successor.ticket == observed.ticket
                && revision.successor.program == observed.program
                && revision.successor.epoch == observed.epoch
                && revision.successor.revision > observed.revision
        })
    {
        return Ok((current.successor.clone(), current.event.clone()));
    }
    Ok((observed.clone(), outcome.request.key.clone()))
}
