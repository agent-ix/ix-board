// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The projection: the plan laid out, each ticket's remaining stages estimated, and the whole
//! scheduled on the lanes there are.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use crate::factory::view::{Evidence, Hold, eligibility, recorded_busy};
use crate::fleet::github::ChangePullRequest;
use crate::plan::document::{Batch, Change, Kind, Plan, Wait};
use crate::plan::lifecycle::Lifecycle;
use crate::plan::queue::{Footprint, dispatch_rank};

use super::backtest;
use super::estimate::{self, Stay};
use super::model::{
    BatchProjection, CriticalPath, FORMAT, Inputs, Instant, PullRequest, Span, StageEstimate,
    TicketProjection, WaitsFor,
};
use super::route;
use super::samples::Journey;
use super::schedule::{self, Remaining, Scheduled, Task};
use super::{Projection, model};

/// Everything a projection reads.
pub struct Input<'a> {
    /// The program.
    pub program: &'a str,
    /// The plan's revision.
    pub revision: u64,
    /// The plan.
    pub plan: &'a Plan,
    /// The lifecycle of changes.
    pub lifecycle: &'a Lifecycle,
    /// How many tickets may work at once.
    pub lanes: u32,
    /// Where that number came from.
    pub lanes_source: &'a str,
    /// The journeys of the plan's history.
    pub plan_journeys: Vec<Journey>,
    /// The journeys of the observation logs.
    pub log_journeys: Vec<Journey>,
    /// Pull requests of the program's repositories.
    pub pull_requests: &'a [ChangePullRequest],
    /// Sources that were not read.
    pub notes: Vec<String>,
    /// Now, Unix milliseconds.
    pub now_ms: i64,
}

/// The name the allowance for time off the shortest run of moves goes by.
const REWORK: &str = "rework";

const NOT_MODELLED: &str = "start prerequisites use dispatch holds; merge order constrains finish";

/// One ticket as the plan lays it out.
struct Place<'a> {
    change: &'a Change,
    batch: Option<&'a Batch>,
    merge_order: usize,
    merges_after: Option<&'a str>,
}

struct Layout<'a> {
    /// `(batch, landing group, place in it)`, in landing order.
    batches: Vec<(&'a Batch, Option<&'a str>, Option<usize>)>,
    places: BTreeMap<&'a str, Place<'a>>,
    /// Tickets in no batch, in plan order.
    loose: Vec<&'a str>,
}

fn layout(plan: &Plan) -> Layout<'_> {
    let mut batches = Vec::new();
    let mut seen = BTreeSet::new();
    for group in &plan.landing_groups {
        let mut position = 0;
        for member in &group.members {
            if let Some(batch) = plan.batch(&member.batch)
                && seen.insert(batch.name.as_str())
            {
                position += 1;
                batches.push((batch, Some(group.name.as_str()), Some(position)));
            }
        }
    }
    for batch in &plan.batches {
        if seen.insert(batch.name.as_str()) {
            batches.push((batch, None, None));
        }
    }
    // A ticket belongs to the first batch that is not over and holds it, else to the first.
    let mut claimed = BTreeMap::<&str, usize>::new();
    for over in [false, true] {
        for (index, (batch, ..)) in batches.iter().enumerate() {
            if batch.status.ended != over {
                continue;
            }
            for member in &batch.members {
                claimed.entry(member).or_insert(index);
            }
        }
    }
    let mut places = BTreeMap::new();
    let mut counters = BTreeMap::<&str, usize>::new();
    let mut last_of_group = BTreeMap::<&str, &str>::new();
    for (index, (batch, group, _)) in batches.iter().enumerate() {
        let mut previous: Option<&str> = None;
        for member in &batch.members {
            if claimed.get(member.as_str()) != Some(&index) {
                continue;
            }
            let Some(change) = plan.change(member) else {
                continue;
            };
            let counter = counters
                .entry(group.unwrap_or(batch.name.as_str()))
                .or_default();
            *counter += 1;
            let merges_after =
                previous.or_else(|| group.and_then(|group| last_of_group.get(group).copied()));
            places.insert(
                change.ticket.as_str(),
                Place {
                    change,
                    batch: Some(batch),
                    merge_order: *counter,
                    merges_after,
                },
            );
            previous = Some(change.ticket.as_str());
            if let Some(group) = group {
                last_of_group.insert(group, change.ticket.as_str());
            }
        }
    }
    let loose = plan
        .changes
        .iter()
        .filter(|change| !places.contains_key(change.ticket.as_str()))
        .map(|change| change.ticket.as_str())
        .collect::<Vec<_>>();
    for ticket in &loose {
        if let Some(change) = plan.change(ticket) {
            places.insert(
                ticket,
                Place {
                    change,
                    batch: None,
                    merge_order: 0,
                    merges_after: None,
                },
            );
        }
    }
    Layout {
        batches,
        places,
        loose,
    }
}

/// Whether `text` names `ticket` and not a longer id that starts with it.
fn mentions(text: &str, ticket: &str) -> bool {
    let word = char::is_alphanumeric;
    let (text, ticket) = (text.to_lowercase(), ticket.to_lowercase());
    text.match_indices(&ticket).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + ticket.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

fn pull_requests_of(change: &Change, all: &[ChangePullRequest]) -> Vec<PullRequest> {
    let mut found = all
        .iter()
        .filter(|pr| {
            pr.repository == change.repository
                && [&pr.title, &pr.head_ref, &pr.body]
                    .iter()
                    .any(|text| mentions(text, &change.ticket))
        })
        .map(|pr| PullRequest {
            repository: pr.repository.clone(),
            number: pr.number,
            state: if pr.merged_at.is_some() {
                "merged"
            } else if pr.draft {
                "draft"
            } else {
                "open"
            }
            .to_owned(),
            opened_ms: pr.created_at * 1000,
            merged_ms: pr.merged_at.map(|at| at * 1000),
        })
        .collect::<Vec<_>>();
    found.sort_by_key(|pr| pr.number);
    found
}

/// What a held item waits on, as tickets that are not done; `None` when it waits on something
/// the plan does not hold.
fn held_on(plan: &Plan, wait: &Wait) -> Option<Vec<String>> {
    open_work(plan, wait.target()?)
}

fn open_work(plan: &Plan, on: &str) -> Option<Vec<String>> {
    let open = |ticket: &str| {
        plan.change(ticket)
            .is_some_and(|change| !change.status.ended)
    };
    if plan.change(on).is_some() {
        return Some(if open(on) {
            vec![on.to_owned()]
        } else {
            Vec::new()
        });
    }
    plan.batch(on).map(|batch| {
        batch
            .members
            .iter()
            .filter(|member| open(member))
            .cloned()
            .collect()
    })
}

fn hold_text(wait: &Wait) -> String {
    if wait.kind.is_some() {
        return wait.description();
    }
    wait.on.as_ref().map_or_else(
        || format!("held: {}", wait.reason),
        |on| format!("held on {on}: {}", wait.reason),
    )
}

/// What is left of `change`, or why that cannot be told.
fn remaining(
    input: &Input<'_>,
    known: &BTreeMap<String, StageEstimate>,
    end: Option<&str>,
    change: &Change,
    wait: Option<&Wait>,
    rework: Option<estimate::Rework>,
) -> (Vec<StageEstimate>, Result<Remaining, String>) {
    let Some(end) = end else {
        return (
            Vec::new(),
            Err(
                "no change in the history reached an end state, so where work ends is not known"
                    .to_owned(),
            ),
        );
    };
    let waiting = wait.is_some();
    let from = wait.map_or(change.status.state.as_str(), |wait| {
        wait.resumes_to.as_str()
    });
    let Some(path) = route::stages(input.lifecycle, from, end) else {
        return (
            Vec::new(),
            Err(format!("no declared move leads from {from} to {end}")),
        );
    };
    let stages = path
        .iter()
        .map(|stage| estimate::of(known, stage))
        .collect::<Vec<_>>();
    if let Some(reason) = wait.filter(|wait| held_on(input.plan, wait).is_none()) {
        return (stages, Err(hold_text(reason)));
    }
    let mut stages = stages;
    let total = match estimate::path_total(known, &path) {
        Ok(total) => total,
        Err(reason) => return (stages, Err(reason)),
    };
    // What has elapsed in the current stage is only taken off a stage that counts.
    let elapsed = if waiting || total.queued > 0 {
        0
    } else {
        (input.now_ms - change.status.since_ms).max(0) / 1000
    };
    let (allowance_low, allowance_median, allowance_high) = rework
        .filter(|_| !path.is_empty())
        .map_or((0, 0, 0), |rework| (rework.low, rework.median, rework.high));
    if let Some(rework) = rework.filter(|_| !path.is_empty()) {
        stages.push(StageEstimate {
            stage: REWORK.to_owned(),
            samples: rework.samples,
            median_seconds: Some(rework.median),
            low_seconds: Some(rework.low),
            high_seconds: Some(rework.high),
            no_estimate: None,
        });
    }
    // The elapsed time comes off the current stage only, so a stage that has overrun its
    // estimate leaves the later stages whole.
    let current = stages.first();
    let spent = |stage: Option<i64>| elapsed.min(stage.unwrap_or_default());
    let result = Remaining {
        low: total.low - spent(current.and_then(|s| s.low_seconds)) + allowance_low,
        median: total.median - spent(current.and_then(|s| s.median_seconds)) + allowance_median,
        high: total.high - spent(current.and_then(|s| s.high_seconds)) + allowance_high,
    };
    (stages, Ok(result))
}

fn instant(slot: &Result<Scheduled, String>, pick: fn(&Scheduled) -> Span) -> Instant {
    match slot {
        Ok(slot) => Instant::Estimate {
            span: pick(slot),
            actual: false,
        },
        Err(reason) => Instant::NoEstimate {
            reason: reason.clone(),
        },
    }
}

fn earliest_latest(spans: &[Span], latest: bool) -> Span {
    let fold = |pick: fn(&Span) -> i64| {
        let values = spans.iter().map(pick);
        if latest { values.max() } else { values.min() }.unwrap_or_default()
    };
    Span {
        median_ms: fold(|span| span.median_ms),
        low_ms: fold(|span| span.low_ms),
        high_ms: fold(|span| span.high_ms),
    }
}

/// The span of every estimate in `instants`, `Err` with the first reason when one has none.
fn all_of(instants: &[(&str, &Instant)], latest: bool) -> Instant {
    let mut spans = Vec::new();
    for (ticket, instant) in instants {
        match instant.span() {
            Some(span) => spans.push(span),
            None => {
                return Instant::NoEstimate {
                    reason: format!("{ticket}: {}", instant.reason().unwrap_or_default()),
                };
            }
        }
    }
    if spans.is_empty() {
        return Instant::NoEstimate {
            reason: "no tickets".to_owned(),
        };
    }
    Instant::Estimate {
        span: earliest_latest(&spans, latest),
        actual: instants
            .iter()
            .all(|(_, instant)| matches!(instant, Instant::Estimate { actual: true, .. })),
    }
}

/// Record competing offers without deciding which one acquires a file. That depends on
/// which prerequisites have cleared when a projected lane opens.
#[implements("FR-081-AC-4", "FR-083-AC-3", "FR-090-AC-5")]
fn file_offers(input: &Input<'_>, layout: &Layout<'_>, evidence: &Evidence) -> schedule::Offers {
    let plan = input.plan;
    let mut offers = schedule::Offers::default();
    for change in &plan.changes {
        if change.status.ended || change.status.lane.is_some() {
            continue;
        }
        let ticket = &change.ticket;
        let owner = layout.places[ticket.as_str()]
            .batch
            .filter(|batch| !batch.status.ended && !evidence.partial_batch(plan, &batch.name))
            .map_or(ticket, |batch| &batch.name);
        offers.owners.insert(ticket.clone(), owner.clone());
        offers
            .members
            .entry(owner.clone())
            .or_default()
            .push(ticket.clone());
    }
    let mut units = plan.ids(Kind::Batch);
    units.extend(plan.ids(Kind::Change));
    units.retain(|item| offers.members.contains_key(*item));
    units.sort_by_key(|item| {
        let stage = plan.change(item).and_then(|change| {
            input
                .lifecycle
                .states
                .iter()
                .position(|s| *s == change.status.state)
        });
        dispatch_rank(
            plan.status(item).is_some_and(|s| s.lane.is_some()),
            plan.kind(item).unwrap_or(Kind::Change),
            stage,
        )
    });
    let possible = units
        .iter()
        .map(|id| ((*id).to_owned(), Footprint::of(plan, id)))
        .collect::<Vec<_>>();
    for (rank, id) in units.into_iter().enumerate() {
        for ticket in &offers.members[id] {
            offers.rank.insert(ticket.clone(), rank);
        }
        for hold in eligibility(plan, id, &possible, evidence) {
            if let Hold::FileConflict { with, .. } = hold {
                offers
                    .conflicts
                    .entry(id.to_owned())
                    .or_default()
                    .push(with);
            }
        }
    }
    offers
}

/// The projection of `input`.
#[must_use]
pub fn build(input: &Input<'_>) -> Projection {
    build_with_evidence(input, &Evidence::default())
}

#[implements("FR-081-AC-4", "FR-083-AC-3", "FR-083-AC-4", "FR-090-AC-5")]
pub(super) fn build_with_evidence(input: &Input<'_>, evidence: &Evidence) -> Projection {
    let all = input
        .plan_journeys
        .iter()
        .chain(&input.log_journeys)
        .cloned()
        .collect::<Vec<_>>();
    let stays = all.iter().flat_map(Journey::totals).collect::<Vec<Stay>>();
    let known = estimate::stages(&stays, None);
    let end = route::usual_end(input.lifecycle, &all);
    let rework = end
        .as_deref()
        .and_then(|end| estimate::rework(input.lifecycle, &all, end, None));
    let layout = layout(input.plan);
    let busy = recorded_busy(input.plan);
    let mut offers = file_offers(input, &layout, evidence);
    let order = layout
        .batches
        .iter()
        .flat_map(|(batch, ..)| {
            batch
                .members
                .iter()
                .filter(|member| {
                    layout
                        .places
                        .get(member.as_str())
                        .is_some_and(|p| p.batch.is_some_and(|own| own.name == batch.name))
                })
                .map(String::as_str)
        })
        .chain(layout.loose.iter().copied())
        .collect::<Vec<_>>();

    let mut tasks = Vec::new();
    let mut stages_of = BTreeMap::<&str, Vec<StageEstimate>>::new();
    let mut waits = BTreeMap::<&str, Vec<WaitsFor>>::new();
    for ticket in &order {
        let place = &layout.places[ticket];
        let change = place.change;
        // A ticket's own hold decides where its route starts. A batch's hold is in the batch's
        // own states, so a member only waits on what the batch waits on and keeps its own state.
        // A lane belongs to the ticket that holds it, never to the batch.
        let own_wait = change.status.wait.as_ref();
        let lane = change.status.lane.as_ref();
        let (stages, mut left) = remaining(input, &known, end.as_deref(), change, own_wait, rework);
        stages_of.insert(ticket, stages);
        let mut after = BTreeSet::new();
        let mut entries = Vec::new();
        let mut reasons = eligibility(input.plan, ticket, &busy, evidence);
        // Dispatch offers a whole batch unless a dependency exposes its individual tickets.
        // A file conflict on that offer also delays members whose own files are disjoint.
        if let Some(batch) = place.batch
            && !batch.status.ended
            && lane.is_none()
            && !evidence.partial_batch(input.plan, &batch.name)
        {
            for hold in eligibility(input.plan, &batch.name, &busy, evidence) {
                if matches!(hold, Hold::FileConflict { .. }) && !reasons.contains(&hold) {
                    reasons.push(hold);
                }
            }
        }
        for hold in reasons {
            let wait_kind = match &hold {
                Hold::ManualHold { wait } => wait.kind,
                _ => None,
            };
            let (kind, on, reason, targets) = match hold {
                Hold::DependencyOpen { ticket, .. } => {
                    let targets = layout
                        .places
                        .contains_key(ticket.as_str())
                        .then(|| vec![ticket.clone()]);
                    (
                        "dependency",
                        Some(ticket.clone()),
                        format!("depends on {ticket}"),
                        targets,
                    )
                }
                Hold::WaitsOnBatch { batch } => (
                    "dependency",
                    Some(batch.clone()),
                    format!("waits for batch {batch}"),
                    open_work(input.plan, &batch).filter(|ids| !ids.is_empty()),
                ),
                Hold::FileConflict { with, files } => (
                    "file_conflict",
                    Some(with.clone()),
                    format!("{with} is changing {}", files.join(", ")),
                    open_work(input.plan, &with),
                ),
                Hold::LaneBusy { lane, with } => (
                    "lane",
                    Some(with.clone()),
                    format!("{with} occupies {lane}"),
                    open_work(input.plan, &with),
                ),
                Hold::ManualHold { wait } => (
                    "hold",
                    wait.on.clone(),
                    hold_text(&wait),
                    held_on(input.plan, &wait),
                ),
                _ => continue,
            };
            match targets {
                Some(ids) => {
                    for id in ids.into_iter().filter(|id| id != *ticket) {
                        if kind == "file_conflict" {
                            offers
                                .occupied
                                .entry((*ticket).to_owned())
                                .or_default()
                                .insert(id);
                            continue;
                        }
                        if kind == "hold" && on.as_deref() == Some(id.as_str()) {
                            entries.push(WaitsFor {
                                wait_kind: None,
                                kind: "dependency".to_owned(),
                                on: Some(id.clone()),
                                reason: format!("held until {id} is done"),
                            });
                        }
                        after.insert(id);
                    }
                }
                None => left = Err(reason.clone()),
            }
            entries.push(WaitsFor {
                wait_kind,
                kind: kind.to_owned(),
                on,
                reason,
            });
        }
        let open = |id: &str| {
            layout
                .places
                .get(id)
                .is_some_and(|p| !p.change.status.ended)
        };
        let merges_after = place.merges_after.filter(|id| open(id));
        if let Some(previous) = merges_after {
            entries.push(WaitsFor {
                wait_kind: None,
                kind: "merge_order".to_owned(),
                on: Some(previous.to_owned()),
                reason: format!("merges after {previous}"),
            });
        }
        let entries_have_no_manual_hold = entries.iter().all(|wait| wait.kind != "hold");
        let holds_start = entries.iter().any(|wait| wait.kind != "merge_order");
        waits.insert(ticket, entries);
        let ended = change.status.ended;
        tasks.push(Task {
            id: (*ticket).to_owned(),
            done_ms: ended.then_some(change.status.since_ms),
            running_since_ms: (lane.is_some()
                && entries_have_no_manual_hold
                && !ended
                && (!holds_start || input.lifecycle.states.first() != Some(&change.status.state)))
            .then_some(change.status.since_ms),
            remaining: left,
            after: after.into_iter().collect(),
            merges_after: place
                .merges_after
                .map(str::to_owned)
                .filter(|id| layout.places.contains_key(id.as_str())),
        });
    }
    let lanes = usize::try_from(input.lanes).unwrap_or(usize::MAX);
    let scheduled = schedule::schedule_with_files(&tasks, lanes, input.now_ms, &offers);
    let open_ids = tasks
        .iter()
        .filter(|task| task.done_ms.is_none())
        .map(|task| task.id.clone())
        .collect::<Vec<_>>();
    let steps = schedule::critical_path(&scheduled, &open_ids);
    let critical = steps
        .iter()
        .map(|step| step.ticket.as_str())
        .collect::<BTreeSet<_>>();

    let first_seen = input
        .plan_journeys
        .iter()
        .filter_map(|journey| Some((journey.item.as_str(), journey.visits.first()?.start * 1000)))
        .collect::<BTreeMap<_, _>>();
    let mut projected = BTreeMap::<&str, TicketProjection>::new();
    let mut matched = 0;
    for task in &tasks {
        let place = &layout.places[task.id.as_str()];
        let change = place.change;
        let slot = &scheduled[&task.id];
        let mut waits_for = waits.remove(task.id.as_str()).unwrap_or_default();
        if let Ok(Scheduled {
            bound: Some((holder, "file_conflict")),
            ..
        }) = slot
            && let Some(owner) = offers.owners.get(holder)
            && !waits_for
                .iter()
                .any(|entry| entry.kind == "file_conflict" && entry.on.as_ref() == Some(owner))
        {
            waits_for.push(WaitsFor {
                wait_kind: None,
                kind: "file_conflict".to_owned(),
                on: Some(owner.clone()),
                reason: format!("{owner} is changing shared files"),
            });
        }
        if let Ok(Scheduled {
            bound: Some((holder, "lane")),
            ..
        }) = slot
        {
            waits_for.push(WaitsFor {
                wait_kind: None,
                kind: "lane".to_owned(),
                on: Some(holder.clone()),
                reason: format!("no lane is free until {holder} is done"),
            });
        }
        let pull_requests = pull_requests_of(change, input.pull_requests);
        matched += pull_requests.len();
        let (start, finish) = if let Some(done) = task.done_ms {
            (
                Instant::actual(first_seen.get(task.id.as_str()).copied().unwrap_or(done)),
                Instant::actual(done),
            )
        } else if let Some(since) = task.running_since_ms {
            (Instant::actual(since), instant(slot, |slot| slot.finish))
        } else {
            (
                instant(slot, |slot| slot.start),
                instant(slot, |slot| slot.finish),
            )
        };
        projected.insert(
            &task.id,
            TicketProjection {
                ticket: change.ticket.clone(),
                repository: change.repository.clone(),
                stage: change.status.state.clone(),
                since_ms: change.status.since_ms,
                lane: change.status.lane.clone(),
                ended: change.status.ended,
                merge_order: place.batch.map(|_| place.merge_order),
                pull_requests,
                waits_for,
                remaining: stages_of.remove(task.id.as_str()).unwrap_or_default(),
                start,
                finish,
                critical: critical.contains(task.id.as_str()),
            },
        );
    }

    let mut batches = Vec::new();
    for (batch, group, position) in &layout.batches {
        let tickets = batch
            .members
            .iter()
            .filter_map(|member| {
                layout
                    .places
                    .get(member.as_str())
                    .filter(|p| p.batch.is_some_and(|own| own.name == batch.name))
                    .and_then(|_| projected.remove(member.as_str()))
            })
            .collect::<Vec<_>>();
        let starts = tickets
            .iter()
            .map(|t| (t.ticket.as_str(), &t.start))
            .collect::<Vec<_>>();
        let finishes = tickets
            .iter()
            .map(|t| (t.ticket.as_str(), &t.finish))
            .collect::<Vec<_>>();
        let mut waits_for = Vec::new();
        for hold in eligibility(input.plan, &batch.name, &[], evidence) {
            if let Hold::WaitsOnBatch { ref batch } = hold {
                waits_for.push(WaitsFor {
                    wait_kind: None,
                    kind: "dependency".to_owned(),
                    on: Some(batch.clone()),
                    reason: format!("waits for batch {batch}"),
                });
            } else if let Hold::ManualHold { wait } = hold {
                waits_for.push(WaitsFor {
                    wait_kind: wait.kind,
                    kind: "hold".to_owned(),
                    on: wait.on.clone(),
                    reason: wait.reason,
                });
            }
        }
        if let (Some(group), Some(position)) = (group, position)
            && *position > 1
            && let Some(before) = input
                .plan
                .landing_group(group)
                .and_then(|group| group.members.get(position - 2))
        {
            waits_for.push(WaitsFor {
                wait_kind: None,
                kind: "merge_order".to_owned(),
                on: Some(before.batch.clone()),
                reason: format!("lands after {} in {group}", before.batch),
            });
        }
        batches.push(BatchProjection {
            name: batch.name.clone(),
            repository: batch.repository.clone(),
            landing_group: group.map(str::to_owned),
            merge_order: *position,
            stage: batch.status.state.clone(),
            since_ms: batch.status.since_ms,
            waits_for,
            start: first_estimate(&starts),
            finish: all_of(&finishes, true),
            tickets,
        });
    }
    let unbatched = layout
        .loose
        .iter()
        .filter_map(|ticket| projected.remove(ticket))
        .collect::<Vec<_>>();

    let finish = if open_ids.is_empty() {
        let recorded = batches
            .iter()
            .flat_map(|batch| &batch.tickets)
            .chain(&unbatched)
            .map(|ticket| (ticket.ticket.as_str(), &ticket.finish))
            .collect::<Vec<_>>();
        if recorded.is_empty() {
            overall(&scheduled, &open_ids)
        } else {
            all_of(&recorded, true)
        }
    } else {
        overall(&scheduled, &open_ids)
    };
    let critical_path = CriticalPath {
        no_estimate: steps.is_empty().then(|| {
            if open_ids.is_empty() {
                "nothing is open".to_owned()
            } else {
                "no open ticket has an estimate".to_owned()
            }
        }),
        steps,
    };

    let backtest = end.as_deref().map_or_else(
        || {
            (
                model::Backtest {
                    samples: 0,
                    median_abs_error_seconds: None,
                    median_signed_error_seconds: None,
                    within_range: 0,
                    no_estimate: Some("no change in the history reached an end state".to_owned()),
                },
                0,
            )
        },
        |end| {
            let found = backtest::run(input.lifecycle, &all, &stays, end);
            (found.backtest, found.skipped)
        },
    );
    let mut notes = vec![NOT_MODELLED.to_owned()];
    if let Some(end) = &end {
        notes.push(format!(
            "remaining stages are the shortest run of declared moves to {end}, where most finished changes ended; rework such as a fix after review is not projected"
        ));
    }
    if backtest.1 > 0 {
        notes.push(format!(
            "backtest left out {} finished journey(s) that crossed a stage with too few stays",
            backtest.1
        ));
    }
    notes.extend(input.notes.iter().cloned());
    let count = |source: &[Journey]| source.iter().flat_map(Journey::finished).count();

    let wanted = stages_wanted(input.lifecycle, &known, &batches, &unbatched);
    Projection {
        format: FORMAT.to_owned(),
        program: input.program.to_owned(),
        revision: input.revision,
        as_of_ms: input.now_ms,
        inputs: Inputs {
            log_stays: count(&input.log_journeys),
            history_stays: count(&input.plan_journeys),
            observation_cutoff_ms: input
                .log_journeys
                .iter()
                .chain(&input.plan_journeys)
                .flat_map(|journey| &journey.visits)
                .flat_map(|visit| [Some(visit.start), visit.end])
                .flatten()
                .max()
                .map(|seconds| seconds * 1000),
            pull_requests: matched,
            lanes: input.lanes,
            lanes_source: input.lanes_source.to_owned(),
            notes,
        },
        stages: wanted
            .iter()
            .map(|stage| estimate::of(&known, stage))
            .chain(rework.map(|rework| StageEstimate {
                stage: REWORK.to_owned(),
                samples: rework.samples,
                median_seconds: Some(rework.median),
                low_seconds: Some(rework.low),
                high_seconds: Some(rework.high),
                no_estimate: None,
            }))
            .collect(),
        batches,
        unbatched,
        finish,
        critical_path,
        backtest: backtest.0,
    }
}

/// The earliest of the starts that have an estimate; none only when no ticket has one.
fn first_estimate(starts: &[(&str, &Instant)]) -> Instant {
    let spans = starts
        .iter()
        .filter_map(|(_, instant)| instant.span())
        .collect::<Vec<_>>();
    if spans.is_empty() {
        return all_of(starts, false);
    }
    Instant::Estimate {
        span: earliest_latest(&spans, false),
        actual: false,
    }
}

fn overall(scheduled: &BTreeMap<String, Result<Scheduled, String>>, open: &[String]) -> Instant {
    let mut spans = Vec::new();
    let mut missing = Vec::new();
    for id in open {
        match &scheduled[id] {
            Ok(slot) => spans.push(slot.finish),
            Err(reason) => missing.push((id, reason)),
        }
    }
    if let Some((id, reason)) = missing.first() {
        return Instant::NoEstimate {
            reason: format!(
                "{} of {} open tickets have no estimate; first, {id}: {reason}",
                missing.len(),
                open.len()
            ),
        };
    }
    if spans.is_empty() {
        return Instant::NoEstimate {
            reason: "no ticket is open".to_owned(),
        };
    }
    Instant::Estimate {
        span: earliest_latest(&spans, true),
        actual: false,
    }
}

/// The stages shown: those with stays and those a remaining route crosses, in lifecycle order.
fn stages_wanted(
    lifecycle: &Lifecycle,
    known: &BTreeMap<String, StageEstimate>,
    batches: &[BatchProjection],
    unbatched: &[TicketProjection],
) -> Vec<String> {
    let mut wanted = known.keys().cloned().collect::<BTreeSet<_>>();
    for ticket in batches.iter().flat_map(|b| &b.tickets).chain(unbatched) {
        wanted.extend(
            ticket
                .remaining
                .iter()
                .filter(|stage| stage.stage != REWORK)
                .map(|stage| stage.stage.clone()),
        );
    }
    let mut ordered = lifecycle
        .states
        .iter()
        .filter(|state| wanted.remove(*state))
        .cloned()
        .collect::<Vec<_>>();
    ordered.extend(wanted);
    ordered
}

#[cfg(test)]
mod unit {
    use super::mentions;

    #[test]
    fn a_ticket_is_not_a_longer_id() {
        assert!(mentions("SWM-1078: projection", "SWM-1078"));
        assert!(mentions("peter/swm-1078", "swm-1078"));
        assert!(!mentions("SWM-10780", "SWM-1078"));
        assert!(!mentions("XSWM-1078", "SWM-1078"));
        assert!(mentions("peter/swm-1078-plan-project", "SWM-1078"));
    }
}
