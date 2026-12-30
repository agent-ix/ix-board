// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Serial placement with interval reservations. Later work can fill holes before a
//! reservation, including holes on a different resource in the same replay.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::{
    Binding, Constraint, Finish,
    archive::Span,
    durations::{History, missing},
    invalid,
    resources::{Choices, Demand, Resources},
};
use crate::{
    factory::{
        error::FactoryError,
        model::ItemId,
        view::{Evidence, Hold, eligibility},
    },
    plan::{
        document::{Batch, Plan},
        queue::Footprint,
    },
};

#[derive(Clone)]
pub(super) struct Step {
    pub ms: i64,
    pub choices: Choices,
    /// Time in a queue, before anybody works on the item.
    pub queue: bool,
}

/// The states of an item that nobody works on yet.
pub(super) fn is_queue(state: &str) -> bool {
    ["planned", "ready", "assigned", "queued", "pending"]
        .iter()
        .any(|name| state.eq_ignore_ascii_case(name))
}

#[derive(Clone)]
pub(super) struct Job {
    pub id: ItemId,
    pub after: Vec<(String, Constraint)>,
    pub landing_after: Option<String>,
    pub paths: Result<Vec<Vec<Step>>, Finish>,
    /// The parts of this item that are placed as jobs of their own.
    pub members: Vec<String>,
    pub running: bool,
    pub window: Option<(i64, i64)>,
}

fn open_members(plan: &Plan, batch: &Batch) -> Vec<String> {
    batch
        .members
        .iter()
        .filter(|id| plan.change(id).is_some_and(|c| !c.status.ended))
        .cloned()
        .collect()
}

/// Replay the same plan gates as dispatch. Live capacity and file reservations
/// belong to the simulated calendar. A named clearer has no inferred finish.
#[cfg(test)]
pub(super) fn predecessors(plan: &Plan, id: &str) -> Result<Vec<(String, Constraint)>, Finish> {
    predecessors_with(plan, id, &Evidence::default())
}

#[implements("FR-098-AC-8")]
pub(super) fn predecessors_with(
    plan: &Plan,
    id: &str,
    evidence: &Evidence,
) -> Result<Vec<(String, Constraint)>, Finish> {
    let mut after = Vec::new();
    for hold in eligibility(plan, id, &[], evidence) {
        match hold {
            Hold::WaitsOnBatch { batch } => after.push((batch, Constraint::Dependency)),
            Hold::DependencyOpen {
                ticket,
                source: crate::factory::model::Source::Tracker,
                ..
            } if plan.change(&ticket).is_none() => {
                return Err(missing(
                    format!("{id} waits on open tracker blocker {ticket}"),
                    0,
                    1,
                ));
            }
            Hold::DependencyOpen { ticket, .. } if plan.change(id).is_some() => {
                after.push((ticket, Constraint::Dependency));
            }
            // A batch waits for its open members, and each of them carries its own holds.
            Hold::DeliverableOpen { .. } | Hold::MilestoneOpen { .. }
                if plan.change(id).is_none() => {}
            Hold::DeliverableOpen { need } => {
                if let Some(gap) = need.missing.first() {
                    return Err(missing(format!("{need}; {gap}"), 0, 1));
                }
                after.extend(
                    need.tickets
                        .into_iter()
                        .map(|t| (t, Constraint::Dependency)),
                );
            }
            Hold::MilestoneOpen { milestone } => {
                if let Some(gap) = milestone.missing.first() {
                    return Err(missing(
                        format!("{id} waits for milestone {}; {gap}", milestone.milestone),
                        0,
                        1,
                    ));
                }
                after.extend(
                    milestone
                        .tickets
                        .into_iter()
                        .map(|t| (t, Constraint::Dependency)),
                );
            }
            Hold::ManualHold { wait } => {
                if wait.kind.is_some() {
                    return Err(missing(
                        format!("{id} waits on {}", wait.description()),
                        0,
                        1,
                    ));
                }
                after.push((wait.on.unwrap_or(wait.reason), Constraint::Hold));
            }
            _ => {}
        }
    }
    Ok(after)
}

fn landing_order(plan: &Plan) -> BTreeMap<String, String> {
    let mut before = BTreeMap::new();
    for group in &plan.landing_groups {
        let mut previous = None;
        for member in &group.members {
            if let Some(batch) = plan.batch(&member.batch).filter(|b| !b.status.ended) {
                for ticket in open_members(plan, batch) {
                    if let Some(prior) = previous.replace(ticket.clone()) {
                        before.insert(ticket, prior);
                    }
                }
            }
        }
    }
    before
}

#[implements("FR-091-AC-1", "FR-091-AC-3", "FR-091-AC-7", "FR-091-AC-12")]
pub(super) fn jobs(
    plan: &Plan,
    history: &History<'_>,
    pool: &mut Resources,
    order: &[ItemId],
    as_of: i64,
) -> Result<Vec<Job>, FactoryError> {
    let evidence = Evidence::default().at(as_of);
    let mut priority = BTreeMap::new();
    for (rank, id) in order.iter().enumerate() {
        if plan.status(id.as_str()).is_none_or(|s| s.ended)
            || priority.insert(id.as_str(), rank).is_some()
        {
            return Err(invalid(format!("unknown, ended or repeated item {id}")));
        }
    }
    let mut ids = Vec::new();
    let mut owners = BTreeMap::new();
    for batch in plan.batches.iter().filter(|b| !b.status.ended) {
        for member in open_members(plan, batch) {
            if owners.insert(member.clone(), batch).is_none() {
                ids.push(member);
            }
        }
        ids.push(batch.name.clone());
    }
    ids.extend(
        plan.changes
            .iter()
            .filter(|c| !c.status.ended && !owners.contains_key(&c.ticket))
            .map(|c| c.ticket.clone()),
    );
    let mut landing = landing_order(plan);
    let mut result = Vec::new();
    for id in ids {
        let status = plan
            .status(&id)
            .ok_or_else(|| invalid(format!("unknown item {id}")))?;
        let batch = plan.batch(&id).or_else(|| owners.get(&id).copied());
        let members = plan
            .batch(&id)
            .map(|b| open_members(plan, b))
            .unwrap_or_default();
        let repo = plan
            .change(&id)
            .map(|c| c.repository.as_str())
            .or_else(|| batch.map(|b| b.repository.as_str()))
            .unwrap_or_default();
        let lane = status.lane.as_deref().or_else(|| {
            batch.and_then(|b| {
                b.status
                    .lane
                    .as_deref()
                    .or_else(|| b.dispatch.as_ref().map(|d| d.lane.as_str()))
            })
        });
        // A batch reserves its own remaining stages after its open members.
        let (mut after, paths) = match predecessors_with(plan, &id, &evidence) {
            Ok(required) => {
                let paths = history.samples(&id, status).map(|draws| {
                    draws
                        .into_iter()
                        .map(|path| {
                            path.into_iter()
                                .map(|stage| Step {
                                    ms: stage.ms,
                                    choices: pool.stage(&stage.name, batch, lane, repo),
                                    queue: is_queue(&stage.name),
                                })
                                .collect()
                        })
                        .collect()
                });
                (required, paths)
            }
            Err(hold) => (Vec::new(), Err(hold)),
        };
        after.extend(members.iter().map(|m| (m.clone(), Constraint::Dependency)));
        result.push(Job {
            id: ItemId::new(&id)?,
            after,
            landing_after: landing.remove(&id),
            paths,
            members,
            running: lane.is_some(),
            window: None,
        });
    }
    result.sort_by_key(|job| {
        let rank = priority.get(job.id.as_str()).or_else(|| {
            owners
                .get(job.id.as_str())
                .and_then(|b| priority.get(b.name.as_str()))
        });
        (!job.running, rank.copied().unwrap_or(usize::MAX))
    });
    Ok(result)
}

pub(super) fn placement_order(
    plan: &Plan,
    mut result: Vec<Job>,
    operations: &BTreeMap<ItemId, String>,
) -> Vec<Job> {
    // Resolve hard precedence before ordering conflicts. A reversed dependency must
    // not create an artificial cycle between two edits of the same file.
    let mut placed = Vec::<Job>::new();
    let mut ready = BTreeSet::new();
    let mut footprints = Vec::<(String, String, Footprint)>::new();
    while !result.is_empty() {
        let next = result.iter().position(|job| {
            job.after
                .iter()
                .map(|(name, _)| name)
                .chain(&job.landing_after)
                .all(|name| ready.contains(name) || !result.iter().any(|j| j.id.as_str() == name))
        });
        let Some(index) = next else {
            for mut cycle in result {
                cycle.paths = Err(missing("dependency cycle", 0, 1));
                placed.push(cycle);
            }
            break;
        };
        let mut job = result.remove(index);
        let ticket = operations
            .get(&job.id)
            .map_or_else(|| job.id.as_str(), String::as_str);
        if job.members.is_empty()
            && (operations.contains_key(&job.id) || plan.handoffs.path(ticket).is_none())
        {
            let footprint = Footprint::of(plan, ticket);
            for (other, prior_ticket, prior) in &footprints {
                if prior_ticket != ticket && !footprint.shared(prior).is_empty() {
                    job.after.push((other.clone(), Constraint::Dependency));
                }
            }
            footprints.push((job.id.to_string(), ticket.to_owned(), footprint));
        }
        ready.insert(job.id.to_string());
        placed.push(job);
    }
    placed
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(super) struct End {
    pub at: i64,
    pub chain: Vec<Binding>,
    /// The placement of the first stage.
    placed: Option<i64>,
    /// The start of the first stage that is not a queue.
    begun: Option<i64>,
}

/// What every replay gave, before it is summarized.
pub(super) struct Replays {
    pub runs: usize,
    ends: BTreeMap<ItemId, Result<Row, Finish>>,
}

/// The ends of one item, in the order of the replays.
pub(super) struct Row {
    pub ends: Vec<End>,
    pub samples: usize,
}

impl Replays {
    /// The ends of an item, or why it has none.
    pub(super) fn of(&self, item: &str) -> Result<&Row, Finish> {
        self.ends
            .iter()
            .find(|(id, _)| id.as_str() == item)
            .map_or_else(
                || Err(missing(format!("{item} is not scheduled"), 0, 1)),
                |(_, row)| row.as_ref().map_err(Clone::clone),
            )
    }
}

pub(super) struct Reserved {
    pub resource: usize,
    pub owner: ItemId,
    pub from: i64,
    pub until: i64,
}

struct Booking<'a> {
    start: i64,
    end: End,
    owner: &'a ItemId,
    amount: u64,
}

type Calendar<'a> = BTreeMap<usize, Vec<Booking<'a>>>;

fn wait(end: &mut End, item: &ItemId, on: &ItemId, prior: &End, kind: Constraint, name: &str) {
    if prior.at > end.at {
        end.at = prior.at;
        end.chain.clone_from(&prior.chain);
        end.chain.push(Binding {
            item: item.clone(),
            on: on.clone(),
            kind,
            name: name.into(),
            until_ms: prior.at,
        });
    }
}

// Usage can increase only at the requested start or at another reservation's start.
// On a violation, advance to the first release and recheck every simultaneous demand.
fn earliest(
    calendar: &Calendar<'_>,
    item: &ItemId,
    ready: &End,
    ms: i64,
    demands: &[Demand],
) -> Option<End> {
    let mut start = ready.clone();
    'search: loop {
        for demand in demands {
            if demand.amount > demand.capacity {
                return None;
            }
            let Some(slots) = calendar.get(&demand.index) else {
                continue;
            };
            let finish = start.at.checked_add(ms)?;
            for at in std::iter::once(start.at).chain(
                slots
                    .iter()
                    .map(|b| b.start)
                    .filter(|t| *t > start.at && *t < finish),
            ) {
                let busy = slots
                    .iter()
                    .filter(|b| b.owner != item && b.start <= at && at < b.end.at);
                let used = busy
                    .clone()
                    .try_fold(demand.amount, |sum, b| sum.checked_add(b.amount))?;
                if used > demand.capacity {
                    let first = busy.min_by_key(|b| b.end.at)?;
                    wait(
                        &mut start,
                        item,
                        first.owner,
                        &first.end,
                        demand.kind,
                        &demand.name,
                    );
                    continue 'search;
                }
            }
        }
        return Some(start);
    }
}

type Run<'a> = BTreeMap<&'a str, Result<End, Finish>>;

fn depend(
    end: &mut End,
    id: &ItemId,
    on: &str,
    kind: Constraint,
    done: &Run<'_>,
) -> Result<(), Finish> {
    let Some((name, prior)) = done.get_key_value(on) else {
        return Err(missing(format!("{id} waits on {on}"), 0, 1));
    };
    let prior = prior.as_ref().map_err(Clone::clone)?;
    if let Ok(other) = ItemId::new(*name) {
        wait(end, id, &other, prior, kind, on);
    }
    Ok(())
}

#[implements(
    "FR-091-AC-1",
    "FR-091-AC-3",
    "FR-091-AC-4",
    "FR-091-AC-5",
    "FR-091-AC-7"
)]
fn place<'a>(
    job: &'a Job,
    path: &[Step],
    now: i64,
    done: &Run<'_>,
    calendar: &mut Calendar<'a>,
) -> Result<End, Finish> {
    let mut end = End {
        at: now,
        chain: Vec::new(),
        placed: None,
        begun: None,
    };
    for (on, kind) in &job.after {
        depend(&mut end, &job.id, on, *kind, done)?;
    }
    if let Some((from, _)) = job.window {
        end.at = end.at.max(from);
    }
    let mut landing = job.landing_after.as_deref();
    for stage in path {
        if stage
            .choices
            .iter()
            .flatten()
            .any(|d| d.kind == Constraint::MergeSlot)
            && let Some(on) = landing.take()
        {
            depend(&mut end, &job.id, on, Constraint::Dependency, done)?;
        }
        let (mut start, demands) = stage
            .choices
            .iter()
            .filter_map(|choice| {
                earliest(calendar, &job.id, &end, stage.ms, choice).map(|start| (start, choice))
            })
            .min_by_key(|(start, _)| start.at)
            .ok_or_else(|| missing("insufficient observed capacity", 0, 1))?;
        let at = start.at;
        start.placed = Some(end.placed.unwrap_or(at));
        start.begun = end.begun.or((!stage.queue).then_some(at));
        start.at = at
            .checked_add(stage.ms)
            .ok_or_else(|| missing("finish out of range", 0, 1))?;
        if job.window.is_some_and(|(_, until)| start.at > until) {
            return Err(missing(
                "operation cannot fit within its booked environment window",
                0,
                1,
            ));
        }
        end = start;
        for demand in demands {
            calendar.entry(demand.index).or_default().push(Booking {
                start: at,
                end: end.clone(),
                owner: &job.id,
                amount: demand.amount,
            });
        }
    }
    if let Some(on) = landing {
        depend(&mut end, &job.id, on, Constraint::Dependency, done)?;
    }
    Ok(end)
}

// SplitMix64. Fixed integer arithmetic makes bootstrap draws portable across hosts.
fn draw(seed: &mut u64, count: usize) -> usize {
    *seed = seed.wrapping_add(0x9e3779b97f4a7c15);
    let mut x = *seed;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    usize::try_from((x ^ (x >> 31)) % u64::try_from(count).unwrap_or(1)).unwrap_or_default()
}

/// The 10th, 50th and 90th percentile, and the end that is the median.
pub(super) fn span<'a>(ends: &[&'a End]) -> Option<(Span, &'a End)> {
    let mut ends = ends.to_vec();
    ends.sort_by_key(|end| end.at);
    let last = ends.len().checked_sub(1)?;
    let middle = ends[last / 2];
    let range = Span {
        low_ms: ends[last / 10].at,
        median_ms: middle.at,
        high_ms: ends[last * 9 / 10].at,
    };
    Some((range, middle))
}

fn summary(ends: &[End], samples: usize) -> Finish {
    span(&ends.iter().collect::<Vec<_>>()).map_or_else(
        || missing("no runs", 0, 1),
        |(range, middle)| Finish::Range {
            range,
            samples,
            chain: middle.chain.clone(),
        },
    )
}

fn times(all: impl Iterator<Item = i64>) -> Option<Span> {
    let mut all: Vec<_> = all.collect();
    all.sort_unstable();
    let last = all.len().checked_sub(1)?;
    Some(Span {
        low_ms: all[last / 10],
        median_ms: all[last / 2],
        high_ms: all[last * 9 / 10],
    })
}

/// The result of all replays.
pub(super) struct Simulated {
    pub items: BTreeMap<ItemId, Finish>,
    /// The placement of the first stage of each item.
    pub starts: BTreeMap<ItemId, Span>,
    /// When the work on each item begins, after its queues.
    pub begins: BTreeMap<ItemId, Span>,
    pub chain: Vec<Binding>,
    pub replays: Replays,
}

#[cfg(test)]
pub(super) fn simulate(
    jobs: &[Job],
    now: i64,
    seed: u64,
    runs: u32,
) -> (BTreeMap<ItemId, Finish>, Vec<Binding>) {
    let simulated = simulate_reserved(jobs, &[], now, seed, runs);
    (simulated.items, simulated.chain)
}

#[implements("FR-091-AC-6", "FR-091-AC-7")]
pub(super) fn simulate_reserved(
    jobs: &[Job],
    reserved: &[Reserved],
    now: i64,
    mut seed: u64,
    runs: u32,
) -> Simulated {
    let mut finishes = BTreeMap::<ItemId, Vec<End>>::new();
    let mut failures = BTreeMap::new();
    let mut last = Vec::new();
    for _ in 0..runs {
        let mut calendar = Calendar::new();
        for booking in reserved {
            calendar.entry(booking.resource).or_default().push(Booking {
                start: booking.from,
                end: End {
                    at: booking.until,
                    ..End::default()
                },
                owner: &booking.owner,
                amount: 1,
            });
        }
        let mut done = Run::new();
        for job in jobs {
            let result = match &job.paths {
                Err(reason) => Err(reason.clone()),
                Ok(paths) => {
                    let path = if paths.is_empty() {
                        &[][..]
                    } else {
                        &paths[draw(&mut seed, paths.len())][..]
                    };
                    place(job, path, now, &done, &mut calendar).map(|mut end| {
                        // An item with parts begins with the first of them.
                        end.begun = job
                            .members
                            .iter()
                            .filter_map(|part| done.get(part.as_str())?.as_ref().ok()?.begun)
                            .min()
                            .or(end.begun);
                        end
                    })
                }
            };
            match &result {
                Ok(end) => finishes
                    .entry(job.id.clone())
                    .or_default()
                    .push(end.clone()),
                Err(reason) => {
                    failures.insert(job.id.clone(), reason.clone());
                }
            }
            done.insert(job.id.as_str(), result);
        }
        if let Some(end) = done
            .values()
            .filter_map(|r| r.as_ref().ok())
            .max_by_key(|e| e.at)
        {
            last.push(end.clone());
        }
    }
    let mut starts = BTreeMap::new();
    let mut begins = BTreeMap::new();
    let mut items = BTreeMap::new();
    let mut ends = BTreeMap::new();
    for job in jobs {
        if let Some(reason) = failures.remove(&job.id) {
            items.insert(job.id.clone(), reason.clone());
            ends.insert(job.id.clone(), Err(reason));
            continue;
        }
        let samples = job.paths.as_ref().map_or(0, Vec::len);
        let results = finishes.remove(&job.id).unwrap_or_default();
        if let Some(span) = times(results.iter().filter_map(|end| end.placed)) {
            starts.insert(job.id.clone(), span);
        }
        // Work that is nothing but a queue ends where it would have begun.
        if let Some(span) = times(results.iter().map(|end| end.begun.unwrap_or(end.at))) {
            begins.insert(job.id.clone(), span);
        }
        items.insert(job.id.clone(), summary(&results, samples));
        ends.insert(
            job.id.clone(),
            Ok(Row {
                ends: results,
                samples,
            }),
        );
    }
    last.sort_by_key(|e| e.at);
    let chain = last
        .get(last.len().saturating_sub(1) / 2)
        .map(|e| e.chain.clone())
        .unwrap_or_default();
    Simulated {
        items,
        starts,
        begins,
        chain,
        replays: Replays {
            runs: runs as usize,
            ends,
        },
    }
}
