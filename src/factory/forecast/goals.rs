// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! When what the tickets deliver is there, from the same replays as the tickets (FR-100).

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{
    Constraint, Finish,
    durations::missing,
    schedule::{Replays, span},
};
use crate::{
    factory::model::{ForecastId, Timestamp},
    plan::delivery::{Gap, On, Progress, Report},
};

/// What a forecast of the delivery records is about.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalKind {
    /// A deliverable, at the level it counts as done at.
    Deliverable,
    /// Everything in a milestone.
    Milestone,
    /// A milestone with its release ticket.
    Release,
}

/// The finish of a deliverable, milestone or release that is not there yet.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GoalForecast {
    /// What it is.
    pub kind: GoalKind,
    /// The deliverable or milestone.
    pub name: String,
    /// When the last ticket it still needs is done.
    pub finish: Finish,
    /// The share of the replays in which a wait of each kind came before that finish, in basis
    /// points. One replay can hold waits of several kinds.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub waits: BTreeMap<Constraint, u16>,
}

/// How likely a target's date is.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetForecast {
    /// The target.
    pub name: String,
    /// The date it was worked out for.
    pub by: Timestamp,
    /// The share of the replays that finish by then, in basis points; absent without an estimate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance_basis_points: Option<u16>,
}

/// The part of an issued forecast that a delivery report carries.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeliveryForecast {
    /// The issued forecast.
    pub id: ForecastId,
    /// The moment it was made for.
    pub as_of: Timestamp,
    /// How many replays it rests on.
    pub runs: u32,
    /// The deliverables, milestones and releases.
    pub goals: Vec<GoalForecast>,
    /// The targets.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub targets: Vec<TargetForecast>,
}

/// What still has to happen before a goal is there.
struct Goal<'a> {
    kind: GoalKind,
    name: &'a str,
    tickets: BTreeSet<&'a str>,
    gap: Option<String>,
}

fn open_goals(report: &Report) -> Vec<Goal<'_>> {
    fn of<'a>(kind: GoalKind, name: &'a str, tickets: &'a [String], gaps: &[Gap]) -> Goal<'a> {
        Goal {
            kind,
            name,
            tickets: tickets.iter().map(String::as_str).collect(),
            gap: gaps.first().map(ToString::to_string),
        }
    }
    let deliverables = report
        .deliverables
        .iter()
        .filter(|row| !row.done)
        .map(|row| of(GoalKind::Deliverable, &row.name, &row.tickets, &row.missing));
    let milestones = report
        .milestones
        .iter()
        .filter(|row| !row.reached)
        .map(|row| of(GoalKind::Milestone, &row.name, &row.tickets, &row.missing));
    let releases = report
        .releases
        .iter()
        .filter(|row| !row.shipped)
        .filter_map(|row| {
            let milestone = report.milestones.iter().find(|m| m.name == row.milestone)?;
            let mut goal = of(
                GoalKind::Release,
                &milestone.name,
                &milestone.tickets,
                &milestone.missing,
            );
            match &row.ticket {
                Some(ticket) if row.progress == Some(Progress::Dropped) => {
                    let text = || format!("release ticket {ticket} was cancelled");
                    goal.gap.get_or_insert_with(text);
                }
                Some(ticket) => {
                    goal.tickets.insert(ticket);
                }
                None => {
                    let text = || format!("release {} has no ticket", row.version);
                    goal.gap.get_or_insert_with(text);
                }
            }
            Some(goal)
        });
    deliverables.chain(milestones).chain(releases).collect()
}

/// In each replay a goal ends with the last ticket it needs, so its range is not that of any one
/// ticket. A share of the replays is rounded down.
#[implements("FR-100-AC-1", "FR-100-AC-2", "FR-100-AC-3", "FR-100-AC-4")]
pub(super) fn forecast(
    report: &Report,
    replays: &Replays,
) -> (Vec<GoalForecast>, Vec<TargetForecast>) {
    let mut ends = BTreeMap::new();
    let goals = open_goals(report)
        .into_iter()
        .map(|goal| {
            let result = finish(&goal, replays);
            let (finish, waits) = match result {
                Ok((finish, waits, at)) => {
                    ends.insert((goal.kind, goal.name), at);
                    (finish, waits)
                }
                Err(reason) => (reason, BTreeMap::new()),
            };
            GoalForecast {
                kind: goal.kind,
                name: goal.name.to_owned(),
                finish,
                waits,
            }
        })
        .collect();
    let targets = report
        .targets
        .iter()
        .filter(|target| !target.done)
        .map(|target| {
            let key = match &target.on {
                On::Deliverable(name) => (GoalKind::Deliverable, name.as_str()),
                On::Milestone(name) => (GoalKind::Milestone, name.as_str()),
            };
            TargetForecast {
                name: target.name.clone(),
                by: target.by,
                chance_basis_points: ends.get(&key).map(|at: &Vec<i64>| {
                    share(
                        at.iter().filter(|at| **at <= target.by.millis()).count(),
                        at.len(),
                    )
                }),
            }
        })
        .collect();
    (goals, targets)
}

fn share(part: usize, whole: usize) -> u16 {
    let share = part.saturating_mul(10_000) / whole.max(1);
    u16::try_from(share).unwrap_or(10_000)
}

type Ends = (Finish, BTreeMap<Constraint, u16>, Vec<i64>);

fn finish(goal: &Goal<'_>, replays: &Replays) -> Result<Ends, Finish> {
    if let Some(gap) = &goal.gap {
        return Err(missing(gap, 0, 1));
    }
    let mut rows = Vec::new();
    for ticket in &goal.tickets {
        rows.push(replays.of(ticket).map_err(|reason| match reason {
            Finish::NoEstimate {
                reason,
                found,
                needed,
                ..
            } if !reason.contains(ticket) => missing(format!("{ticket}: {reason}"), found, needed),
            other => other,
        })?);
    }
    let samples = rows
        .iter()
        .map(|row| row.samples)
        .filter(|samples| *samples > 0)
        .min()
        .unwrap_or_default();
    let last: Vec<_> = (0..replays.runs)
        .filter_map(|run| {
            rows.iter()
                .filter_map(|row| row.ends.get(run))
                .max_by_key(|end| end.at)
        })
        .collect();
    let mut waits = BTreeMap::new();
    for end in &last {
        for kind in end
            .chain
            .iter()
            .map(|wait| wait.kind)
            .collect::<BTreeSet<_>>()
        {
            *waits.entry(kind).or_insert(0usize) += 1;
        }
    }
    let Some((range, middle)) = span(&last) else {
        return Err(missing(format!("nothing brings {}", goal.name), 0, 1));
    };
    Ok((
        Finish::Range {
            range,
            samples,
            chain: middle.chain.clone(),
        },
        waits
            .into_iter()
            .map(|(kind, count)| (kind, share(count, last.len())))
            .collect(),
        last.iter().map(|end| end.at).collect(),
    ))
}
