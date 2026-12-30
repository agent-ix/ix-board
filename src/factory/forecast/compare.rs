// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What another order or more capacity would do to one finish, beside the plan as it is (FR-101).

use std::{collections::BTreeMap, fmt};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{
    Base, Constraint, Finish, ForecastModel, GoalForecast, GoalKind, Issued, Scenario, goals,
    invalid, schedule::Replays,
};
use crate::{
    factory::{
        error::FactoryError,
        event::Event,
        fold::Replay,
        model::{Coverage, EnvironmentId, ItemId, ProgramId, Resource, Timestamp},
    },
    plan::delivery::On,
    program_review::LaneRef,
};

const FORMAT: &str = "forecast-comparison/1";
/// The most of one resource that the search adds.
const MOST: u32 = 64;
/// The most that a question may add of one resource.
const LIMIT: u32 = 100;
/// Finishes this close, in parts of the time that is left, count as the same.
const SAME: i64 = 50;

/// The finish that a comparison is about.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum About {
    /// Everything in a milestone.
    Milestone(String),
    /// A milestone with its release ticket.
    Release(String),
    /// A deliverable.
    Deliverable(String),
    /// What a target is on, with the chance of its date.
    Target(String),
}

/// What is asked.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    /// Whose finish; absent for all open work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<About>,
    /// The other plans.
    #[serde(default)]
    pub plans: Vec<Alternate>,
}

/// Another way to run the same open work.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alternate {
    /// What it is called.
    pub name: String,
    /// Capacity beside what is there.
    #[serde(default)]
    pub add: Add,
    /// Other slot counts for lanes of the roster.
    #[serde(default)]
    pub lane_slots: BTreeMap<String, u32>,
    /// Other slot counts for shared environments.
    #[serde(default)]
    pub environment_slots: BTreeMap<EnvironmentId, u32>,
    /// Tickets and batches that go first, in this order.
    #[serde(default)]
    pub order: Vec<ItemId>,
}

/// Capacity that is not there yet.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Add {
    /// Workers who take any work that no lane has.
    pub workers: u32,
    /// Build machines like the largest one seen.
    pub build_machines: u32,
    /// Reviewers for every repository that has one.
    pub reviewers: u32,
}

/// What a replay gets beside the observed capacity.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::factory) struct Added {
    pub workers: u32,
    pub build_machines: u32,
    pub reviewers: u32,
    /// No limit on any of the three.
    pub unlimited: bool,
}

impl From<Add> for Added {
    fn from(add: Add) -> Self {
        Self {
            workers: add.workers,
            build_machines: add.build_machines,
            reviewers: add.reviewers,
            unlimited: false,
        }
    }
}

/// One plan of a comparison.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    /// What it is called.
    pub name: String,
    /// The finish in it.
    pub finish: Finish,
    /// How much sooner its median is than that of the plan as it is; negative when later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sooner_ms: Option<i64>,
    /// The chance of the target's date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance_basis_points: Option<u16>,
    /// The share of the replays in which a wait of each kind led to the finish, in basis points.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub waits: BTreeMap<Constraint, u16>,
}

/// A resource that can be added.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Workers.
    Workers,
    /// Build machines.
    BuildMachines,
    /// Reviewers.
    Reviewers,
}

impl Kind {
    fn add(self, count: u32) -> Added {
        let mut added = Added::default();
        *match self {
            Self::Workers => &mut added.workers,
            Self::BuildMachines => &mut added.build_machines,
            Self::Reviewers => &mut added.reviewers,
        } = count;
        added
    }

    fn constraint(self) -> Constraint {
        match self {
            Self::Workers => Constraint::Lane,
            Self::BuildMachines => Constraint::Host,
            Self::Reviewers => Constraint::Reviewer,
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Workers => "worker",
            Self::BuildMachines => "build machine",
            Self::Reviewers => "reviewer",
        })
    }
}

/// How far more of one resource helps, with the others as they are.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adding {
    /// The resource.
    pub kind: Kind,
    /// How many to add, after which more bring little; absent when none can be added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enough: Option<u32>,
    /// How much sooner the median is with that many.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sooner_ms: Option<i64>,
    /// What holds the finish from there on. It can be the resource itself: the tickets are assigned
    /// to particular workers, or even the most that was tried is not enough.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub then: Option<Constraint>,
    /// Why none can be added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// The plan as it is beside others, for one finish.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    /// Wire format.
    pub format: String,
    /// The program.
    pub program: ProgramId,
    /// The plan revision.
    pub plan_revision: u64,
    /// The moment it is made for.
    pub as_of: Timestamp,
    /// The seed that every plan shares.
    pub seed: u64,
    /// The replays of each plan.
    pub runs: u32,
    /// The finish it is about; absent for all open work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<About>,
    /// The plan as it is, then the others in the order they were given.
    pub plans: Vec<Column>,
    /// The same work without a limit on workers, build machines and reviewers: only what the
    /// tickets need from each other, the merge slots and the environments hold it.
    pub needs_only: Column,
    /// How far more of each resource helps.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub adding: Vec<Adding>,
    /// Resources whose capacity nobody observed. No plan is limited by them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknown: Vec<String>,
}

struct Asker<'a> {
    base: Base<'a>,
    about: Option<&'a About>,
    seed: u64,
    runs: u32,
    operations: bool,
}

impl Asker<'_> {
    fn column(
        &self,
        name: &str,
        added: &Added,
        scenario: &Scenario,
        order: &[ItemId],
    ) -> Result<(Column, Issued), FactoryError> {
        let (record, replays) = self.base.run(
            self.seed,
            self.runs,
            ForecastModel {
                order,
                scenario: Some(scenario),
                operations: self.operations,
                added: Some(added),
            },
        )?;
        let (GoalForecast { finish, waits, .. }, chance) = self.answer(&record, &replays)?;
        let column = Column {
            name: name.to_owned(),
            finish,
            sooner_ms: None,
            chance_basis_points: chance,
            waits,
        };
        Ok((column, record))
    }

    fn answer(
        &self,
        record: &Issued,
        replays: &Replays,
    ) -> Result<(GoalForecast, Option<u16>), FactoryError> {
        let goal = |kind, name: &str| {
            let found = record
                .goals
                .iter()
                .find(|g| g.kind == kind && g.name == name);
            found
                .cloned()
                .ok_or_else(|| invalid(format!("{name} is not open in the plan")))
        };
        Ok(match self.about {
            None => (goals::everything(record, replays), None),
            Some(About::Milestone(name)) => (goal(GoalKind::Milestone, name)?, None),
            Some(About::Release(name)) => (goal(GoalKind::Release, name)?, None),
            Some(About::Deliverable(name)) => (goal(GoalKind::Deliverable, name)?, None),
            Some(About::Target(name)) => {
                let target = self.base.target(name);
                let target =
                    target.ok_or_else(|| invalid(format!("the plan has no target {name}")))?;
                let on = match &target.on {
                    On::Deliverable(on) => goal(GoalKind::Deliverable, on),
                    On::Milestone(on) => goal(GoalKind::Milestone, on),
                }
                .map_err(|error| invalid(format!("target {name}: {}", error.message)))?;
                let told = record.targets.iter().find(|told| told.name == *name);
                (on, told.and_then(|told| told.chance_basis_points))
            }
        })
    }

    /// How many more of one resource come close to the most that is tried, when one fewer does not.
    #[implements("FR-101-AC-3")]
    fn adding(&self, kind: Kind, current: &Column, least: i64) -> Result<Adding, FactoryError> {
        let now = median(&current.finish).unwrap_or(least);
        let same =
            |one: i64, other: i64| one - other <= (now - self.base.as_of.millis()).max(0) / SAME;
        let try_more = |count| self.column("", &kind.add(count), &Scenario::default(), &[]);
        let most = match try_more(MOST) {
            Ok((column, _)) => column,
            Err(error) => {
                return Ok(Adding {
                    kind,
                    enough: None,
                    sooner_ms: None,
                    then: None,
                    reason: Some(error.message),
                });
            }
        };
        let best = median(&most.finish).unwrap_or(now);
        let (mut few, mut enough) = (0, MOST);
        let mut at = best;
        if same(now, best) {
            (enough, at) = (0, now);
        }
        while enough - few > 1 {
            let count = few.midpoint(enough);
            let (column, _) = try_more(count)?;
            match median(&column.finish).filter(|at| same(*at, best)) {
                Some(near) => (enough, at) = (count, near),
                None => few = count,
            }
        }
        // With fewer, work can still wait for what more of it would no longer bring sooner.
        let other = most
            .waits
            .iter()
            .filter(|(wait, _)| **wait != Constraint::Dependency);
        let then = other
            .max_by_key(|(_, share)| **share)
            .map(|(wait, _)| *wait);
        Ok(Adding {
            kind,
            enough: Some(enough),
            sooner_ms: Some(now - at),
            then: then
                .filter(|_| !same(at, least))
                .or(Some(Constraint::Dependency)),
            reason: None,
        })
    }
}

fn median(finish: &Finish) -> Option<i64> {
    match finish {
        Finish::Range { range, .. } => Some(range.median_ms),
        Finish::NoEstimate { .. } => None,
    }
}

/// Every plan gets the same evidence, seed and replays, and each ticket the same durations in all.
/// Nothing is issued.
#[implements("FR-101-AC-1", "FR-101-AC-4", "FR-101-AC-5")]
pub fn compare(
    input: &Replay<'_>,
    lanes: &[LaneRef],
    events: &[Event],
    as_of: Timestamp,
    (seed, runs): (u64, u32),
    question: &Question,
    operations: bool,
    earlier: &[Issued],
) -> Result<Comparison, FactoryError> {
    let asker = Asker {
        base: Base::new(input, lanes, events, as_of, earlier),
        about: question.about.as_ref(),
        seed,
        runs,
        operations,
    };
    let none = Scenario::default();
    let (current, record) = asker.column("As it is", &Added::default(), &none, &[])?;
    let now = median(&current.finish);
    let sooner = |mut column: Column| {
        column.sooner_ms = now.zip(median(&column.finish)).map(|(now, at)| now - at);
        column
    };
    let mut plans = vec![current];
    for plan in &question.plans {
        let unknown = plan.lane_slots.keys().find(|name| {
            let known = |lane: &LaneRef| lane.address == **name && lane.binding.is_none();
            !lanes.iter().any(known)
        });
        if let Some(name) = unknown {
            return Err(invalid(format!("{}: no worker {name}", plan.name)));
        }
        let Add {
            workers,
            build_machines,
            reviewers,
        } = plan.add;
        if [workers, build_machines, reviewers]
            .iter()
            .any(|count| *count > LIMIT)
        {
            return Err(invalid(format!(
                "{}: at most {LIMIT} of each can be added",
                plan.name
            )));
        }
        if !operations && !plan.environment_slots.is_empty() {
            return Err(invalid("environment_slots need the operation model"));
        }
        let scenario = Scenario {
            lane_slots: plan.lane_slots.clone(),
            environment_slots: plan.environment_slots.clone(),
        };
        let (column, _) = asker
            .column(&plan.name, &plan.add.into(), &scenario, &plan.order)
            .map_err(|error| invalid(format!("{}: {}", plan.name, error.message)))?;
        plans.push(sooner(column));
    }
    let free = Added {
        unlimited: true,
        ..Added::default()
    };
    let (needs_only, _) = asker.column("Only what tickets need", &free, &none, &[])?;
    let needs_only = sooner(needs_only);
    let mut adding = Vec::new();
    if let Some((_, least)) = now.zip(median(&needs_only.finish)) {
        for kind in [Kind::Workers, Kind::BuildMachines, Kind::Reviewers] {
            adding.push(asker.adding(kind, &plans[0], least)?);
        }
    }
    let mut unknown: Vec<_> = record
        .resources
        .iter()
        .filter(|resource| matches!(resource.coverage, Coverage::Unknown))
        .filter_map(|resource| {
            let what = match resource.resource {
                Resource::Lane => "worker",
                Resource::HostUnits | Resource::HostMemory => "build machine",
                Resource::Reviewer => "reviewers of",
                Resource::MergeSlot => "merge slot of",
                Resource::Environment => "environment",
                // Nothing is ever scheduled by it.
                Resource::TokenBudget => return None,
            };
            Some(format!("{what} {}", resource.name))
        })
        .collect();
    unknown.sort();
    unknown.dedup();
    Ok(Comparison {
        format: FORMAT.into(),
        program: ProgramId::new(input.program)?,
        plan_revision: input.plan_revision,
        as_of,
        seed,
        runs,
        about: question.about.clone(),
        plans,
        needs_only,
        adding,
        unknown,
    })
}

/// `2026-12-30 14:05`, in UTC.
fn minute(ms: i64) -> String {
    let text = Timestamp::from_millis(ms).map_or_else(|_| ms.to_string(), |at| at.to_string());
    text.get(..16).unwrap_or(&text).replace('T', " ")
}

fn length(ms: i64) -> String {
    let minutes = (ms.abs() + 30_000) / 60_000;
    let text = match (minutes / 1440, minutes / 60 % 24, minutes % 60) {
        (0, 0, minutes) => format!("{minutes} min"),
        (0, hours, 0) => format!("{hours} h"),
        (0, hours, minutes) => format!("{hours} h {minutes} min"),
        (days, hours, _) => format!("{days} d {hours} h"),
    };
    if minutes == 0 {
        "at the same time".to_owned()
    } else if ms < 0 {
        format!("{text} later")
    } else {
        format!("{text} sooner")
    }
}

fn percent(share: u16) -> String {
    match share {
        1..100 => "under 1%".to_owned(),
        9_901..10_000 => "over 99%".to_owned(),
        _ => format!("{}%", share / 100),
    }
}

fn held_by(kind: Constraint) -> &'static str {
    match kind {
        Constraint::Dependency => "what the tickets need from each other",
        Constraint::Lane => "workers",
        Constraint::Host => "build machines",
        Constraint::Reviewer => "reviewers",
        Constraint::MergeSlot => "merge slots",
        Constraint::Environment => "shared environments",
        Constraint::Hold => "recorded holds",
    }
}

impl fmt::Display for Comparison {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let about = match &self.about {
            None => "All open work".to_owned(),
            Some(About::Milestone(name)) => format!("Milestone {name}"),
            Some(About::Release(name)) => format!("Release of {name}"),
            Some(About::Deliverable(name)) => format!("Deliverable {name}"),
            Some(About::Target(name)) => format!("Target {name}"),
        };
        writeln!(
            f,
            "{about} of {}, plan revision {}, {} replays, times in UTC",
            self.program, self.plan_revision, self.runs
        )?;
        for column in self.plans.iter().chain([&self.needs_only]) {
            write!(f, "\n{}\n  ", column.name)?;
            match &column.finish {
                Finish::NoEstimate { reason, .. } => writeln!(f, "no estimate: {reason}")?,
                Finish::Range { range, .. } => {
                    write!(
                        f,
                        "{} ({} to {})",
                        minute(range.median_ms),
                        minute(range.low_ms),
                        minute(range.high_ms)
                    )?;
                    if let Some(sooner) = column.sooner_ms {
                        write!(f, ", {}", length(sooner))?;
                    }
                    if let Some(chance) = column.chance_basis_points {
                        write!(f, ", {} chance of the date", percent(chance))?;
                    }
                    writeln!(f)?;
                }
            }
            let mut waits: Vec<_> = column.waits.iter().collect();
            waits.sort_by_key(|(kind, share)| (std::cmp::Reverse(**share), **kind));
            for (kind, share) in waits {
                writeln!(
                    f,
                    "  waits for {} in {} of the replays",
                    held_by(*kind),
                    percent(*share)
                )?;
            }
        }
        if !self.adding.is_empty() {
            writeln!(f)?;
        }
        for row in &self.adding {
            let (Some(count), Some(sooner), Some(then)) = (row.enough, row.sooner_ms, row.then)
            else {
                let reason = row.reason.as_deref().unwrap_or("not known");
                writeln!(f, "More {}s: {reason}.", row.kind)?;
                continue;
            };
            let own = then == row.kind.constraint();
            match count {
                0 => write!(f, "More {}s bring little: ", row.kind)?,
                1 => write!(
                    f,
                    "1 more {}: {}. Beyond that more bring little: ",
                    row.kind,
                    length(sooner)
                )?,
                _ => write!(
                    f,
                    "{count} more {}s: {}. Beyond that more bring little: ",
                    row.kind,
                    length(sooner)
                )?,
            }
            match (own, count) {
                (true, 0) => writeln!(f, "the tickets wait for particular {}s.", row.kind)?,
                (true, _) => writeln!(f, "{}s still hold it.", row.kind)?,
                _ => writeln!(f, "{} hold it.", held_by(then))?,
            }
        }
        if !self.unknown.is_empty() {
            writeln!(
                f,
                "Nobody observed the capacity of: {}.",
                self.unknown.join(", ")
            )?;
        }
        Ok(())
    }
}
