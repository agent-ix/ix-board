// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The landing queue as the plan recorded it, and the tests of its landing groups as the factory
//! log did.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::facts::seconds;
use crate::factory::event::{BuildOutcome, BuildSubject, BuildSubjectKind, Event, Payload};
use crate::plan::document::{Event as PlanEvent, Plan};
use crate::plan::edit::{EJECT, JOIN, LEAVE};

/// The code of a build whose own command failed. Any other names something outside the command.
const COMMAND_EXIT: &str = "IB_COMMAND_EXIT";

/// A batch that landed after a wait in the queue.
#[derive(Debug, PartialEq)]
pub(super) struct Landing {
    /// Unix seconds.
    pub at: i64,
    /// The landing group it was in.
    pub group: String,
    /// Seconds in the queue, every stay added.
    pub waited: i64,
}

/// A test of a landing group that ended with a result.
#[derive(Debug)]
pub(super) struct Test {
    /// Unix seconds it ended.
    pub at: i64,
    /// The group.
    pub group: String,
    /// The main head and the pull request head of each ticket; none when one is not recorded.
    tested: Option<(String, BTreeSet<(String, String)>)>,
}

/// The landing queue.
#[derive(Debug, Default)]
pub(super) struct Queue {
    /// The batches that landed from it, in the order recorded, without those found landed as they
    /// joined.
    pub landed: Vec<Landing>,
    /// Unix seconds of each eject from it.
    pub ejected: Vec<i64>,
    /// Unix seconds of each time a batch left it in any way, and whether the plan recorded the
    /// joining and the end of every stay the batch had had.
    left: Vec<(i64, bool)>,
    /// The tests of its groups that the log holds, oldest first.
    pub tests: Vec<Test>,
}

impl Queue {
    /// The queue in `moves`, where a batch in `landed_state` has landed, and in the builds of
    /// `events`. Empty when no state is named.
    #[implements("FR-095-AC-9", "FR-095-AC-10", "FR-095-AC-11")]
    pub(super) fn read(
        moves: &[PlanEvent],
        plan: &Plan,
        events: &[Event],
        landed_state: Option<&str>,
    ) -> Self {
        let mut queue = Self::default();
        let Some(landed_state) = landed_state else {
            return queue;
        };
        // Changes and landing groups make moves of these names too.
        let others: BTreeSet<&str> = plan
            .changes
            .iter()
            .map(|change| change.ticket.as_str())
            .chain(plan.landing_groups.iter().map(|group| group.name.as_str()))
            .collect();
        // Since when, and in which group, each batch is in the queue.
        let mut inside: BTreeMap<&str, (i64, &str)> = BTreeMap::new();
        let mut waited: BTreeMap<&str, i64> = BTreeMap::new();
        let mut left: BTreeMap<&str, i64> = BTreeMap::new();
        let mut partial: BTreeSet<&str> = BTreeSet::new();
        for event in moves {
            let Some(operation) = event.operation.as_deref() else {
                continue;
            };
            let batch = event.item.as_str();
            if others.contains(batch) {
                continue;
            }
            if operation == JOIN {
                let group = event.other.as_deref().unwrap_or_default();
                // A batch that joins while it is in the queue has left it unrecorded.
                if inside.insert(batch, (event.at_ms, group)).is_some() {
                    partial.insert(batch);
                }
                continue;
            }
            let landed = event.to.as_deref() == Some(landed_state);
            if !landed && operation != EJECT && operation != LEAVE {
                continue;
            }
            let stay = inside.remove(batch);
            let before = left.insert(batch, event.at_ms);
            if stay.is_none() {
                // A batch that landed outside the queue is in no group it has not left since.
                if landed && !holds(plan, batch, before) {
                    continue;
                }
                partial.insert(batch);
            }
            let at = event.at_ms.div_euclid(1000);
            queue.left.push((at, !partial.contains(batch)));
            if operation == EJECT {
                queue.ejected.push(at);
            }
            let Some((joined, group)) = stay else {
                continue;
            };
            let total = waited.entry(batch).or_default();
            *total += (event.at_ms - joined).max(0);
            if landed && event.at_ms > joined {
                queue.landed.push(Landing {
                    at,
                    group: group.to_owned(),
                    waited: total.div_euclid(1000),
                });
            }
        }
        let groups: BTreeSet<&str> = plan
            .landing_groups
            .iter()
            .map(|group| group.name.as_str())
            .collect();
        for event in events {
            let Payload::BuildEnded(ended) = &event.payload else {
                continue;
            };
            // A test that was cancelled, ran out of time, was killed or never ran gave no result.
            let result = match ended.outcome {
                BuildOutcome::Succeeded => true,
                BuildOutcome::Failed => ended
                    .failure_code
                    .as_deref()
                    .is_none_or(|code| code == COMMAND_EXIT),
                _ => false,
            };
            if !ended.ran || !result {
                continue;
            }
            queue.tests.extend(
                ended
                    .subjects
                    .iter()
                    .filter(|subject| {
                        subject.kind == BuildSubjectKind::LandingGroup
                            && groups.contains(subject.id.as_str())
                    })
                    .map(|group| Test {
                        at: seconds(event),
                        group: group.id.as_str().to_owned(),
                        tested: tested(group, &ended.subjects),
                    }),
            );
        }
        queue.tests.sort_by_key(|test| test.at);
        queue
    }

    /// Why the plan does not tell all that the queue did `inside` the window, when it does not.
    pub(super) fn partial(&self, inside: impl Fn(i64) -> bool) -> Option<String> {
        let left: Vec<bool> = self
            .left
            .iter()
            .filter(|(at, _)| inside(*at))
            .map(|(_, whole)| *whole)
            .collect();
        let unknown = left.iter().filter(|whole| !**whole).count();
        (unknown > 0).then(|| {
            format!(
                "{unknown} of {} exits from the landing queue are of a batch with an unrecorded \
                 joining",
                left.len()
            )
        })
    }

    /// Of the tests that ended `inside` the window: how many they are, how many tested what an
    /// earlier test of their group had, and of how many the records do not tell.
    pub(super) fn repeats(&self, inside: impl Fn(i64) -> bool) -> (usize, usize, usize) {
        let (mut tests, mut repeats, mut untold) = (0, 0, 0);
        for (index, test) in self.tests.iter().enumerate() {
            if !inside(test.at) {
                continue;
            }
            tests += 1;
            let mut earlier = self.tests[..index]
                .iter()
                .filter(|other| other.group == test.group)
                .peekable();
            if earlier.peek().is_none() {
                continue;
            }
            let seen: Vec<_> = earlier.map(|other| &other.tested).collect();
            if test.tested.is_some() && seen.contains(&&test.tested) {
                repeats += 1;
            } else if test.tested.is_none() || seen.contains(&&None) {
                untold += 1;
            }
        }
        (tests, repeats, untold)
    }
}

/// Whether a landing group of the plan holds `batch`, which last left one at `left`. A group keeps
/// a batch that landed with it, and one that left when the group ended.
fn holds(plan: &Plan, batch: &str, left: Option<i64>) -> bool {
    plan.landing_groups
        .iter()
        .flat_map(|group| &group.members)
        .any(|member| member.batch == batch && left.is_none_or(|left| left < member.joined_ms))
}

/// What the test of `group` ran on: its main head and the head of each ticket merged onto it.
fn tested(
    group: &BuildSubject,
    subjects: &[BuildSubject],
) -> Option<(String, BTreeSet<(String, String)>)> {
    let heads: BTreeSet<_> = subjects
        .iter()
        .filter(|subject| subject.kind == BuildSubjectKind::Ticket)
        .map(|ticket| {
            let head = ticket.head.as_ref()?;
            Some((ticket.id.as_str().to_owned(), head.as_str().to_owned()))
        })
        .collect::<Option<_>>()?;
    let base = group.base.as_ref()?.as_str().to_owned();
    (!heads.is_empty()).then_some((base, heads))
}
