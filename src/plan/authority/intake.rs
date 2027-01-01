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

mod protected {
    mod route;
    use super::*;
    pub(crate) use route::{Record, file};
    pub(in crate::plan::authority) use route::{planned, publication};
    #[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Intake {
        requester: Original,
        request: Original,
        program: String,
        revision: u64,
        planner: Original,
        payload: String,
    }
    #[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    enum Existing {
        Matched(Original),
        Absent(Original),
    }

    #[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Acceptance {
        intake: Intake,
        scope: Original,
        existing: Existing,
        evidence: Original,
        criteria: Original,
        project: Original,
        owner: Original,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        qualification: Option<route::Qualification>,
    }
    #[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Filing {
        accepted: Acceptance,
        operation: Original,
    }
    #[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Filed {
        filing: Filing,
        permit: Original,
        ticket: String,
        tracker: Original,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Uptake {
        created: Filed,
        membership: Original,
        delivered: Original,
    }
    /// Only M17's verified dispatch opens this exact question's clock.
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Question {
        intake: Intake,
        question: Original,
        dispatch: Original,
        deadline: Original,
        dispatched_at: u64,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Expiry {
        question: Question,
        clock: Original,
        elapsed_at: u64,
        // D-016 has no default.
        clarification_due_time: Option<u64>,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    enum Step {
        Declined(String),
        Duplicate(Original),
        Reserve(Filing),
        Reconcile(Filing),
        Clarifying(Question),
        Obligation(Expiry),
        Answered(Question, Original),
        CreateCase(Filed),
        Planned(Uptake),
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    enum Input {
        Ask(Question),
        Expire(Expiry),
        Answer {
            question: Question,
            requester: Original,
            answer: Original,
        },
        Decline {
            by: Original,
            reason: String,
        },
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
        let outstanding = match step {
            Some(
                Step::Clarifying(q)
                | Step::Obligation(Expiry { question: q, .. })
                | Step::Answered(q, _),
            ) => Some(q),
            _ => None,
        };
        if outstanding.is_some_and(|q| q.intake != *current) {
            return Err(Hold::Stale);
        }
        match (step, input) {
            (
                None | Some(Step::Clarifying(_) | Step::Obligation(_) | Step::Answered(_, _)),
                Input::Ask(question),
            ) if question.intake == *current
                && outstanding.is_none_or(|old| {
                    old.question != question.question
                        && old.dispatch != question.dispatch
                        && old.deadline != question.deadline
                })
                && question.question.valid()
                && question.dispatch.valid()
                && question.deadline.valid() =>
            {
                Ok(Step::Clarifying(question.clone()))
            }
            (Some(Step::Clarifying(question)), Input::Expire(expiry))
                if expiry.question == *question
                    && question.intake == *current
                    && expiry.clock.valid() =>
            {
                let due = expiry
                    .clarification_due_time
                    .filter(|duration| *duration > 0)
                    .and_then(|duration| question.dispatched_at.checked_add(duration))
                    .ok_or(Hold::Unverified("M01 D-016 clarification_due_time"))?;
                if expiry.elapsed_at < due {
                    return Err(Hold::Stale);
                }
                Ok(Step::Obligation(expiry.clone()))
            }
            (
                Some(Step::Clarifying(question) | Step::Obligation(Expiry { question, .. })),
                Input::Answer {
                    question: named,
                    requester,
                    answer,
                },
            ) if question == named
                && question.intake == *current
                && *requester == current.requester
                && answer.valid() =>
            {
                Ok(Step::Answered(question.clone(), answer.clone()))
            }
            (
                None | Some(Step::Clarifying(_) | Step::Obligation(_) | Step::Answered(_, _)),
                Input::Decline { by, reason },
            ) if *by == current.planner && !reason.trim().is_empty() => {
                Ok(Step::Declined(reason.clone()))
            }
            (None | Some(Step::Answered(_, _)), Input::Accept(accept))
                if accept.intake == *current =>
            {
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
            (Some(Step::Reserve(filing) | Step::Reconcile(filing)), Input::Readback(record))
                if filing.accepted.intake == *current =>
            {
                match record {
                    Some(readback)
                        if readback.filing == *filing
                            && readback.permit.valid()
                            && readback.tracker.valid()
                            && !readback.ticket.trim().is_empty() =>
                    {
                        Ok(Step::CreateCase(readback.clone()))
                    }
                    Some(_) => Err(Hold::Conflict),
                    None => Ok(Step::Reconcile(filing.clone())),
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
        #[trace("FR-068-AC-2")]
        fn clarification_starts_at_verified_dispatch_and_only_creates_an_obligation() {
            let id = |v: &str| Original {
                issuer: "fixture".into(),
                id: v.into(),
            };
            let current = Intake {
                requester: id("r"),
                request: id("request"),
                program: "p".into(),
                revision: 2,
                planner: id("planner"),
                payload: "report".into(),
            };
            let question = Question {
                intake: current.clone(),
                question: id("question"),
                dispatch: id("M17"),
                deadline: id("deadline"),
                dispatched_at: 100,
            };
            let asked = decide(&current, None, &Input::Ask(question.clone())).unwrap();
            let mut expiry = Expiry {
                question: question.clone(),
                clock: id("clock"),
                elapsed_at: 109,
                clarification_due_time: None,
            };
            let expire =
                |step: &Step, e: &Expiry| decide(&current, Some(step), &Input::Expire(e.clone()));
            assert!(matches!(expire(&asked, &expiry), Err(Hold::Unverified(_))));
            expiry.clarification_due_time = Some(10);
            assert_eq!(expire(&asked, &expiry), Err(Hold::Stale));
            expiry.elapsed_at = 110;
            let due = expire(&asked, &expiry).unwrap();
            assert_eq!(due, Step::Obligation(expiry.clone()));
            let answer = Input::Answer {
                question: question.clone(),
                requester: id("r"),
                answer: id("reply"),
            };
            let answered = decide(&current, Some(&due), &answer).unwrap();
            assert_eq!(expire(&answered, &expiry), Err(Hold::Stale));
            let other = Question {
                question: id("new"),
                dispatch: id("new dispatch"),
                deadline: id("new deadline"),
                ..question
            };
            let renewed = decide(&current, Some(&asked), &Input::Ask(other)).unwrap();
            assert_eq!(expire(&renewed, &expiry), Err(Hold::Stale));
            assert_eq!(decide(&current, Some(&renewed), &answer), Err(Hold::Stale));
        }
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
                qualification: None,
            };
            let ask = |a: &Acceptance| decide(&current, None, &Input::Accept(a.clone()));
            assert_eq!(ask(&acceptance), Ok(Step::Duplicate(id("old"))));
            acceptance.existing = Existing::Absent(id("cut"));
            assert!(ask(&acceptance).is_err());
            acceptance.evidence = id("m69");
            let reserved = ask(&acceptance).unwrap();
            let pending = decide(&current, Some(&reserved), &Input::Readback(None)).unwrap();
            let Step::Reserve(filing) = reserved.clone() else {
                panic!()
            };
            assert_eq!(pending, Step::Reconcile(filing.clone()));
            assert!(decide(&current, Some(&pending), &Input::Accept(acceptance)).is_err());
            let filed = Filed {
                filing,
                permit: id("reservation"),
                ticket: "EX-1".into(),
                tracker: id("tracker"),
            };
            let created = decide(
                &current,
                Some(&pending),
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
pub(crate) use protected::{Record, file};
pub(in crate::plan::authority) use protected::{planned, publication};
