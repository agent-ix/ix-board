// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The process viewer reads the existing observation contract (FR-090).
use super::Context;
use crate::flow::log::{LoggedFinding, LoggedResult, Observation};
use crate::flow::pack::FactValue;

pub(super) fn readings(cx: &Context<'_>) -> Vec<Observation> {
    cx.plan
        .changes
        .iter()
        .map(|change| {
            let id = &change.ticket;
            let item = cx.item(id);
            let at = cx
                .events
                .iter()
                .copied()
                .filter(|event| cx.touches(event, id))
                .map(super::time)
                .max()
                .unwrap_or(cx.at);
            Observation {
                format: "flow-observation/1".into(),
                at: at.text(),
                lifecycle: change.status.lifecycle.clone(),
                item: id.clone(),
                state: item.map(|i| i.state.clone()),
                state_reason: item
                    .is_none()
                    .then(|| "lifecycle or event evidence missing".into()),
                facts: item
                    .into_iter()
                    .flat_map(|i| &i.facts)
                    .map(|(name, value)| (name.clone(), FactValue::Boolean(*value)))
                    .collect(),
                findings: cx
                    .fold
                    .findings
                    .iter()
                    .filter(|f| f.item.id == *id)
                    .map(|f| LoggedFinding {
                        rule: f.rule.clone(),
                        title: f.title.clone(),
                        result: LoggedResult::Violation,
                        missing: None,
                    })
                    .collect(),
            }
        })
        .collect()
}
