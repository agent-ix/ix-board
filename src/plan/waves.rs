// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What is derived from a plan's batches without being stored: the waves of batches that may run
//! together, and the merge queue with the builds that gate it.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::PlanError;
use super::document::{Batch, Kind, Plan, Wait};
use super::queue::{Withhold, next};
use super::rules::Rules;

/// Batches that can run at the same time, and what the wave waits for.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    /// 1 for the first wave.
    pub wave: usize,
    /// The batches in the wave, in plan order.
    pub batches: Vec<String>,
    /// The open batches, of earlier waves, that the wave waits for.
    pub waits_on: Vec<String>,
}

/// The waves of a plan, and what could not be placed in one.
#[derive(Clone, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Waves {
    /// The waves, first first.
    pub waves: Vec<Wave>,
    /// Open batches whose waits lead back to themselves, or that wait on one that does: they
    /// are in no wave.
    pub cyclic: Vec<String>,
    /// Waits on a ticket the plan does not hold: `batch waits on ticket`. Such a wait is not
    /// judged and holds nothing back.
    pub external: Vec<String>,
}

/// The open batches `batch` waits on: the batches it names, and the batches that hold the open
/// tickets its changes depend on, collapsed to one edge each.
pub(crate) fn waits_of<'a>(plan: &'a Plan, batch: &'a Batch) -> BTreeSet<&'a str> {
    let named = batch
        .waits_on
        .iter()
        .filter(|other| plan.batch(other).is_some_and(|b| !b.status.ended));
    let depended = batch
        .members
        .iter()
        .filter_map(|member| plan.change(member)?.radius.as_ref())
        .flat_map(|radius| &radius.depends_on)
        .filter(|ticket| plan.change(ticket).is_some_and(|c| !c.status.ended))
        .filter_map(|ticket| {
            plan.batches
                .iter()
                .find(|other| !other.status.ended && other.members.contains(ticket))
        })
        .map(|other| &other.name);
    named
        .chain(depended)
        .map(String::as_str)
        .filter(|other| *other != batch.name)
        .collect()
}

/// The waves of the batches that are not over: a batch is in the wave after the last wave of any
/// open batch it waits on, by its own waits or by the tickets its changes depend on. A batch that
/// waits on none is in the first. Nothing is stored: there is no wave number to keep true.
#[must_use]
#[implements("FR-075-AC-19")]
pub fn waves(plan: &Plan) -> Waves {
    let open: Vec<_> = plan
        .batches
        .iter()
        .filter(|batch| !batch.status.ended)
        .collect();
    let waits: BTreeMap<&str, BTreeSet<&str>> = open
        .iter()
        .map(|batch| (batch.name.as_str(), waits_of(plan, batch)))
        .collect();
    let external = open
        .iter()
        .flat_map(|batch| {
            batch
                .members
                .iter()
                .filter_map(|member| plan.change(member)?.radius.as_ref())
                .flat_map(|radius| &radius.depends_on)
                .filter(|ticket| plan.change(ticket).is_none())
                .map(|ticket| format!("{} waits on {ticket}", batch.name))
        })
        .collect();
    let mut level: BTreeMap<&str, usize> = BTreeMap::new();
    // A batch is placed once every batch it waits on is; what is never placed is in a cycle or
    // behind one.
    loop {
        let before = level.len();
        for batch in &open {
            let name = batch.name.as_str();
            if level.contains_key(name) {
                continue;
            }
            let deepest = waits[name]
                .iter()
                .map(|other| level.get(other).copied())
                .collect::<Option<Vec<_>>>();
            if let Some(deepest) = deepest {
                level.insert(name, deepest.into_iter().max().map_or(1, |most| most + 1));
            }
        }
        if level.len() == before {
            break;
        }
    }
    let cyclic = open
        .iter()
        .filter(|batch| !level.contains_key(batch.name.as_str()))
        .map(|batch| batch.name.clone())
        .collect();
    let last = level.values().copied().max().unwrap_or(0);
    let waves = (1..=last)
        .map(|wave| {
            let batches: Vec<_> = open
                .iter()
                .filter(|batch| level.get(batch.name.as_str()) == Some(&wave))
                .collect();
            let waits_on: BTreeSet<_> = batches
                .iter()
                .flat_map(|batch| waits[batch.name.as_str()].iter().map(|o| (*o).to_owned()))
                .collect();
            Wave {
                wave,
                batches: batches.iter().map(|batch| batch.name.clone()).collect(),
                waits_on: waits_on.into_iter().collect(),
            }
        })
        .collect();
    Waves {
        waves,
        cyclic,
        external,
    }
}

/// Why one open item is not offered by `plan next`, as `plan next` itself decides it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Explained {
    /// A batch or a ticket.
    pub item: String,
    /// What `plan next` withholds it for.
    pub dispatch: Vec<Withhold>,
    /// The hold it is listed as waiting for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait: Option<Wait>,
    /// What the plan records that `plan next` does not act on, in words.
    pub disagreements: Vec<String>,
}

/// The lane name the unassigned items are read for: no lane holds an item under it.
const NO_LANE: &str = "";

/// Explains every open item `plan next` leaves out, from the answers `plan next` gives: each
/// item is read in the run of the lane that holds it, and an unheld one in a run for no lane.
///
/// A batch's `waits_on` is the plan's record of an order that `plan next` does not read. A batch
/// that waits on a batch that is not final and that `plan next` offers is a disagreement, shown
/// and not acted on.
///
/// # Errors
///
/// A pack of a kind the plan holds is not named or is for another lifecycle.
#[implements("FR-075-AC-25")]
pub fn explain(plan: &Plan, rules: &Rules) -> Result<Vec<Explained>, PlanError> {
    let lanes: BTreeSet<&str> = plan
        .batches
        .iter()
        .filter_map(|batch| batch.status.lane.as_deref())
        .chain(
            plan.changes
                .iter()
                .filter_map(|change| change.status.lane.as_deref()),
        )
        .chain([NO_LANE])
        .collect();
    let mut runs = BTreeMap::new();
    for lane in lanes {
        runs.insert(lane.to_ascii_lowercase(), next(plan, rules, lane)?);
    }
    let run_of = |lane: Option<&str>| runs.get(&lane.unwrap_or(NO_LANE).to_ascii_lowercase());
    let mut found = Vec::new();
    let holders = plan
        .batches
        .iter()
        .map(|batch| (batch.name.as_str(), batch.status.lane.as_deref()))
        .chain(
            plan.changes
                .iter()
                .map(|change| (change.ticket.as_str(), change.status.lane.as_deref())),
        );
    for (item, lane) in holders {
        let Some(run) = run_of(lane) else { continue };
        let mut explained = Explained {
            item: item.to_owned(),
            dispatch: Vec::new(),
            wait: None,
            disagreements: Vec::new(),
        };
        for withheld in run.withheld.iter().filter(|w| w.item == item) {
            explained.dispatch.push(withheld.why.clone());
        }
        if let Some(waiting) = run.waiting.iter().find(|w| w.item == item) {
            explained.wait.clone_from(&waiting.wait);
        }
        let offered = run.queue.iter().any(|t| t.item == item);
        if let Some(batch) = plan.batch(item).filter(|_| offered) {
            for other in &batch.waits_on {
                let Some(waited) = plan.batch(other) else {
                    continue;
                };
                let lifecycle = rules.lifecycle(Kind::Batch, other, &waited.status)?;
                if !lifecycle.is_final(&waited.status.state) {
                    explained.disagreements.push(format!(
                        "{item} waits on batch {other}, which is not finished; plan next offers \
                         {item} and does not read waits_on"
                    ));
                }
            }
        }
        if !explained.dispatch.is_empty()
            || explained.wait.is_some()
            || !explained.disagreements.is_empty()
        {
            found.push(explained);
        }
    }
    Ok(found)
}

/// A build as the queue shows it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BuildRow {
    /// The batch or landing group the build is for.
    pub owner: String,
    /// What it is for.
    pub purpose: String,
    /// The ix-build request, once submitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request: Option<String>,
    /// What it read back as when it ended without passing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
    /// Its state as ix-build gives it now; absent while it was not submitted or not read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Why its state could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unread: Option<String>,
}

/// A batch in a landing group, in merge order.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct MemberRow {
    /// Its place in the group, from 1.
    pub order: usize,
    /// The batch.
    pub batch: String,
    /// Its state.
    pub state: String,
}

/// A landing group in the queue.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct GroupRow {
    /// Its place in the landing order, from 1.
    pub position: usize,
    /// The group.
    pub group: String,
    /// `owner/name`.
    pub repository: String,
    /// Its state.
    pub state: String,
    /// Whether it has ended.
    pub ended: bool,
    /// Its batches, in merge order.
    pub members: Vec<MemberRow>,
}

/// A batch that is open and in no open landing group: it waits to be put in one.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct WaitingBatch {
    /// The batch.
    pub batch: String,
    /// `owner/name`.
    pub repository: String,
    /// Its state.
    pub state: String,
    /// Its lane.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lane: Option<String>,
    /// The open batches it waits on.
    pub waits_on: Vec<String>,
}

/// `plan queue`.
#[derive(Debug, Serialize)]
pub struct QueueReport {
    /// `plan-queue/1`.
    pub format: &'static str,
    /// The program.
    pub program: String,
    /// Its revision.
    pub revision: u64,
    /// The landing groups, in landing order.
    pub landing: Vec<GroupRow>,
    /// The batches that wait to be put in a landing group.
    pub waiting: Vec<WaitingBatch>,
    /// The builds of the batches and the test builds of the landing groups.
    pub builds: Vec<BuildRow>,
}

/// The merge queue of `plan`. `read` gives a submitted build's state from its request id.
#[must_use]
#[implements("FR-075-AC-20")]
pub fn queue(
    plan: &Plan,
    program: &str,
    revision: u64,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> QueueReport {
    let landing = plan
        .landing_groups
        .iter()
        .enumerate()
        .map(|(index, group)| GroupRow {
            position: index + 1,
            group: group.name.clone(),
            repository: group.repository.clone(),
            state: group.status.state.clone(),
            ended: group.status.ended,
            members: group
                .members
                .iter()
                .enumerate()
                .map(|(order, member)| MemberRow {
                    order: order + 1,
                    batch: member.batch.clone(),
                    state: plan
                        .batch(&member.batch)
                        .map_or_else(String::new, |batch| batch.status.state.clone()),
                })
                .collect(),
        })
        .collect();
    let queued: BTreeSet<_> = plan
        .landing_groups
        .iter()
        .filter(|group| !group.status.ended)
        .flat_map(|group| group.members.iter().map(|member| member.batch.as_str()))
        .collect();
    let open = |name: &String| plan.batch(name).is_some_and(|batch| !batch.status.ended);
    let waiting = plan
        .batches
        .iter()
        .filter(|batch| !batch.status.ended && !queued.contains(batch.name.as_str()))
        .map(|batch| WaitingBatch {
            batch: batch.name.clone(),
            repository: batch.repository.clone(),
            state: batch.status.state.clone(),
            lane: batch.status.lane.clone(),
            waits_on: batch.waits_on.iter().filter(|o| open(o)).cloned().collect(),
        })
        .collect();
    let batch_builds = plan.batches.iter().flat_map(|batch| {
        batch.builds.iter().map(|build| {
            (
                &batch.name,
                build.purpose.as_str(),
                &build.request,
                &build.failed,
            )
        })
    });
    let group_builds = plan
        .landing_groups
        .iter()
        .filter(|group| group.submitted.is_some())
        .map(|group| (&group.name, "landing test", &group.submitted, &group.failed));
    let builds = batch_builds
        .chain(group_builds)
        .map(|(owner, purpose, request, failed)| {
            let (state, unread) = match request {
                Some(request) if failed.is_none() => match read(request) {
                    Ok(state) => (Some(state), None),
                    Err(reason) => (None, Some(reason)),
                },
                _ => (None, None),
            };
            BuildRow {
                owner: owner.clone(),
                purpose: purpose.to_owned(),
                request: request.clone(),
                failed: failed.clone(),
                state,
                unread,
            }
        })
        .collect();
    QueueReport {
        format: "plan-queue/1",
        program: program.to_owned(),
        revision,
        landing,
        waiting,
        builds,
    }
}
