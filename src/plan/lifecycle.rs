// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The exported lifecycle a rule pack names: its states and the moves between them.

use std::collections::BTreeSet;
use std::path::Path;

use ix_trace_rs::implements;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{PlanCode, PlanError};
use crate::flow::pack::Pack;

const LIFECYCLE_FORMAT: &str = "lifecycle/1";

/// One declared move.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Move {
    /// The state it leaves.
    pub from: String,
    /// The state it ends in.
    pub to: String,
    /// The operation that makes it.
    pub operation: String,
    /// The rule that must hold after it.
    pub guard: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LifecycleFile {
    format: String,
    id: String,
    title: String,
    states: Vec<String>,
    moves: Vec<Move>,
}

/// A declared lifecycle.
#[derive(Clone, Debug)]
pub struct Lifecycle {
    /// The record that declares it.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its states, in declared order.
    pub states: Vec<String>,
    moves: Vec<Move>,
    start: String,
    fingerprint: String,
}

impl Lifecycle {
    /// Loads the lifecycle `pack` names.
    ///
    /// # Errors
    ///
    /// [`PlanCode::Rules`] naming the file and what is wrong with it.
    #[implements("FR-075-AC-4")]
    pub fn load(pack: &Pack) -> Result<Self, PlanError> {
        let path = pack.lifecycle_file.as_deref().ok_or_else(|| {
            PlanError::new(
                PlanCode::Rules,
                format!("rule pack {} names no lifecycle_file", pack.dir.display()),
            )
        })?;
        Self::read(path, &pack.lifecycle).map_err(|reason| {
            PlanError::new(
                PlanCode::Rules,
                format!("lifecycle {}: {reason}", path.display()),
            )
        })
    }

    #[implements("FR-075-AC-4")]
    fn read(path: &Path, id: &str) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        let file: LifecycleFile = serde_json::from_str(&text).map_err(|error| error.to_string())?;
        if file.format != LIFECYCLE_FORMAT {
            return Err(format!("format {} is not {LIFECYCLE_FORMAT}", file.format));
        }
        if file.id != id {
            return Err(format!("it is {}, but the pack is for {id}", file.id));
        }
        let mut states = BTreeSet::new();
        if let Some(twice) = file.states.iter().find(|state| !states.insert(*state)) {
            return Err(format!("state {twice} is listed twice"));
        }
        for step in &file.moves {
            for state in [&step.from, &step.to] {
                if !states.contains(state) {
                    return Err(format!(
                        "operation {} uses state {state}, which is not listed",
                        step.operation
                    ));
                }
            }
        }
        let starts = file
            .states
            .iter()
            .filter(|state| {
                !file
                    .moves
                    .iter()
                    .any(|step| step.to == **state && step.from != **state)
            })
            .cloned()
            .collect::<Vec<_>>();
        let [start] = starts.as_slice() else {
            return Err(format!(
                "it needs one state that no other state leads to, and has {}",
                if starts.is_empty() {
                    "none".to_owned()
                } else {
                    starts.join(", ")
                }
            ));
        };
        Ok(Self {
            fingerprint: format!("{:x}", Sha256::digest(text.as_bytes())),
            start: start.clone(),
            id: file.id,
            title: file.title,
            states: file.states,
            moves: file.moves,
        })
    }

    /// Content identity used by named operation bindings.
    #[must_use]
    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    /// The state an item begins in: the one no other state leads to.
    #[must_use]
    pub fn start(&self) -> &str {
        &self.start
    }

    /// The moves `operation` makes from `state`.
    pub fn moves<'a>(
        &'a self,
        state: &'a str,
        operation: &'a str,
    ) -> impl Iterator<Item = &'a Move> {
        self.moves
            .iter()
            .filter(move |step| step.from == state && step.operation == operation)
    }

    /// The operations declared from `state`, each once, in declared order.
    #[must_use]
    pub fn operations(&self, state: &str) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for step in self.moves.iter().filter(|step| step.from == state) {
            if !found.contains(&step.operation.as_str()) {
                found.push(&step.operation);
            }
        }
        found
    }

    /// The states `operation` is declared from, each once; empty when it is declared nowhere.
    #[must_use]
    pub fn declared_from(&self, operation: &str) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for step in self.moves.iter().filter(|step| step.operation == operation) {
            if !found.contains(&step.from.as_str()) {
                found.push(&step.from);
            }
        }
        found
    }

    /// The states `operation` leads to, each once.
    #[must_use]
    pub fn leads_to(&self, operation: &str) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for step in self.moves.iter().filter(|step| step.operation == operation) {
            if !found.contains(&step.to.as_str()) {
                found.push(&step.to);
            }
        }
        found
    }

    /// The operations that lead to `state`.
    pub(crate) fn operations_into<'a>(&'a self, state: &'a str) -> impl Iterator<Item = &'a str> {
        self.moves_into(state).map(|step| step.operation.as_str())
    }

    /// The moves that lead to `state`, preserving their distinct source states.
    pub(crate) fn moves_into<'a>(&'a self, state: &'a str) -> impl Iterator<Item = &'a Move> {
        self.moves.iter().filter(move |step| step.to == state)
    }

    /// Whether no move leaves `state`.
    #[must_use]
    pub fn is_final(&self, state: &str) -> bool {
        !self.moves.iter().any(|step| step.from == state)
    }

    /// Whether a move from `from` to `to` is declared.
    #[must_use]
    pub fn declares(&self, from: &str, to: &str) -> bool {
        self.moves
            .iter()
            .any(|step| step.from == from && step.to == to)
    }

    /// The operation that returns an item from `state` to where it came from: the one declared
    /// from it to several states. A state that has one is a wait.
    #[must_use]
    pub fn return_operation(&self, state: &str) -> Option<&str> {
        self.operations(state)
            .into_iter()
            .find(|operation| self.moves(state, operation).count() > 1)
    }
}
