// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Release coverage of the actual shared evaluator, keyed by the export's rules.

use std::collections::BTreeSet;
use std::fmt;

use serde::Deserialize;

use super::engine::{
    Decision, Delivery, Disposition, EffectResult, Input, Instruction, Lifecycle, Owner, Policy,
    PolicyError, PolicyFormat, Resolution, Substate, TrackerRead, decode,
};

#[derive(Debug)]
pub(super) enum Error {
    Input(PolicyError),
    Format,
    Digest,
    DuplicateRule(String),
    OrphanRule(String),
    MissingRule(String),
    InvalidScenario(String),
    Mismatch(String, String, Resolution, Resolution),
    UnexercisedRule(String),
    Evaluation(String, String, PolicyError),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(error) => error.fmt(out),
            Self::Format => out.write_str("unsupported declared lead conformance format"),
            Self::Digest => out.write_str("conformance does not pin these exact policy bytes"),
            Self::DuplicateRule(id) => write!(out, "duplicate check for {id}"),
            Self::OrphanRule(id) => write!(out, "orphan check for {id}"),
            Self::MissingRule(id) => write!(out, "missing check for {id}"),
            Self::InvalidScenario(rule) => {
                write!(out, "empty or duplicate scenario in check for {rule}")
            }
            Self::Mismatch(rule, scenario, expected, actual) => write!(
                out,
                "conformance decision mismatch for {rule}/{scenario} (expected resolution {expected:?}, actual {actual:?})"
            ),
            Self::UnexercisedRule(id) => write!(
                out,
                "scenarios never exercise the matched effect of rule {id}"
            ),
            Self::Evaluation(rule, scenario, error) => write!(
                out,
                "invalid conformance evidence for {rule}/{scenario}: {error}"
            ),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Corpus {
    format: String,
    policy_sha256: String,
    checks: Vec<Check>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    rule_id: String,
    scenarios: Vec<Scenario>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    id: String,
    input: Input,
    expect: Expected,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Expected {
    rule_id: Option<String>,
    result: EffectResult,
    resolution: Resolution,
    operation: Option<String>,
    instruction: Option<Instruction>,
    owner: Option<Owner>,
    disposition: Option<Disposition>,
    ticket: Option<String>,
    child_id: Option<String>,
    missing_fact: Option<String>,
    lifecycle: Option<Lifecycle>,
    substate: Option<Substate>,
    delivery: Option<Delivery>,
    tracker_read: Option<TrackerRead>,
}

impl From<Decision> for Expected {
    fn from(answer: Decision) -> Self {
        let effect = answer.effect;
        Self {
            rule_id: answer.rule_id,
            result: effect.result,
            resolution: answer.resolution,
            operation: effect.operation,
            instruction: effect.instruction,
            owner: effect.owner,
            disposition: effect.disposition,
            ticket: answer.ticket,
            child_id: answer.child_id,
            missing_fact: answer.missing_fact,
            lifecycle: effect.lifecycle,
            substate: effect.substate,
            delivery: effect.delivery,
            tracker_read: effect.tracker_read,
        }
    }
}

/// Require exactly one exercised check per exported rule and compare each actual decision.
pub(super) fn verify(policy: &Policy, bytes: &[u8], digest: &str) -> Result<usize, Error> {
    let corpus: Corpus = decode(bytes, "conformance checks").map_err(Error::Input)?;
    if corpus.format != policy.format().checks_format() {
        return Err(Error::Format);
    }
    if corpus.policy_sha256 != digest {
        return Err(Error::Digest);
    }
    let rules: BTreeSet<_> = policy.rule_ids().collect();
    let mut covered = BTreeSet::new();
    for check in &corpus.checks {
        let id = check.rule_id.as_str();
        if !rules.contains(id) {
            return Err(Error::OrphanRule(id.into()));
        }
        if !covered.insert(id) {
            return Err(Error::DuplicateRule(id.into()));
        }
    }
    if let Some(missing) = rules.difference(&covered).next() {
        return Err(Error::MissingRule((*missing).into()));
    }
    let mut seen = BTreeSet::new();
    let mut count = 0;
    for check in &corpus.checks {
        if policy.format() == PolicyFormat::V1 {
            seen.clear();
        }
        verify_check(policy, check, &mut seen)?;
        count += check.scenarios.len();
    }
    Ok(count)
}

fn verify_check<'a>(
    policy: &Policy,
    check: &'a Check,
    seen: &mut BTreeSet<&'a str>,
) -> Result<(), Error> {
    let mut exercised = false;
    for scenario in &check.scenarios {
        if scenario.id.trim().is_empty() || !seen.insert(&scenario.id) {
            return Err(Error::InvalidScenario(check.rule_id.clone()));
        }
        let actual = Expected::from(policy.evaluate(&scenario.input).map_err(|error| {
            Error::Evaluation(check.rule_id.clone(), scenario.id.clone(), error)
        })?);
        if actual != scenario.expect {
            return Err(Error::Mismatch(
                check.rule_id.clone(),
                scenario.id.clone(),
                scenario.expect.resolution,
                actual.resolution,
            ));
        }
        exercised |= actual.rule_id.as_deref() == Some(check.rule_id.as_str())
            && actual.resolution == Resolution::Matched;
    }
    if !exercised {
        return Err(Error::UnexercisedRule(check.rule_id.clone()));
    }
    Ok(())
}
