// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Structural validation of the export and its canonical source cross-references.

use std::collections::BTreeSet;

use super::PolicyError::InvalidPolicy;
use super::model::*;

type Checked<T = ()> = Result<T, super::PolicyError>;

const LEAD_LIFECYCLE: &str = "SM-CODE-FACTORY-CHANGE";
const LEAD_PROCESS: &str = "PROC-CODE-FACTORY";

const ATTEMPT_MATCH: [IdentityField; 6] = [
    IdentityField::CaseId,
    IdentityField::Ticket,
    IdentityField::ParentSession,
    IdentityField::AssignmentGeneration,
    IdentityField::JobId,
    IdentityField::AttemptId,
];

const REQUEST_MATCH: [IdentityField; 5] = [
    IdentityField::CaseId,
    IdentityField::Ticket,
    IdentityField::ParentSession,
    IdentityField::AssignmentGeneration,
    IdentityField::RequestId,
];

pub(super) fn validate(
    policy: &Policy,
    lifecycle: &LifecycleAuthority,
    execution: &ExecutionAuthority,
) -> Checked {
    if lifecycle.format != "lifecycle/1"
        || execution.format != "lifecycle-execution/1"
        || policy.lifecycle != LEAD_LIFECYCLE
        || lifecycle.id != LEAD_LIFECYCLE
        || policy.process != LEAD_PROCESS
        || policy.role != "code_lead"
        || lifecycle.title.is_empty()
    {
        return Err(InvalidPolicy(
            "unsupported policy or canonical authority header",
        ));
    }
    let execution = validate_authority(lifecycle, execution)?;
    validate_selection(policy)?;
    validate_facts(policy, lifecycle)?;
    validate_operations(policy, lifecycle, execution)?;
    validate_rules(policy, lifecycle, execution)?;
    validate_case_trigger_sources(policy)?;
    validate_case_transition_producers(policy, lifecycle, execution)?;
    validate_lane(policy)?;
    validate_build(policy)?;
    Ok(())
}

fn validate_case_transition_producers(
    policy: &Policy,
    lifecycle: &LifecycleAuthority,
    execution: &Execution,
) -> Checked {
    if policy.case_transition_producers.is_empty() {
        return Ok(());
    }
    let source = policy
        .case_transition_producers
        .get("start_build")
        .ok_or(InvalidPolicy("unknown case transition producer"))?;
    if policy.format != PolicyFormat::V2
        || policy.case_transition_producers.len() != 1
        || source.accepted_phases != ["queued", "admitted", "running"]
        || source.before_submission != "record_protected_attempt"
        || source.binding_input != "direct_ix_build_acceptance_receipt"
        || source.binding_producer != "managed_worktree_and_build_adapter"
        || source.binding_version != 1
        || source.commit != "compare_case_and_assignment"
        || source.from != "Assigned"
        || source.to != "Building"
        || source.matching
            != [
                "case_id",
                "case_revision",
                "program",
                "lane",
                "ticket",
                "parent_session",
                "assignment_generation",
                "assignment_epoch",
                "submission_attempt_id",
                "provider_host",
                "provider_store_id",
                "request_id",
            ]
        || source.on_ambiguity != "build_start_request_ambiguous"
        || source.on_conflict != "build_start_request_conflict"
        || source.on_ineligible_request != "build_start_request_ineligible"
        || source.on_replay != "read_existing_transition"
        || source.on_uncertain_submission != "retain_attempt"
        || source.on_unknown != "build_start_evidence_required"
        || source.owner != Owner::Coder
        || source.producer != "protected_case_controller"
        || source.readback != ["previous_case_revision", "case_revision", "request_id"]
        || source.request_source != FactSource::IxBuild
        || source.requires
            != [
                "accepted_nonterminal_build_request_verified",
                "build_start_request_binding_matches",
                "build_start_handoff_verified",
            ]
        || policy.fact_sources("build_start_handoff_verified") != Some(&[FactSource::ProtectedCase])
        || policy.fact_sources("build_start_request_binding_matches")
            != Some(&[
                FactSource::ProtectedCase,
                FactSource::LaneScope,
                FactSource::NativeJournal,
                FactSource::IxBuild,
            ])
        || !lifecycle.moves.iter().any(|edge| {
            edge.from == source.from && edge.to == source.to && edge.operation == "start_build"
        })
        || !execution
            .operations
            .get("start_build")
            .is_some_and(|operation| {
                operation.bindings.iter().any(|binding| {
                    binding.role == "coder"
                        && binding.command_or_producer == "Managed worktree and build adapter"
                })
            })
    {
        return Err(InvalidPolicy(
            "invalid protected start_build transition producer",
        ));
    }
    Ok(())
}

fn validate_case_trigger_sources(policy: &Policy) -> Checked {
    use CaseTriggerIdentity::{
        AssignmentEpoch, CaseId, Lane, MergeCommit, NativeBinding, Program, PullRequestNumber,
        SourceRepository, Ticket,
    };
    if policy.case_trigger_sources.is_empty() {
        return Ok(());
    }
    let source = policy
        .case_trigger_sources
        .get("close")
        .ok_or(InvalidPolicy("unknown protected case trigger source"))?;
    let matching = [
        CaseId,
        Ticket,
        Program,
        Lane,
        NativeBinding,
        AssignmentEpoch,
        SourceRepository,
        PullRequestNumber,
        MergeCommit,
    ];
    if policy.format != PolicyFormat::V2
        || policy.case_trigger_sources.len() != 1
        || source.case_rule != "CL-STOP-07"
        || source.producer != CaseTriggerProducer::ProtectedVerifiedMerge
        || source.matching != matching
        || source.facts != ["merge_verified", "guard:CloseAfterMerge"]
        || policy.fact_sources("merge_verified")
            != Some(&[FactSource::ProtectedCase, FactSource::ProviderPull])
        || !policy.case_rules.iter().any(|rule| {
            rule.id == source.case_rule
                && rule.state.as_deref() == Some("Merged")
                && rule.branches.iter().any(|branch| {
                    branch.effect.operation.as_deref() == Some("close")
                        && branch.effect.result == EffectResult::Move
                        && branch.effect.owner == Some(Owner::CodeLead)
                        && branch.requires == source.facts
                })
        })
    {
        return Err(InvalidPolicy(
            "invalid protected verified merge trigger source",
        ));
    }
    Ok(())
}

fn validate_authority<'a>(
    lifecycle: &LifecycleAuthority,
    authority: &'a ExecutionAuthority,
) -> Checked<&'a Execution> {
    if lifecycle.states.is_empty()
        || !unique(&lifecycle.states)
        || lifecycle.states.iter().any(String::is_empty)
    {
        return Err(InvalidPolicy("canonical lifecycle has invalid states"));
    }
    let defaults = authority
        .compensation
        .get("default")
        .ok_or(InvalidPolicy("canonical compensation is missing"))?;
    if defaults.len() != 4
        || ["refusal", "timeout", "crash", "illegal_stop"]
            .iter()
            .any(|kind| defaults.get(*kind).is_none_or(String::is_empty))
    {
        return Err(InvalidPolicy("canonical move compensation is incomplete"));
    }
    let execution = authority
        .lifecycles
        .get(&lifecycle.id)
        .ok_or(InvalidPolicy("canonical execution binding is missing"))?;
    let mut owned = BTreeSet::new();
    for role in execution.roles.values() {
        if role.owned.is_empty()
            || role
                .owned
                .iter()
                .any(|state| !owned.insert(state) || role.wait.contains(state))
            || role
                .owned
                .iter()
                .chain(&role.wait)
                .any(|state| !lifecycle.states.contains(state))
        {
            return Err(InvalidPolicy("invalid canonical Stop ownership"));
        }
    }
    let mut transition_keys = BTreeSet::new();
    if lifecycle.moves.iter().any(|state_move| {
        !lifecycle.states.contains(&state_move.from)
            || !lifecycle.states.contains(&state_move.to)
            || state_move.operation.is_empty()
            || !transition_keys.insert((&state_move.from, &state_move.operation, &state_move.to))
    }) {
        return Err(InvalidPolicy("invalid canonical move"));
    }
    let operations: BTreeSet<_> = lifecycle
        .moves
        .iter()
        .map(|state_move| state_move.operation.as_str())
        .collect();
    if !operations
        .iter()
        .copied()
        .eq(execution.operations.keys().map(String::as_str))
    {
        return Err(InvalidPolicy(
            "canonical lifecycle and execution operations disagree",
        ));
    }
    for (operation, policy) in &execution.operations {
        if !authority.compensation.contains_key(&policy.compensation)
            || !unique(policy.bindings.iter().map(|binding| &binding.role))
        {
            return Err(InvalidPolicy(
                "invalid canonical operation compensation or binding",
            ));
        }
        for binding in &policy.bindings {
            let role = execution
                .roles
                .get(&binding.role)
                .ok_or(InvalidPolicy("unknown canonical operation owner"))?;
            if binding.command_or_producer.is_empty()
                || binding.evidence.is_empty()
                || !lifecycle.moves.iter().any(|state_move| {
                    state_move.operation == *operation
                        && (role.owned.contains(&state_move.from)
                            || role.wait.contains(&state_move.from))
                })
            {
                return Err(InvalidPolicy("invalid canonical operation binding"));
            }
        }
    }
    Ok(execution)
}

fn validate_selection(policy: &Policy) -> Checked {
    let selection = &policy.case_move_selection;
    if selection.applicability != "recorded_case_triggers"
        || selection.evidence != "three_valued_all"
        || selection.resolution != "unique_proven"
        || selection.fallback != "ordered_non_moves"
        || [
            &selection.on_unknown,
            &selection.on_ambiguity,
            &policy.lane_fallback,
        ]
        .into_iter()
        .any(|effect| {
            effect.result != EffectResult::Hold
                || effect.instruction != Some(Instruction::VerifyCaseEvidence)
                || !no_operation(effect)
                || !plain_effect(effect)
                || effect.disposition.is_some()
                || effect.select.is_some()
                || !no_build(effect)
                || effect.resume_event.is_some()
        })
    {
        return Err(InvalidPolicy(
            "invalid trigger, ambiguity, or fallback policy",
        ));
    }
    Ok(())
}

fn validate_facts(policy: &Policy, lifecycle: &LifecycleAuthority) -> Checked {
    for (id, fact) in &policy.facts {
        let is_guard = id.strip_prefix("guard:").is_some_and(|guard| {
            lifecycle
                .moves
                .iter()
                .any(|state_move| state_move.guard.as_deref() == Some(guard))
        });
        if fact.kind != FactType::Boolean
            || fact.sources.is_empty()
            || !unique(&fact.sources)
            || (is_guard && fact.sources != [FactSource::LifecycleGuard])
            || (!is_guard && (!fact_name(id) || fact.sources.contains(&FactSource::LifecycleGuard)))
        {
            return Err(InvalidPolicy("invalid declared fact type or source"));
        }
    }
    Ok(())
}

fn fact_name(id: &str) -> bool {
    id.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && id.len() >= 2
        && id
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

fn validate_operations(
    policy: &Policy,
    lifecycle: &LifecycleAuthority,
    execution: &Execution,
) -> Checked {
    for (operation, evidence) in &policy.operation_evidence {
        if !execution.operations.contains_key(operation)
            || execution.roles.contains_key(owner_name(evidence.owner))
            || evidence.requires.is_empty()
            || !unique(&evidence.requires)
            || evidence.requires.iter().any(|id| {
                policy
                    .facts
                    .get(id)
                    .is_none_or(|fact| !fact.sources.contains(&evidence.producer))
            })
        {
            return Err(InvalidPolicy(
                "invalid external operation producer or evidence",
            ));
        }
        if evidence.owner == Owner::ResumeOwner {
            if evidence.resume_field != Some(ResumeField::ResumesTo)
                || !lifecycle
                    .moves
                    .iter()
                    .filter(|state_move| state_move.operation == *operation)
                    .all(|state_move| {
                        execution.roles.values().any(|role| {
                            role.wait.contains(&state_move.from)
                                && role.resume_owner_field.as_deref() == Some("resumes_to")
                        }) && execution
                            .roles
                            .values()
                            .any(|role| role.owned.contains(&state_move.to))
                    })
            {
                return Err(InvalidPolicy(
                    "dynamic resume lacks canonical resumes_to authority",
                ));
            }
        } else if evidence.resume_field.is_some() {
            return Err(InvalidPolicy(
                "only a dynamic resume can name a resume field",
            ));
        }
    }
    Ok(())
}

fn validate_rules(
    policy: &Policy,
    lifecycle: &LifecycleAuthority,
    execution: &Execution,
) -> Checked {
    if !policy
        .case_rules
        .iter()
        .filter_map(|rule| rule.state.as_deref())
        .eq(lifecycle.states.iter().map(String::as_str))
        || policy.case_rules.len() != lifecycle.states.len()
        || policy.lane_rules.is_empty()
    {
        return Err(InvalidPolicy(
            "case rules do not cover the canonical lifecycle in order",
        ));
    }
    let overlay_states: BTreeSet<_> = lifecycle
        .moves
        .iter()
        .filter(|state_move| {
            matches!(
                state_move.operation.as_str(),
                "freeze_for_review" | "refreeze"
            )
        })
        .map(|state_move| state_move.from.as_str())
        .collect();
    let mut used_facts = BTreeSet::new();
    let mut used_external = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for rule in policy.rules() {
        if rule.id.is_empty() || !ids.insert(rule.id.as_str()) || rule.branches.is_empty() {
            return Err(InvalidPolicy(
                "duplicate or missing rule identifier or branch",
            ));
        }
        validate_rule(
            rule,
            policy,
            lifecycle,
            execution,
            &overlay_states,
            &mut used_facts,
            &mut used_external,
        )?;
    }
    used_facts.extend(
        policy
            .operation_evidence
            .values()
            .flat_map(|binding| binding.requires.iter().map(String::as_str)),
    );
    used_facts.extend(
        policy
            .case_transition_producers
            .values()
            .flat_map(|source| source.requires.iter().map(String::as_str)),
    );
    if !used_facts
        .iter()
        .copied()
        .eq(policy.facts.keys().map(String::as_str))
        || !used_external
            .iter()
            .copied()
            .eq(policy.operation_evidence.keys().map(String::as_str))
    {
        return Err(InvalidPolicy("unreferenced fact or external operation"));
    }
    Ok(())
}

fn validate_rule<'a>(
    rule: &'a Rule,
    policy: &Policy,
    lifecycle: &LifecycleAuthority,
    execution: &Execution,
    overlay_states: &BTreeSet<&str>,
    used_facts: &mut BTreeSet<&'a str>,
    used_external: &mut BTreeSet<&'a str>,
) -> Checked {
    let state = rule.state.as_deref();
    if rule.overlays.contains(&Substate::EndRegisteredBuildWait)
        || rule.overlays.contains(&Substate::RegisteredBuildWait)
            != state.is_some_and(|state| overlay_states.contains(state))
        || state.is_some()
            && rule
                .branches
                .last()
                .is_none_or(|last| !last.requires.is_empty())
    {
        return Err(InvalidPolicy("invalid overlay or case fallback"));
    }
    let mut branches = BTreeSet::new();
    let mut operations = BTreeSet::new();
    for (index, branch) in rule.branches.iter().enumerate() {
        let requires: BTreeSet<_> = branch.requires.iter().map(String::as_str).collect();
        if requires.len() != branch.requires.len()
            || !branches.insert(requires.clone())
            || requires.iter().any(|id| !policy.facts.contains_key(*id))
            || requires.is_empty() && (state.is_none() || index + 1 != rule.branches.len())
        {
            return Err(InvalidPolicy(
                "unknown or duplicate predicate, or invalid fallback order",
            ));
        }
        used_facts.extend(requires.iter().copied());
        let effect = &branch.effect;
        if effect
            .rule
            .as_deref()
            .is_some_and(|target| target != policy.child_rule.id || rule.id == target)
            || !valid_selector(effect)
        {
            return Err(InvalidPolicy(
                "invalid or cyclic rule reference or selector",
            ));
        }
        if effect.result == EffectResult::Move
            && effect
                .operation
                .as_deref()
                .is_some_and(|operation| !operations.insert(operation))
        {
            return Err(InvalidPolicy("duplicate declared case move operation"));
        }
        if let Some(operation) = validate_case_effect(state, branch, lifecycle, execution, policy)?
        {
            used_external.insert(operation);
        }
    }
    Ok(())
}

fn validate_case_effect<'a>(
    state: Option<&str>,
    branch: &'a Branch,
    lifecycle: &LifecycleAuthority,
    execution: &Execution,
    policy: &Policy,
) -> Checked<Option<&'a str>> {
    let effect = &branch.effect;
    let Some(operation) = effect.operation.as_deref() else {
        if effect.operation_mode.is_some()
            || (state.is_some() && effect.result == EffectResult::Move)
            || branch
                .requires
                .iter()
                .any(|fact| fact.starts_with("guard:"))
        {
            return Err(InvalidPolicy(
                "case operation, advisory, or guard is unbound",
            ));
        }
        return Ok(None);
    };
    let advisory = effect.operation_mode == Some(OperationMode::Advisory);
    if !matches!(
        effect.result,
        EffectResult::Move | EffectResult::Handoff | EffectResult::Unassigned
    ) || advisory != (effect.result != EffectResult::Move)
    {
        return Err(InvalidPolicy("invalid authorization on advisory operation"));
    }
    let owner = effect
        .owner
        .ok_or(InvalidPolicy("operation has no owner"))?;
    let bound = lifecycle.moves.iter().any(|state_move| {
        state == Some(state_move.from.as_str())
            && state_move.operation == operation
            && state_move
                .guard
                .as_ref()
                .is_none_or(|guard| branch.requires.contains(&format!("guard:{guard}")))
            && branch
                .requires
                .iter()
                .filter_map(|fact| fact.strip_prefix("guard:"))
                .all(|guard| state_move.guard.as_deref() == Some(guard))
    });
    if !bound {
        return Err(InvalidPolicy(
            "case operation or guard not present in canonical transitions",
        ));
    }
    if execution.roles.contains_key(owner_name(owner)) {
        if !execution.operations.get(operation).is_some_and(|policy| {
            policy
                .bindings
                .iter()
                .any(|binding| binding.role == owner_name(owner))
        }) {
            return Err(InvalidPolicy(
                "operation has no canonical producer binding for its owner",
            ));
        }
        return Ok(None);
    }
    if !policy
        .operation_evidence
        .get(operation)
        .is_some_and(|binding| {
            binding.owner == owner
                && (advisory
                    || binding
                        .requires
                        .iter()
                        .all(|fact| branch.requires.contains(fact)))
        })
    {
        return Err(InvalidPolicy(
            "operation lacks exact external producer evidence",
        ));
    }
    Ok(Some(operation))
}

fn validate_lane(policy: &Policy) -> Checked {
    if policy.child_rule.state.is_some()
        || policy
            .lane_rules
            .iter()
            .chain(&policy.build_wait_rules)
            .any(|rule| rule.state.is_some())
        || policy
            .rules()
            .filter(|rule| !policy.lane_rules.iter().any(|lane| lane.id == rule.id))
            .flat_map(|rule| &rule.branches)
            .any(|branch| branch.effect.rule.is_some())
        || policy.child_rule.branches.iter().any(|branch| {
            branch.effect.result != EffectResult::Hold
                || branch.effect.select != Some(Selector::NativeChildIdByteOrder)
                || branch.effect.instruction != Some(Instruction::DeclareChildBinding)
        })
    {
        return Err(InvalidPolicy("invalid lane or child guard scope"));
    }
    let mut allows = policy
        .lane_rules
        .iter()
        .flat_map(|rule| rule.branches.iter().map(move |branch| (rule, branch)))
        .filter(|(_, branch)| branch.effect.result == EffectResult::Allow);
    let allow = allows.next().filter(|(rule, branch)| {
        policy
            .lane_rules
            .last()
            .is_some_and(|last| last.id == rule.id)
            && [
                "lane_authority_verified",
                "live_child_inventory_verified",
                "all_case_dispositions_valid",
                "exact_halt_evidence_verified",
            ]
            .iter()
            .all(|required| branch.requires.iter().any(|fact| fact == required))
    });
    if allow.is_none() || allows.next().is_some() {
        return Err(InvalidPolicy(
            "lane Stop allow lacks positive authority, child, disposition or HALT evidence",
        ));
    }
    let declaration_guard = validate_stop_declaration_guards(policy)?;
    validate_awaiting_assignment(policy, usize::from(declaration_guard))
}

fn validate_stop_declaration_guards(policy: &Policy) -> Checked<bool> {
    use FactSource::{LaneScope, NativeJournal, ProtectedCase};
    let guards = [
        (
            0,
            "LaneStopDeclarationAuthorityRequired",
            "lane_stop_due_authority_unavailable",
            Instruction::VerifyLaneAssignment,
            Selector::MissingLaneSource,
        ),
        (
            3,
            "LaneStopDeclarationRequired",
            "lane_stop_due_ticket_verified",
            Instruction::CorrectStopDeclaration,
            Selector::ScopeTicketOrder,
        ),
    ];
    if !policy
        .rules()
        .any(|rule| guards.iter().any(|(_, id, _, _, _)| rule.id == *id))
    {
        return Ok(false);
    }
    if policy.format != PolicyFormat::V2
        || policy.fact_sources("lane_scoped_stop_intake_verified")
            != Some(&[LaneScope, NativeJournal])
        || policy.fact_sources("lane_stop_declaration_unusable") != Some(&[NativeJournal])
    {
        return Err(InvalidPolicy("invalid scoped Stop declaration authority"));
    }
    for (position, id, predicate, instruction, selector) in guards {
        let Some(rule) = policy.lane_rules.get(position).filter(|rule| rule.id == id) else {
            return Err(InvalidPolicy("invalid scoped Stop declaration rule order"));
        };
        let [branch] = rule.branches.as_slice() else {
            return Err(InvalidPolicy("invalid scoped Stop declaration branches"));
        };
        let effect = &branch.effect;
        if branch.requires
            != [
                "lane_scoped_stop_intake_verified",
                "lane_stop_declaration_unusable",
                predicate,
            ]
            || policy.fact_sources(predicate) != Some(&[LaneScope, ProtectedCase])
            || effect.result != EffectResult::Hold
            || effect.instruction != Some(instruction)
            || effect.select != Some(selector)
            || effect.tracker_read != Some(TrackerRead::None)
            || !no_operation(effect)
            || !plain_effect(effect)
            || !effect.matching.is_empty()
            || effect.substate.is_some()
            || effect.delivery.is_some()
            || effect.lifecycle.is_some()
            || effect.disposition.is_some()
            || effect.resume_event.is_some()
        {
            return Err(InvalidPolicy("invalid scoped Stop declaration refusal"));
        }
    }
    Ok(true)
}

fn validate_awaiting_assignment(policy: &Policy, first: usize) -> Checked {
    use FactSource::{LaneScope, NativeJournal, ProtectedCase};
    let mut empty = policy
        .rules()
        .flat_map(|rule| rule.branches.iter().map(move |branch| (rule, branch)))
        .filter(|(_, branch)| branch.effect.result == EffectResult::AwaitAssignment);
    let Some((rule, branch)) = empty.next() else {
        return Ok(());
    };
    let required = [
        ("lane_unassigned_verified", LaneScope),
        ("lane_case_absence_verified", ProtectedCase),
        ("lane_native_stop_verified", NativeJournal),
    ];
    let effect = &branch.effect;
    if empty.next().is_some()
        || policy.format != PolicyFormat::V2
        || !policy.lane_rules.get(first).is_some_and(|rule| {
            rule.id == "LaneAuthorityRequired"
                && rule.branches.first().is_some_and(|branch| {
                    branch.requires == ["lane_authority_missing"]
                        && branch.effect.result == EffectResult::Hold
                        && branch.effect.select == Some(Selector::MissingLaneSource)
                })
        })
        || !policy
            .lane_rules
            .get(first + 1)
            .is_some_and(|lane| lane.id == rule.id)
        || rule.id != "LaneAwaitingFleetAssignment"
        || rule.branches.len() != 1
        || branch.requires.len() != required.len()
        || required.iter().any(|(fact, source)| {
            !branch.requires.iter().any(|required| required == fact)
                || policy.fact_sources(fact) != Some(std::slice::from_ref(source))
        })
        || effect.select != Some(Selector::VerifiedEmptyLane)
        || effect.tracker_read != Some(TrackerRead::None)
        || !plain_effect(effect)
        || !no_operation(effect)
        || effect.instruction.is_some()
        || effect.disposition.is_some()
        || effect.substate.is_some()
        || effect.delivery.is_some()
        || effect.lifecycle.is_some()
        || !effect.matching.is_empty()
    {
        return Err(InvalidPolicy("invalid verified empty native Stop rule"));
    }
    Ok(())
}

fn validate_build(policy: &Policy) -> Checked {
    let phases: &[(BuildPhase, &[&str])] = match policy.format {
        PolicyFormat::V1 => &[
            (
                BuildPhase::Register,
                &["running_build_verified", "registration_binding_matches"],
            ),
            (
                BuildPhase::Stop,
                &[
                    "wait_registration_current",
                    "running_build_verified",
                    "native_wait_halt_matches",
                    "lane_dispositions_permit_wait",
                ],
            ),
            (
                BuildPhase::Wake,
                &[
                    "wait_registration_current",
                    "terminal_build_verified",
                    "accepted_wait_stop_matches",
                    "delivery_unclaimed",
                ],
            ),
        ],
        PolicyFormat::V2 => &[
            (
                BuildPhase::Register,
                &[
                    "accepted_nonterminal_build_request_verified",
                    "registration_binding_matches",
                ],
            ),
            (
                BuildPhase::Stop,
                &[
                    "wait_registration_current",
                    "accepted_nonterminal_build_request_verified",
                    "stop_admission_binding_matches",
                    "native_wait_halt_matches",
                    "lane_dispositions_permit_wait",
                ],
            ),
            (
                BuildPhase::Admit,
                &[
                    "wait_registration_current",
                    "build_admission_verified",
                    "admission_binding_compatible",
                ],
            ),
            (
                BuildPhase::Wake,
                &[
                    "wait_registration_current",
                    "terminal_build_verified",
                    "terminal_request_binding_matches",
                    "accepted_wait_stop_matches",
                    "delivery_unclaimed",
                ],
            ),
        ],
    };
    let matching: &[IdentityField] = match policy.format {
        PolicyFormat::V1 => &ATTEMPT_MATCH,
        PolicyFormat::V2 => &REQUEST_MATCH,
    };
    if policy.build_wait_rules.len() != phases.len() {
        return Err(InvalidPolicy("missing build phase"));
    }
    for (rule, &(phase, required)) in policy.build_wait_rules.iter().zip(phases) {
        let [branch] = rule.branches.as_slice() else {
            return Err(InvalidPolicy("build phase must have one branch"));
        };
        let effect = &branch.effect;
        if effect.result != phase.result()
            || effect.matching != matching
            || effect.lifecycle != Some(Lifecycle::Retain)
            || effect.tracker_read != Some(TrackerRead::None)
            || !plain_effect(effect)
            || !no_operation(effect)
            || effect.select.is_some()
            || effect.resume_event.is_some()
        {
            return Err(InvalidPolicy("invalid exact build identity or effects"));
        }
        let (substate, disposition, delivery, instruction, rule_id) = match phase {
            BuildPhase::Register => (
                Substate::RegisteredBuildWait,
                None,
                None,
                None,
                "BuildWaitRegister",
            ),
            BuildPhase::Stop => (
                Substate::RegisteredBuildWait,
                Some(Disposition::Waiting),
                None,
                None,
                "BuildWaitStop",
            ),
            BuildPhase::Admit => (
                Substate::RegisteredBuildWait,
                None,
                None,
                None,
                "BuildWaitAdmit",
            ),
            BuildPhase::Wake => (
                Substate::EndRegisteredBuildWait,
                None,
                Some(Delivery::ClaimOnce),
                Some(Instruction::InspectBuildResult),
                "BuildWaitWake",
            ),
        };
        let valid_evidence = match policy.format {
            PolicyFormat::V1 => required
                .iter()
                .all(|id| branch.requires.iter().any(|fact| fact == id)),
            PolicyFormat::V2 => {
                rule.id == rule_id
                    && branch
                        .requires
                        .iter()
                        .map(String::as_str)
                        .eq(required.iter().copied())
            }
        };
        if effect.substate != Some(substate)
            || effect.disposition != disposition
            || effect.delivery != delivery
            || effect.instruction != instruction
            || !valid_evidence
        {
            return Err(InvalidPolicy(
                "invalid build transition, evidence, or delivery effect",
            ));
        }
    }
    if policy.format == PolicyFormat::V2 {
        validate_request_sources(policy)?;
    }
    Ok(())
}

fn validate_request_sources(policy: &Policy) -> Checked {
    use FactSource::{
        IxBuild, LaneScope, NativeJournal, ProtectedCase, RelayDispatch, WakeRegistry,
    };

    let authorities: &[(&str, &[FactSource])] = &[
        ("accepted_nonterminal_build_request_verified", &[IxBuild]),
        (
            "registration_binding_matches",
            &[
                ProtectedCase,
                LaneScope,
                NativeJournal,
                IxBuild,
                WakeRegistry,
            ],
        ),
        (
            "wait_registration_current",
            &[WakeRegistry, ProtectedCase, LaneScope],
        ),
        ("stop_admission_binding_matches", &[IxBuild, WakeRegistry]),
        ("native_wait_halt_matches", &[NativeJournal, WakeRegistry]),
        (
            "lane_dispositions_permit_wait",
            &[
                ProtectedCase,
                LaneScope,
                NativeJournal,
                WakeRegistry,
                RelayDispatch,
            ],
        ),
        ("build_admission_verified", &[IxBuild]),
        ("admission_binding_compatible", &[IxBuild, WakeRegistry]),
        ("terminal_build_verified", &[IxBuild, NativeJournal]),
        ("terminal_request_binding_matches", &[IxBuild, WakeRegistry]),
        ("accepted_wait_stop_matches", &[NativeJournal, WakeRegistry]),
        ("delivery_unclaimed", &[WakeRegistry]),
    ];
    if authorities.iter().any(|(id, required)| {
        policy.fact_sources(id).is_none_or(|sources| {
            sources.len() != required.len()
                || required.iter().any(|source| !sources.contains(source))
        })
    }) {
        return Err(InvalidPolicy("invalid request build fact authority"));
    }
    Ok(())
}

fn valid_selector(effect: &Effect) -> bool {
    use EffectResult::{Hold, Move};
    use Instruction::{
        CorrectStopDeclaration, DeclareChildBinding, DeclareHalt, SelectedCaseMove,
        VerifyCaseEvidence, VerifyLaneAssignment,
    };
    match effect.select {
        None => true,
        Some(Selector::VerifiedEmptyLane) => effect.result == EffectResult::AwaitAssignment,
        Some(Selector::MissingLaneSource) => {
            effect.instruction == Some(VerifyLaneAssignment) && effect.result == Hold
        }
        Some(Selector::NativeChildIdByteOrder) => {
            effect.result == Hold
                && (effect.instruction == Some(DeclareChildBinding) || effect.rule.is_some())
        }
        Some(Selector::ScopeTicketOrder) => match effect.instruction {
            Some(SelectedCaseMove) => {
                effect.result == Move
                    && effect.independence == Some(Independence::DeclaredDependencies)
                    && effect.on_ambiguity == Some(VerifyCaseEvidence)
            }
            Some(VerifyCaseEvidence | DeclareHalt | CorrectStopDeclaration) => {
                effect.result == Hold
            }
            _ => false,
        },
    }
}

fn no_operation(effect: &Effect) -> bool {
    effect.operation.is_none() && effect.owner.is_none() && effect.operation_mode.is_none()
}

fn plain_effect(effect: &Effect) -> bool {
    effect.rule.is_none() && effect.on_ambiguity.is_none() && effect.independence.is_none()
}

fn no_build(effect: &Effect) -> bool {
    effect.matching.is_empty()
        && effect.substate.is_none()
        && effect.delivery.is_none()
        && effect.lifecycle.is_none()
        && effect.tracker_read.is_none()
}

fn owner_name(owner: Owner) -> &'static str {
    match owner {
        Owner::Planner => "planner",
        Owner::CodeLead => "code-lead",
        Owner::Coder => "coder",
        Owner::Reviewer => "reviewer",
        Owner::ResumeOwner => "resume_owner",
    }
}

fn unique<T: Ord>(items: impl IntoIterator<Item = T>) -> bool {
    let mut seen = BTreeSet::new();
    items.into_iter().all(|item| seen.insert(item))
}
