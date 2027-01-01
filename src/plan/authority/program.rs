// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M03. Compare the actual validated program document, including assignment
//! mode, roster, scope and plan. A matching revision alone cannot attest them.
use super::*;
use crate::{
    program_registry::ProgramDefinition, program_review::ProgramScope, program_store::ProgramRecord,
};

#[implements("FR-055-AC-19", "FR-055-AC-11")]
pub(crate) fn same(expected: &ProgramDefinition, observed: &ProgramDefinition) -> bool {
    expected.revision() == observed.revision()
        && expected.revision() > 0
        && expected
            .scope()
            .to_body()
            .ok()
            .zip(observed.scope().to_body().ok())
            .is_some_and(|(a, b)| a == b)
}

#[implements("FR-055-AC-19")]
pub(crate) fn published(scope: &ProgramScope, revision: u64, record: &ProgramRecord) -> bool {
    record.name == scope.program
        && revision.checked_add(1) == Some(record.revision)
        && scope.to_body().is_ok_and(|body| body == record.body)
}

#[allow(dead_code)] // Preserves the existing document schema until the protected control owner is enrolled.
mod control {
    use super::*;
    #[derive(Clone, Debug, Eq, PartialEq)]
    enum Basis {
        Empty,
        Committed {
            plan: Original,
            members: std::collections::BTreeSet<String>,
        },
    }
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Phase {
        Draft,
        Validating,
        Validated,
        Active,
        Paused,
        Completing,
        Completed,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Candidate {
        program: String,
        revision: u64,
        document: serde_json::Value,
        basis: Basis,
        planner: Original,
        coordinator: Original,
        owner: Original,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    struct Program {
        candidate: Candidate,
        phase: Phase,
    }
    #[derive(Clone, Debug, Eq, PartialEq)]
    enum Action {
        Validate,
        Pass(Original),
        Fail(Original),
        Activate(Original),
        Pause,
        Resume,
        Complete,
        ReadCompleted(Original),
    }
    impl Program {
        #[implements("FR-055-AC-19")]
        fn transition(
            &self,
            expected: &Candidate,
            actor: &Original,
            action: &Action,
        ) -> Result<Self, Hold> {
            if &self.candidate != expected {
                return Err(Hold::Stale);
            }
            if !actor.valid()
                || !expected.owner.valid()
                || !expected.planner.valid()
                || !expected.coordinator.valid()
                || expected.revision == 0
                || expected.program.trim().is_empty()
            {
                return Err(Hold::Unverified("M03 resolved program roles and revision"));
            }
            let scope: ProgramScope = serde_json::from_value(expected.document.clone())
                .map_err(|_| Hold::Unverified("M03 candidate document"))?;
            if scope.program != expected.program
                || scope.planner.as_ref() != Some(&expected.planner.id)
                || scope.coordinator.as_ref() != Some(&expected.coordinator.id)
                || scope.to_body().is_err()
            {
                return Err(Hold::Conflict);
            }
            let resolved = scope
                .scope
                .as_ref()
                .ok_or(Hold::Unverified("M03 explicit scope"))?;
            match &expected.basis {
                Basis::Empty if resolved.refs.is_empty() && scope.plan.is_empty() => {}
                Basis::Committed { plan, members }
                    if plan.valid()
                        && !members.is_empty()
                        && !resolved.refs.is_empty()
                        && scope.plan.changes.len() == members.len()
                        && scope
                            .plan
                            .changes
                            .iter()
                            .all(|change| members.contains(&change.ticket)) => {}
                _ => return Err(Hold::Unverified("M03 governing plan basis")),
            }
            let planner = actor == &expected.planner;
            let owner = actor == &expected.owner;
            let phase = match (self.phase, action) {
                (Phase::Draft, Action::Validate) if planner => Phase::Validating,
                (Phase::Validating, Action::Pass(verdict))
                    if verdict.valid() && actor == verdict =>
                {
                    Phase::Validated
                }
                (Phase::Validating, Action::Fail(findings))
                    if findings.valid() && actor == findings =>
                {
                    Phase::Draft
                }
                (Phase::Validated, Action::Activate(readback)) if planner && readback.valid() => {
                    Phase::Active
                }
                (Phase::Active, Action::Pause) if owner => Phase::Paused,
                (Phase::Active, Action::Complete) if owner || planner => Phase::Completing,
                (Phase::Paused | Phase::Completing, Action::Resume) if owner => Phase::Active,
                (Phase::Completing, Action::ReadCompleted(receipt)) if owner && receipt.valid() => {
                    Phase::Completed
                }
                _ => return Err(Hold::Refused("M03 phase or actor")),
            };
            Ok(Self {
                candidate: expected.clone(),
                phase,
            })
        }
        fn can_assign(&self, ticket: &str) -> bool {
            self.phase == Phase::Active
                && matches!(&self.candidate.basis,Basis::Committed{members,..} if members.contains(ticket))
        }
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use ix_trace_rs::trace;
        #[test]
        #[trace("FR-055-AC-19")]
        fn explicit_empty_may_activate_without_authorizing_a_start() {
            let id = |v: &str| Original {
                issuer: "test".into(),
                id: v.into(),
            };
            let planner = id("host:swm:planner");
            let owner = id("host:swm:owner");
            let coordinator = id("host:swm:coordinator");
            let verdict = id("board");
            let candidate = Candidate {
                program: "SWM".into(),
                revision: 1,
                planner: planner.clone(),
                coordinator: coordinator.clone(),
                owner: owner.clone(),
                basis: Basis::Empty,
                document: serde_json::json!({"version":1,"program":"SWM","planner":planner.id,"coordinator":coordinator.id,"scope":{"refs":[],"set_by":planner.id,"set_at_ms":42}}),
            };
            let draft = Program {
                candidate: candidate.clone(),
                phase: Phase::Draft,
            };
            assert!(
                draft
                    .transition(&candidate, &owner, &Action::Validate)
                    .is_err()
            );
            let mut stale = candidate.clone();
            stale.revision += 1;
            assert_eq!(
                draft.transition(&stale, &planner, &Action::Validate),
                Err(Hold::Stale)
            );
            let mut missing = draft.clone();
            missing
                .candidate
                .document
                .as_object_mut()
                .unwrap()
                .remove("scope");
            assert!(
                missing
                    .transition(&missing.candidate, &planner, &Action::Validate)
                    .is_err()
            );
            let validating = draft
                .transition(&candidate, &planner, &Action::Validate)
                .unwrap();
            let validated = validating
                .transition(&candidate, &verdict, &Action::Pass(verdict.clone()))
                .unwrap();
            let active = validated
                .transition(&candidate, &planner, &Action::Activate(id("readback")))
                .unwrap();
            assert_eq!(active.phase, Phase::Active);
            assert!(!active.can_assign("EX-1"));
            let paused = active
                .transition(&candidate, &owner, &Action::Pause)
                .unwrap();
            assert!(!paused.can_assign("EX-1"));
            let completing = active
                .transition(&candidate, &owner, &Action::Complete)
                .unwrap();
            let completed = completing
                .transition(&candidate, &owner, &Action::ReadCompleted(id("E324")))
                .unwrap();
            assert!(!completed.can_assign("EX-1"));
        }
    }
}
