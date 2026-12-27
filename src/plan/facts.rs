// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The plan as a source of facts for `flow check`.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::document::{Change, Plan};
use crate::factory::event::{Event, Payload};
use crate::flow::evaluate::Subject;
use crate::flow::pack::{FactValue, Pack};

const TICKET_READY: &str = "ticket_ready";
const ASSIGNED: &str = "assigned";
const SOURCE: &str = "program plan";

/// Gives each change the facts the plan holds and its source did not give. `read_at` is the
/// Unix time the plan was read.
#[implements("FR-075-AC-15")]
pub fn supply(plan: &Plan, pack: &Pack, subjects: &mut [Subject], read_at: i64) {
    supply_with_events(plan, &[], pack, subjects, read_at);
}

/// Gives each change the facts the plan and its factory log hold and its source did not give.
pub fn supply_with_events(
    plan: &Plan,
    events: &[Event],
    pack: &Pack,
    subjects: &mut [Subject],
    read_at: i64,
) {
    let ready_states = pack
        .states
        .iter()
        .filter(|entry| entry.when.get(TICKET_READY) == Some(&true.into()))
        .map(|entry| entry.state.as_str())
        .collect::<BTreeSet<_>>();
    for subject in subjects {
        let ready = if ready_states.is_empty() {
            Err("the pack names no state by ticket_ready".to_owned())
        } else {
            // Every ticket must have been ready, so one that was not settles it.
            settle(plan, pack, &subject.tickets, false, |change| {
                was_in(plan, change, &ready_states, events)
            })
        };
        // One lane is enough, so one ticket that has a lane settles it.
        let assigned = settle(plan, pack, &subject.tickets, true, |change| {
            lane(plan, change).is_some()
        });
        for (fact, value) in [(TICKET_READY, ready), (ASSIGNED, assigned)] {
            if subject.facts.contains_key(fact) {
                continue;
            }
            match value {
                Ok(value) => {
                    subject.missing.remove(fact);
                    subject.observe(fact, FactValue::Boolean(value), SOURCE, read_at);
                }
                Err(reason) => {
                    let known = subject.missing.remove(fact);
                    let reason =
                        known.map_or_else(|| reason.clone(), |known| format!("{known}; {reason}"));
                    subject.leave_out(fact, reason);
                }
            }
        }
    }
}

/// The facts the plan alone gives of `ticket`, for a change no source reads yet.
#[must_use]
pub fn ticket_facts(plan: &Plan, pack: &Pack, ticket: &str) -> BTreeMap<String, FactValue> {
    ticket_facts_with_events(plan, &[], pack, ticket)
}

/// The facts the plan and its factory event log give of `ticket`.
#[must_use]
pub fn ticket_facts_with_events(
    plan: &Plan,
    events: &[Event],
    pack: &Pack,
    ticket: &str,
) -> BTreeMap<String, FactValue> {
    let mut subject = Subject {
        subject: ticket.to_owned(),
        url: None,
        title: String::new(),
        state: None,
        tickets: vec![ticket.to_owned()],
        facts: BTreeMap::new(),
        missing: BTreeMap::new(),
    };
    supply_with_events(plan, events, pack, std::slice::from_mut(&mut subject), 0);
    subject
        .facts
        .into_iter()
        .map(|(name, observed)| (name, observed.value))
        .collect()
}

/// Asks `test` of every ticket. One that answers `settling` decides; else a ticket the plan does
/// not hold leaves the answer open.
fn settle(
    plan: &Plan,
    pack: &Pack,
    tickets: &[String],
    settling: bool,
    test: impl Fn(&Change) -> bool,
) -> Result<bool, String> {
    let mut unknown = tickets
        .is_empty()
        .then(|| "the plan is read by ticket, and the change has none".to_owned());
    for ticket in tickets {
        match plan.change(ticket) {
            None => unknown = Some(format!("{ticket} is not in the plan")),
            Some(change) if change.status.lifecycle != pack.lifecycle => {
                unknown = Some(format!(
                    "the plan has {ticket} in lifecycle {}, and the pack is for {}",
                    change.status.lifecycle, pack.lifecycle
                ));
            }
            Some(change) if test(change) == settling => return Ok(settling),
            Some(_) => {}
        }
    }
    unknown.map_or(Ok(!settling), Err)
}

fn was_in(plan: &Plan, change: &Change, states: &BTreeSet<&str>, events: &[Event]) -> bool {
    states.contains(change.status.state.as_str())
        || plan.history.iter().any(|event| {
            event.item == change.ticket && event.to.as_deref().is_some_and(|to| states.contains(to))
        })
        || events.iter().any(|event| {
            matches!(&event.payload, Payload::PlanMoved(moved)
                if moved.item.as_str() == change.ticket
                    && states.contains(moved.to.as_str()))
                || matches!(&event.payload, Payload::PlanActivityRecorded(record)
                    if record.activity.item == change.ticket
                        && record.activity.to.as_deref().is_some_and(|to| states.contains(to)))
        })
}

/// The lane of the change, or of the last batch that holds it.
fn lane<'a>(plan: &'a Plan, change: &'a Change) -> Option<&'a str> {
    change.status.lane.as_deref().or_else(|| {
        plan.batches
            .iter()
            .rev()
            .find(|batch| batch.members.contains(&change.ticket))
            .and_then(|batch| batch.status.lane.as_deref())
    })
}
