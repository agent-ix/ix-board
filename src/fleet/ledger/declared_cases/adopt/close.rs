// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Protected declared-case closure following independent tracker readback.

use super::*;
use crate::tracker::ExactCloseAcknowledgment;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct VerifiedClose {
    attempt: CloseAttempt,
    provider_ack: Option<ExactCloseAcknowledgment>,
    completed_at_ms: i64,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct CloseAttempt {
    case_id: String,
    ticket: String,
    program: String,
    lane: String,
    scope_revision: String,
    assignment_epoch_ms: i64,
    binding: Binding,
    case_revision: u64,
    issue_id: String,
    authorized_at_ms: i64,
    expires_at_ms: i64,
    plan: Option<PlanClose>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlanClose {
    authorization_id: String,
    reconciliation_id: String,
    move_id: String,
    authorized_at_ms: i64,
    expires_at_ms: i64,
}

impl CloseAttempt {
    fn same_case(&self, case: &CaseRecord) -> bool {
        self.case_id == case.case_id
            && self.ticket == case.ticket
            && self.program == case.program
            && self.lane == case.lane
            && self.scope_revision == case.scope_revision
            && self.assignment_epoch_ms == case.assignment_epoch_ms
            && self.binding == case.binding
    }

    fn accepts_ack(&self, ack: &ExactCloseAcknowledgment) -> bool {
        ack.issue_id == self.issue_id
            && ack.ticket == self.ticket
            && (self.authorized_at_ms..self.expires_at_ms).contains(&ack.completed_at_ms)
    }
}

pub(crate) fn verified_close_for_case(case: &CaseRecord) -> bool {
    let Some(verified) = &case.verified_close else {
        return false;
    };
    let attempt = &verified.attempt;
    case.state == "Closed"
        && case.transition.operation == "close"
        && case.transition.from == "Merged"
        && case.transition.to == "Closed"
        && case.facts.get("close_evidence_verified") == Some(&Some(true))
        && case.facts.get("registered_resume_settled") == Some(&Some(true))
        && attempt.same_case(case)
        && attempt.case_revision.checked_add(1) == Some(case.revision)
        && match (&attempt.plan, &verified.provider_ack) {
            (Some(_), None) => true,
            (None, Some(ack)) => {
                attempt.accepts_ack(ack) && ack.completed_at_ms == verified.completed_at_ms
            }
            _ => false,
        }
        && (attempt.authorized_at_ms..attempt.expires_at_ms).contains(&verified.completed_at_ms)
        && verified.completed_at_ms <= case.transition.at_ms
        && verified_merge_for_case(case)
            .is_some_and(|merge| merge.completed_at_ms() <= attempt.authorized_at_ms)
        && crate::tracker::valid_linear_issue_id(&attempt.issue_id)
}

#[cfg(target_os = "linux")]
mod live;
#[cfg(target_os = "linux")]
pub(crate) use live::{CloseSources, planned_close};
