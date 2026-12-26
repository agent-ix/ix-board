// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! When each ticket starts and finishes if `lanes` tickets work at once: list scheduling in plan
//! order, run for the median stays and for the quicker and slower quarters.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::model::{PathStep, Span};

/// What is left of a ticket's work in seconds, by variant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Remaining {
    /// From the quicker quarter of each stage.
    pub low: i64,
    /// From the median of each stage.
    pub median: i64,
    /// From the slower quarter of each stage.
    pub high: i64,
}

/// A ticket to schedule.
#[derive(Clone, Debug)]
pub struct Task {
    /// The ticket.
    pub id: String,
    /// Done: when it was, Unix ms. No other field matters.
    pub done_ms: Option<i64>,
    /// A lane holds it already, since this time (Unix ms).
    pub running_since_ms: Option<i64>,
    /// What is left, or why that cannot be told.
    pub remaining: Result<Remaining, String>,
    /// Tickets that must be done before it starts.
    pub after: Vec<String>,
    /// The ticket that merges before it, so it is not done earlier.
    pub merges_after: Option<String>,
}

/// When one ticket starts and is done.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scheduled {
    /// Start.
    pub start: Span,
    /// Finish.
    pub finish: Span,
    /// The ticket and the kind of wait that decided the median finish.
    pub bound: Option<(String, &'static str)>,
}

#[derive(Clone, Debug)]
struct Slot {
    start: i64,
    work_done: i64,
    finish: i64,
    bound: Option<(String, &'static str)>,
}

type Run = BTreeMap<String, Result<Slot, String>>;
pub(super) type FileHolders = BTreeMap<String, BTreeSet<String>>;

/// Every member of an offer holds its files until all of the members have finished work.
#[derive(Default)]
pub(super) struct Offers {
    pub occupied: FileHolders,
    pub owners: BTreeMap<String, String>,
    pub members: BTreeMap<String, Vec<String>>,
    pub conflicts: BTreeMap<String, Vec<String>>,
    pub rank: BTreeMap<String, usize>,
}

impl Offers {
    /// Only an offer that actually started can hold up later work. Point every conflict
    /// at the earlier offer, never back at a queued prerequisite.
    #[implements("FR-081-AC-4", "FR-083-AC-3")]
    fn reserve(&self, ticket: &str, reserved: &mut BTreeSet<String>, holders: &mut FileHolders) {
        let Some(owner) = self.owners.get(ticket) else {
            return;
        };
        if !reserved.insert(owner.clone()) {
            return;
        }
        for other in self.conflicts.get(owner).into_iter().flatten() {
            if reserved.contains(other) {
                continue;
            }
            for member in &self.members[other] {
                holders
                    .entry(member.clone())
                    .or_default()
                    .extend(self.members[owner].iter().cloned());
            }
        }
    }
}

fn pick(variant: usize, remaining: Remaining) -> i64 {
    [remaining.low, remaining.median, remaining.high][variant]
}

/// One run of the variant: 0 low, 1 median, 2 high.
#[implements("FR-083-AC-3", "FR-081-AC-4")]
fn run(tasks: &[Task], lanes: usize, now_ms: i64, variant: usize, offers: &Offers) -> Run {
    let mut holders = offers.occupied.clone();
    let mut reserved = BTreeSet::new();
    let mut done = Run::new();
    for task in tasks {
        if let Some(at) = task.done_ms {
            done.insert(
                task.id.clone(),
                Ok(Slot {
                    start: at,
                    work_done: at,
                    finish: at,
                    bound: None,
                }),
            );
        }
    }
    let running = tasks
        .iter()
        .filter(|task| task.done_ms.is_none() && task.running_since_ms.is_some())
        .count();
    // Each lane: when it is free, and the ticket that last held it.
    let mut free: Vec<(i64, Option<String>)> = vec![(now_ms, None); lanes.max(running).max(1)];
    let mut pending: Vec<&Task> = tasks.iter().filter(|task| task.done_ms.is_none()).collect();
    pending.sort_by_key(|task| offers.rank.get(&task.id).copied().unwrap_or(usize::MAX));
    while !pending.is_empty() {
        let ready = pending.iter().enumerate().filter(|(_, task)| {
            task.merges_after.iter().all(|id| done.contains_key(id))
                && (task.running_since_ms.is_some()
                    || task
                        .after
                        .iter()
                        .chain(holders.get(task.id.as_str()).into_iter().flatten())
                        .all(|id| done.contains_key(id)))
        });
        // A future start cannot claim a free lane while another offer could use it now.
        // The stable minimum keeps running tickets first, then dispatch order on ties.
        let next = ready
            .map(|(index, task)| {
                let result = place(task, &done, &free, now_ms, variant, holders.get(&task.id));
                let priority = (
                    task.running_since_ms.is_none(),
                    result.as_ref().map_or(i64::MAX, |(_, slot)| slot.start),
                );
                (priority, index, result)
            })
            .min_by_key(|(priority, ..)| *priority);
        let Some((_, index, result)) = next else {
            for task in pending.drain(..) {
                done.insert(
                    task.id.clone(),
                    Err("it waits in a cycle of dependencies and merge order".to_owned()),
                );
            }
            break;
        };
        let task = pending.remove(index);
        let result = result.map(|(lane, slot)| {
            free[lane] = (slot.work_done, Some(task.id.clone()));
            offers.reserve(&task.id, &mut reserved, &mut holders);
            slot
        });
        done.insert(task.id.clone(), result);
    }
    done
}

#[implements("FR-083-AC-3", "FR-081-AC-4")]
fn place(
    task: &Task,
    done: &Run,
    free: &[(i64, Option<String>)],
    now_ms: i64,
    variant: usize,
    holders: Option<&BTreeSet<String>>,
) -> Result<(usize, Slot), String> {
    let blocked_by = |id: &String| match done.get(id) {
        Some(Err(reason)) => Some(format!("it waits on {id}, which has no estimate: {reason}")),
        _ => None,
    };
    let remaining = task.remaining.as_ref().map_err(Clone::clone)?;
    let queued = task.running_since_ms.is_none();
    if let Some(reason) = task
        .merges_after
        .iter()
        .chain(
            task.after
                .iter()
                .chain(holders.into_iter().flatten())
                .filter(|_| queued),
        )
        .find_map(blocked_by)
    {
        return Err(reason);
    }
    let finish_of = |id: &String| {
        done.get(id)
            .and_then(|slot| slot.as_ref().ok())
            .map_or(0, |s| s.finish)
    };
    let mut start = now_ms;
    let mut bound = None;
    let lane = free
        .iter()
        .enumerate()
        .min_by_key(|(_, (at, _))| *at)
        .map_or(0, |(index, _)| index);
    if let Some(since) = task.running_since_ms {
        start = since.min(now_ms);
    } else {
        let (slot_free, holder) = free[lane].clone();
        for id in &task.after {
            if finish_of(id) > start {
                start = finish_of(id);
                bound = Some((id.clone(), "dependency"));
            }
        }
        // The files are free when the holder's work ends, even if merge order delays its finish.
        for id in holders.into_iter().flatten() {
            if let Some(Ok(slot)) = done.get(id)
                && slot.work_done > start
            {
                start = slot.work_done;
                bound = Some((id.clone(), "file_conflict"));
            }
        }
        if slot_free > start {
            start = slot_free;
            bound = holder.map(|holder| (holder, "lane"));
        }
    }
    let own = if queued {
        start + pick(variant, *remaining) * 1000
    } else {
        now_ms + pick(variant, *remaining) * 1000
    };
    let mut finish = own;
    if let Some(previous) = &task.merges_after
        && finish_of(previous) > finish
    {
        finish = finish_of(previous);
        bound = Some((previous.clone(), "merge_order"));
    }
    Ok((
        lane,
        Slot {
            start,
            work_done: own,
            finish,
            bound,
        },
    ))
}

/// Schedules `tasks` for the median and the two ranges.
#[must_use]
pub fn schedule(
    tasks: &[Task],
    lanes: usize,
    now_ms: i64,
) -> BTreeMap<String, Result<Scheduled, String>> {
    schedule_with_files(tasks, lanes, now_ms, &Offers::default())
}

#[implements("FR-081-AC-4", "FR-083-AC-3")]
pub(super) fn schedule_with_files(
    tasks: &[Task],
    lanes: usize,
    now_ms: i64,
    offers: &Offers,
) -> BTreeMap<String, Result<Scheduled, String>> {
    let [low, median, high] = [0, 1, 2].map(|variant| run(tasks, lanes, now_ms, variant, offers));
    median
        .into_iter()
        .map(|(id, slot)| {
            let result = slot.map(|median| {
                let other = |run: &Run| run.get(&id).and_then(|slot| slot.as_ref().ok()).cloned();
                let (low, high) = (
                    other(&low).unwrap_or_else(|| median.clone()),
                    other(&high).unwrap_or_else(|| median.clone()),
                );
                Scheduled {
                    start: Span {
                        median_ms: median.start,
                        low_ms: low.start.min(median.start),
                        high_ms: high.start.max(median.start),
                    },
                    finish: Span {
                        median_ms: median.finish,
                        low_ms: low.finish.min(median.finish),
                        high_ms: high.finish.max(median.finish),
                    },
                    bound: median.bound,
                }
            });
            (id, result)
        })
        .collect()
}

/// The chain of waits that ends at the last ticket to finish, first step first. Done tickets
/// are not part of it.
#[must_use]
pub fn critical_path(
    scheduled: &BTreeMap<String, Result<Scheduled, String>>,
    open: &[String],
) -> Vec<PathStep> {
    let last = open
        .iter()
        .filter_map(|id| scheduled.get(id)?.as_ref().ok().map(|slot| (id, slot)))
        .max_by_key(|(id, slot)| (slot.finish.median_ms, std::cmp::Reverse((*id).clone())));
    let Some((id, _)) = last else {
        return Vec::new();
    };
    let mut steps = Vec::new();
    let mut current = Some(id.clone());
    while let Some(id) = current.take() {
        let Some(Ok(slot)) = scheduled.get(&id) else {
            break;
        };
        let before = slot
            .bound
            .clone()
            .filter(|(before, _)| open.contains(before));
        steps.push(PathStep {
            ticket: id.clone(),
            after_by: before.as_ref().map(|(_, kind)| (*kind).to_owned()),
            finish_ms: slot.finish.median_ms,
        });
        current = before.map(|(before, _)| before);
    }
    steps.reverse();
    steps
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::{implements, trace};

    use super::*;

    fn task(id: &str, seconds: i64) -> Task {
        Task {
            id: id.to_owned(),
            done_ms: None,
            running_since_ms: None,
            remaining: Ok(Remaining {
                low: seconds / 2,
                median: seconds,
                high: seconds * 2,
            }),
            after: Vec::new(),
            merges_after: None,
        }
    }

    #[test]
    fn one_lane_runs_tickets_in_order_and_two_run_them_together() {
        let tasks = vec![task("A", 100), task("B", 100)];
        let one = schedule(&tasks, 1, 0);
        assert_eq!(one["B"].as_ref().unwrap().finish.median_ms, 200_000);
        assert_eq!(
            one["B"].as_ref().unwrap().bound,
            Some(("A".to_owned(), "lane"))
        );
        let two = schedule(&tasks, 2, 0);
        assert_eq!(two["B"].as_ref().unwrap().finish.median_ms, 100_000);
        assert_eq!(two["B"].as_ref().unwrap().finish.low_ms, 50_000);
        assert_eq!(two["B"].as_ref().unwrap().finish.high_ms, 200_000);
    }

    #[test]
    #[implements("FR-083-AC-5")]
    fn a_dependency_delays_the_start_and_the_path_follows_it() {
        let mut b = task("B", 100);
        b.after = vec!["A".to_owned()];
        let tasks = vec![task("A", 300), b, task("C", 50)];
        let scheduled = schedule(&tasks, 3, 0);
        assert_eq!(scheduled["B"].as_ref().unwrap().start.median_ms, 300_000);
        let path = critical_path(&scheduled, &["A".into(), "B".into(), "C".into()]);
        assert_eq!(
            path.iter()
                .map(|s| (s.ticket.as_str(), s.after_by.as_deref()))
                .collect::<Vec<_>>(),
            [("A", None), ("B", Some("dependency"))]
        );
    }

    #[test]
    #[trace("FR-081-AC-4", "FR-083-AC-3")]
    fn a_file_reservation_ends_with_work_even_when_merge_is_delayed() {
        let mut quick = task("B", 10);
        quick.merges_after = Some("A".to_owned());
        let holders = Offers {
            occupied: FileHolders::from([("C".to_owned(), BTreeSet::from(["B".to_owned()]))]),
            ..Offers::default()
        };
        let scheduled =
            schedule_with_files(&[task("A", 100), quick, task("C", 20)], 3, 0, &holders);
        let holder = scheduled["B"].as_ref().unwrap();
        let next = scheduled["C"].as_ref().unwrap();
        assert_eq!(holder.finish.median_ms, 100_000);
        assert_eq!(next.start.median_ms, 10_000);
        assert_eq!(next.bound, Some(("B".to_owned(), "file_conflict")));
    }

    #[test]
    fn merge_order_holds_a_quick_ticket_behind_a_slow_one() {
        let mut b = task("B", 10);
        b.merges_after = Some("A".to_owned());
        let scheduled = schedule(&[task("A", 100), b], 2, 0);
        let b = scheduled["B"].as_ref().unwrap();
        assert_eq!(b.finish.median_ms, 100_000);
        assert_eq!(b.bound, Some(("A".to_owned(), "merge_order")));
    }

    #[test]
    #[implements("FR-083-AC-4")]
    fn no_estimate_passes_to_what_waits_on_it() {
        let mut a = task("A", 1);
        a.remaining = Err("InReview has 1 finished stay".to_owned());
        let mut b = task("B", 1);
        b.after = vec!["A".to_owned()];
        let scheduled = schedule(&[a, b], 2, 0);
        assert!(scheduled["B"].as_ref().unwrap_err().contains("waits on A"));
    }

    #[test]
    fn a_cycle_is_a_reason_not_a_hang() {
        let mut a = task("A", 1);
        a.after = vec!["B".to_owned()];
        let mut b = task("B", 1);
        b.after = vec!["A".to_owned()];
        let scheduled = schedule(&[a, b], 2, 0);
        assert!(scheduled["A"].as_ref().unwrap_err().contains("cycle"));
    }

    #[test]
    fn a_running_ticket_holds_its_lane_until_it_finishes() {
        let mut a = task("A", 100);
        a.running_since_ms = Some(0);
        let scheduled = schedule(&[a, task("B", 100)], 1, 0);
        assert_eq!(scheduled["B"].as_ref().unwrap().start.median_ms, 100_000);
    }
}
