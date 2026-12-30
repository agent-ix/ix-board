// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Assemble policy evidence for a verified lane. The policy selects the action.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    declared_child,
    declared_policy::{
        BuildIdentity, BuildPhase, Decision, Disposition, EffectResult, FactSource, Facts, Input,
        Owner, Policy, PolicyError, RequestBuildIdentity, Resolution,
    },
};
use crate::fleet::ledger::declared_cases::{CaseRecord, Projection, adopt};
use crate::role_state::TurnResult;

pub(crate) struct LaneEvidence<'a> {
    pub(crate) scope: &'a [String],
    pub(crate) projection: Option<&'a Projection>,
    pub(crate) children: Option<&'a declared_child::Projection>,
    pub(crate) authority_gap: Option<&'a str>,
    pub(crate) halt_source_verified: bool,
    pub(crate) wait: Option<&'a WaitStop>,
}

/// An existing exact lease and the separately observed native HALT and live build.
pub(crate) enum WaitStop {
    Attempt(AttemptWaitStop),
    Request {
        expected: RequestBuildIdentity,
        observed: RequestBuildIdentity,
    },
}

impl WaitStop {
    fn ticket(&self) -> &str {
        match self {
            Self::Attempt(wait) => &wait.expected.ticket,
            Self::Request { expected, .. } => &expected.ticket,
        }
    }
}

#[derive(Clone)]
pub(crate) struct AttemptWaitStop {
    pub(crate) expected: BuildIdentity,
    pub(crate) observed: BuildIdentity,
    pub(crate) registration_current: Option<bool>,
    pub(crate) running_build_verified: Option<bool>,
    pub(crate) native_wait_halt_matches: Option<bool>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HaltEvidence {
    Verified,
    Missing,
    Unavailable,
}

#[derive(Debug, serde::Serialize)]
pub(crate) struct Evaluation {
    pub(crate) cases: Vec<Decision>,
    pub(crate) lane: Decision,
    pub(crate) build_wait: Option<Decision>,
    pub(crate) counts: BTreeMap<Resolution, u64>,
    #[serde(skip)]
    pub(super) independent_case_move: bool,
}

impl Evaluation {
    pub(super) fn stop_result(&self) -> Option<TurnResult> {
        if self.lane.resolution != Resolution::Matched
            || self.lane.effect.result != EffectResult::Allow
        {
            return None;
        }
        let mut blocked = false;
        let mut waiting = false;
        for decision in &self.cases {
            if decision.resolution != Resolution::Matched {
                return None;
            }
            match (decision.effect.result, decision.effect.disposition) {
                (EffectResult::Handoff, None)
                | (EffectResult::Wait, Some(Disposition::Waiting)) => waiting = true,
                (EffectResult::Wait, Some(Disposition::Blocked)) => blocked = true,
                (
                    EffectResult::Settled,
                    None | Some(Disposition::Done | Disposition::Cancelled),
                ) => {}
                _ => return None,
            }
        }
        Some(match (waiting, blocked) {
            (true, _) => TurnResult::Waiting,
            (false, true) => TurnResult::Blocked,
            (false, false) => TurnResult::Terminal,
        })
    }
}

pub(crate) fn evaluate(
    policy: &Policy,
    evidence: LaneEvidence<'_>,
    mut halt: impl FnMut(&CaseRecord, &Decision) -> HaltEvidence,
) -> Result<Evaluation, PolicyError> {
    let authority_gap = lane_authority_gap(&evidence);
    let records = evidence
        .projection
        .filter(|_| authority_gap.is_none())
        .map_or(&[][..], |view| &view.cases);
    let mut cases = records
        .iter()
        .map(|record| evaluate_case(policy, record, evidence.children))
        .collect::<Result<Vec<_>, _>>()?;
    let (case_moves, mut missing) = move_evidence(policy, records, &cases);
    let mut counts = BTreeMap::new();
    for case in &cases {
        count(&mut counts, case);
    }
    let mut build_wait = None;
    if authority_gap.is_none()
        && let Some(wait) = evidence.wait
    {
        let (waiting_index, waiting_case) = records
            .iter()
            .enumerate()
            .find(|(_, record)| record.ticket == wait.ticket())
            .ok_or(PolicyError::InvalidInput(
                "build wait has no current declared case",
            ))?;
        let permits_wait = case_moves.is_empty()
            && cases
                .iter()
                .enumerate()
                .all(|(index, decision)| index == waiting_index || disposition_valid(decision));
        let answer = verify_wait(policy, waiting_case, wait, permits_wait)?;
        count(&mut counts, &answer);
        if answer.effect.result == EffectResult::Wait && answer.resolution == Resolution::Matched {
            cases[waiting_index] = answer.clone();
            missing.remove(&waiting_case.ticket);
        } else {
            missing.insert(
                waiting_case.ticket.clone(),
                answer
                    .missing_fact
                    .as_deref()
                    .unwrap_or("exact_build_wait")
                    .into(),
            );
        }
        build_wait = Some(answer);
    }

    let mut missing_halt = Vec::new();
    let mut exact_halt = evidence.halt_source_verified;
    for (record, decision) in records.iter().zip(&cases) {
        if !disposition_valid(decision) {
            continue;
        }
        match halt(record, decision) {
            HaltEvidence::Verified => {}
            HaltEvidence::Missing => missing_halt.push(record.ticket.clone()),
            HaltEvidence::Unavailable => {
                exact_halt = false;
                missing.insert(record.ticket.clone(), "exact_halt_evidence".into());
            }
        }
    }
    let dispositions_valid =
        authority_gap.is_none() && missing.is_empty() && cases.iter().all(disposition_valid);
    let unbound_children = evidence
        .children
        .map_or_else(Vec::new, |child| child.unbound_child_ids.clone());
    let independent_case_move = !case_moves.is_empty();
    let facts: Facts = [
        ("lane_authority_missing", Some(authority_gap.is_some())),
        ("lane_authority_verified", Some(authority_gap.is_none())),
        (
            "live_child_inventory_verified",
            evidence.children.map(|_| true),
        ),
        (
            "live_child_unbound",
            evidence.children.map(|_| !unbound_children.is_empty()),
        ),
        (
            "independent_case_move_available",
            Some(independent_case_move),
        ),
        ("unsettled_case_evidence_missing", Some(!missing.is_empty())),
        ("all_case_dispositions_valid", Some(dispositions_valid)),
        ("halt_evidence_missing", Some(!missing_halt.is_empty())),
        (
            "exact_halt_evidence_verified",
            Some(exact_halt && missing_halt.is_empty() && dispositions_valid),
        ),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value))
    .collect();
    let lane = policy.evaluate(&Input::Lane {
        facts,
        scope: evidence.scope.to_vec(),
        unbound_children,
        case_moves,
        missing_case_evidence: missing,
        missing_halt,
        due_stop_tickets: Vec::new(),
        missing_lane_source: authority_gap,
    })?;
    count(&mut counts, &lane);
    Ok(Evaluation {
        cases,
        lane,
        build_wait,
        counts,
        independent_case_move,
    })
}

fn lane_authority_gap(evidence: &LaneEvidence<'_>) -> Option<String> {
    if let Some(gap) = evidence.authority_gap {
        return Some(gap.into());
    }
    let Some(projection) = evidence.projection else {
        return Some("declared_case_ledger".into());
    };
    let present: BTreeSet<_> = projection
        .cases
        .iter()
        .map(|record| &record.ticket)
        .collect();
    if let Some(ticket) = evidence
        .scope
        .iter()
        .find(|ticket| projection.missing_tickets.contains(ticket) || !present.contains(ticket))
    {
        return Some(format!("declared_case:{ticket}"));
    }
    if present.len() != projection.cases.len()
        || projection
            .cases
            .iter()
            .any(|record| !evidence.scope.contains(&record.ticket))
        || !projection.missing_tickets.is_empty()
    {
        return Some("declared_case_projection".into());
    }
    None
}

/// Check independent moves for the accepted build without applying old case effects to the lane.
#[ix_trace_rs::implements("FR-058-AC-5")]
pub(super) fn resumed_build_pending_move(
    policy: &Policy,
    scope: &[String],
    projection: &Projection,
    children: &declared_child::Projection,
) -> Result<bool, PolicyError> {
    let evidence = LaneEvidence {
        scope,
        projection: Some(projection),
        children: Some(children),
        authority_gap: None,
        halt_source_verified: false,
        wait: None,
    };
    if lane_authority_gap(&evidence).is_some() || !children.unbound_child_ids.is_empty() {
        return Err(PolicyError::InvalidInput(
            "incomplete declared case or child evidence for the accepted build",
        ));
    }
    let records = &projection.cases;
    let cases = records
        .iter()
        .map(|record| evaluate_case(policy, record, Some(children)))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(!move_evidence(policy, records, &cases).0.is_empty())
}

pub(crate) fn evaluate_case(
    policy: &Policy,
    record: &CaseRecord,
    children: Option<&declared_child::Projection>,
) -> Result<Decision, PolicyError> {
    let mut facts = record.facts.clone();
    let mut triggers = record.triggers.clone();
    if record.state == "Merged"
        && let Some(required) = policy.verified_merge_trigger_facts()
    {
        let answered = adopt::verified_merge_for_case(record).is_some()
            && triggers.get("close") != Some(&Some(false))
            && required
                .iter()
                .all(|fact| facts.get(fact) != Some(&Some(false)));
        triggers.insert("close".into(), answered.then_some(true));
        for fact in required {
            facts.insert(fact.clone(), answered.then_some(true));
        }
    }
    if record.state == "Closed"
        && policy.verified_merge_trigger_facts().is_some()
        && !adopt::verified_close_for_case(record)
    {
        facts.insert("close_evidence_verified".into(), None);
    }
    if policy
        .fact_sources("dispatch_verified")
        .is_some_and(|sources| {
            sources.contains(&FactSource::RelayDispatch)
                && sources.contains(&FactSource::NativeJournal)
        })
        && let Some(children) = children
    {
        // The projection already joins the direct child to the current
        // native parent, assignment epoch and verified relay declaration.
        let mut delivery = children.bindings.iter().filter(|binding| {
            binding.kind == declared_child::Kind::Delivery
                && binding.tickets.len() == 1
                && binding.tickets[0] == record.ticket
        });
        if delivery.next().is_some() {
            let unique = delivery.next().is_none();
            let contradicted = facts.get("dispatch_verified") == Some(&Some(false));
            facts.insert(
                "dispatch_verified".into(),
                (unique && !contradicted).then_some(true),
            );
        }
    }
    let mut decision = policy.evaluate(&Input::Case {
        state: record.state.clone(),
        facts,
        triggers,
    })?;
    decision.ticket = Some(record.ticket.clone());
    Ok(decision)
}

fn move_evidence(
    policy: &Policy,
    records: &[CaseRecord],
    cases: &[Decision],
) -> (BTreeMap<String, Vec<String>>, BTreeMap<String, String>) {
    let settled: BTreeSet<_> = records
        .iter()
        .zip(cases)
        .filter(|(record, answer)| {
            answer.effect.result == EffectResult::Settled
                && answer.resolution == Resolution::Matched
                && !policy
                    .canonical_transitions()
                    .any(|edge| edge.from == record.state)
        })
        .map(|(record, _)| record.ticket.as_str())
        .collect();
    let mut moves = BTreeMap::new();
    let mut missing = BTreeMap::new();
    for (record, decision) in records.iter().zip(cases) {
        if decision.resolution == Resolution::Matched
            && decision.effect.result == EffectResult::Move
            && let Some(operation) = &decision.effect.operation
        {
            if decision.effect.owner != Some(Owner::CodeLead) {
                missing.insert(
                    record.ticket.clone(),
                    "declared_move_owner_authority".into(),
                );
            } else if let Some(blocker) = record
                .dependencies
                .iter()
                .find(|id| !settled.contains(id.as_str()))
            {
                missing.insert(record.ticket.clone(), format!("case_dependency:{blocker}"));
            } else {
                moves.insert(record.ticket.clone(), vec![operation.clone()]);
            }
        } else if !disposition_valid(decision) {
            missing.insert(
                record.ticket.clone(),
                decision
                    .missing_fact
                    .as_deref()
                    .unwrap_or("declared_case_disposition")
                    .into(),
            );
        }
    }
    (moves, missing)
}

fn disposition_valid(decision: &Decision) -> bool {
    decision.resolution == Resolution::Matched
        && matches!(
            decision.effect.result,
            EffectResult::Handoff | EffectResult::Settled | EffectResult::Wait
        )
}

#[ix_trace_rs::implements("FR-057-AC-26", "FR-057-AC-27")]
pub(crate) fn due_stop_tickets(
    policy: &Policy,
    projection: &Projection,
    declared: bool,
    halt_covers: impl Fn(&str) -> bool,
) -> Result<Vec<String>, PolicyError> {
    let records = &projection.cases;
    let cases = records
        .iter()
        .map(|record| evaluate_case(policy, record, None))
        .collect::<Result<Vec<_>, _>>()?;
    let (actionable, _) = move_evidence(policy, records, &cases);
    let protected_closure = declared && policy.verified_merge_trigger_facts().is_some();
    Ok(records
        .iter()
        .zip(cases)
        .filter(|(record, decision)| {
            let unresolved_closure = protected_closure
                && matches!(
                    decision.rule_id.as_deref(),
                    Some("CL-STOP-07" | "CL-STOP-08")
                )
                && !disposition_valid(decision);
            let recorded_assignment = record.revision == 1
                && record.state == "Assigned"
                && record.transition.to == "Assigned"
                && matches!(record.transition.operation.as_str(), "adopt" | "assign")
                && !disposition_valid(decision);
            unresolved_closure
                || !halt_covers(&record.ticket)
                    && (actionable.contains_key(&record.ticket) || recorded_assignment)
        })
        .map(|(record, _)| record.ticket.clone())
        .collect())
}

fn verify_wait(
    policy: &Policy,
    record: &CaseRecord,
    wait: &WaitStop,
    permits_wait: bool,
) -> Result<Decision, PolicyError> {
    use super::declared_policy::{PolicyFormat, embedded_legacy};

    if let WaitStop::Request { expected, observed } = wait {
        let current_case = expected.case_id == record.case_id
            && expected.ticket == record.ticket
            && expected.parent_session == record.binding.session
            && expected.assignment_generation == record.scope_revision;
        let facts = [
            ("wait_registration_current", current_case),
            ("accepted_nonterminal_build_request_verified", true),
            ("stop_admission_binding_matches", true),
            ("native_wait_halt_matches", true),
            ("lane_dispositions_permit_wait", permits_wait),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), Some(value)))
        .collect();
        return policy.evaluate(&Input::RequestBuild {
            phase: BuildPhase::Stop,
            state: record.state.clone(),
            facts,
            expected: expected.clone(),
            observed: observed.clone(),
        });
    }
    let WaitStop::Attempt(wait) = wait else {
        return Err(PolicyError::InvalidInput(
            "build wait attempt evidence unavailable",
        ));
    };
    let current_case = wait.expected.case_id == record.case_id
        && wait.expected.ticket == record.ticket
        && wait.expected.parent_session == record.binding.session
        && wait.expected.assignment_generation == record.scope_revision;
    let facts = [
        (
            "wait_registration_current",
            wait.registration_current
                .map(|verified| verified && current_case),
        ),
        ("running_build_verified", wait.running_build_verified),
        ("native_wait_halt_matches", wait.native_wait_halt_matches),
        ("lane_dispositions_permit_wait", Some(permits_wait)),
    ]
    .into_iter()
    .map(|(key, value)| (key.to_owned(), value))
    .collect();
    let wait_policy = match policy.format() {
        PolicyFormat::V1 => policy,
        PolicyFormat::V2 => embedded_legacy()?,
    };
    wait_policy.evaluate(&Input::Build {
        phase: BuildPhase::Stop,
        state: record.state.clone(),
        facts,
        expected: wait.expected.clone(),
        observed: wait.observed.clone(),
    })
}

fn count(counts: &mut BTreeMap<Resolution, u64>, decision: &Decision) {
    let count = counts.entry(decision.resolution).or_default();
    *count = count.saturating_add(1);
}

#[cfg(all(test, feature = "declared-lead-policy"))]
mod tests;
