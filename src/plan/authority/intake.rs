// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M01 qualification of the existing-work read and protected filing.

use super::*;
use std::collections::BTreeSet;

#[derive(Default)]
pub(crate) struct Search {
    cursors: BTreeSet<String>,
    complete: bool,
}
impl Search {
    #[implements("FR-068-AC-3")]
    pub(crate) fn page(
        &mut self,
        more: bool,
        cursor: Option<String>,
    ) -> Result<Option<String>, String> {
        if self.complete {
            return Err("page after end of existing-work search".into());
        }
        if !more {
            self.complete = true;
            return Ok(None);
        }
        let next = cursor
            .filter(|c| !c.trim().is_empty() && self.cursors.insert(c.clone()))
            .ok_or("missing or repeated existing-work cursor")?;
        Ok(Some(next))
    }
    pub(crate) fn finish(self) -> Result<(), String> {
        self.complete.then_some(()).ok_or_else(|| {
            "existing-work search reached its page bound before coverage was complete".into()
        })
    }
}

#[allow(dead_code)] // Legacy feedback tracking cannot certify M31 or M69 records.
mod protected {
    use super::*;
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Intake {
        requester: Original,
        request: Original,
        program: String,
        revision: u64,
        planner: Original,
        payload: String,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    enum Existing {
        Matched(Original),
        Absent(Original),
    }

    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Acceptance {
        intake: Intake,
        scope: Original,
        existing: Existing,
        evidence: Original,
        criteria: Original,
        project: Original,
        owner: Original,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Filing {
        accepted: Acceptance,
        operation: Original,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Filed {
        filing: Filing,
        ticket: String,
        tracker: Original,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Uptake {
        created: Filed,
        membership: Original,
        delivered: Original,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    enum Step {
        Declined(String),
        Duplicate(Original),
        Reserve(Filing),
        Reconcile(Original),
        CreateCase(Filed),
        Planned(Uptake),
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    enum Input {
        Decline { by: Original, reason: String },
        Accept(Acceptance),
        Readback(Option<Filed>),
        Plan(Uptake),
    }
    #[implements("FR-068-AC-2", "FR-068-AC-3")]
    fn decide(current: &Intake, step: Option<&Step>, input: &Input) -> Result<Step, Hold> {
        if !current.requester.valid()
            || !current.request.valid()
            || !current.planner.valid()
            || current.program.trim().is_empty()
            || current.payload.trim().is_empty()
            || current.revision == 0
        {
            return Err(Hold::Unverified("M01 requester, subject and planner"));
        }
        match (step, input) {
            (None, Input::Decline { by, reason })
                if *by == current.planner && !reason.trim().is_empty() =>
            {
                Ok(Step::Declined(reason.clone()))
            }
            (None, Input::Accept(accept)) if accept.intake == *current => {
                if let Existing::Matched(original) = &accept.existing
                    && original.valid()
                {
                    return Ok(Step::Duplicate(original.clone()));
                }
                if !matches!(&accept.existing,Existing::Absent(cut) if cut.valid())
                    || [
                        &accept.scope,
                        &accept.evidence,
                        &accept.criteria,
                        &accept.project,
                        &accept.owner,
                    ]
                    .iter()
                    .any(|id| !id.valid())
                {
                    return Err(Hold::Unverified(
                        "M01 existing work, scope, M69 evidence, acceptance, project or owner",
                    ));
                }
                Ok(Step::Reserve(Filing {
                    accepted: accept.clone(),
                    operation: current.request.clone(),
                }))
            }
            (Some(Step::Reserve(filing)), Input::Readback(record))
                if filing.accepted.intake == *current =>
            {
                match record {
                    Some(readback)
                        if readback.filing == *filing
                            && readback.tracker.valid()
                            && !readback.ticket.trim().is_empty() =>
                    {
                        Ok(Step::CreateCase(readback.clone()))
                    }
                    Some(_) => Err(Hold::Conflict),
                    None => Ok(Step::Reconcile(filing.operation.clone())),
                }
            }
            (Some(Step::CreateCase(case)), Input::Plan(uptake))
                if case.filing.accepted.intake == *current
                    && uptake.created == *case
                    && uptake.membership.valid()
                    && uptake.delivered.valid() =>
            {
                Ok(Step::Planned(uptake.clone()))
            }
            _ => Err(Hold::Stale),
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use ix_trace_rs::trace;
        #[test]
        #[trace("FR-068-AC-2", "FR-068-AC-3")]
        fn intake_needs_original_filing_before_case_and_delivered_membership_before_plan() {
            let id = |v: &str| Original {
                issuer: "fixture".into(),
                id: v.into(),
            };
            let current = Intake {
                requester: id("requester"),
                request: id("request"),
                program: "p".into(),
                revision: 1,
                planner: id("planner"),
                payload: "report".into(),
            };
            let mut acceptance = Acceptance {
                intake: current.clone(),
                scope: id("scope"),
                existing: Existing::Matched(id("old")),
                evidence: id(""),
                criteria: id("criteria"),
                project: id("project"),
                owner: id("owner"),
            };
            let ask = |a: &Acceptance| decide(&current, None, &Input::Accept(a.clone()));
            assert_eq!(ask(&acceptance), Ok(Step::Duplicate(id("old"))));
            acceptance.existing = Existing::Absent(id("cut"));
            assert!(ask(&acceptance).is_err());
            acceptance.evidence = id("m69");
            let reserved = ask(&acceptance).unwrap();
            assert_eq!(
                decide(&current, Some(&reserved), &Input::Readback(None)),
                Ok(Step::Reconcile(id("request")))
            );
            let Step::Reserve(filing) = reserved.clone() else {
                panic!()
            };
            let filed = Filed {
                filing,
                ticket: "EX-1".into(),
                tracker: id("tracker"),
            };
            let created = decide(
                &current,
                Some(&reserved),
                &Input::Readback(Some(filed.clone())),
            )
            .unwrap();
            let mut plan = Uptake {
                created: filed,
                membership: id("E026"),
                delivered: id(""),
            };
            assert!(decide(&current, Some(&created), &Input::Plan(plan.clone())).is_err());
            plan.delivered = id("delivery");
            assert_eq!(
                decide(&current, Some(&created), &Input::Plan(plan.clone())),
                Ok(Step::Planned(plan))
            );
            assert!(matches!(
                decide(
                    &current,
                    None,
                    &Input::Decline {
                        by: id("planner"),
                        reason: "out of scope".into()
                    }
                ),
                Ok(Step::Declined(_))
            ));
        }
    }
}
