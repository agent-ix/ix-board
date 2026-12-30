// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Protected declared-case closure following independent tracker readback.

use crate::lead::{
    declared_lane::evaluate_case,
    declared_policy::{EffectResult, Owner, Resolution},
};

use super::*;

impl CaseStore {
    #[ix_trace_rs::implements("FR-057-AC-27")]
    pub(crate) fn close_exact_case(
        &mut self,
        policy: &Policy,
        case: &CaseRecord,
        caller: &str,
        mut check_authority: impl FnMut() -> Result<(), String>,
        confirm_tracker: impl FnOnce() -> Result<i64, String>,
    ) -> Result<CaseRecord, String> {
        if !caller.eq_ignore_ascii_case(&case.lane) {
            return Err("case closure requires the verified assigned code lead".into());
        }
        if case.state == "Closed"
            && case.transition.operation == "close"
            && case.facts.get("close_evidence_verified") == Some(&Some(true))
            && case.facts.get("registered_resume_settled") == Some(&Some(true))
            && verified_merge_for_case(case).is_some()
        {
            check_authority()?;
            return Ok(case.clone());
        }
        let decision = evaluate_case(policy, case, None).map_err(|error| error.to_string())?;
        if decision.resolution != Resolution::Matched
            || decision.effect.result != EffectResult::Move
            || decision.effect.operation.as_deref() != Some("close")
            || decision.effect.owner != Some(Owner::CodeLead)
            || policy
                .canonical_transition(&case.state, "close", "Closed")
                .is_none()
            || verified_merge_for_case(case).is_none()
            || case.facts.get("registered_resume_settled") == Some(&Some(false))
        {
            return Err("the current exact case has no verified declared close move".into());
        }
        self.append_case_revision(case, || {
            check_authority()?;
            let at_ms = confirm_tracker()?;
            check_authority()?;
            if at_ms < case.transition.at_ms {
                return Err("verified tracker close observation predates the case revision".into());
            }
            let mut next = case.clone();
            next.state = "Closed".into();
            next.facts
                .insert("close_evidence_verified".into(), Some(true));
            next.facts
                .insert("registered_resume_settled".into(), Some(true));
            let mut evidence = case.transition.evidence.clone();
            evidence.push(format!("linear-close:{}", case.ticket));
            next.transition = CaseTransition {
                operation: "close".into(),
                from: case.state.clone(),
                to: next.state.clone(),
                actor: caller.into(),
                evidence,
                at_ms,
            };
            Ok(next)
        })
    }
}
