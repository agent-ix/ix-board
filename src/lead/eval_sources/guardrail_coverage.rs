// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Join the declared lead Stop guardrails to the executable scenario registry.

use std::collections::BTreeMap;

use serde::Deserialize;

pub(super) const POLICY_FORMAT: &str = "lifecycle-lead-stop/1";

/// The sections of the authoritative export, in generation order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleGroup {
    Case,
    Child,
    Lane,
    BuildWait,
}

/// The identity and group needed for coverage. Rule behavior stays in the export.
#[derive(Debug, PartialEq, Eq)]
pub struct DeclaredGuardrail {
    pub group: RuleGroup,
    pub id: String,
}

/// The registry in which an invalid ID was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Registry {
    Declared,
    Executable,
}

/// Coverage defects. Positions are one-based in the flattened export or scenario registry.
#[derive(Debug, PartialEq, Eq)]
pub enum CoverageIssue {
    Blank {
        registry: Registry,
        position: usize,
    },
    Duplicate {
        registry: Registry,
        id: String,
        positions: Vec<usize>,
    },
    MissingScenario(String),
    OrphanScenario(String),
}

/// Invalid IDs or a difference between the declared and executable sets.
#[derive(Debug, thiserror::Error)]
#[error("guardrail coverage mismatch: {0:?}")]
pub struct CoverageError(pub Vec<CoverageIssue>);

/// An unreadable or unrecognized authoritative export.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("invalid lead Stop export: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unsupported lead Stop export format {0:?}")]
    Format(String),
}

/// One generator input in declared order, paired with the executable implementation.
#[derive(Debug)]
pub struct BoundScenario<'a, T> {
    pub rule: DeclaredGuardrail,
    pub scenario: &'a T,
}

#[derive(Deserialize)]
struct RuleId {
    id: String,
}

#[derive(Deserialize)]
struct ExportIds {
    format: String,
    case_rules: Vec<RuleId>,
    child_rule: RuleId,
    lane_rules: Vec<RuleId>,
    build_wait_rules: Vec<RuleId>,
}

/// Project IDs from the explicit authoritative bytes, preserving group and row order.
/// The full rule loader owns validation and interpretation of branches and effects.
pub fn declared_guardrails(bytes: &[u8]) -> Result<Vec<DeclaredGuardrail>, ExportError> {
    let export: ExportIds = serde_json::from_slice(bytes)?;
    if export.format != POLICY_FORMAT {
        return Err(ExportError::Format(export.format));
    }
    Ok([
        (RuleGroup::Case, export.case_rules),
        (RuleGroup::Child, vec![export.child_rule]),
        (RuleGroup::Lane, export.lane_rules),
        (RuleGroup::BuildWait, export.build_wait_rules),
    ]
    .into_iter()
    .flat_map(|(group, rules)| {
        rules
            .into_iter()
            .map(move |rule| DeclaredGuardrail { group, id: rule.id })
    })
    .collect())
}

/// Bind every declaration to one executable scenario and reject coverage defects.
/// Callers with a fully typed export can project its IDs directly and skip JSON decoding here.
pub fn bind_scenarios<T>(
    rules: Vec<DeclaredGuardrail>,
    scenarios: &[T],
    scenario_id: impl Fn(&T) -> &str,
) -> Result<Vec<BoundScenario<'_, T>>, CoverageError> {
    let mut issues = Vec::new();
    let declared = index(
        rules.iter().map(|rule| rule.id.as_str()),
        Registry::Declared,
        &mut issues,
    );
    let executable = index(
        scenarios.iter().map(scenario_id),
        Registry::Executable,
        &mut issues,
    );
    issues.extend(
        declared
            .keys()
            .filter(|id| !executable.contains_key(*id))
            .map(|id| CoverageIssue::MissingScenario((*id).to_owned())),
    );
    issues.extend(
        executable
            .keys()
            .filter(|id| !declared.contains_key(*id))
            .map(|id| CoverageIssue::OrphanScenario((*id).to_owned())),
    );
    if !issues.is_empty() {
        return Err(CoverageError(issues));
    }
    Ok(rules
        .into_iter()
        .map(|rule| BoundScenario {
            scenario: &scenarios[executable[rule.id.as_str()][0] - 1],
            rule,
        })
        .collect())
}

fn index<'a>(
    ids: impl Iterator<Item = &'a str>,
    registry: Registry,
    issues: &mut Vec<CoverageIssue>,
) -> BTreeMap<&'a str, Vec<usize>> {
    let mut occurrences = BTreeMap::<_, Vec<_>>::new();
    for (offset, id) in ids.enumerate() {
        let position = offset + 1;
        if id.trim().is_empty() {
            issues.push(CoverageIssue::Blank { registry, position });
        } else {
            occurrences.entry(id).or_default().push(position);
        }
    }
    issues.extend(
        occurrences
            .iter()
            .filter(|(_, positions)| positions.len() > 1)
            .map(|(&id, positions)| CoverageIssue::Duplicate {
                registry,
                id: id.to_owned(),
                positions: positions.clone(),
            }),
    );
    occurrences
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn export(case_ids: &[&str], child_id: &str, lane_ids: &[&str], wait_ids: &[&str]) -> Vec<u8> {
        let row = |id: &str| json!({"id": id, "branches": [{"requires": [], "effect": {}}]});
        let rows = |ids: &[&str]| ids.iter().map(|id| row(id)).collect::<Vec<_>>();
        serde_json::to_vec(&json!({
            "format": "lifecycle-lead-stop/1",
            "case_rules": rows(case_ids),
            "child_rule": row(child_id),
            "lane_rules": rows(lane_ids),
            "build_wait_rules": rows(wait_ids),
        }))
        .unwrap()
    }

    #[test]
    fn generation_follows_declared_groups_and_row_order() {
        let rules = declared_guardrails(&export(&["Zulu", "Alpha"], "Child", &["Lane"], &["Wait"]))
            .unwrap();
        let registry = [
            ("Wait", 50),
            ("Lane", 40),
            ("Child", 30),
            ("Alpha", 20),
            ("Zulu", 10),
        ];
        let generated = bind_scenarios(rules, &registry, |scenario| scenario.0).unwrap();
        assert_eq!(
            generated
                .iter()
                .map(|binding| (
                    binding.rule.group,
                    binding.rule.id.as_str(),
                    binding.scenario.1
                ))
                .collect::<Vec<_>>(),
            vec![
                (RuleGroup::Case, "Zulu", 10),
                (RuleGroup::Case, "Alpha", 20),
                (RuleGroup::Child, "Child", 30),
                (RuleGroup::Lane, "Lane", 40),
                (RuleGroup::BuildWait, "Wait", 50),
            ],
        );
    }

    #[test]
    fn reports_blanks_duplicates_missing_and_orphans_in_fixed_order() {
        let rules =
            declared_guardrails(&export(&["Case", " "], "Child", &["Case", "Lane"], &[])).unwrap();
        let registry = ["Orphan", "Child", "\t", "Child", "Orphan"];
        let error = bind_scenarios(rules, &registry, |id| id).unwrap_err();
        assert_eq!(
            error.0,
            vec![
                CoverageIssue::Blank {
                    registry: Registry::Declared,
                    position: 2
                },
                CoverageIssue::Duplicate {
                    registry: Registry::Declared,
                    id: "Case".into(),
                    positions: vec![1, 4]
                },
                CoverageIssue::Blank {
                    registry: Registry::Executable,
                    position: 3
                },
                CoverageIssue::Duplicate {
                    registry: Registry::Executable,
                    id: "Child".into(),
                    positions: vec![2, 4]
                },
                CoverageIssue::Duplicate {
                    registry: Registry::Executable,
                    id: "Orphan".into(),
                    positions: vec![1, 5]
                },
                CoverageIssue::MissingScenario("Case".into()),
                CoverageIssue::MissingScenario("Lane".into()),
                CoverageIssue::OrphanScenario("Orphan".into()),
            ]
        );
    }

    #[test]
    fn requires_the_published_format_and_all_declared_groups() {
        let mut document: serde_json::Value =
            serde_json::from_slice(&export(&[], "Child", &[], &[])).unwrap();
        document["format"] = json!("some-other-export/1");
        assert!(matches!(
            declared_guardrails(&serde_json::to_vec(&document).unwrap()),
            Err(ExportError::Format(_))
        ));
        document["format"] = json!("lifecycle-lead-stop/1");
        document.as_object_mut().unwrap().remove("build_wait_rules");
        assert!(matches!(
            declared_guardrails(&serde_json::to_vec(&document).unwrap()),
            Err(ExportError::Json(_))
        ));
    }
}
