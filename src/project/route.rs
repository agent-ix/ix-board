// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The stages a change still goes through: the shortest run of declared moves from its state to
//! the state changes usually end in.

use std::collections::{BTreeMap, VecDeque};

use crate::plan::lifecycle::Lifecycle;

use super::samples::Journey;

/// Where changes end: the final state most journeys finished in; the first by name on a tie.
/// `None` when no journey ended.
#[must_use]
pub fn usual_end(lifecycle: &Lifecycle, journeys: &[Journey]) -> Option<String> {
    let mut ends = BTreeMap::<&str, usize>::new();
    for journey in journeys {
        if let Some(last) = journey.last()
            && last.end.is_none()
            && lifecycle.is_final(&last.stage)
        {
            *ends.entry(&last.stage).or_default() += 1;
        }
    }
    ends.into_iter()
        .max_by_key(|(stage, count)| (*count, std::cmp::Reverse(*stage)))
        .map(|(stage, _)| stage.to_owned())
}

/// The states from `from` up to, not including, `end`; empty when `from` is `end`. `None` when
/// no run of moves leads there.
#[must_use]
pub fn stages(lifecycle: &Lifecycle, from: &str, end: &str) -> Option<Vec<String>> {
    if from == end {
        return Some(Vec::new());
    }
    let mut came_from = BTreeMap::<String, String>::new();
    let mut queue = VecDeque::from([from.to_owned()]);
    while let Some(state) = queue.pop_front() {
        for operation in lifecycle.operations(&state) {
            for step in lifecycle.moves(&state, operation) {
                if step.to == from || came_from.contains_key(&step.to) {
                    continue;
                }
                came_from.insert(step.to.clone(), state.clone());
                if step.to == end {
                    let mut path = vec![state.clone()];
                    let mut at = state.as_str();
                    while let Some(before) = came_from.get(at) {
                        path.push(before.clone());
                        at = before;
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(step.to.clone());
            }
        }
    }
    None
}
