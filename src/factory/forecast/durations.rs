// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! One draw is a whole remaining journey, including returns to earlier stages.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;

use super::{
    Finish,
    measured::{Builds, Split},
};
use crate::{
    factory::{
        error::FactoryErrorCode,
        event::Event,
        fold::{FoldKind, ItemReport, Replay, ReplayReport, Stay},
        model::TimeQuality,
    },
    flow::round::MIN_SAMPLES,
    plan::document::{Change, Status},
};

#[derive(Clone, Debug)]
pub(super) struct Stage {
    pub name: String,
    pub ms: i64,
    /// The time of the stay in which a build ran, and in which builds only waited.
    pub builds: Split,
    movement: Option<(String, String)>,
}

#[cfg(test)]
impl Stage {
    pub(super) fn of(name: &str, ms: i64, builds: Split) -> Self {
        Self {
            name: name.to_owned(),
            ms,
            builds,
            movement: None,
        }
    }
}

pub(super) type Samples = Result<Vec<Vec<Stage>>, Finish>;

pub(super) fn missing(reason: impl Into<String>, found: usize, needed: usize) -> Finish {
    Finish::NoEstimate {
        code: FactoryErrorCode::NoEstimate,
        reason: reason.into(),
        found,
        needed,
    }
}

// Preserve the pack's named size dimensions. No conversion between unlike units.
fn comparable(a: &Change, b: &Change) -> bool {
    let level = |c: &Change| {
        c.radius
            .as_ref()
            .and_then(|r| r.risk.as_ref())
            .map(|r| r.level.clone())
    };
    level(a) == level(b) && a.radius.as_ref().map(|r| &r.size) == b.radius.as_ref().map(|r| &r.size)
}

pub(super) struct History<'a> {
    journeys: BTreeMap<&'a str, Vec<Stage>>,
    input: &'a Replay<'a>,
    minimum: usize,
    pub builds: Builds,
}

pub(super) fn exact_stay(stay: &Stay, next: &Stay) -> Option<Stage> {
    if stay.incomplete || stay.observed_after || next.observed_after || stay.left != next.entered {
        return None;
    }
    let ms = stay.left?.millis().checked_sub(stay.entered?.millis())?;
    (ms >= 0).then(|| Stage {
        name: stay.state.clone(),
        ms,
        builds: Split::default(),
        movement: None,
    })
}

impl<'a> History<'a> {
    #[implements("FR-091-AC-2")]
    pub(super) fn new(input: &'a Replay<'_>, report: &'a ReplayReport, events: &[Event]) -> Self {
        let minimum = input
            .rules
            .of(FoldKind::Change)
            .and_then(|rules| {
                rules
                    .pack
                    .measures
                    .iter()
                    .find(|m| m.id.eq_ignore_ascii_case("MIN_SAMPLES"))
                    .and_then(|m| m.target)
            })
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or_default()
            .max(MIN_SAMPLES as usize);
        let builds = Builds::new(input.plan, events, minimum);
        let part = |item: &ItemReport, stay: &Stay, mut stage: Stage| {
            if let (Some(from), Some(until)) = (stay.entered, stay.left) {
                stage.builds = builds.split(item.kind, &item.id, from.millis(), until.millis());
            }
            stage
        };
        let exact: BTreeSet<_> = events
            .iter()
            .filter(|e| e.time_quality == TimeQuality::Exact)
            .map(|e| &e.id)
            .collect();
        let mut journeys = BTreeMap::new();
        let mut by_item = BTreeMap::new();
        for movement in &report.moves {
            by_item
                .entry((movement.item.kind, movement.item.id.as_str()))
                .or_insert_with(Vec::new)
                .push(movement);
        }
        for item in &report.items {
            if !matches!(item.kind, FoldKind::Change | FoldKind::Batch)
                || !input
                    .rules
                    .of(item.kind)
                    .is_some_and(|r| r.lifecycle.is_final(&item.state))
            {
                continue;
            }
            let Some(moves) = by_item.get(&(item.kind, item.id.as_str())) else {
                continue;
            };
            let mut seen = BTreeSet::new();
            let mut path = Vec::new();
            if input.plan.handoffs.operation_model
                && let (Some(first), [stay, next, ..]) = (moves.first(), item.stays.as_slice())
                && exact.contains(&first.event)
                && !first.observed_after
                && let Some(mut stage) = exact_stay(stay, next)
            {
                seen.insert(&first.event);
                stage.movement = Some((first.operation.clone(), first.to.clone()));
                path.push(part(item, stay, stage));
            }
            for (pair, endpoints) in item.stays.windows(2).skip(1).zip(moves.windows(2)) {
                let [entry, movement] = endpoints else {
                    continue;
                };
                if !seen.insert(&movement.event)
                    || !exact.contains(&entry.event)
                    || entry.observed_after
                    || !exact.contains(&movement.event)
                    || movement.observed_after
                {
                    path.clear();
                    continue;
                }
                // Only the contiguous, exact suffix is safe to bootstrap. A bad earlier
                // endpoint need not discard evidence for a later stage.
                if let [stay, next] = pair
                    && let Some(mut stage) = exact_stay(stay, next)
                {
                    stage.movement = Some((movement.operation.clone(), movement.to.clone()));
                    path.push(part(item, stay, stage));
                } else {
                    path.clear();
                }
            }
            if !path.is_empty() {
                journeys.entry(item.id.as_str()).or_insert(path);
            }
        }
        Self {
            journeys,
            input,
            minimum,
            builds,
        }
    }

    /// The median time of the finished work.
    #[implements("FR-103-AC-8")]
    pub(super) fn pace(&self) -> Option<i64> {
        let journeys = self.journeys.values();
        let mut all: Vec<i64> = journeys
            .map(|path| path.iter().map(|stage| stage.ms).sum())
            .collect();
        all.sort_unstable();
        all.get(all.len().checked_sub(1)? / 2).copied()
    }

    pub(super) fn operation_samples(
        &self,
        op: &crate::factory::model::handoff::Operation,
    ) -> Result<Vec<Stage>, Finish> {
        use crate::factory::model::handoff::OperationSubject;
        let plan = self.input.plan;
        let change = plan.change(&op.change);
        let samples: Vec<_> = self
            .journeys
            .iter()
            .filter(|(id, _)| {
                **id != op.change
                    && match op.subject {
                        OperationSubject::BatchMember => plan.batch(id).is_some(),
                        OperationSubject::Change => change
                            .zip(plan.change(id))
                            .is_some_and(|(a, b)| comparable(a, b)),
                    }
            })
            .filter_map(|(_, stages)| {
                stages
                    .iter()
                    .filter(|stage| {
                        stage.name == op.from
                            && stage.movement.as_ref().is_some_and(|(operation, to)| {
                                *operation == op.operation && *to == op.to
                            })
                    })
                    .cloned()
                    .reduce(|mut all, again| {
                        all.ms = all.ms.saturating_add(again.ms);
                        all.builds.waited += again.builds.waited;
                        all.builds.runs.extend(again.builds.runs);
                        all
                    })
            })
            .collect();
        if samples.len() < self.minimum {
            return Err(missing(op.to_string(), samples.len(), self.minimum));
        }
        Ok(samples)
    }

    #[implements("FR-091-AC-1", "FR-091-AC-2")]
    pub(super) fn samples(&self, id: &str, status: &Status) -> Samples {
        let plan = self.input.plan;
        let change = plan.change(id);
        let mut paths = Vec::new();
        for (ticket, path) in &self.journeys {
            if *ticket == id {
                continue;
            }
            let same = match (change, plan.change(ticket)) {
                (Some(a), Some(b)) => comparable(a, b),
                (None, None) => plan.batch(ticket).is_some(),
                _ => false,
            };
            if same && let Some(start) = path.iter().position(|s| s.name == status.state) {
                paths.push(path[start..].to_vec());
            }
        }
        if paths.len() < self.minimum {
            return Err(missing(
                format!("{id} in {}", status.state),
                paths.len(),
                self.minimum,
            ));
        }
        // A repeated visit is rework within one draw, never another independent sample.
        let mut counts = BTreeMap::new();
        for path in &paths {
            for name in path.iter().map(|s| &s.name).collect::<BTreeSet<_>>() {
                *counts.entry(name).or_insert(0usize) += 1;
            }
        }
        if let Some((state, count)) = counts.into_iter().find(|(_, n)| *n < self.minimum) {
            return Err(missing(format!("{id} in {state}"), count, self.minimum));
        }
        Ok(paths)
    }
}
