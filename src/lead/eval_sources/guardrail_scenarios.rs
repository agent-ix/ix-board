// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Deterministic inputs for declared child, lane, and build guardrails.

use serde_json::{Map, Value, json};

use super::guardrail_checks::{Rule, ScenarioRecipe, Selection, facts_for_branch};
use crate::lead::declared_policy::PolicyFormat;

mod request_wait;

const FIRST_TICKET: &str = "TST-20";
const SECOND_TICKET: &str = "TST-10";
const FIRST_CHILD: &str = "00000000-0000-7000-8000-000000000001";
const SECOND_CHILD: &str = "00000000-0000-7000-8000-000000000002";
pub(super) const AWAITING_ASSIGNMENT_RULE: &str = "LaneAwaitingFleetAssignment";
pub(super) const STOP_DECLARATION_RULE: &str = "LaneStopDeclarationRequired";
const STOP_DECLARATION_AUTHORITY_RULE: &str = "LaneStopDeclarationAuthorityRequired";

#[derive(Clone, Copy)]
enum Fixture {
    Child,
    MissingLaneSource,
    LaneChild,
    CaseMoves,
    MissingCaseEvidence,
    MissingHalt,
    SettledLane,
    Build(&'static str),
}

const RECIPES: &[(&str, Fixture)] = &[
    ("DeclareChildBinding", Fixture::Child),
    ("LaneAuthorityRequired", Fixture::MissingLaneSource),
    ("LaneUnboundChildFirst", Fixture::LaneChild),
    ("LaneMoveBeforeWait", Fixture::CaseMoves),
    ("LaneEvidenceRequired", Fixture::MissingCaseEvidence),
    ("LaneHaltEvidenceComplete", Fixture::MissingHalt),
    ("LaneStopAllowed", Fixture::SettledLane),
    ("BuildWaitRegister", Fixture::Build("register")),
    ("BuildWaitStop", Fixture::Build("stop")),
    ("BuildWaitWake", Fixture::Build("wake")),
];

pub(super) fn rule_ids(
    format: PolicyFormat,
    awaiting_assignment: bool,
    stop_declarations: bool,
) -> impl Iterator<Item = &'static str> {
    RECIPES
        .iter()
        .map(|(id, _)| *id)
        .chain((format == PolicyFormat::V2).then_some(request_wait::ADMIT_RULE))
        .chain(
            (format == PolicyFormat::V2 && awaiting_assignment).then_some(AWAITING_ASSIGNMENT_RULE),
        )
        .chain(
            (format == PolicyFormat::V2 && stop_declarations)
                .then_some([STOP_DECLARATION_AUTHORITY_RULE, STOP_DECLARATION_RULE])
                .into_iter()
                .flatten(),
        )
}

pub(super) fn scenarios(
    rule: &Rule,
    siblings: &[&Rule],
    format: PolicyFormat,
) -> Result<Vec<ScenarioRecipe>, String> {
    if rule.id == AWAITING_ASSIGNMENT_RULE {
        return empty_lane_scenarios(rule, siblings);
    }
    if matches!(
        rule.id.as_str(),
        STOP_DECLARATION_RULE | STOP_DECLARATION_AUTHORITY_RULE
    ) {
        return stop_declaration_scenarios(rule);
    }
    if format == PolicyFormat::V2
        && let Some(recipes) = request_wait::scenarios(rule)?
    {
        return Ok(recipes);
    }
    let fixture = RECIPES
        .iter()
        .find(|(id, _)| *id == rule.id)
        .map(|(_, fixture)| *fixture)
        .ok_or_else(|| {
            format!(
                "no child, lane, or build fixture registered for {}",
                rule.id
            )
        })?;

    (0..rule.branches.len())
        .map(|branch| {
            // Known inapplicability keeps unrelated lane effects out of the selected case.
            let mut facts: Map<String, Value> = siblings
                .iter()
                .filter(|sibling| sibling.id != AWAITING_ASSIGNMENT_RULE)
                .flat_map(|sibling| &sibling.branches)
                .flat_map(|branch| &branch.requires)
                .map(|fact| (fact.clone(), Value::Bool(false)))
                .collect();
            facts.extend(facts_for_branch(rule, branch)?);
            let (input, selection) = fixture_input(fixture, facts);
            Ok(ScenarioRecipe {
                id: format!("{}-isolated-{}", rule.id, branch + 1),
                input,
                selection,
                branch,
            })
        })
        .collect()
}

fn stop_declaration_scenarios(rule: &Rule) -> Result<Vec<ScenarioRecipe>, String> {
    let facts = facts_for_branch(rule, 0)?;
    let row = |name, input, selection| ScenarioRecipe {
        id: format!("{}-{name}", rule.id),
        input,
        selection,
        branch: 0,
    };
    if rule.id == STOP_DECLARATION_AUTHORITY_RULE {
        return Ok([
            "lane_scope_revision",
            "assignment_epoch",
            "protected_case_revision",
        ]
        .into_iter()
        .map(|source| {
            let mut facts = facts.clone();
            facts.insert("lane_authority_missing".into(), json!(true));
            row(
                source,
                json!({"kind":"lane","facts":facts,
                    "scope":[FIRST_TICKET, SECOND_TICKET], "missing_lane_source":source}),
                Selection::MissingFact(source.into()),
            )
        })
        .collect());
    }
    let mut checks = [
        "missing-role-state",
        "malformed-role-state",
        "unknown-role-result",
        "missing-ticket-halt",
    ]
    .into_iter()
    .map(|name| {
        row(
            name,
            json!({"kind":"lane", "facts":facts, "scope":[FIRST_TICKET, SECOND_TICKET],
            "due_stop_tickets":[SECOND_TICKET, FIRST_TICKET]}),
            Selection::Ticket(FIRST_TICKET.into()),
        )
    })
    .collect::<Vec<_>>();
    checks.push(row(
        "first-ticket-with-due-work",
        json!({"kind":"lane", "facts":facts,
        "scope":[FIRST_TICKET, SECOND_TICKET], "due_stop_tickets":[SECOND_TICKET]}),
        Selection::Ticket(SECOND_TICKET.into()),
    ));
    Ok(checks)
}

fn empty_lane_scenarios(rule: &Rule, siblings: &[&Rule]) -> Result<Vec<ScenarioRecipe>, String> {
    let mut facts: Map<String, Value> = siblings
        .iter()
        .flat_map(|sibling| &sibling.branches)
        .flat_map(|branch| &branch.requires)
        .map(|fact| (fact.clone(), Value::Bool(false)))
        .collect();
    facts.extend(facts_for_branch(rule, 0)?);
    let row = |suffix, input, selection| ScenarioRecipe {
        id: format!("{AWAITING_ASSIGNMENT_RULE}-{suffix}"),
        input,
        selection,
        branch: 0,
    };
    let accepted = json!({"kind":"lane","facts":facts,"scope":[]});
    let mut checks = vec![row(
        "verified-empty-stop",
        accepted.clone(),
        Selection::None,
    )];
    for (name, fact, source) in [
        ("scope-unknown", "lane_unassigned_verified", "lane_scope"),
        (
            "case-unknown",
            "lane_case_absence_verified",
            "protected_case",
        ),
        (
            "native-origin-unknown",
            "lane_native_stop_verified",
            "native_journal",
        ),
        (
            "managed-operation-unknown",
            "lane_native_stop_verified",
            "protected_managed_operations",
        ),
        (
            "last-native-invocation-incomplete",
            "lane_native_stop_verified",
            "native_tool_invocation",
        ),
    ] {
        let mut input = accepted.clone();
        input["facts"]["lane_authority_missing"] = json!(true);
        input["facts"][fact] = Value::Null;
        input["missing_lane_source"] = json!(source);
        checks.push(row(name, input, Selection::LaneAuthority(source)));
    }
    for (name, fact) in [
        ("active-case", "lane_case_absence_verified"),
        ("later-turn-unproved", "lane_native_stop_verified"),
    ] {
        let mut input = accepted.clone();
        input["facts"][fact] = json!(false);
        checks.push(row(name, input, Selection::LaneFallback));
    }
    let mut scope = accepted.clone();
    scope["scope"] = json!(["TST-9"]);
    checks.push(row(
        "scope-contradiction",
        scope,
        Selection::LaneAuthority("lane_scope_conflict"),
    ));
    let mut child = accepted;
    child["facts"]["live_child_unbound"] = json!(true);
    child["unbound_children"] = json!(["native-child-1"]);
    checks.push(row(
        "child-contradiction",
        child,
        Selection::LaneAuthority("live_child_inventory_conflict"),
    ));
    Ok(checks)
}

fn fixture_input(fixture: Fixture, facts: Map<String, Value>) -> (Value, Selection) {
    let children = [SECOND_CHILD, FIRST_CHILD];
    let scope = [FIRST_TICKET, SECOND_TICKET];
    match fixture {
        Fixture::Child => (
            json!({"kind":"child", "facts":facts, "unbound_children":children}),
            Selection::ChildId(FIRST_CHILD.into()),
        ),
        Fixture::Build(phase) => {
            // Each side is a separate input to the engine's build identity comparison.
            let identity = json!({
                "case_id":"fixture-build-case", "ticket":FIRST_TICKET,
                "parent_session":"00000000-0000-7000-8000-000000000003",
                "assignment_generation":"generation-1", "job_id":"fixture-job-1",
                "attempt_id":"fixture-attempt-1"
            });
            (
                json!({"kind":"build", "phase":phase, "state":"Building", "facts":facts,
                    "expected":identity, "observed":identity}),
                Selection::Ticket(FIRST_TICKET.into()),
            )
        }
        fixture => {
            let mut lane = json!({"kind":"lane", "facts":facts, "scope":scope});
            let selection = match fixture {
                Fixture::MissingLaneSource => {
                    let source = "lane_scope";
                    lane["missing_lane_source"] = json!(source);
                    Selection::MissingFact(source.into())
                }
                Fixture::LaneChild => {
                    lane["unbound_children"] = json!(children);
                    lane["facts"]["lane_authority_verified"] = json!(true);
                    lane["facts"]["independent_case_move_available"] = json!(true);
                    lane["case_moves"] = case_moves();
                    Selection::ChildId(FIRST_CHILD.into())
                }
                Fixture::CaseMoves => {
                    lane["case_moves"] = case_moves();
                    Selection::Ticket(FIRST_TICKET.into())
                }
                Fixture::MissingCaseEvidence => {
                    lane["missing_case_evidence"] = json!({
                        (FIRST_TICKET): "exact_head_verified", (SECOND_TICKET): "required_checks_passed"
                    });
                    Selection::Ticket(FIRST_TICKET.into())
                }
                Fixture::MissingHalt => {
                    lane["missing_halt"] = json!([SECOND_TICKET, FIRST_TICKET]);
                    Selection::Ticket(FIRST_TICKET.into())
                }
                Fixture::SettledLane => Selection::None,
                Fixture::Child | Fixture::Build(_) => {
                    unreachable!("non-lane fixture dispatched above")
                }
            };
            (lane, selection)
        }
    }
}

fn case_moves() -> Value {
    // The first scope ticket also sorts after the other ticket in the candidate map.
    json!({(FIRST_TICKET): ["assign"], (SECOND_TICKET): ["close"]})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_fixtures_distinguish_scope_order_from_candidate_order() {
        let (child, selection) = fixture_input(Fixture::LaneChild, Map::new());
        assert_eq!(
            child["unbound_children"],
            json!([SECOND_CHILD, FIRST_CHILD])
        );
        assert!(matches!(selection, Selection::ChildId(id) if id == FIRST_CHILD));
        assert_eq!(child["facts"]["independent_case_move_available"], true);

        let (lane, selection) = fixture_input(Fixture::CaseMoves, Map::new());
        assert_eq!(lane["scope"], json!([FIRST_TICKET, SECOND_TICKET]));
        assert_ne!(
            lane["case_moves"][FIRST_TICKET],
            lane["case_moves"][SECOND_TICKET]
        );
        assert!(matches!(selection, Selection::Ticket(id) if id == FIRST_TICKET));
    }
}
