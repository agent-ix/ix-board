// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Serial placement with interval reservations. Later work can fill holes before a
//! reservation, including holes on a different resource in the same replay.

use std::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    sync::Arc,
};

use ix_trace_rs::implements;

use super::{
    Binding, Constraint, Finish,
    archive::Span,
    correct::Correction,
    durations::{History, Stage, missing},
    invalid,
    measured::Measures,
    resources::{Choices, Demand, Resources, is_check},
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
    pub choices: Arc<Choices>,
    /// Time in a queue, before anybody works on the item.
    pub queue: bool,
    /// The runs of builds in it, beside `ms`. The build machine is held for these alone, and all else
    /// for the whole step. Without them the machine is held for the whole step.
    pub runs: Vec<BuildRun>,
}

/// One run of a build.
#[derive(Clone, Debug)]
pub(super) struct BuildRun {
    ms: i64,
    /// Measured times to draw from in place of `ms`.
    measured: Arc<[i64]>,
}

/// How long a step holds what it needs.
#[derive(Clone, Copy, Debug)]
struct Length {
    whole: i64,
    machine: i64,
}

impl Length {
    #[cfg(test)]
    fn all(ms: i64) -> Self {
        Self {
            whole: ms,
            machine: ms,
        }
    }

    fn of(self, demand: &Demand) -> i64 {
        if demand.kind == Constraint::Host {
            self.machine
        } else {
            self.whole
        }
    }
}

impl Step {
    fn hold(&self, seed: &mut u64) -> Option<Length> {
        let mut machine = 0_i64;
        for run in &self.runs {
            let ms = match run.measured.len() {
                0 => run.ms,
                count => run.measured[draw(seed, count)],
            };
            machine = machine.checked_add(ms)?;
        }
        let whole = self.ms.checked_add(machine)?;
        Some(Length {
            whole,
            machine: if self.runs.is_empty() { whole } else { machine },
        })
    }
}

/// The steps of one sampled journey. The schedule places the waits for a worker and a machine, so
/// they are left out of the samples where it knows the capacity.
#[implements("FR-102-AC-1", "FR-102-AC-2", "FR-102-AC-3")]
pub(super) fn steps(path: Vec<(Stage, Arc<Choices>)>, measures: &Measures) -> Vec<Step> {
    let needs = |choices: &Choices, kind| choices.iter().flatten().any(|d| d.kind == kind);
    let last = path
        .iter()
        .rposition(|(_, choices)| needs(choices, Constraint::Lane));
    let machine = path
        .iter()
        .rposition(|(_, choices)| needs(choices, Constraint::Host));
    path.into_iter()
        .enumerate()
        .map(|(index, (stage, mut choices))| {
            let queue = is_queue(&stage.name);
            let (mut ms, mut runs) = (stage.ms, Vec::new());
            if queue && last.is_some_and(|last| index <= last) {
                ms = 0;
            } else if queue && machine.is_some_and(|machine| index < machine) {
                ms -= stage.builds.waited;
            } else if needs(&choices, Constraint::Host) {
                ms -= stage.builds.waited;
                if stage.builds.runs.is_empty() {
                    if !is_check(&stage.name) {
                        // The work of a worker, in which no build is known.
                        choices = Arc::new(without_machine(&choices));
                    }
                } else {
                    ms -= stage.builds.runs.iter().map(|run| run.ms).sum::<i64>();
                    runs = stage
                        .builds
                        .runs
                        .iter()
                        .map(|run| BuildRun {
                            ms: run.ms,
                            measured: measures.of(run),
                        })
                        .collect();
                }
            }
            Step {
                ms,
                choices,
                queue,
                runs,
            }
        })
        .collect()
}

fn without_machine(choices: &Choices) -> Choices {
    let mut rest = Choices::new();
    for choice in choices {
        let other = choice.iter().filter(|d| d.kind != Constraint::Host);
        let other: Vec<_> = other.cloned().collect();
        if !rest.contains(&other) {
            rest.push(other);
        }
    }
    rest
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
    if !plan.delivery.ticket_delivery.is_empty() && !crate::plan::delivery::anchored(plan) {
        return Err(missing(
            format!("{id} lacks verified ticket delivery declarations"),
            0,
            1,
        ));
    }
    for edge in plan
        .delivery
        .dependency_edges
        .iter()
        .filter(|e| e.waiting_task.id == id)
    {
        if let Some(owner) = crate::plan::authority::readiness::unresolved(plan, edge) {
            return Err(missing(
                format!("{id} waits for {} from {owner}", edge.id),
                0,
                1,
            ));
        }
    }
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
    evidence: &Evidence,
) -> Result<Vec<Job>, FactoryError> {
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
        let measures = history.builds.measures(batch);
        let mut needs = BTreeMap::<String, Arc<Choices>>::new();
        let (mut after, paths) = match predecessors_with(plan, &id, evidence) {
            Ok(required) => {
                let paths = history.samples(&id, status).map(|draws| {
                    draws
                        .into_iter()
                        .map(|path| {
                            let path = path.into_iter().map(|stage| {
                                let choices =
                                    needs.entry(stage.name.clone()).or_insert_with_key(|name| {
                                        Arc::new(pool.stage(name, batch, lane, repo))
                                    });
                                let choices = choices.clone();
                                (stage, choices)
                            });
                            steps(path.collect(), &measures)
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
    pub chain: Chain,
    /// The placement of the first stage.
    pub placed: Option<i64>,
    /// The start of the first stage that is not a queue.
    begun: Option<i64>,
}

/// The waits that led to an end, the last one first. Ends share what came before them, since a
/// replay of a long plan has as many chains as tickets.
#[derive(Clone, Default, Debug, PartialEq, Eq)]
pub(super) struct Chain(Option<Rc<(Binding, Chain)>>);

/// A chain can be longer than the stack is deep.
impl Drop for Chain {
    fn drop(&mut self) {
        let mut next = self.0.take();
        while let Some(link) = next {
            next = Rc::into_inner(link).and_then(|(_, mut before)| before.0.take());
        }
    }
}

impl Chain {
    fn then(&self, binding: Binding) -> Self {
        Self(Some(Rc::new((binding, self.clone()))))
    }

    /// The waits, the last one first.
    pub(super) fn back(&self) -> impl Iterator<Item = &Binding> {
        std::iter::successors(self.0.as_deref(), |(_, before)| before.0.as_deref())
            .map(|(binding, _)| binding)
    }

    /// The waits in the order they came.
    pub(super) fn list(&self) -> Vec<Binding> {
        let mut list: Vec<_> = self.back().cloned().collect();
        list.reverse();
        list
    }
}

/// What every replay gave, before it is summarized.
pub(super) struct Replays {
    pub runs: usize,
    pub correction: Correction,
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
    /// How many were booked before it.
    turn: usize,
}

/// The reservations of one resource.
#[derive(Default)]
struct Slots<'a> {
    /// By their start.
    booked: Vec<Booking<'a>>,
    /// The ends in order, with the amount that each frees.
    ends: Vec<(i64, u64)>,
}

impl<'a> Slots<'a> {
    fn book(&mut self, mut booking: Booking<'a>) {
        booking.turn = self.booked.len();
        let (end, amount) = (booking.end.at, booking.amount);
        let at = self.ends.partition_point(|(other, _)| *other <= end);
        self.ends.insert(at, (end, amount));
        let at = self
            .booked
            .partition_point(|slot| slot.start <= booking.start);
        self.booked.insert(at, booking);
    }
}

type Calendar<'a> = BTreeMap<usize, Slots<'a>>;

fn wait(end: &mut End, item: &ItemId, on: &ItemId, prior: &End, kind: Constraint, name: &str) {
    if prior.at > end.at {
        end.at = prior.at;
        end.chain = prior.chain.then(Binding {
            item: item.clone(),
            on: on.clone(),
            kind,
            name: name.into(),
            until_ms: prior.at,
        });
    }
}

/// The reservation that the item waits for next, when the demand does not fit now: the first to end
/// of those in the way, and of equal ones the first booked.
fn blocker<'c, 'a>(
    slots: &'c Slots<'a>,
    item: &ItemId,
    start: i64,
    ms: i64,
    demand: &Demand,
) -> Option<Option<&'c Booking<'a>>> {
    let slots = &slots.booked;
    let finish = start.checked_add(ms)?;
    let later = slots.partition_point(|slot| slot.start <= start);
    let until = later + slots[later..].partition_point(|slot| slot.start < finish);
    let mut within: Vec<_> = slots[later..until].iter().collect();
    within.sort_by_key(|slot| slot.turn);
    for at in std::iter::once(start).chain(within.into_iter().map(|slot| slot.start)) {
        let begun = slots.partition_point(|slot| slot.start <= at);
        let busy = slots[..begun]
            .iter()
            .filter(|slot| slot.owner != item && at < slot.end.at);
        let used = busy
            .clone()
            .try_fold(demand.amount, |sum, slot| sum.checked_add(slot.amount))?;
        if used > demand.capacity {
            return Some(busy.min_by_key(|slot| (slot.end.at, slot.turn)));
        }
    }
    Some(None)
}

/// Where one demand fits first.
enum Fit<'c, 'a> {
    /// At once.
    Now,
    /// When this reservation ends.
    After(&'c Booking<'a>),
    /// When several end at one moment, so that the order of the waits decides which one is named.
    Several,
}

/// The first moment from which the demand fits for the whole time, in one walk over the
/// reservations by time. The plain search takes one step for each of them.
fn first_fit<'c, 'a>(
    slots: &'c Slots<'a>,
    item: &ItemId,
    ready: i64,
    ms: i64,
    demand: &Demand,
) -> Option<Fit<'c, 'a>> {
    let own = |slot: &Booking<'_>| slot.owner == item && slot.end.at > ready;
    if slots.booked.iter().any(own) {
        return Some(Fit::Several);
    }
    let room = demand.capacity - demand.amount;
    let begun = slots.booked.partition_point(|slot| slot.start <= ready);
    let over = slots.ends.partition_point(|(end, _)| *end <= ready);
    let mut used = 0_u64;
    for slot in slots.booked[..begun]
        .iter()
        .filter(|slot| slot.end.at > ready)
    {
        used = used.checked_add(slot.amount)?;
    }
    let mut at = (used <= room).then_some(ready);
    let (mut starts, mut ends) = (
        slots.booked[begun..].iter().peekable(),
        slots.ends[over..].iter().peekable(),
    );
    loop {
        let next = match (starts.peek(), ends.peek()) {
            (Some(slot), Some((end, _))) => slot.start.min(*end),
            (Some(slot), None) => slot.start,
            (None, Some((end, _))) => *end,
            (None, None) => break,
        };
        if let Some(at) = at
            && next >= at.checked_add(ms)?
        {
            break;
        }
        while let Some(slot) = starts.next_if(|slot| slot.start == next) {
            used = used.checked_add(slot.amount)?;
        }
        while let Some((_, amount)) = ends.next_if(|(end, _)| *end == next) {
            used -= amount;
        }
        at = if used > room { None } else { at.or(Some(next)) };
    }
    let at = at?;
    at.checked_add(ms)?;
    if at == ready {
        return Some(Fit::Now);
    }
    let mut ending = slots
        .booked
        .iter()
        .filter(|slot| slot.end.at == at && slot.start < at);
    Some(match (ending.next(), ending.next()) {
        (Some(slot), None) => Fit::After(slot),
        _ => Fit::Several,
    })
}

/// The choice that can start first, and of equal ones the first.
///
/// A worker beside a machine gives a choice for each pair. No pair starts before either of the two
/// could alone, which leaves few pairs to search.
fn first<'d>(
    calendar: &Calendar<'_>,
    item: &ItemId,
    ready: &End,
    hold: Length,
    choices: &'d Choices,
) -> Option<(End, &'d Vec<Demand>)> {
    let mut alone = BTreeMap::<(usize, u64), Option<i64>>::new();
    let mut best: Option<(End, &Vec<Demand>)> = None;
    for choice in choices.iter() {
        if let Some((best, _)) = &best {
            if best.at <= ready.at {
                break;
            }
            let late = choice.len() > 1
                && choice.iter().any(|demand| {
                    alone
                        .entry((demand.index, demand.amount))
                        .or_insert_with(|| {
                            let one = std::slice::from_ref(demand);
                            earliest(calendar, item, ready, hold, one).map(|start| start.at)
                        })
                        .is_none_or(|at| at >= best.at)
                });
            if late {
                continue;
            }
        }
        let start = earliest(calendar, item, ready, hold, choice);
        if let Some(start) = start.filter(|s| best.as_ref().is_none_or(|(b, _)| s.at < b.at)) {
            best = Some((start, choice));
        }
    }
    best
}

// Usage can increase only at the requested start or at another reservation's start.
// On a violation, advance to the first release and recheck every simultaneous demand.
fn earliest(
    calendar: &Calendar<'_>,
    item: &ItemId,
    ready: &End,
    hold: Length,
    demands: &[Demand],
) -> Option<End> {
    let mut start = ready.clone();
    // Only the last wait decides the chain.
    let mut last: Option<(&Booking<'_>, &Demand)> = None;
    let mut at_once = demands.len() == 1;
    'search: loop {
        for demand in demands {
            if demand.amount > demand.capacity {
                return None;
            }
            let Some(slots) = calendar.get(&demand.index) else {
                continue;
            };
            if std::mem::take(&mut at_once) {
                match first_fit(slots, item, start.at, hold.of(demand), demand)? {
                    Fit::Now => break 'search,
                    Fit::After(on) => {
                        last = Some((on, demand));
                        break 'search;
                    }
                    Fit::Several => {}
                }
            }
            if let Some(on) = blocker(slots, item, start.at, hold.of(demand), demand)? {
                start.at = on.end.at;
                last = Some((on, demand));
                continue 'search;
            }
        }
        break;
    }
    if let Some((on, demand)) = last {
        start.at = ready.at;
        wait(
            &mut start,
            item,
            on.owner,
            &on.end,
            demand.kind,
            &demand.name,
        );
    }
    Some(start)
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
    seed: &mut u64,
) -> Result<End, Finish> {
    let mut end = End {
        at: now,
        chain: Chain::default(),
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
        let hold = stage.hold(seed);
        let hold = hold.ok_or_else(|| missing("finish out of range", 0, 1))?;
        if stage
            .choices
            .iter()
            .flatten()
            .any(|d| d.kind == Constraint::MergeSlot)
            && let Some(on) = landing.take()
        {
            depend(&mut end, &job.id, on, Constraint::Dependency, done)?;
        }
        let (mut start, demands) = first(calendar, &job.id, &end, hold, &stage.choices)
            .ok_or_else(|| missing("insufficient observed capacity", 0, 1))?;
        let at = start.at;
        start.placed = Some(end.placed.unwrap_or(at));
        start.begun = end.begun.or((!stage.queue).then_some(at));
        start.at = at
            .checked_add(hold.whole)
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
            let mut end = end.clone();
            end.at = at + hold.of(demand);
            calendar.entry(demand.index).or_default().book(Booking {
                start: at,
                end,
                owner: &job.id,
                amount: demand.amount,
                turn: 0,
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

/// How the replays choose the duration of a ticket.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Draws {
    /// One after another, in the order of placement.
    InTurn,
    /// By the ticket and the replay. Another order or more capacity leaves each ticket its durations,
    /// so what differs between two plans is the plan.
    ByItem,
}

fn of_item(seed: u64, run: u32, item: &ItemId) -> u64 {
    // FNV-1a, which is the same on every host.
    item.as_str()
        .bytes()
        .chain(run.to_le_bytes())
        .chain(seed.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
        })
}

/// The same work with as many workers, build machines and reviewers as it can use.
pub(super) fn unlimited(mut jobs: Vec<Job>) -> Vec<Job> {
    let steps = jobs
        .iter_mut()
        .filter_map(|job| job.paths.as_mut().ok())
        .flatten()
        .flatten();
    for choice in steps.flat_map(|step| Arc::make_mut(&mut step.choices)) {
        choice.retain(|demand| {
            !matches!(
                demand.kind,
                Constraint::Lane | Constraint::Host | Constraint::Reviewer
            )
        });
    }
    jobs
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

fn summary(ends: &[End], samples: usize, correction: &Correction) -> Finish {
    span(&ends.iter().collect::<Vec<_>>()).map_or_else(
        || missing("no runs", 0, 1),
        |(range, middle)| Finish::Range {
            range,
            samples,
            chain: correction.told(middle.chain.list()),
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

/// Move the replays of each item by what earlier forecasts got wrong. No item then ends before one
/// that it waits for in the same replay. An operation keeps its booked times.
#[implements("FR-103-AC-1", "FR-103-AC-5", "FR-103-AC-6")]
fn correct(
    jobs: &[Job],
    finishes: &mut BTreeMap<ItemId, Vec<End>>,
    correction: &Correction,
) -> BTreeMap<ItemId, Span> {
    let (mut before, mut done) = (BTreeMap::new(), BTreeMap::<&str, Vec<End>>::new());
    if !correction.corrects() {
        return before;
    }
    for job in jobs {
        let Some(mut ends) = finishes.remove(&job.id) else {
            continue;
        };
        if job.window.is_none() {
            before
                .extend(times(ends.iter().map(|end| end.at)).map(|range| (job.id.clone(), range)));
            move_ends(job, &mut ends, &done, correction);
        }
        done.insert(job.id.as_str(), ends);
    }
    for job in jobs {
        if let Some(ends) = done.remove(job.id.as_str()) {
            finishes.insert(job.id.clone(), ends);
        }
    }
    before
}

fn move_ends(job: &Job, ends: &mut [End], done: &BTreeMap<&str, Vec<End>>, by: &Correction) {
    let latest = |on: &mut dyn Iterator<Item = &String>, run: usize| {
        on.filter_map(|on| Some(done.get(on.as_str())?.get(run)?.at))
            .max()
    };
    let raw: Vec<_> = ends.iter().map(|end| end.at).collect();
    let moved = by.ends(&raw);
    let median = |all: &mut dyn Iterator<Item = i64>| times(all).map_or(0, |all| all.median_ms);
    let finish = median(&mut raw.iter().copied());
    let placed = by.start(
        median(&mut ends.iter().filter_map(|end| end.placed)),
        finish,
    );
    let begun = by.start(median(&mut ends.iter().filter_map(|end| end.begun)), finish);
    // An item without work of its own is there with the last that it waits for.
    let idle = job.paths.iter().flatten().all(Vec::is_empty);
    for (run, end) in ends.iter_mut().enumerate() {
        let mut after = job.after.iter().map(|(on, _)| on);
        let ready = latest(&mut after.clone(), run);
        let last = latest(&mut after.by_ref().chain(&job.landing_after), run);
        end.at = match last {
            Some(last) if idle => last,
            last => moved[run].max(last.unwrap_or(i64::MIN)),
        };
        let from = ready.unwrap_or(i64::MIN);
        end.placed = end.placed.map(|at| placed(at).max(from).min(end.at));
        let first = job
            .members
            .iter()
            .filter_map(|part| done.get(part.as_str())?.get(run)?.begun);
        end.begun = first
            .min()
            .or(end.begun.map(|at| begun(at).max(from).min(end.at)));
    }
}

/// The result of all replays.
pub(super) struct Simulated {
    pub items: BTreeMap<ItemId, Finish>,
    /// The ranges before the correction, when there is one.
    pub uncorrected: BTreeMap<ItemId, Span>,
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
    let simulated = simulate_reserved(
        jobs,
        &[],
        now,
        seed,
        runs,
        Draws::InTurn,
        Correction::default(),
    );
    (simulated.items, simulated.chain)
}

#[implements("FR-091-AC-6", "FR-091-AC-7")]
pub(super) fn simulate_reserved(
    jobs: &[Job],
    reserved: &[Reserved],
    now: i64,
    mut seed: u64,
    runs: u32,
    draws: Draws,
    mut correction: Correction,
) -> Simulated {
    let mut finishes = BTreeMap::<ItemId, Vec<End>>::new();
    let mut failures = BTreeMap::new();
    let first = seed;
    for run in 0..runs {
        let mut calendar = Calendar::new();
        for booking in reserved {
            calendar.entry(booking.resource).or_default().book(Booking {
                start: booking.from,
                end: End {
                    at: booking.until,
                    ..End::default()
                },
                owner: &booking.owner,
                amount: 1,
                turn: 0,
            });
        }
        let mut done = Run::new();
        for job in jobs {
            let result = match &job.paths {
                Err(reason) => Err(reason.clone()),
                Ok(paths) => {
                    if draws == Draws::ByItem {
                        seed = of_item(first, run, &job.id);
                    }
                    let path = if paths.is_empty() {
                        &[][..]
                    } else {
                        &paths[draw(&mut seed, paths.len())][..]
                    };
                    place(job, path, now, &done, &mut calendar, &mut seed).map(|mut end| {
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
    }
    let windows = jobs.iter().filter(|job| job.window.is_some());
    let windows = windows.map(|job| &job.id);
    // An operation whose booking has run out moves like any other.
    let owners = reserved.iter().map(|booking| &booking.owner);
    let others = owners.filter(|owner| jobs.iter().all(|job| job.id != **owner));
    correction.booked = windows.chain(others).cloned().collect();
    finishes.retain(|id, _| !failures.contains_key(id));
    let uncorrected = correct(jobs, &mut finishes, &correction);
    let mut last: Vec<_> = (0..runs as usize)
        .filter_map(|run| {
            let ends = finishes.values().filter_map(|ends| ends.get(run));
            ends.max_by_key(|end| end.at).cloned()
        })
        .collect();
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
        items.insert(job.id.clone(), summary(&results, samples, &correction));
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
        .map(|e| correction.told(e.chain.list()))
        .unwrap_or_default();
    Simulated {
        items,
        uncorrected,
        starts,
        begins,
        chain,
        replays: Replays {
            runs: runs as usize,
            correction,
            ends,
        },
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    /// The search before it was made faster: every reservation in the order of booking, one release
    /// at a time. Gives the start, and the reservation and the demand waited for last.
    fn plain(
        slots: &[Vec<(i64, i64, u64)>],
        ready: i64,
        ms: i64,
        demands: &[Demand],
    ) -> (i64, Option<(usize, usize)>) {
        let (mut start, mut last) = (ready, None);
        'search: loop {
            for (nth, demand) in demands.iter().enumerate() {
                let slots = &slots[demand.index];
                let starts = slots.iter().map(|slot| slot.0);
                for at in
                    std::iter::once(start).chain(starts.filter(|t| *t > start && *t < start + ms))
                {
                    let busy = (0..slots.len()).filter(|n| slots[*n].0 <= at && at < slots[*n].1);
                    let used: u64 = busy.clone().map(|n| slots[n].2).sum();
                    if demand.amount + used > demand.capacity {
                        let first = busy.min_by_key(|n| slots[*n].1).unwrap();
                        start = slots[first].1;
                        last = Some((nth, first));
                        continue 'search;
                    }
                }
            }
            return (start, last);
        }
    }

    #[test]
    #[trace("FR-091-AC-3", "FR-091-AC-4", "FR-091-AC-7")]
    fn the_faster_search_finds_the_same_start_and_names_the_same_wait() {
        let mut seed = 5;
        let mut number = |low: usize, high: usize| low + draw(&mut seed, high - low + 1);
        let long = |n: usize| i64::try_from(n).unwrap();
        let item = ItemId::new("item").unwrap();
        let owners: Vec<_> = (0..20)
            .map(|n| ItemId::new(format!("other-{n}")).unwrap())
            .collect();
        let (mut waited, mut walked) = (0, 0);
        for round in 0..20_000 {
            let mut slots = vec![Vec::new(), Vec::new()];
            let mut calendar = Calendar::new();
            for (resource, slots) in slots.iter_mut().enumerate() {
                let mut free = 0;
                for turn in 0..number(0, 9) {
                    // Every other round the reservations of a resource follow each other.
                    let start = if round % 2 == 0 {
                        free + long(number(0, 4))
                    } else {
                        long(number(0, 30))
                    };
                    let slot = (start, start + long(number(0, 9)), number(1, 3) as u64);
                    free = slot.1;
                    slots.push(slot);
                    calendar.entry(resource).or_default().book(Booking {
                        start: slot.0,
                        end: End {
                            at: slot.1,
                            ..End::default()
                        },
                        owner: &owners[turn + 10 * resource],
                        amount: slot.2,
                        turn: 0,
                    });
                }
            }
            let demands: Vec<_> = (0..number(1, 2))
                .map(|index| {
                    let capacity = number(1, 4);
                    Demand {
                        index,
                        amount: number(1, capacity) as u64,
                        capacity: capacity as u64,
                        kind: [Constraint::Host, Constraint::MergeSlot][index],
                        name: format!("resource {index}"),
                    }
                })
                .collect();
            let (at, ms) = (long(number(0, 30)), long(number(0, 9)));
            let ready = End {
                at,
                ..End::default()
            };
            let found = earliest(&calendar, &item, &ready, Length::all(ms), &demands).unwrap();
            let (start, last) = plain(&slots, at, ms, &demands);
            let wait = last.map(|(nth, slot)| Binding {
                item: item.clone(),
                on: owners[slot + 10 * nth].clone(),
                kind: demands[nth].kind,
                name: demands[nth].name.clone(),
                until_ms: start,
            });
            assert_eq!(
                (found.at, found.chain.list()),
                (start, wait.into_iter().collect()),
                "{slots:?} {at} {ms} {demands:?}"
            );
            waited += usize::from(start > at);
            let one = calendar.get(&0).filter(|_| demands.len() == 1);
            let fit = one.and_then(|slots| first_fit(slots, &item, at, ms, &demands[0]));
            walked += usize::from(matches!(fit, Some(Fit::After(_))));
        }
        assert!(waited > 2_000 && walked > 500, "{waited} {walked}");
    }

    #[test]
    fn a_chain_may_be_longer_than_the_stack_is_deep() {
        let link = Binding {
            item: ItemId::new("a").unwrap(),
            on: ItemId::new("b").unwrap(),
            kind: Constraint::Lane,
            name: String::new(),
            until_ms: 0,
        };
        let long = (0..300_000).fold(Chain::default(), |chain, _| chain.then(link.clone()));
        assert_eq!(long.back().count(), 300_000);
    }

    #[test]
    #[trace("FR-091-AC-3", "FR-102-AC-2")]
    fn the_first_pair_of_a_worker_and_a_machine_is_that_of_a_full_search() {
        let mut seed = 9;
        let mut number = |high: usize| i64::try_from(draw(&mut seed, high + 1)).unwrap();
        let item = ItemId::new("item").unwrap();
        let other = ItemId::new("other").unwrap();
        for _ in 0..3_000 {
            let mut calendar = Calendar::new();
            for resource in 0..7 {
                let mut free = 0;
                for _ in 0..number(5) {
                    let start = free + number(3);
                    free = start + number(9);
                    calendar.entry(resource).or_default().book(Booking {
                        start,
                        end: End {
                            at: free,
                            ..End::default()
                        },
                        owner: &other,
                        amount: 1,
                        turn: 0,
                    });
                }
            }
            let need = |index: usize, kind| Demand {
                index,
                amount: 1,
                capacity: 1,
                kind,
                name: index.to_string(),
            };
            let choices: Choices = (0..4)
                .flat_map(|worker| (4..7).map(move |machine| (worker, machine)))
                .map(|(worker, machine)| {
                    vec![
                        need(worker, Constraint::Lane),
                        need(machine, Constraint::Host),
                    ]
                })
                .collect();
            let machine = number(5);
            let hold = Length {
                whole: machine + number(5),
                machine,
            };
            let ready = End {
                at: number(20),
                ..End::default()
            };
            let all = choices.iter().filter_map(|choice| {
                earliest(&calendar, &item, &ready, hold, choice).map(|start| (start.at, choice))
            });
            let full = all.min_by_key(|(at, _)| *at);
            let found = first(&calendar, &item, &ready, hold, &choices);
            assert_eq!(found.map(|(start, choice)| (start.at, choice)), full);
        }
    }
}
