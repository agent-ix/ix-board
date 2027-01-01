// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Protected plan decisions. Pure operations return a candidate disposition.
//! Only an owner comparing the entire input cut in its commit may publish one.

use super::{
    document::{Event, Status},
    rules::KindRules,
};
use ix_trace_rs::implements;
use std::collections::BTreeMap;

pub(crate) mod change;
pub(crate) mod coordination;
pub(crate) mod delivery;
pub(crate) mod governing;
pub(crate) mod grant;
pub(crate) mod intake;
pub(crate) mod journal;
pub(crate) mod outcomes;
pub(crate) mod program;
pub(crate) mod readiness;
pub(crate) mod satisfaction;

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Terminal {
    Closed,
    Cancelled,
}

/// The last actual move, when retained in this view, must agree with the
/// declared terminal operation. Historical plans often archive their moves.
/// A state with only one declared disposition can still be displayed locally.
/// This projection cannot create a protected terminal receipt.
#[implements("FR-097-AC-8")]
pub(super) fn terminal(
    rules: &KindRules,
    status: &Status,
    ticket: &str,
    history: &[Event],
) -> Option<Terminal> {
    let lifecycle = &rules.lifecycle;
    if !status.ended || lifecycle.id != status.lifecycle || !lifecycle.is_final(&status.state) {
        return None;
    }
    let classify = |op: &str| {
        if rules
            .pack
            .operations
            .get(op)
            .is_some_and(|declared| declared.cancels)
        {
            Terminal::Cancelled
        } else {
            Terminal::Closed
        }
    };
    let mut outcomes = lifecycle.operations_into(&status.state).map(classify);
    let disposition = outcomes.next()?;
    if outcomes.any(|other| other != disposition) {
        return None;
    }
    if let Some(movement) = history.iter().rev().find(|event| {
        event.item == ticket
            && event.from.is_some()
            && event.to.is_some()
            && event.at_ms >= status.since_ms
    }) {
        let operation = movement.operation.as_deref()?;
        if movement.by.trim().is_empty()
            || movement.to.as_ref() != Some(&status.state)
            || movement.at_ms != status.since_ms
            || movement.guard_not_checked.is_some()
            || !lifecycle
                .moves(movement.from.as_deref()?, operation)
                .any(|m| m.to == status.state)
            || classify(operation) != disposition
        {
            return None;
        }
    }
    Some(disposition)
}

/// An original is addressed in its issuer domain. Unqualified strings from
/// logs or observations cannot be deserialized into protected input records.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Original {
    issuer: String,
    id: String,
}

impl Original {
    fn valid(&self) -> bool {
        !self.issuer.trim().is_empty() && !self.id.trim().is_empty()
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
struct Case {
    program: String,
    ticket: String,
    revision: u64,
    epoch: u64,
}

impl Case {
    fn valid(&self) -> bool {
        !self.program.trim().is_empty()
            && !self.ticket.trim().is_empty()
            && self.epoch > 0
            && self.revision > 0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Hold {
    Unverified(&'static str),
    Stale,
    Conflict,
    Refused(&'static str),
}

#[derive(Debug, Eq, PartialEq)]
enum Decision<T> {
    Commit(T),
    Replay(T),
}

/// One issuer-qualified input cannot be reused with a different payload.
/// Original readback precedes current-state checks, including after a lost reply.
fn original<I: Eq, O: Clone>(
    journal: &BTreeMap<Original, (I, O)>,
    key: &Original,
    input: &I,
) -> Result<Option<Decision<O>>, Hold> {
    if !key.valid() {
        return Err(Hold::Unverified("issuer and original identity"));
    }
    match journal.get(key) {
        Some((prior, outcome)) if input == prior => Ok(Some(Decision::Replay(outcome.clone()))),
        Some(_) => Err(Hold::Conflict),
        None => Ok(None),
    }
}
