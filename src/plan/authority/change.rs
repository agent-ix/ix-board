// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M06. E201 is a physical fact. M47 alone adjudicates permission, and the
//! original authorized execution must match every part of the E201 subject.

use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Candidate {
    repository: String,
    head: String,
    target: String,
    pull: u64,
}

impl Candidate {
    fn valid(&self) -> bool {
        self.pull > 0
            && [&self.repository, &self.head, &self.target]
                .iter()
                .all(|s| !s.trim().is_empty())
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Merged {
    case: Case,
    candidate: Candidate,
    attempt: Original,
    github: Original,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum Permission {
    Authorized,
    Denied,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Judgment {
    original: Original,
    execution: Merged,
    permission: Permission,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Review {
    case: Case,
    required: BTreeMap<String, Candidate>,
    received: BTreeMap<String, Merged>,
    decisions: BTreeMap<String, Judgment>,
    complete: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum Route {
    AwaitM47,
    Partial,
    RequestDelivery,
    ReferDivergence,
    RefuseCancellation,
}

impl Review {
    /// M06-T20/T21/T28. No branch creates a provider request or an E211.
    #[implements("FR-075-AC-21")]
    fn merge(
        &self,
        fact: &Merged,
        authority: Option<&Judgment>,
    ) -> Result<Decision<(Self, Route)>, Hold> {
        let repo = &fact.candidate.repository;
        if !self.case.valid()
            || self.case != fact.case
            || !fact.github.valid()
            || !fact.attempt.valid()
            || !fact.candidate.valid()
            || self.required.get(repo) != Some(&fact.candidate)
        {
            return Err(Hold::Stale);
        }
        if self.received.iter().any(|(key, prior)| {
            if key == repo {
                prior != fact
            } else {
                prior.github == fact.github || prior.attempt == fact.attempt
            }
        }) {
            return Err(Hold::Conflict);
        }
        let mut next = self.clone();
        next.received.insert(repo.clone(), fact.clone());
        if let Some(judgment) = authority {
            if judgment.execution != *fact
                || !judgment.original.valid()
                || self.decisions.iter().any(|(key, prior)| {
                    if key == repo {
                        prior != judgment
                    } else {
                        prior.original == judgment.original
                    }
                })
            {
                return Err(Hold::Conflict);
            }
            next.decisions.insert(repo.clone(), judgment.clone());
        }
        let complete = next.required.keys().eq(next.received.keys());
        let route = if !next.received.keys().eq(next.decisions.keys()) {
            Route::AwaitM47
        } else if next
            .decisions
            .values()
            .any(|judgment| judgment.permission == Permission::Denied)
        {
            next.complete = complete;
            Route::ReferDivergence
        } else if complete {
            next.complete = true;
            Route::RequestDelivery
        } else {
            Route::Partial
        };
        if &next == self {
            Ok(Decision::Replay((next, route)))
        } else if self.complete {
            Err(Hold::Stale)
        } else {
            Ok(Decision::Commit((next, route)))
        }
    }

    fn cancellation(&self) -> Result<(), Route> {
        if self.received.is_empty() {
            Ok(())
        } else {
            Err(Route::RefuseCancellation)
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct TestPolicy {
    case: Case,
    candidate: Candidate,
    environment: String,
    revision: Original,
    required: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultRecord {
    case: Case,
    candidate: Candidate,
    environment: String,
    policy: Original,
    test: String,
    run: Original,
    success: bool,
    outputs: BTreeMap<String, Original>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum Freeze {
    Initial,
    NewHead,
    Unchanged,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum Finding {
    Open,
    Answered,
    Terminal,
}

#[implements("FR-057-AC-29")]
fn freeze(
    current: &TestPolicy,
    observed: &TestPolicy,
    stage: Freeze,
    draft: bool,
    results: &[ResultRecord],
    findings: Option<&[Finding]>,
) -> Result<(), Hold> {
    if current != observed
        || !current.case.valid()
        || !current.candidate.valid()
        || !current.revision.valid()
        || current.environment.trim().is_empty()
    {
        return Err(Hold::Stale);
    }
    if draft {
        return Err(Hold::Refused("candidate is a draft"));
    }
    if stage != Freeze::Initial {
        for finding in findings.ok_or(Hold::Unverified("M46 finding coverage"))? {
            if *finding == Finding::Open
                || (stage == Freeze::Unchanged && *finding != Finding::Terminal)
            {
                return Err(Hold::Refused("M46 finding disposition"));
            }
        }
    }
    // T24 retains the existing candidate and returns to review without
    // issuing fresh run or output credit. M47 must adjudicate again.
    if stage == Freeze::Unchanged {
        return Ok(());
    }
    let mut runs = BTreeSet::new();
    let mut outputs = BTreeSet::new();
    for (test, required) in &current.required {
        let mut matching = results.iter().filter(|record| record.test == *test);
        let result = matching
            .next()
            .ok_or(Hold::Unverified("original M36 result"))?;
        if matching.next().is_some()
            || test.trim().is_empty()
            || !result.run.valid()
            || !runs.insert(&result.run)
            || result.case != current.case
            || result.candidate != current.candidate
            || result.environment != current.environment
            || result.policy != current.revision
        {
            return Err(Hold::Conflict);
        }
        if !result.success {
            return Err(Hold::Refused("required M36 run failed"));
        }
        for name in required {
            if name.trim().is_empty()
                || !result
                    .outputs
                    .get(name)
                    .is_some_and(|id| id.valid() && outputs.insert(id))
            {
                return Err(Hold::Unverified("required original M36 output"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

/// Exact owner readings used by CommitStart. No value is derived from a
/// scheduler admission or an activity label. The original case controller
/// compares these same rows, including the active native generation, on write.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct StartCut {
    case: Case,
    program: Original,
    plan: Original,
    eligible: Original,
    assignment: Original,
    spent_grant: Original,
    approved_design: Original,
    adoption: Original,
    generation: Original,
    provider: Binding,
    target: Resume,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum Resume {
    Building,
    Fixing,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum Binding {
    Worktree {
        case: Case,
        source: String,
        path: String,
        e184: Original,
    },
    Accepted {
        case: Case,
        source: String,
        path: String,
        request: Original,
        e163: Original,
        phase: Phase,
    },
    AdmissionOnly(Original),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
enum Phase {
    Queued,
    Admitted,
    Running,
    Terminal,
}

impl Binding {
    fn qualifies(&self, expected: &Case) -> bool {
        let bound = |case: &Case, source: &str, path: &str| {
            case == expected && !source.trim().is_empty() && !path.trim().is_empty()
        };
        match self {
            Self::Worktree {
                case,
                source,
                path,
                e184,
            } => bound(case, source, path) && e184.valid(),
            Self::Accepted {
                case,
                source,
                path,
                request,
                e163,
                phase,
            } => {
                bound(case, source, path)
                    && request.valid()
                    && e163.valid()
                    && *phase != Phase::Terminal
            }
            Self::AdmissionOnly(_) => false,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Started {
    e040: Original,
    revision: u64,
    target: Resume,
}

#[implements("FR-057-AC-29")]
fn start(
    request: &Original,
    wanted: &StartCut,
    live: Option<&StartCut>,
    journal: &BTreeMap<Original, (StartCut, Started)>,
) -> Result<Decision<Started>, Hold> {
    if let Some(replay) = original(journal, request, wanted)? {
        return Ok(replay);
    }
    let current = live.ok_or(Hold::Unverified(
        "current protected start authority and provider readback",
    ))?;
    if current != wanted {
        return Err(Hold::Stale);
    }
    if !wanted.case.valid()
        || !wanted.provider.qualifies(&wanted.case)
        || [
            &wanted.program,
            &wanted.plan,
            &wanted.eligible,
            &wanted.assignment,
            &wanted.spent_grant,
            &wanted.approved_design,
            &wanted.adoption,
            &wanted.generation,
        ]
        .iter()
        .any(|receipt| !receipt.valid())
    {
        return Err(Hold::Unverified(
            "M02/M03/M04/M05/M12/adoption and E184 or E163",
        ));
    }
    let revision = wanted.case.revision.checked_add(1).ok_or(Hold::Stale)?;
    Ok(Decision::Commit(Started {
        e040: Original {
            issuer: "M06".into(),
            id: format!("{}:{}:{}", request.issuer.len(), request.issuer, request.id),
        },
        revision,
        target: wanted.target,
    }))
}

pub(super) mod assignment;
mod route;
pub(crate) use route::{Managed, Record, build, merge, review};
pub(super) use route::{allow_cancellation, verify_lineage};
