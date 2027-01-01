// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Write back just the missing suffix of each plan item's replay (FR-088).

pub(super) mod replay;

use std::collections::{BTreeMap, VecDeque};

use ix_trace_rs::implements;

use super::cli::{AdvanceArgs, Failure, lookup_failure, rules_of};
use super::error::{FactoryError, FactoryErrorCode};
use super::event::{Event, Origin, Payload};
use super::fold::{Cut, FoldKind, FoldRules, MoveRecord, Replay, project};
use super::log::FactoryLog;
use super::model::ProgramId;
use crate::flow::replay::run_cases;
use crate::plan::cli::{Changed, Write, write_plan_checked};
use crate::plan::document::{Kind, Plan};
use crate::plan::rules::{Fsl, RuleRunner, Rules};
use crate::plan::{PlanCode, PlanError};
use crate::program_registry;
use crate::program_store::ProgramStore;

impl Failure {
    fn refused(message: impl Into<String>) -> Self {
        Self {
            exit: 2,
            error: FactoryError::new(FactoryErrorCode::NoMove, message),
        }
    }
}

impl From<PlanError> for Failure {
    fn from(error: PlanError) -> Self {
        let code = match error.code {
            PlanCode::Handoff => FactoryErrorCode::Guard,
            PlanCode::Rules
            | PlanCode::Program
            | PlanCode::UnknownItem
            | PlanCode::Store
            | PlanCode::Run => FactoryErrorCode::Store,
            PlanCode::StaleRevision
            | PlanCode::Refused
            | PlanCode::UndeclaredMove
            | PlanCode::Limit
            | PlanCode::TestFailed => FactoryErrorCode::NoMove,
        };
        Self {
            exit: error.code.exit(),
            error: FactoryError::new(code, error.message),
        }
    }
}

pub(super) fn run(
    store: &mut dyn ProgramStore,
    args: &AdvanceArgs,
) -> Result<Option<Changed>, Failure> {
    run_with(store, args, &Fsl(args.packs.fsl.clone()))
}

#[implements("FR-088-AC-12", "FR-088-AC-18")]
pub(super) fn run_with(
    store: &mut dyn ProgramStore,
    args: &AdvanceArgs,
    runner: &dyn RuleRunner,
) -> Result<Option<Changed>, Failure> {
    let program = program_registry::fetch(store, &args.program).map_err(lookup_failure)?;
    if !program.scope().factory.advance {
        return Err(Failure::refused(format!(
            "factory advance is off for {}",
            args.program
        )));
    }
    let rules = rules_of(&args.packs, &args.more, true)?;
    let plan = &program.scope().plan;
    let plan_rules = checked_rules(&rules, plan, args, runner)?;
    let id = ProgramId::new(args.program.as_str())?;
    let events = FactoryLog::new(store, &id).read()?;
    let input = Replay {
        rules: &rules,
        plan,
        program: program.name(),
        plan_revision: program.revision(),
        runner,
    };
    replay::verify_identities(&events)?;
    let report = project(&input, &events, Cut::default());
    if let Some(event) = report.unapplied.first() {
        return Err(Failure::refused(format!(
            "unapplied plan event {}",
            event.as_str()
        )));
    }
    let pending = missing(&input, &events, &report.moves)?;
    if pending.is_empty() {
        return Ok(None);
    }
    let write = Write {
        program: program.name(),
        command: "factory advance",
        by: "factory",
        revision: Some(program.revision()),
        events: true,
    };
    let changed = write_plan_checked(store, &plan_rules, &write, Some(events.len()), |editor| {
        for step in &pending {
            editor.advance(step)?;
        }
        Ok(())
    })?;
    Ok(Some(changed))
}

const KINDS: [(FoldKind, Kind); 3] = [
    (FoldKind::Change, Kind::Change),
    (FoldKind::Batch, Kind::Batch),
    (FoldKind::LandingGroup, Kind::LandingGroup),
];

#[implements("FR-088-AC-12", "FR-089-AC-7")]
fn checked_rules(
    fold: &FoldRules,
    plan: &Plan,
    args: &AdvanceArgs,
    runner: &dyn RuleRunner,
) -> Result<Rules, Failure> {
    let mut kinds = BTreeMap::new();
    for (subject, kind) in KINDS {
        if let Some(found) = fold.of(subject) {
            kinds.insert(kind, found.clone());
        }
    }
    let rules = Rules::from_kinds(kinds, Box::new(Fsl(args.packs.fsl.clone())));
    for (_, kind) in KINDS {
        for id in plan.ids(kind) {
            let status = plan
                .status(id)
                .ok_or_else(|| Failure::unknown(format!("unknown item {id}")))?;
            rules.lifecycle(kind, id, status)?;
        }
    }
    for found in fold.kinds.values() {
        let pack = &found.pack;
        if pack.rules.is_empty() {
            continue;
        }
        let (_, cases) = run_cases(pack, |jobs| runner.run(pack, jobs))
            .map_err(|error| Failure::refused(error.message))?;
        if cases.is_empty() {
            return Err(Failure::refused(format!(
                "{} has no checked cases",
                pack.lifecycle
            )));
        }
        if let Some(failed) = cases.iter().find(|case| !case.matched) {
            return Err(Failure {
                exit: 2,
                error: FactoryError::new(
                    FactoryErrorCode::Guard,
                    format!(
                        "{} case {} failed on {}",
                        pack.lifecycle, failed.case, failed.rule
                    ),
                ),
            });
        }
    }
    Ok(rules)
}

/// The relay appends moves in plan write order. Each command must correspond to its own
/// triggering event, and every advance to a prior fold move. State equality alone loses cycles.
#[implements("FR-088-AC-12", "FR-088-AC-18")]
fn missing<'a>(
    input: &Replay<'_>,
    events: &[Event],
    moves: &'a [MoveRecord],
) -> Result<Vec<&'a MoveRecord>, Failure> {
    let mut recorded = BTreeMap::<&str, VecDeque<_>>::new();
    let mut sources = BTreeMap::new();
    let mut legacy_sources = BTreeMap::<&str, VecDeque<Option<&str>>>::new();
    let mut legacy_history = input.plan.history.clone();
    for activity in crate::plan::events::activities(events) {
        if !legacy_history.contains(&activity) {
            legacy_history.push(activity);
        }
    }
    for entry in &legacy_history {
        if entry.command == "factory advance" {
            legacy_sources
                .entry(entry.item.as_str())
                .or_default()
                .push_back(entry.source.as_deref());
        }
    }
    for event in events {
        sources.insert(&event.id, &event.payload);
        if let Payload::PlanMoved(moved) = &event.payload {
            recorded
                .entry(moved.item.as_str())
                .or_default()
                .push_back((&event.id, moved));
        }
    }
    let mut states = BTreeMap::new();
    for (subject, kind) in KINDS {
        for id in input.plan.ids(kind) {
            let start = input
                .rules
                .of(subject)
                .ok_or_else(|| Failure::unknown(format!("missing pack for {id}")))?
                .lifecycle
                .start();
            // Keep both the replay cursor and the end of the prefix already committed.
            states.insert(id, (subject, start, start));
        }
    }
    let mut pending = Vec::new();
    for step in moves {
        if !matches!(
            step.item.kind,
            FoldKind::Change | FoldKind::Batch | FoldKind::LandingGroup
        ) {
            continue;
        }
        let id = step.item.id.as_str();
        let Some((kind, cursor, recorded_state)) = states.get_mut(id) else {
            return Err(Failure::refused(format!("unknown plan item {id}")));
        };
        let Some(source) = sources.get(&step.event) else {
            return Err(Failure::refused(format!(
                "unknown event {}",
                step.event.as_str()
            )));
        };
        if *kind != step.item.kind || *cursor != step.from {
            return Err(Failure::refused(format!("inconsistent replay of {id}")));
        }
        if let Some((event, moved)) = recorded.get_mut(id).and_then(VecDeque::pop_front) {
            let legacy_source = if moved.origin == Origin::Advance && moved.source.is_none() {
                legacy_sources
                    .get_mut(id)
                    .and_then(VecDeque::pop_front)
                    .flatten()
            } else {
                None
            };
            let same_source = match moved.origin {
                Origin::Command => *event == step.event,
                Origin::Advance => {
                    !matches!(source, Payload::PlanMoved(_))
                        && moved.source.as_deref().or(legacy_source) == Some(step.event.as_str())
                }
            };
            if !same_source
                || moved.operation != step.operation
                || moved.from != step.from
                || moved.to != step.to
            {
                return Err(Failure::refused(format!(
                    "{id} disagrees with move {}",
                    event.as_str()
                )));
            }
            *recorded_state = &step.to;
        } else {
            if matches!(source, Payload::PlanMoved(_)) {
                return Err(Failure::refused(format!("unmatched plan move for {id}")));
            }
            pending.push(step);
        }
        *cursor = &step.to;
    }
    for (id, (_, _, state)) in states {
        if recorded.get(id).is_some_and(|entries| !entries.is_empty())
            || input
                .plan
                .status(id)
                .is_none_or(|status| status.state != state)
        {
            return Err(Failure::refused(format!(
                "{id} has no matching replay history"
            )));
        }
    }
    Ok(pending)
}
