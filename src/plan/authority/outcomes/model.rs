// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Verify selectors against the exact accepted machine artifacts.

use std::{collections::BTreeMap, sync::OnceLock};

use ix_factory_contracts::{
    Validate,
    machine::{MachineOperatingContract, MachineTransitionBinding},
};
use serde::Deserialize;

use super::{Hold, Machine};

pub(super) struct Row {
    pub(super) binding: MachineTransitionBinding,
    pub(super) from: String,
    pub(super) to: String,
}

#[derive(Deserialize)]
struct Header {
    operating_contract: MachineOperatingContract,
}

pub(super) struct Model {
    pub(super) initial: String,
    pub(super) rows: Vec<Row>,
}

const MODEL_ERROR: Hold = Hold::Unverified("approved transition table");
pub(super) const COMMON_REVISION: &str = "aba3ce767b18eb268c1bbbb18876d9297d0da7a9";

impl Model {
    fn parse(document: &str) -> Result<Self, Hold> {
        let document = document.strip_prefix("---\n").ok_or(MODEL_ERROR)?;
        let (header, body) = document.split_once("\n---\n").ok_or(MODEL_ERROR)?;
        let header: Header = serde_yaml::from_str(header).map_err(|_| MODEL_ERROR)?;
        let contract = header.operating_contract;
        contract.validate().map_err(|_| MODEL_ERROR)?;
        if contract.common_revision != COMMON_REVISION {
            return Err(MODEL_ERROR);
        }
        let (_, table) = body.split_once("\n## Transitions\n").ok_or(MODEL_ERROR)?;
        let table = table.split("\n## ").next().ok_or(MODEL_ERROR)?;
        let mut operations: BTreeMap<_, _> = contract
            .transitions
            .into_iter()
            .map(|row| (row.operation.clone(), row))
            .collect();
        let mut rows = Vec::new();
        for line in table.lines().filter(|line| line.starts_with("| ")) {
            let columns: Vec<_> = line.split('|').map(str::trim).collect();
            let [_, from, to, operation, guard, _, _] = columns.as_slice() else {
                return Err(MODEL_ERROR);
            };
            if *from == "From" {
                continue;
            }
            if !contract.guards.iter().any(|entry| entry.clause == *guard) {
                return Err(MODEL_ERROR);
            }
            let binding = operations.remove(*operation).ok_or(MODEL_ERROR)?;
            rows.push(Row {
                binding,
                from: (*from).into(),
                to: (*to).into(),
            });
        }
        if rows.is_empty() || !operations.is_empty() {
            return Err(MODEL_ERROR);
        }
        Ok(Self {
            initial: contract.initial_state,
            rows,
        })
    }
}

pub(super) fn get(machine: Machine) -> Result<&'static Model, Hold> {
    type Cache = OnceLock<Result<Model, Hold>>;
    static M63: Cache = OnceLock::new();
    static M66: Cache = OnceLock::new();
    static M68: Cache = OnceLock::new();
    static M69: Cache = OnceLock::new();
    let (cache, document) = match machine {
        Machine::Forecast => (
            &M63,
            include_str!("../../../../spec/machines/M63-forecast.md"),
        ),
        Machine::Improvement => (
            &M66,
            include_str!("../../../../spec/machines/M66-improvement-intervention.md"),
        ),
        Machine::Obligation => (
            &M68,
            include_str!("../../../../spec/machines/M68-scheduled-program-obligation.md"),
        ),
        Machine::Feature => (
            &M69,
            include_str!("../../../../spec/machines/tool-request/machine.md"),
        ),
    };
    cache
        .get_or_init(|| Model::parse(document))
        .as_ref()
        .map_err(|error| *error)
}

/// Find the unique expanded binding of the reducer's semantic decision.
pub(super) fn select(
    machine: Machine,
    from: Option<&str>,
    to: Option<&str>,
    event: &str,
    actor: &str,
    decision: &str,
) -> Result<&'static Row, Hold> {
    let model = get(machine)?;
    let from = from.unwrap_or(&model.initial);
    let to = to.unwrap_or(from);
    let exact_or_expanded = |id: &str| {
        id == decision
            || id
                .strip_prefix(decision)
                .is_some_and(|suffix| suffix.starts_with('_'))
    };
    let mut matching = model.rows.iter().filter(|row| {
        row.from == from
            && row.to == to
            && row.binding.event == event
            && row.binding.actor == actor
            && exact_or_expanded(&row.binding.id)
    });
    let row = matching
        .next()
        .ok_or(Hold::Refused("binding does not apply"))?;
    if matching.next().is_some() {
        return Err(Hold::Conflict);
    }
    Ok(row)
}
