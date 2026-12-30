// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The executable policy shared by live Board and the build conformance gate.

use std::collections::BTreeSet;
use std::fmt;

#[path = "model.rs"]
mod model;
#[path = "validation.rs"]
mod validation;

use model::{
    Branch, ExecutionAuthority, IdentityField, LifecycleAuthority, Rule, Selector,
    ValidatedAuthority,
};
pub(crate) use model::{
    BuildIdentity, BuildPhase, CaseTriggerSource, Decision, Delivery, Disposition, Effect,
    EffectResult, ExecutionBinding, ExecutionRole, FactSource, Facts, Input, Instruction,
    Lifecycle, OperationEvidence, OperationMode, Owner, Policy, PolicyFormat, RequestBuildIdentity,
    Resolution, Substate, TrackerRead, Transition,
};

/// Typed failure at the input, export, or availability boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PolicyError {
    #[cfg_attr(feature = "declared-lead-policy", allow(dead_code))]
    Unavailable,
    Decode(&'static str, usize, usize),
    InvalidPolicy(&'static str),
    InvalidInput(&'static str),
}

impl fmt::Display for PolicyError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable => out.write_str("declared lead policy unavailable in this build"),
            Self::Decode(source, line, column) => {
                write!(out, "invalid {source} JSON at {line}:{column}")
            }
            Self::InvalidPolicy(reason) => write!(out, "invalid declared lead policy: {reason}"),
            Self::InvalidInput(reason) => write!(out, "invalid declared lead evidence: {reason}"),
        }
    }
}

impl std::error::Error for PolicyError {}

/// Decode private inputs without disclosing their values in parse errors.
pub(super) fn decode<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
    source: &'static str,
) -> Result<T, PolicyError> {
    serde_json::from_slice(bytes)
        .map_err(|error| PolicyError::Decode(source, error.line(), error.column()))
}

#[derive(Clone, Copy)]
enum Proof<'a> {
    Proven,
    Refuted,
    Unknown(&'a str),
}

fn proof<'a>(requires: &'a [String], facts: &Facts) -> Proof<'a> {
    let mut unknown = None;
    for fact in requires {
        match facts.get(fact).copied().flatten() {
            Some(false) => return Proof::Refuted,
            Some(true) => {}
            None => {
                unknown.get_or_insert(fact.as_str());
            }
        }
    }
    unknown.map_or(Proof::Proven, Proof::Unknown)
}

impl Rule {
    fn matching(&self, facts: &Facts) -> Option<&Branch> {
        self.branches
            .iter()
            .find(|branch| matches!(proof(&branch.requires, facts), Proof::Proven))
    }
}

enum BuildEvidence<'a> {
    Attempt(&'a BuildIdentity, &'a BuildIdentity),
    Request(&'a RequestBuildIdentity, &'a RequestBuildIdentity),
}

impl BuildEvidence<'_> {
    fn format(&self) -> PolicyFormat {
        match self {
            Self::Attempt(..) => PolicyFormat::V1,
            Self::Request(..) => PolicyFormat::V2,
        }
    }

    fn ticket(&self) -> &str {
        match self {
            Self::Attempt(expected, _) => &expected.ticket,
            Self::Request(expected, _) => &expected.ticket,
        }
    }

    fn matches(&self, field: IdentityField) -> bool {
        let (expected, observed) = match self {
            Self::Attempt(expected, observed) => (expected.field(field), observed.field(field)),
            Self::Request(expected, observed) => (expected.field(field), observed.field(field)),
        };
        expected.is_some_and(|wanted| !wanted.is_empty() && Some(wanted) == observed)
    }

    fn admission_gap(&self, phase: BuildPhase) -> Option<&'static str> {
        let Self::Request(expected, observed) = self else {
            return None;
        };
        let gap = match phase {
            BuildPhase::Register => "registration_binding_matches",
            BuildPhase::Admit => "admission_binding_compatible",
            BuildPhase::Stop => "stop_admission_binding_matches",
            BuildPhase::Wake => "terminal_request_binding_matches",
        };
        let (Ok(bound), Ok(seen)) = (expected.admission_pair(), observed.admission_pair()) else {
            return Some(gap);
        };
        let compatible = match phase {
            BuildPhase::Register => true,
            BuildPhase::Admit => seen.is_some() && (bound.is_none() || bound == seen),
            BuildPhase::Stop | BuildPhase::Wake => bound == seen,
        };
        (!compatible).then_some(gap)
    }
}

impl Policy {
    /// Validate the policy and its cross-references to the canonical lifecycle and execution exports.
    pub(crate) fn parse(
        policy: &[u8],
        lifecycle: &[u8],
        execution: &[u8],
    ) -> Result<Self, PolicyError> {
        let mut policy: Self = decode(policy, "policy")?;
        let lifecycle: LifecycleAuthority = decode(lifecycle, "lifecycle authority")?;
        let execution: ExecutionAuthority = decode(execution, "execution authority")?;
        validation::validate(&policy, &lifecycle, &execution)?;
        policy.authority = Some(ValidatedAuthority { lifecycle });
        Ok(policy)
    }

    pub(crate) fn format(&self) -> PolicyFormat {
        self.format
    }

    fn rules(&self) -> impl Iterator<Item = &Rule> {
        self.case_rules
            .iter()
            .chain([&self.child_rule])
            .chain(&self.lane_rules)
            .chain(&self.build_wait_rules)
    }

    /// Rule coverage is read from the export, including the child guard and overlays.
    #[allow(dead_code, reason = "called by the shared build-time conformance gate")]
    pub(crate) fn rule_ids(&self) -> impl Iterator<Item = &str> {
        self.rules().map(|rule| rule.id.as_str())
    }

    /// Canonical lifecycle identity used to bind pre/post change records.
    pub(crate) fn lifecycle_id(&self) -> &str {
        &self.lifecycle
    }

    /// Canonical state selectors in the lifecycle's declared order.
    pub(crate) fn case_states(&self) -> impl Iterator<Item = &str> {
        self.case_rules
            .iter()
            .filter_map(|rule| rule.state.as_deref())
    }

    /// The unique entry state identified by the validated transition graph.
    #[cfg(test)]
    pub(crate) fn initial_state(&self) -> Result<&str, PolicyError> {
        let mut entries = self
            .case_states()
            .filter(|state| !self.canonical_transitions().any(|edge| edge.to == *state));
        let entry = entries.next().filter(|_| entries.next().is_none());
        entry.ok_or(PolicyError::InvalidPolicy(
            "canonical lifecycle has no unique entry state",
        ))
    }

    /// Exact canonical transitions available for case adoption and protected trigger readback.
    pub(crate) fn canonical_transitions(&self) -> impl Iterator<Item = &Transition> {
        self.authority
            .iter()
            .flat_map(|authority| &authority.lifecycle.moves)
    }

    /// The canonical source, operation and destination must all agree.
    pub(crate) fn canonical_transition(
        &self,
        from: &str,
        operation: &str,
        to: &str,
    ) -> Option<&Transition> {
        self.canonical_transitions()
            .find(|edge| edge.from == from && edge.operation == operation && edge.to == to)
    }

    /// Declared fact identifiers and their authenticated producer families.
    pub(crate) fn fact_sources(&self, fact: &str) -> Option<&[FactSource]> {
        self.facts.get(fact).map(|fact| fact.sources.as_slice())
    }

    /// The validated exact protected source for the Merged case's close trigger.
    pub(crate) fn verified_merge_trigger_facts(&self) -> Option<&[String]> {
        self.case_trigger_sources
            .get("close")
            .map(|source| source.facts.as_slice())
    }

    pub(crate) fn has_managed_build_start(&self) -> bool {
        self.case_transition_producers.contains_key("start_build")
    }

    /// Evaluate one typed scenario without performing any I/O or provider action.
    pub(crate) fn evaluate(&self, input: &Input) -> Result<Decision, PolicyError> {
        if input
            .facts()
            .keys()
            .any(|fact| !self.facts.contains_key(fact))
        {
            return Err(PolicyError::InvalidInput("unknown fact identifier"));
        }
        match input {
            Input::Case {
                state,
                facts,
                triggers,
            } => self.case(state, facts, triggers),
            Input::Child {
                facts,
                unbound_children,
            } => self.child(facts, unbound_children),
            Input::Lane { .. } => self.lane(input),
            Input::Build {
                phase,
                state,
                facts,
                expected,
                observed,
            } => self.build(
                *phase,
                state,
                facts,
                BuildEvidence::Attempt(expected, observed),
            ),
            Input::RequestBuild {
                phase,
                state,
                facts,
                expected,
                observed,
            } => self.build(
                *phase,
                state,
                facts,
                BuildEvidence::Request(expected, observed),
            ),
        }
    }

    fn case_rule(&self, state: &str) -> Result<&Rule, PolicyError> {
        self.case_rules
            .iter()
            .find(|rule| rule.state.as_deref() == Some(state))
            .ok_or(PolicyError::InvalidInput(
                "state is outside the declared lifecycle",
            ))
    }

    fn case(&self, state: &str, facts: &Facts, triggers: &Facts) -> Result<Decision, PolicyError> {
        let rule = self.case_rule(state)?;
        if triggers.iter().any(|(operation, active)| {
            *active != Some(false)
                && !rule
                    .branches
                    .iter()
                    .any(|branch| branch.effect.operation.as_deref() == Some(operation))
        }) {
            return Err(PolicyError::InvalidInput(
                "trigger has no declared operation in this state",
            ));
        }
        let mut proven = None;
        let mut ambiguous = false;
        let mut unresolved = None;
        for branch in rule
            .branches
            .iter()
            .filter(|branch| branch.effect.result == EffectResult::Move)
        {
            let operation = branch
                .effect
                .operation
                .as_deref()
                .ok_or(PolicyError::InvalidPolicy("case move has no operation"))?;
            let triggered = triggers.get(operation).copied().flatten();
            let evidence = proof(&branch.requires, facts);
            match (triggered, evidence) {
                (Some(false), _) | (_, Proof::Refuted) => {}
                (Some(true), Proof::Proven) => {
                    ambiguous |= proven.replace(branch).is_some();
                }
                (None, _) => {
                    unresolved.get_or_insert("recorded_case_triggers");
                }
                (_, Proof::Unknown(fact)) => {
                    unresolved.get_or_insert(fact);
                }
            }
        }
        if let Some(fact) = unresolved {
            let mut answer = Decision::new(
                Some(rule),
                &self.case_move_selection.on_unknown,
                Resolution::OnUnknown,
            );
            answer.missing_fact = Some(fact.into());
            return Ok(answer);
        }
        if ambiguous {
            return Ok(Decision::new(
                Some(rule),
                &self.case_move_selection.on_ambiguity,
                Resolution::OnAmbiguity,
            ));
        }
        if let Some(branch) = proven {
            return Ok(Decision::new(
                Some(rule),
                &branch.effect,
                Resolution::Matched,
            ));
        }
        for branch in rule
            .branches
            .iter()
            .filter(|branch| branch.effect.result != EffectResult::Move)
        {
            match proof(&branch.requires, facts) {
                Proof::Proven => {
                    let fallback =
                        branch.requires.is_empty() && branch.effect.result == EffectResult::Hold;
                    let resolution = if fallback {
                        Resolution::CaseFallback
                    } else {
                        Resolution::Matched
                    };
                    let mut answer = Decision::new(Some(rule), &branch.effect, resolution);
                    if fallback {
                        answer.missing_fact = unresolved.map(str::to_owned);
                    }
                    return Ok(answer);
                }
                Proof::Unknown(fact) => {
                    unresolved.get_or_insert(fact);
                }
                Proof::Refuted => {}
            }
        }
        Err(PolicyError::InvalidPolicy("case has no fallback"))
    }

    fn child(&self, facts: &Facts, children: &[String]) -> Result<Decision, PolicyError> {
        verify_ids(children)?;
        let Some(branch) = self.child_rule.matching(facts) else {
            return Ok(Decision::new(
                None,
                &self.lane_fallback,
                Resolution::ChildNoMatch,
            ));
        };
        let mut answer = Decision::new(Some(&self.child_rule), &branch.effect, Resolution::Matched);
        answer.child_id = Some(first_child(children)?);
        Ok(answer)
    }

    fn lane(&self, input: &Input) -> Result<Decision, PolicyError> {
        let Input::Lane {
            facts,
            scope,
            unbound_children,
            case_moves,
            missing_case_evidence,
            missing_halt,
            due_stop_tickets,
            missing_lane_source,
        } = input
        else {
            return Err(PolicyError::InvalidInput("wrong lane evidence kind"));
        };
        verify_ids(scope)?;
        verify_ids(unbound_children)?;
        verify_ids(missing_halt)?;
        verify_ids(due_stop_tickets)?;
        if case_moves
            .keys()
            .chain(missing_case_evidence.keys())
            .chain(missing_halt)
            .chain(due_stop_tickets)
            .any(|ticket| !scope.contains(ticket))
        {
            return Err(PolicyError::InvalidInput(
                "lane candidate outside current scope",
            ));
        }
        for operations in case_moves.values() {
            verify_ids(operations)?;
        }
        if let Some((rule, branch)) = self
            .lane_rules
            .iter()
            .find_map(|rule| Some((rule, rule.matching(facts)?)))
        {
            let effect = if branch.effect.rule.is_some() {
                &self
                    .child_rule
                    .matching(facts)
                    .ok_or(PolicyError::InvalidInput(
                        "lane child guard lacks verified evidence",
                    ))?
                    .effect
            } else {
                &branch.effect
            };
            let mut answer = Decision::new(Some(rule), effect, Resolution::Matched);
            match effect.select {
                None => {}
                Some(Selector::MissingLaneSource) => {
                    answer.missing_fact = Some(required_source(missing_lane_source.as_deref())?);
                }
                Some(Selector::NativeChildIdByteOrder) => {
                    answer.child_id = Some(first_child(unbound_children)?);
                }
                Some(Selector::ScopeTicketOrder) => Self::scope_selection(input, &mut answer)?,
                Some(Selector::VerifiedEmptyLane) => {
                    let conflict = if !scope.is_empty() {
                        Some("lane_scope_conflict")
                    } else if !unbound_children.is_empty()
                        || facts.get("live_child_unbound") == Some(&Some(true))
                    {
                        Some("live_child_inventory_conflict")
                    } else {
                        None
                    };
                    if let Some(conflict) = conflict {
                        let authority = self
                            .lane_rules
                            .iter()
                            .find(|rule| rule.id == "LaneAuthorityRequired")
                            .ok_or(PolicyError::InvalidPolicy(
                                "empty lane decision has no authority rule",
                            ))?;
                        let hold = authority
                            .branches
                            .first()
                            .ok_or(PolicyError::InvalidPolicy(
                                "empty lane decision has no authority hold",
                            ))?;
                        answer = Decision::new(Some(authority), &hold.effect, Resolution::Matched);
                        answer.missing_fact = Some(conflict.into());
                    }
                }
            }
            return Ok(answer);
        }
        let mut answer = Decision::new(None, &self.lane_fallback, Resolution::LaneFallback);
        answer.missing_fact = self
            .lane_rules
            .iter()
            .flat_map(|rule| &rule.branches)
            .filter(|branch| branch.effect.result == EffectResult::Allow)
            .flat_map(|branch| &branch.requires)
            .find(|fact| facts.get(fact.as_str()).copied().flatten().is_none())
            .cloned();
        Ok(answer)
    }

    fn scope_selection(input: &Input, answer: &mut Decision) -> Result<(), PolicyError> {
        let Input::Lane {
            scope,
            case_moves,
            missing_case_evidence,
            missing_halt,
            due_stop_tickets,
            ..
        } = input
        else {
            return Err(PolicyError::InvalidInput("wrong scoped evidence kind"));
        };
        let instruction = answer.effect.instruction;
        let ticket = scope
            .iter()
            .find(|ticket| match instruction {
                Some(Instruction::SelectedCaseMove) => case_moves
                    .get(ticket.as_str())
                    .is_some_and(|moves| !moves.is_empty()),
                Some(Instruction::VerifyCaseEvidence) => {
                    missing_case_evidence.contains_key(ticket.as_str())
                }
                Some(Instruction::DeclareHalt) => missing_halt.contains(ticket),
                Some(Instruction::CorrectStopDeclaration) => due_stop_tickets.contains(ticket),
                _ => false,
            })
            .ok_or(PolicyError::InvalidInput(
                "ordered lane selector has no verified candidate",
            ))?;
        answer.ticket = Some(ticket.clone());
        match instruction {
            Some(Instruction::SelectedCaseMove) => {
                match case_moves.get(ticket).map(Vec::as_slice) {
                    Some([operation]) => answer.effect.operation = Some(operation.clone()),
                    Some([_, _, ..]) => {
                        answer.effect.result = EffectResult::Hold;
                        answer.effect.instruction = answer.effect.on_ambiguity;
                        answer.resolution = Resolution::OnAmbiguity;
                    }
                    _ => return Err(PolicyError::InvalidInput("selected case has no move")),
                }
            }
            Some(Instruction::VerifyCaseEvidence) => {
                answer.missing_fact = Some(required_source(
                    missing_case_evidence.get(ticket).map(String::as_str),
                )?);
            }
            _ => {}
        }
        Ok(())
    }

    fn build(
        &self,
        phase: BuildPhase,
        state: &str,
        facts: &Facts,
        evidence: BuildEvidence<'_>,
    ) -> Result<Decision, PolicyError> {
        if evidence.format() != self.format()
            || (phase == BuildPhase::Admit && self.format() == PolicyFormat::V1)
        {
            return Err(PolicyError::InvalidInput(
                "build evidence or phase is incompatible with the policy version",
            ));
        }
        let case = self.case_rule(state)?;
        let (rule, branch) = self
            .build_wait_rules
            .iter()
            .find_map(|rule| {
                rule.branches
                    .iter()
                    .find(|branch| branch.effect.result == phase.result())
                    .map(|branch| (rule, branch))
            })
            .ok_or(PolicyError::InvalidPolicy("build phase has no rule"))?;
        let mut refused = Decision::new(Some(rule), &self.lane_fallback, Resolution::BuildRefused);
        if !case.overlays.contains(&Substate::RegisteredBuildWait) {
            refused.missing_fact = Some("build_wait_overlay".into());
            return Ok(refused);
        }
        for field in &branch.effect.matching {
            if !evidence.matches(*field) {
                refused.missing_fact = Some(field.key().into());
                return Ok(refused);
            }
        }
        if let Some(gap) = evidence.admission_gap(phase) {
            refused.missing_fact = Some(gap.into());
            return Ok(refused);
        }
        match proof(&branch.requires, facts) {
            Proof::Refuted => Ok(refused),
            Proof::Unknown(fact) => {
                refused.missing_fact = Some(fact.into());
                Ok(refused)
            }
            Proof::Proven => {
                let mut answer = Decision::new(Some(rule), &branch.effect, Resolution::Matched);
                answer.ticket = Some(evidence.ticket().into());
                Ok(answer)
            }
        }
    }
}

fn verify_ids(ids: &[String]) -> Result<(), PolicyError> {
    if ids.iter().any(|id| id.is_empty()) || ids.iter().collect::<BTreeSet<_>>().len() != ids.len()
    {
        return Err(PolicyError::InvalidInput(
            "empty or duplicate scoped identity",
        ));
    }
    Ok(())
}

fn first_child(children: &[String]) -> Result<String, PolicyError> {
    children
        .iter()
        .min()
        .cloned()
        .ok_or(PolicyError::InvalidInput("no exact unbound child"))
}

fn required_source(source: Option<&str>) -> Result<String, PolicyError> {
    source
        .filter(|source| !source.is_empty())
        .map(str::to_owned)
        .ok_or(PolicyError::InvalidInput(
            "missing evidence source is not identified",
        ))
}
