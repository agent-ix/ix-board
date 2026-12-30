// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Join the declared lead Stop guardrails to the executable scenario registry.

use std::collections::BTreeMap;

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

/// One generator input in declared order, paired with the executable implementation.
#[derive(Debug)]
pub struct BoundScenario<'a, T> {
    pub rule: DeclaredGuardrail,
    pub scenario: &'a T,
}

/// Bind every declaration to one executable scenario and reject coverage defects.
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

    fn rules(rows: &[(RuleGroup, &str)]) -> Vec<DeclaredGuardrail> {
        rows.iter()
            .map(|&(group, id)| DeclaredGuardrail {
                group,
                id: id.into(),
            })
            .collect()
    }

    #[test]
    fn generation_follows_declared_groups_and_row_order() {
        let rules = rules(&[
            (RuleGroup::Case, "Zulu"),
            (RuleGroup::Case, "Alpha"),
            (RuleGroup::Child, "Child"),
            (RuleGroup::Lane, "Lane"),
            (RuleGroup::BuildWait, "Wait"),
        ]);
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
        let rules = rules(&[
            (RuleGroup::Case, "Case"),
            (RuleGroup::Case, " "),
            (RuleGroup::Child, "Child"),
            (RuleGroup::Lane, "Case"),
            (RuleGroup::Lane, "Lane"),
        ]);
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
}
