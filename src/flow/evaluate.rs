// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Evaluates a rule pack on facts, wherever the facts came from. A fact source fills
//! [`Subject`]s by fact name and calls [`evaluate`]; it needs to know nothing about the pack,
//! and nothing here knows a fact, a rule or a source by name.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::Serialize;
use serde_json::Value;

use super::FlowError;
use super::fsl::{Cause, Evaluator, Job, Verdict};
use super::pack::{FactType, FactValue, Limit, Pack, StatePattern, time_text};

/// Why a fact is missing that no source mentions.
const NOT_SUPPLIED: &str = "the fact source does not supply it";

/// One observed fact.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Observed {
    /// Its value; a time is RFC 3339 text, or null when the event has not happened.
    pub value: FactValue,
    /// What it was read from.
    pub source: String,
    /// When that source was read.
    pub read_at: String,
    /// What a reader needs to know besides the value, such as why it is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// One thing a pack is evaluated on, with the facts a source gave for it.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Subject {
    /// Its id, unique in one evaluation.
    pub subject: String,
    /// Its web page, when it has one.
    pub url: Option<String>,
    /// What it is called.
    pub title: String,
    /// The state the pack names from the facts; [`evaluate`] sets it, a source leaves it out.
    pub state: Option<String>,
    /// The tickets it belongs to.
    pub tickets: Vec<String>,
    /// The observed facts, by the name a pack asks for them.
    pub facts: BTreeMap<String, Observed>,
    /// Why each fact the source supplies but could not read is missing.
    pub missing: BTreeMap<String, String>,
}

impl Subject {
    /// Records `value`, read from `source` at `read_at` (Unix seconds).
    pub fn observe(
        &mut self,
        fact: &str,
        value: FactValue,
        source: impl Into<String>,
        read_at: i64,
    ) {
        self.facts.insert(
            fact.to_owned(),
            Observed {
                value,
                source: source.into(),
                read_at: time_text(read_at),
                detail: None,
            },
        );
    }

    /// Adds what a reader needs to know besides the value to an observed fact.
    pub fn explain(&mut self, fact: &str, detail: impl Into<String>) {
        if let Some(observed) = self.facts.get_mut(fact) {
            observed.detail = Some(detail.into());
        }
    }

    /// Records why `fact` could not be read.
    pub fn leave_out(&mut self, fact: &str, reason: impl Into<String>) {
        self.missing.insert(fact.to_owned(), reason.into());
    }

    /// The fact as a rule that declares it `kind` gets it, or why it does not get it.
    #[implements("FR-071-AC-7")]
    pub(super) fn fact(&self, name: &str, kind: FactType) -> Result<&Observed, String> {
        match self.facts.get(name) {
            Some(fact) if fact.value.fact_type() == kind => Ok(fact),
            Some(_) => {
                Err("the source supplies it with another type than the pack declares".into())
            }
            None => Err(self
                .missing
                .get(name)
                .cloned()
                .unwrap_or_else(|| NOT_SUPPLIED.to_owned())),
        }
    }
}

/// How often one rule held, broke or could not be told.
#[derive(Clone, Debug, Serialize)]
pub struct RuleCount {
    /// The rule's clause.
    pub rule: String,
    /// What it says.
    pub title: String,
    /// Its limit, when it has one.
    pub limit: Option<Limit>,
    /// Subjects that keep it.
    pub holds: usize,
    /// Subjects that break it.
    pub broken: usize,
    /// Subjects it could not be told for.
    pub cannot_tell: usize,
}

/// One rule one subject breaks.
#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    /// The subject's id.
    pub subject: String,
    /// Its web page, when it has one.
    pub url: Option<String>,
    /// Its tickets.
    pub tickets: Vec<String>,
    /// The rule's clause.
    pub rule: String,
    /// What the rule says.
    pub title: String,
    /// The limit used, when the rule has one.
    pub limit: Option<Limit>,
    /// The operands FSL compared; empty when it gave none.
    pub witness: Vec<Value>,
    /// The facts the rule read.
    pub facts: BTreeMap<String, Observed>,
}

/// A fact a rule needed and did not get.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct MissingFact {
    /// The fact.
    pub fact: String,
    /// Why it is missing.
    pub reason: String,
}

/// One rule that could not be told for one subject.
#[derive(Clone, Debug, Serialize)]
pub struct Untold {
    /// The subject's id.
    pub subject: String,
    /// Its web page, when it has one.
    pub url: Option<String>,
    /// The rule's clause.
    pub rule: String,
    /// The facts that are missing.
    pub missing: Vec<MissingFact>,
    /// What FSL gave as the cause.
    pub cause: Option<Cause>,
}

/// Every rule of a pack on every subject.
#[derive(Clone, Debug, Serialize)]
pub struct Assessment {
    /// Counts per rule, in pack order.
    pub rules: Vec<RuleCount>,
    /// Broken rules, by subject and then pack order.
    pub findings: Vec<Finding>,
    /// Rules that could not be told, by subject and then pack order.
    pub cannot_tell: Vec<Untold>,
    /// The subjects with their facts.
    pub subjects: Vec<Subject>,
}

/// Sets the state the pack names for `subject` and the fact that says when it was entered.
#[implements("FR-071-AC-12", "FR-071-AC-13")]
pub(super) fn name_state(pack: &Pack, subject: &mut Subject) {
    let values = subject
        .facts
        .iter()
        .map(|(name, fact)| (name.clone(), fact.value))
        .collect();
    let entry = pack.state(&values);
    subject.state = entry.map(|entry| entry.state.clone());
    let Some(entered_as) = &pack.entered_as else {
        return;
    };
    // The pack decides the start of a state, so what the source gave under that name is dropped.
    subject.facts.remove(entered_as);
    subject.missing.remove(entered_as);
    match entered(entry, subject) {
        Ok(start) => {
            subject.facts.insert(entered_as.clone(), start);
        }
        Err(reason) => subject.leave_out(entered_as, reason),
    }
}

/// The latest time the entry reads its start from, null when it names none, or why the start is
/// not known.
fn entered(entry: Option<&StatePattern>, subject: &Subject) -> Result<Observed, String> {
    let entry = entry.ok_or("the state is not known")?;
    if entry.entered_from.is_empty() {
        // The state follows from the facts, so it is known as of their latest read.
        let read_at = subject.facts.values().map(|fact| &fact.read_at).max();
        return Ok(Observed {
            value: FactValue::Time(None),
            source: format!("the pack names no start for {}", entry.state),
            read_at: read_at.cloned().unwrap_or_default(),
            detail: None,
        });
    }
    let mut latest: Option<(i64, Observed)> = None;
    for name in &entry.entered_from {
        let fact = subject
            .fact(name, FactType::Time)
            .map_err(|reason| format!("{name}: {reason}"))?;
        if let FactValue::Time(Some(at)) = fact.value
            && latest.as_ref().is_none_or(|(other, _)| at > *other)
        {
            let source = format!("{name}, {}", fact.source);
            latest = Some((
                at,
                Observed {
                    source,
                    ..fact.clone()
                },
            ));
        }
    }
    latest
        .map(|(_, start)| start)
        .ok_or_else(|| format!("none of {} has happened", entry.entered_from.join(", ")))
}

/// Why [`name_state`] gave `subject` no state; `None` when it has one.
#[implements("FR-071-AC-12", "FR-078-AC-2")]
pub(super) fn unknown_state(pack: &Pack, subject: &Subject) -> Option<String> {
    if subject.state.is_some() {
        return None;
    }
    let values = subject
        .facts
        .iter()
        .map(|(name, fact)| (name.clone(), fact.value))
        .collect();
    let undecided = pack
        .states
        .iter()
        .find(|entry| entry.matches(&values).is_none());
    let Some(entry) = undecided else {
        return Some("the pack names no state for these facts".to_owned());
    };
    let unread = entry
        .when
        .keys()
        .filter(|name| !subject.facts.contains_key(*name))
        .map(|name| {
            let reason = subject
                .missing
                .get(name)
                .map_or(NOT_SUPPLIED, String::as_str);
            format!("{name}: {reason}")
        })
        .collect::<Vec<_>>();
    Some(unread.join("; "))
}

/// Runs every rule of `pack` on every subject, in the order given.
///
/// # Errors
///
/// A rule run that gave no answer.
#[implements("FR-071-AC-7", "FR-071-AC-8", "FR-071-AC-10", "FR-071-AC-12")]
pub fn evaluate(
    pack: &Pack,
    evaluator: &Evaluator,
    mut subjects: Vec<Subject>,
) -> Result<Assessment, FlowError> {
    for subject in &mut subjects {
        name_state(pack, subject);
    }
    // What each rule gets of each subject: only the facts of the type it declares.
    let given = subjects
        .iter()
        .flat_map(|subject| {
            pack.rules.iter().map(move |rule| {
                rule.facts
                    .iter()
                    .filter_map(|(name, kind)| {
                        Some((name.clone(), subject.fact(name, *kind).ok()?.value))
                    })
                    .collect::<BTreeMap<_, _>>()
            })
        })
        .collect::<Vec<_>>();
    let jobs = given
        .iter()
        .zip(pack.rules.iter().cycle())
        .map(|(facts, rule)| Job { rule, facts })
        .collect::<Vec<_>>();
    let mut answers = evaluator.run_all(pack, &jobs)?.into_iter();
    let mut rules = pack
        .rules
        .iter()
        .map(|rule| RuleCount {
            rule: rule.clause.clone(),
            title: rule.title.clone(),
            limit: pack.limit(rule),
            holds: 0,
            broken: 0,
            cannot_tell: 0,
        })
        .collect::<Vec<_>>();
    let mut findings = Vec::new();
    let mut cannot_tell = Vec::new();
    for subject in &subjects {
        for ((rule, count), answer) in pack.rules.iter().zip(&mut rules).zip(&mut answers) {
            match answer.verdict {
                Verdict::Holds => count.holds += 1,
                Verdict::Broken => {
                    count.broken += 1;
                    findings.push(Finding {
                        subject: subject.subject.clone(),
                        url: subject.url.clone(),
                        tickets: subject.tickets.clone(),
                        rule: rule.clause.clone(),
                        title: rule.title.clone(),
                        limit: count.limit.clone(),
                        witness: answer.witness,
                        facts: rule
                            .facts
                            .iter()
                            .filter_map(|(name, kind)| {
                                Some((name.clone(), subject.fact(name, *kind).ok()?.clone()))
                            })
                            .collect(),
                    });
                }
                Verdict::CannotTell => {
                    count.cannot_tell += 1;
                    cannot_tell.push(Untold {
                        subject: subject.subject.clone(),
                        url: subject.url.clone(),
                        rule: rule.clause.clone(),
                        missing: rule
                            .facts
                            .iter()
                            .filter_map(|(name, kind)| {
                                Some(MissingFact {
                                    fact: name.clone(),
                                    reason: subject.fact(name, *kind).err()?,
                                })
                            })
                            .collect(),
                        cause: answer.cause,
                    });
                }
            }
        }
    }
    Ok(Assessment {
        rules,
        findings,
        cannot_tell,
        subjects,
    })
}
