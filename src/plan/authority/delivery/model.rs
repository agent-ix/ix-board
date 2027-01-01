// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Versioned row metadata comes from the owning artifacts embedded at build time.
use std::{collections::BTreeMap, sync::OnceLock};

use ix_factory_contracts::{
    Validate,
    machine::{MachineOperatingContract, MachineTransitionBinding, MachineUnknownDisposition},
};
use serde::Deserialize;

use super::{Machine, Refusal};

const BATCH: &str = include_str!("../../../../spec/machines/M43.md");
const LANDING: &str = include_str!("../../../../spec/machines/M44.md");
const MERGE: &str = include_str!("../../../../spec/machines/merge/machine.md");
const CLOCK: &str = include_str!("../../../../spec/machines/merge/clock-projection.md");
const CLOSURE: &str = include_str!("../../../../spec/machines/closure/machine.md");
const RELEASE: &str = include_str!("../../../../spec/machines/assignment-release/machine.md");

pub(super) struct Row {
    pub(super) binding: MachineTransitionBinding,
    pub(super) from: String,
    pub(super) to: String,
    pub(super) unknown: MachineUnknownDisposition,
    pub(super) guard: String,
}

pub(super) struct Model {
    pub(super) initial: String,
    pub(super) rows: Vec<Row>,
}

#[derive(Deserialize)]
struct Header {
    operating_contract: MachineOperatingContract,
}

impl Model {
    fn parse(source: &str) -> Result<Self, Refusal> {
        let (_, tail) = source.split_once("---\n").ok_or(Refusal::Model)?;
        let (header, body) = tail.split_once("\n---\n").ok_or(Refusal::Model)?;
        let header: Header = serde_yaml::from_str(header).map_err(|_| Refusal::Model)?;
        let contract = header.operating_contract;
        contract.validate().map_err(|_| Refusal::Model)?;
        let actors: BTreeMap<_, _> = contract
            .guards
            .iter()
            .map(|guard| (guard.clause.as_str(), guard.on_unknown))
            .collect();
        let mut operations: BTreeMap<_, _> = contract
            .transitions
            .into_iter()
            .map(|binding| (binding.operation.clone(), binding))
            .collect();
        let (_, table) = body
            .split_once("\n## Transitions\n")
            .ok_or(Refusal::Model)?;
        let table = table.split("\n## ").next().ok_or(Refusal::Model)?;
        let mut rows = Vec::new();
        for line in table.lines().filter(|line| line.starts_with("| ")) {
            let columns: Vec<_> = line.split('|').map(str::trim).collect();
            let [_, from, to, operation, guard, _, _] = columns.as_slice() else {
                return Err(Refusal::Model);
            };
            if *from == "From" {
                continue;
            }
            let binding = operations.remove(*operation).ok_or(Refusal::Model)?;
            let unknown = *actors.get(*guard).ok_or(Refusal::Model)?;
            rows.push(Row {
                binding,
                from: (*from).into(),
                to: (*to).into(),
                unknown,
                guard: (*guard).into(),
            });
        }
        if !operations.is_empty() || rows.is_empty() {
            return Err(Refusal::Model);
        }
        Ok(Self {
            initial: contract.initial_state,
            rows,
        })
    }
}

pub(super) fn get(machine: Machine) -> Result<&'static Model, Refusal> {
    type Cached = OnceLock<Result<Model, Refusal>>;
    static BATCH_MODEL: Cached = OnceLock::new();
    static LANDING_MODEL: Cached = OnceLock::new();
    static MERGE_MODEL: Cached = OnceLock::new();
    static CLOCK_MODEL: Cached = OnceLock::new();
    static CLOSURE_MODEL: Cached = OnceLock::new();
    static RELEASE_MODEL: Cached = OnceLock::new();
    let (cache, text) = match machine {
        Machine::Batch => (&BATCH_MODEL, BATCH),
        Machine::Landing => (&LANDING_MODEL, LANDING),
        Machine::Merge => (&MERGE_MODEL, MERGE),
        Machine::MergeClock => (&CLOCK_MODEL, CLOCK),
        Machine::Closure => (&CLOSURE_MODEL, CLOSURE),
        Machine::Release => (&RELEASE_MODEL, RELEASE),
    };
    cache
        .get_or_init(|| Model::parse(text))
        .as_ref()
        .map_err(Clone::clone)
}
