// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Generate deterministic private conformance inputs for the Board evaluator.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

use serde::{Deserialize, Serialize, de::IgnoredAny};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::{
    guardrail_coverage::{DeclaredGuardrail, RuleGroup, bind_scenarios},
    guardrail_scenarios,
};
use crate::lead::declared_policy::{CaseTriggerSource, PolicyFormat};

// These are fixture inputs. Rule IDs and outcomes for them come from the policy.
const CASE_STATES: &[&str] = &[
    "Planned",
    "Ready",
    "Assigned",
    "Building",
    "InReview",
    "Fixing",
    "Merged",
    "Closed",
    "Blocked",
    "Escalated",
    "Cancelled",
];

#[derive(Deserialize)]
pub(super) struct Rule {
    pub(super) id: String,
    state: Option<String>,
    pub(super) branches: Vec<Branch>,
}

#[derive(Deserialize)]
pub(super) struct Branch {
    pub(super) requires: Vec<String>,
    pub(super) effect: Value,
}

#[derive(Deserialize)]
struct OperationEvidence {
    requires: Vec<String>,
}

#[derive(Deserialize)]
struct Policy {
    format: String,
    facts: BTreeMap<String, IgnoredAny>,
    operation_evidence: BTreeMap<String, OperationEvidence>,
    #[serde(default)]
    case_trigger_sources: BTreeMap<String, CaseTriggerSource>,
    case_rules: Vec<Rule>,
    child_rule: Rule,
    lane_rules: Vec<Rule>,
    build_wait_rules: Vec<Rule>,
    lane_fallback: Value,
}

impl Policy {
    fn groups(&self) -> [(RuleGroup, &[Rule]); 4] {
        [
            (RuleGroup::Case, &self.case_rules),
            (RuleGroup::Child, std::slice::from_ref(&self.child_rule)),
            (RuleGroup::Lane, &self.lane_rules),
            (RuleGroup::BuildWait, &self.build_wait_rules),
        ]
    }
}

pub(super) enum Selection {
    None,
    Ticket(String),
    ChildId(String),
    MissingFact(String),
    BuildRefused(Option<&'static str>),
    LaneAuthority(&'static str),
    LaneFallback,
    CaseUnknown(&'static str),
}

pub(super) struct ScenarioRecipe {
    pub(super) id: String,
    pub(super) input: Value,
    pub(super) selection: Selection,
    pub(super) branch: usize,
}

#[derive(Serialize)]
struct Scenario {
    id: String,
    input: Value,
    expect: Map<String, Value>,
}

#[derive(Serialize)]
struct Check {
    rule_id: String,
    scenarios: Vec<Scenario>,
}

#[derive(Serialize)]
struct Checks {
    format: &'static str,
    policy_sha256: String,
    checks: Vec<Check>,
}

/// Generate the private checks file from the exact supplied policy bytes. An
/// existing output is preserved. Generation never calls Board or a provider.
pub fn write_checks(policy: &Path, output: &Path) -> Result<(), String> {
    let bytes = fs::read(policy).map_err(|error| format!("read policy: {error}"))?;
    let checks = generate(&bytes)?;
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| format!("create private checks file: {error}"))?;
    serde_json::to_writer_pretty(&mut file, &checks)
        .map_err(|error| format!("serialize checks: {error}"))?;
    io::Write::write_all(&mut file, b"\n").map_err(|error| format!("write checks: {error}"))?;
    file.persist_noclobber(output)
        .map_err(|error| format!("publish private checks file: {error}"))?;
    Ok(())
}

fn generate(bytes: &[u8]) -> Result<Checks, String> {
    let policy: Policy = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    let format = match policy.format.as_str() {
        "lifecycle-lead-stop/1" => PolicyFormat::V1,
        "lifecycle-lead-stop/2" => PolicyFormat::V2,
        _ => {
            return Err(format!(
                "unsupported lead Stop policy format {:?}",
                policy.format
            ));
        }
    };
    let case_ids = CASE_STATES
        .iter()
        .map(|state| {
            let mut matching = policy
                .case_rules
                .iter()
                .filter(|rule| rule.state.as_deref() == Some(*state));
            let rule = matching
                .next()
                .ok_or_else(|| format!("case fixture state {state} has no declared rule"))?;
            if matching.next().is_some() {
                return Err(format!(
                    "case fixture state {state} has multiple declared rules"
                ));
            }
            Ok(rule.id.clone())
        })
        .collect::<Result<Vec<_>, String>>()?;
    let awaiting_assignment = policy
        .lane_rules
        .iter()
        .any(|rule| rule.id == guardrail_scenarios::AWAITING_ASSIGNMENT_RULE);
    let stop_declarations = policy
        .lane_rules
        .iter()
        .any(|rule| rule.id == guardrail_scenarios::STOP_DECLARATION_RULE);
    let registry: Vec<_> = case_ids
        .into_iter()
        .chain(
            guardrail_scenarios::rule_ids(format, awaiting_assignment, stop_declarations)
                .map(str::to_owned),
        )
        .collect();
    let groups = policy.groups();
    let declared = groups
        .iter()
        .flat_map(|(group, rules)| {
            rules.iter().map(|rule| DeclaredGuardrail {
                group: *group,
                id: rule.id.clone(),
            })
        })
        .collect();
    let ordered =
        bind_scenarios(declared, &registry, String::as_str).map_err(|error| error.to_string())?;
    let mut ids = BTreeSet::new();
    let mut checks = Vec::with_capacity(ordered.len());
    for binding in ordered {
        let siblings: Vec<_> = groups
            .iter()
            .find(|(group, _)| *group == binding.rule.group)
            .into_iter()
            .flat_map(|(_, rules)| rules.iter())
            .collect();
        let rule = siblings
            .iter()
            .copied()
            .find(|rule| rule.id == *binding.scenario)
            .ok_or_else(|| format!("missing rule {} after coverage binding", binding.rule.id))?;
        let recipes = if binding.rule.group == RuleGroup::Case {
            case_scenarios(
                rule,
                &policy.operation_evidence,
                policy.case_trigger_sources.get("close"),
            )?
        } else {
            guardrail_scenarios::scenarios(rule, &siblings, format)?
        };
        if recipes.is_empty() {
            return Err(format!("{} has no executable scenario", rule.id));
        }
        let mut scenarios = Vec::with_capacity(recipes.len());
        for recipe in recipes {
            if recipe.id.trim().is_empty() || !ids.insert(recipe.id.clone()) {
                return Err(format!(
                    "{} has a blank or duplicate scenario ID {:?}",
                    rule.id, recipe.id
                ));
            }
            let facts = recipe.input["facts"]
                .as_object()
                .ok_or("scenario has no fact object")?;
            for (id, value) in facts {
                if !policy.facts.contains_key(id) || !(value.is_boolean() || value.is_null()) {
                    return Err(format!(
                        "{} uses undeclared or invalid fact {id}",
                        recipe.id
                    ));
                }
            }
            let authority = policy
                .lane_rules
                .iter()
                .find(|rule| rule.id == "LaneAuthorityRequired");
            let expect = expectation(
                rule,
                &policy.child_rule,
                &policy.lane_fallback,
                authority,
                &recipe,
            )?;
            scenarios.push(Scenario {
                id: recipe.id,
                input: recipe.input,
                expect,
            });
        }
        checks.push(Check {
            rule_id: binding.rule.id,
            scenarios,
        });
    }
    Ok(Checks {
        format: format.checks_format(),
        policy_sha256: format!("{:x}", Sha256::digest(bytes)),
        checks,
    })
}

fn case_scenarios(
    rule: &Rule,
    operation_evidence: &BTreeMap<String, OperationEvidence>,
    close_source: Option<&CaseTriggerSource>,
) -> Result<Vec<ScenarioRecipe>, String> {
    let state = rule.state.as_deref().ok_or("case rule has no state")?;
    let operations: Map<String, Value> = rule
        .branches
        .iter()
        .filter(|branch| branch.effect["result"] == "move")
        .filter_map(|branch| branch.effect["operation"].as_str())
        .map(|operation| (operation.into(), Value::Bool(false)))
        .collect();
    let mut scenarios = rule.branches.iter().enumerate().map(|(index, branch)| {
        let mut facts = facts_for_branch(rule, index)?;
        let mut triggers = operations.clone();
        if let Some(operation) = branch.effect["operation"].as_str() {
            if let Some(evidence) = operation_evidence.get(operation) {
                facts.extend(evidence.requires.iter().map(|id| (id.clone(), Value::Bool(true))));
            }
            if branch.effect["result"] == "move" {
                triggers.insert(operation.into(), Value::Bool(true));
            }
        }
        Ok(ScenarioRecipe {
            id: format!("{}-branch-{}", rule.id, index + 1),
            input: json!({"kind": "case", "state": state, "facts": facts, "triggers": triggers}),
            branch: index,
            selection: Selection::None,
        })
    }).collect::<Result<Vec<_>, String>>()?;
    if let Some(close) = close_source.filter(|source| source.case_rule == rule.id) {
        let facts: Map<String, Value> = close
            .facts
            .iter()
            .map(|fact| (fact.clone(), json!(true)))
            .collect();
        let branch = rule
            .branches
            .len()
            .checked_sub(1)
            .ok_or("missing close fallback")?;
        scenarios.push(ScenarioRecipe {
            id: format!("{}-no-recorded-close", rule.id),
            input: json!({"kind":"case","state":state,"facts":facts,"triggers":{}}),
            selection: Selection::CaseUnknown("recorded_case_triggers"),
            branch,
        });
        let mut facts = facts;
        facts.insert("merge_verified".into(), Value::Null);
        scenarios.push(ScenarioRecipe {
            id: format!("{}-unverified-protected-merge", rule.id),
            input: json!({"kind":"case","state":state,"facts":facts,"triggers":{"close":true}}),
            selection: Selection::CaseUnknown("merge_verified"),
            branch,
        });
    }
    Ok(scenarios)
}

pub(super) fn facts_for_branch(rule: &Rule, index: usize) -> Result<Map<String, Value>, String> {
    let branch = branch_at(rule, index)?;
    let mut facts: Map<_, _> = rule
        .branches
        .iter()
        .flat_map(|branch| &branch.requires)
        .map(|id| (id.clone(), Value::Bool(false)))
        .collect();
    facts.extend(
        branch
            .requires
            .iter()
            .map(|id| (id.clone(), Value::Bool(true))),
    );
    Ok(facts)
}

fn branch_at(rule: &Rule, index: usize) -> Result<&Branch, String> {
    rule.branches
        .get(index)
        .ok_or_else(|| format!("{} has no branch {}", rule.id, index + 1))
}

fn expectation(
    rule: &Rule,
    child: &Rule,
    lane_fallback: &Value,
    lane_authority: Option<&Rule>,
    recipe: &ScenarioRecipe,
) -> Result<Map<String, Value>, String> {
    let branch = branch_at(rule, recipe.branch)?;
    let (rule_id, effect) = match recipe.selection {
        Selection::BuildRefused(_) => (Some(rule.id.as_str()), lane_fallback),
        Selection::LaneFallback => (None, lane_fallback),
        Selection::LaneAuthority(_) => {
            let authority =
                lane_authority.ok_or("empty lane negative fixture has no lane authority rule")?;
            (
                Some(authority.id.as_str()),
                &branch_at(authority, 0)?.effect,
            )
        }
        _ => (Some(rule.id.as_str()), &branch.effect),
    };
    let referenced = if let Some(reference) = effect["rule"].as_str() {
        if reference != child.id || child.branches.len() != 1 {
            return Err(format!(
                "{} has an unresolved child effect {reference}",
                rule.id
            ));
        }
        let effect = &child.branches[0].effect;
        Some(effect)
    } else {
        None
    };
    if !effect["result"].is_string() {
        return Err(format!("{} has no declared result", rule.id));
    }
    let mut expect = Map::new();
    if let Some(rule_id) = rule_id {
        expect.insert("rule_id".into(), json!(rule_id));
    }
    let resolution = if matches!(recipe.selection, Selection::BuildRefused(_)) {
        "build_refused"
    } else if matches!(recipe.selection, Selection::LaneFallback) {
        "lane_fallback"
    } else if matches!(recipe.selection, Selection::CaseUnknown(_)) {
        "on_unknown"
    } else if recipe.input["kind"] == "case"
        && effect["result"] == "hold"
        && branch.requires.is_empty()
    {
        "case_fallback"
    } else {
        "matched"
    };
    expect.insert("resolution".into(), json!(resolution));
    for key in [
        "result",
        "instruction",
        "operation",
        "owner",
        "disposition",
        "lifecycle",
        "substate",
        "delivery",
        "tracker_read",
    ] {
        if let Some(value) = effect
            .get(key)
            .or_else(|| referenced.and_then(|effect| effect.get(key)))
        {
            expect.insert(key.into(), value.clone());
        }
    }
    let selected = match &recipe.selection {
        Selection::None | Selection::LaneFallback => None,
        Selection::Ticket(ticket) => {
            match effect["instruction"].as_str() {
                Some("selected_case_move") => {
                    let moves = recipe.input["case_moves"][ticket]
                        .as_array()
                        .ok_or("selected fixture case has no moves")?;
                    let [operation] = moves.as_slice() else {
                        return Err("selected fixture case does not have one exact move".into());
                    };
                    if operation.as_str().is_none_or(str::is_empty) {
                        return Err("selected fixture move is not a named operation".into());
                    }
                    expect.insert("operation".into(), operation.clone());
                }
                Some("verify_case_evidence") if recipe.input["kind"] == "lane" => {
                    let fact = recipe.input["missing_case_evidence"][ticket]
                        .as_str()
                        .filter(|fact| !fact.is_empty())
                        .ok_or("selected fixture case has no missing fact")?;
                    expect.insert("missing_fact".into(), json!(fact));
                }
                _ => {}
            }
            Some(("ticket", ticket))
        }
        Selection::ChildId(child) => Some(("child_id", child)),
        Selection::MissingFact(fact) => Some(("missing_fact", fact)),
        Selection::LaneAuthority(fact) => {
            expect.insert("missing_fact".into(), json!(fact));
            None
        }
        Selection::BuildRefused(gap) => {
            if let Some(gap) = gap {
                expect.insert("missing_fact".into(), json!(gap));
            }
            None
        }
        Selection::CaseUnknown(fact) => {
            expect.insert("missing_fact".into(), json!(fact));
            None
        }
    };
    if let Some((key, value)) = selected {
        expect.insert(key.into(), json!(value));
    }
    Ok(expect)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generator_requires_the_supported_format_and_every_group() {
        let mut document = json!({"format":"unknown/1","facts":{},"operation_evidence":{},"case_rules":[],"child_rule":{"id":"child","branches":[]},"lane_rules":[],"build_wait_rules":[],"lane_fallback":{}});
        let reason = generate(&serde_json::to_vec(&document).unwrap())
            .err()
            .unwrap();
        assert!(reason.contains("unsupported lead Stop policy format"));
        document["format"] = json!("lifecycle-lead-stop/1");
        document.as_object_mut().unwrap().remove("build_wait_rules");
        let reason = generate(&serde_json::to_vec(&document).unwrap())
            .err()
            .unwrap();
        assert!(reason.contains("missing field `build_wait_rules`"));
    }

    #[test]
    fn case_recipes_use_the_selected_operation_evidence_and_refute_other_triggers() {
        let rule: Rule = serde_json::from_value(json!({
            "id": "case-review", "state": "Review",
            "branches": [
                {"effect":{"operation":"advance","owner":"reviewer","result":"move"},"requires":["approved"]},
                {"effect":{"operation":"request_changes","owner":"reviewer","result":"move"},"requires":["findings"]},
                {"effect":{"instruction":"verify_case_evidence","result":"hold"},"requires":[]}
            ]
        })).unwrap();
        let evidence = BTreeMap::from([(
            "advance".into(),
            OperationEvidence {
                requires: vec!["verified".into()],
            },
        )]);
        let cases = case_scenarios(&rule, &evidence, None).unwrap();
        assert_eq!(
            cases[0].input["facts"],
            json!({"approved":true,"findings":false,"verified":true})
        );
        assert_eq!(
            cases[0].input["triggers"],
            json!({"advance":true,"request_changes":false})
        );
        assert_eq!(
            cases[2].input["triggers"],
            json!({"advance":false,"request_changes":false})
        );
        let expected = expectation(&rule, &rule, &Value::Null, None, &cases[0]).unwrap();
        assert_eq!(
            json!(expected),
            json!({"rule_id":"case-review","operation":"advance","owner":"reviewer","result":"move","resolution":"matched"})
        );
        assert_eq!(
            expectation(&rule, &rule, &Value::Null, None, &cases[2]).unwrap()["resolution"],
            "case_fallback"
        );
    }

    #[test]
    fn lane_selection_projects_the_fixture_move_or_missing_fact() {
        let rule = |instruction: &str| {
            serde_json::from_value::<Rule>(json!({
            "id":"lane-due", "branches":[{"effect":{"result":"hold","instruction":instruction},"requires":[]}]
        })).unwrap()
        };
        let fixture = ScenarioRecipe {
            id: "lane-due-selection".into(),
            input: json!({"kind":"lane","case_moves":{"TASK-10":["resume"]},"missing_case_evidence":{"TASK-10":"recorded_case_triggers"}}),
            selection: Selection::Ticket("TASK-10".into()),
            branch: 0,
        };
        let move_rule = rule("selected_case_move");
        let evidence_rule = rule("verify_case_evidence");
        let selected_move =
            expectation(&move_rule, &move_rule, &Value::Null, None, &fixture).unwrap();
        assert_eq!(selected_move["operation"], "resume");
        let evidence =
            expectation(&evidence_rule, &evidence_rule, &Value::Null, None, &fixture).unwrap();
        assert_eq!(evidence["ticket"], "TASK-10");
        assert_eq!(evidence["missing_fact"], "recorded_case_triggers");
    }
}
