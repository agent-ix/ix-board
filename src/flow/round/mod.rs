// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `flow round`: one improvement round of a program, stored as a line of a JSON-lines file, which
//! the next round reads to show the change in each measure and to judge the earlier round's
//! proposals and re-plans (FR-087).

mod store;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use clap::Args;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::batch_report::{self, BatchReportArgs};
use super::measures::{Kind, TicketLine};
use super::pack::time_text;
use super::ticket_report::{Figure, SourceArgs, duration};
use super::{FlowCode, FlowError, Unavailable, print, resolve_program};
use crate::factory::event::{EventId, NewEvent, Payload};
#[cfg(test)]
use crate::factory::event::InterventionVerdict;
use crate::factory::log::FactoryLog;
#[cfg(test)]
use crate::factory::model::InterventionId;
use crate::factory::model::{ProgramId, Subject, TimeQuality, Timestamp};
use crate::factory::view::stalls::Stall;
use crate::plan::document::Plan;

pub(super) const EXIT_HELP: &str = "\
Exit status:
  0  every source named was read
  1  a source named was not read; its figures say \"not recorded\" with the reason
  3  the program is unknown
  4  the store could not be read or written, or a proposal has no evidence";

/// Finished tickets needed since an item was made before its effect is judged.
pub const MIN_SAMPLES: u64 = 3;

/// The longest waits a round lists.
pub const LOGJAM_LIMIT: usize = 5;

/// Mean review rounds at a risk level from which a round proposes a review rule change.
pub const REVIEW_ROUNDS_FLAG: f64 = 2.0;

/// The level of tickets whose plan records no risk level.
pub const NOT_RECORDED_LEVEL: &str = "not recorded";

/// `flow round` inputs.
#[derive(Args, Debug)]
pub struct RoundArgs {
    /// The program whose plan the round measures.
    #[arg(long)]
    pub program: String,
    /// The JSON-lines file of rounds: the last line is the previous round.
    #[arg(long, value_name = "FILE")]
    pub store: PathBuf,
    /// Append the round to the store; without it the round is only printed.
    #[arg(long)]
    pub record: bool,
    /// One intervention to make at this round, judged by a later round.
    #[command(flatten)]
    pub intervention: InterventionArgs,
    /// Where the recorded figures are read from, as for `flow batch-report`.
    #[command(flatten)]
    pub sources: SourceArgs,
}

/// The one intervention a round records: what is changed, who owns it, and the fall in a measure
/// it is expected to bring. The baseline is the measure's figure at the level in this round.
#[derive(Args, Clone, Debug, Default)]
pub struct InterventionArgs {
    /// The change being made.
    #[arg(
        long,
        value_name = "ACTION",
        requires_all = ["owner", "measure", "level", "expect_fall"]
    )]
    pub intervene: Option<String>,
    /// Who carries the intervention out.
    #[arg(long, requires = "intervene")]
    pub owner: Option<String>,
    /// The measure it should lower.
    #[arg(long, value_enum, requires = "intervene")]
    pub measure: Option<MeasureName>,
    /// The risk level it is judged at, as the round's measures name it.
    #[arg(long, requires = "intervene")]
    pub level: Option<String>,
    /// The fall in the measure's mean it is expected to bring, in the measure's unit.
    #[arg(long, value_name = "AMOUNT", requires = "intervene")]
    pub expect_fall: Option<f64>,
}

/// A measure a round tracks. Lower is better for each.
#[derive(
    Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum MeasureName {
    /// Seconds from the first working stage to the final state.
    TimeSeconds,
    /// Finished builds.
    Builds,
    /// Review disposition rounds.
    ReviewRounds,
    /// Review findings raised.
    Findings,
}

impl MeasureName {
    const ALL: [Self; 4] = [
        Self::TimeSeconds,
        Self::Builds,
        Self::ReviewRounds,
        Self::Findings,
    ];

    fn of(self, line: &TicketLine) -> Option<f64> {
        let c = &line.comparison;
        let count = |figure: &Figure<u64>| match figure {
            Figure::Recorded { value } => Some(*value as f64),
            Figure::NotRecorded { .. } => None,
        };
        let review = |f: fn(&super::measures::ReviewSum) -> u64| match &c.reviews {
            Figure::Recorded { value } => Some(f(value) as f64),
            Figure::NotRecorded { .. } => None,
        };
        match self {
            Self::TimeSeconds => count(&c.time_seconds.actual),
            Self::Builds => count(&c.builds.actual),
            Self::ReviewRounds => review(|r| r.rounds),
            Self::Findings => review(|r| r.findings),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::TimeSeconds => "time_seconds",
            Self::Builds => "builds",
            Self::ReviewRounds => "review_rounds",
            Self::Findings => "findings",
        }
    }
}

/// The mean of a measure over the tickets that have it recorded.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mean {
    /// Tickets the mean is over.
    pub samples: u64,
    /// The mean.
    pub mean: f64,
}

/// A measure's figure and its change against the previous stored round.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Measured {
    /// The mean, or why there is none.
    pub figure: Figure<Mean>,
    /// This mean minus the previous round's, when both are recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta: Option<f64>,
}

/// The measures of the finished tickets at one risk level.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiskRow {
    /// The level, as the plan records it; `not recorded` for tickets with none.
    pub level: String,
    /// Finished tickets at the level.
    pub finished: u64,
    /// Seconds from first work to the final state.
    pub time_seconds: Measured,
    /// Finished builds.
    pub builds: Measured,
    /// Review disposition rounds.
    pub review_rounds: Measured,
    /// Review findings raised.
    pub findings: Measured,
}

impl RiskRow {
    fn measured(&self, measure: MeasureName) -> &Measured {
        match measure {
            MeasureName::TimeSeconds => &self.time_seconds,
            MeasureName::Builds => &self.builds,
            MeasureName::ReviewRounds => &self.review_rounds,
            MeasureName::Findings => &self.findings,
        }
    }
}

/// A wait: a ticket's time in a waiting state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Logjam {
    /// The ticket.
    pub ticket: String,
    /// The waiting state.
    pub state: String,
    /// Seconds it waited there, over the stays that ended.
    pub waiting_seconds: u64,
}

/// What an item aims at and where it started.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// The measure.
    pub measure: MeasureName,
    /// The risk level it is judged at.
    pub risk_level: String,
    /// The measure's figure at that level when the item was made.
    pub baseline: Figure<Mean>,
}

/// One figure a proposal rests on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    /// The measure it was drawn from.
    pub measure: String,
    /// Its value.
    pub value: f64,
}

/// A proposal to change a rule. It only proposes: nothing here edits a rule.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleChange {
    /// `r<round>-rule-<n>`.
    pub id: String,
    /// What the rule is.
    pub rule: String,
    /// What to change.
    pub proposal: String,
    /// The figures behind it; never empty.
    pub evidence: Vec<Evidence>,
    /// The measure it targets.
    pub target: Target,
}

impl RuleChange {
    /// A proposal with its evidence.
    ///
    /// # Errors
    ///
    /// `evidence` is empty or names no measure.
    #[implements("FR-087-AC-3")]
    pub fn new(
        id: String,
        rule: String,
        proposal: String,
        evidence: Vec<Evidence>,
        target: Target,
    ) -> Result<Self, FlowError> {
        let change = Self {
            id,
            rule,
            proposal,
            evidence,
            target,
        };
        change.validate()?;
        Ok(change)
    }

    fn validate(&self) -> Result<(), FlowError> {
        if self.evidence.is_empty() || self.evidence.iter().any(|e| e.measure.trim().is_empty()) {
            return Err(FlowError::new(
                FlowCode::Log,
                format!(
                    "rule change {} has no evidence: a proposal names the measure and value behind it",
                    self.id
                ),
            ));
        }
        Ok(())
    }
}

/// One change made at a round: its action and owner, the baseline it starts from and the fall in
/// the measure it is expected to bring. A later round judges it, or says the evidence is
/// insufficient.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intervention {
    /// `r<round>-intervention-<n>`.
    pub id: String,
    /// The change being made.
    pub action: String,
    /// Who carries it out.
    pub owner: String,
    /// The measure, the level and the baseline figure at this round.
    pub target: Target,
    /// The fall in the target's mean expected.
    pub expected_fall: f64,
}

impl Intervention {
    /// An intervention at round `number`, its baseline read from `rows`.
    ///
    /// # Errors
    ///
    /// The action or owner is blank, or the expected fall is not a positive number.
    #[implements("FR-087-AC-10")]
    pub fn new(
        number: u64,
        args: &InterventionArgs,
        rows: &[RiskRow],
    ) -> Result<Option<Self>, FlowError> {
        let Some(action) = args.intervene.as_deref() else {
            return Ok(None);
        };
        let bad = |why: &str| FlowError::new(FlowCode::Log, format!("intervention {why}"));
        let owner = args.owner.as_deref().unwrap_or_default().trim();
        let level = args.level.as_deref().unwrap_or_default().trim();
        let fall = args.expect_fall.unwrap_or(f64::NAN);
        let (Some(measure), true) = (args.measure, !action.trim().is_empty()) else {
            return Err(bad("needs an action and a measure"));
        };
        if owner.is_empty() || level.is_empty() {
            return Err(bad("needs an owner and a risk level"));
        }
        if !fall.is_finite() || fall <= 0.0 {
            return Err(bad("needs an expected fall above zero"));
        }
        let baseline = baseline(rows, measure, level);
        if let Figure::NotRecorded { reason } = &baseline {
            return Err(bad(&format!(
                "has no baseline for {} at {level}: {reason}",
                measure.label()
            )));
        }
        Ok(Some(Self {
            id: format!("r{number}-intervention-1"),
            action: action.trim().to_owned(),
            owner: owner.to_owned(),
            target: Target {
                measure,
                risk_level: level.to_owned(),
                baseline,
            },
            expected_fall: fall,
        }))
    }
}

/// How a batch differs from the previous round's plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplanKind {
    /// The batch is new.
    Added,
    /// The batch is gone.
    Removed,
    /// Its members or its state differ.
    Changed,
}

/// A batch re-planned since the previous round.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Replan {
    /// `r<round>-replan-<batch>`.
    pub id: String,
    /// The batch.
    pub batch: String,
    /// How it differs.
    pub change: ReplanKind,
    /// What differs.
    pub detail: String,
    /// The measure it targets: the time at the level of its members.
    pub target: Target,
}

/// A batch as the plan held it at a round.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BatchSnapshot {
    /// Its name.
    pub name: String,
    /// Its state.
    pub state: String,
    /// Its tickets, in order.
    pub members: Vec<String>,
    /// The risk level most of its tickets have.
    pub level: String,
}

/// The kind of item an effect judges.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// A rule-change proposal.
    RuleChange,
    /// A re-plan.
    Replan,
    /// An intervention made at a round.
    Intervention,
}

/// What became of an earlier item.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// The measure fell below its baseline.
    Helped,
    /// The measure did not fall below its baseline.
    DidNot,
    /// Fewer than [`MIN_SAMPLES`] tickets with the figure recorded finished since, or the new
    /// figure is not recorded. Judged again by the next round.
    NotYetMeasurable,
    /// The item's baseline was not recorded when it was made, so there is nothing to compare
    /// with. Judged once and not carried.
    NoBaseline,
}

/// The judgement of one earlier item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    /// The item's id.
    pub item: String,
    /// The round that made it.
    pub from_round: u64,
    /// Its kind.
    pub kind: ItemKind,
    /// Its target and baseline.
    pub target: Target,
    /// The measure over the tickets finished since.
    pub now: Figure<Mean>,
    /// Tickets finished since at the target's level that have the measure recorded.
    pub samples: u64,
    /// [`MIN_SAMPLES`].
    pub minimum: u64,
    /// The verdict.
    pub verdict: Verdict,
}

/// One improvement round: the `flow-round/2` record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Round {
    /// `flow-round/2`.
    pub format: String,
    /// The program.
    pub program: String,
    /// 1 for the first, else the previous number plus 1.
    pub number: u64,
    /// RFC 3339 time of the round.
    pub at: String,
    /// The previous stored round's number; absent for the first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_round: Option<u64>,
    /// Measures by risk level.
    pub measures: Vec<RiskRow>,
    /// The longest waits.
    pub logjams: Vec<Logjam>,
    /// Batches re-planned since the previous round.
    pub replanned: Vec<Replan>,
    /// Proposals to change a rule.
    pub rule_changes: Vec<RuleChange>,
    /// The intervention made at this round, if any.
    #[serde(default)]
    pub interventions: Vec<Intervention>,
    /// Live stalls from the factory fold at this wake.
    #[serde(default)]
    pub stalls: Vec<Stall>,
    /// Earlier items and what became of them.
    pub effects: Vec<Effect>,
    /// Says whether there was an earlier round to check.
    pub effects_note: String,
    /// The plan's batches now.
    pub plan: Vec<BatchSnapshot>,
    /// The tickets finished now.
    pub finished_tickets: Vec<String>,
    /// Sources named and not read.
    pub unavailable: Vec<Unavailable>,
}

struct Item<'a> {
    id: &'a str,
    kind: ItemKind,
    target: &'a Target,
    /// The fall in the mean the item must bring to count as helping; any fall when absent.
    expected_fall: Option<f64>,
}

impl Round {
    /// Refuses a round carrying a proposal with no evidence.
    ///
    /// # Errors
    ///
    /// [`FlowCode::Log`] naming the proposal.
    pub fn validate(&self) -> Result<(), FlowError> {
        self.rule_changes.iter().try_for_each(RuleChange::validate)
    }

    fn items(&self) -> impl Iterator<Item = Item<'_>> {
        let rules = self.rule_changes.iter().map(|r| Item {
            id: &r.id,
            kind: ItemKind::RuleChange,
            target: &r.target,
            expected_fall: None,
        });
        let plans = self.replanned.iter().map(|r| Item {
            id: &r.id,
            kind: ItemKind::Replan,
            target: &r.target,
            expected_fall: None,
        });
        let interventions = self.interventions.iter().map(|i| Item {
            id: &i.id,
            kind: ItemKind::Intervention,
            target: &i.target,
            expected_fall: Some(i.expected_fall),
        });
        rules.chain(plans).chain(interventions)
    }

    /// Adds the intervention `args` names, its baseline read from this round's measures.
    ///
    /// # Errors
    ///
    /// The intervention is incomplete or its expected fall is not above zero.
    pub fn intervene(&mut self, args: &InterventionArgs) -> Result<(), FlowError> {
        self.interventions
            .extend(Intervention::new(self.number, args, &self.measures)?);
        Ok(())
    }
}

fn level_of(line: &TicketLine) -> String {
    match &line.risk {
        Figure::Recorded { value } => value.clone(),
        Figure::NotRecorded { .. } => NOT_RECORDED_LEVEL.to_owned(),
    }
}

fn mean(lines: &[&TicketLine], measure: MeasureName) -> Figure<Mean> {
    let values: Vec<f64> = lines.iter().filter_map(|l| measure.of(l)).collect();
    if values.is_empty() {
        return Figure::missing(format!(
            "no finished ticket has {} recorded",
            measure.label()
        ));
    }
    let samples = values.len() as u64;
    Figure::Recorded {
        value: Mean {
            samples,
            mean: values.iter().sum::<f64>() / values.len() as f64,
        },
    }
}

fn recorded(figure: &Figure<Mean>) -> Option<&Mean> {
    match figure {
        Figure::Recorded { value } => Some(value),
        Figure::NotRecorded { .. } => None,
    }
}

/// A ticket is finished when the plan holds its change in a final state, or its stays reach one:
/// a change merged outside the plan stays Planned there, because the lifecycle declares no move
/// from Planned that a merge makes.
#[implements("FR-087-AC-7")]
fn finished(plan: &Plan, line: &TicketLine) -> bool {
    line.ended
        || plan
            .change(&line.ticket)
            .is_some_and(|change| change.status.ended)
}

fn rows(
    plan: &Plan,
    lines: &BTreeMap<&str, &TicketLine>,
    previous: Option<&Round>,
) -> Vec<RiskRow> {
    let levels: BTreeSet<String> = lines.values().map(|l| level_of(l)).collect();
    levels
        .into_iter()
        .map(|level| {
            let done: Vec<&TicketLine> = lines
                .values()
                .copied()
                .filter(|l| level_of(l) == level && finished(plan, l))
                .collect();
            let before = previous.and_then(|p| p.measures.iter().find(|r| r.level == level));
            let measured = |measure: MeasureName| {
                let figure = mean(&done, measure);
                let delta = before
                    .and_then(|row| recorded(&row.measured(measure).figure))
                    .zip(recorded(&figure))
                    .map(|(was, now)| now.mean - was.mean);
                Measured { figure, delta }
            };
            RiskRow {
                finished: done.len() as u64,
                time_seconds: measured(MeasureName::TimeSeconds),
                builds: measured(MeasureName::Builds),
                review_rounds: measured(MeasureName::ReviewRounds),
                findings: measured(MeasureName::Findings),
                level,
            }
        })
        .collect()
}

fn logjams(lines: &BTreeMap<&str, &TicketLine>) -> Vec<Logjam> {
    let mut found: Vec<Logjam> = lines
        .values()
        .filter_map(|line| match &line.work_wait {
            Figure::Recorded { value } => Some((line, value)),
            Figure::NotRecorded { .. } => None,
        })
        .flat_map(|(line, split)| {
            split
                .stages
                .iter()
                .filter(|stage| stage.kind == Kind::Waiting && stage.seconds > 0)
                .map(|stage| Logjam {
                    ticket: line.ticket.clone(),
                    state: stage.stage.clone(),
                    waiting_seconds: stage.seconds,
                })
        })
        .collect();
    found.sort_by(|a, b| {
        b.waiting_seconds
            .cmp(&a.waiting_seconds)
            .then_with(|| a.ticket.cmp(&b.ticket))
            .then_with(|| a.state.cmp(&b.state))
    });
    found.truncate(LOGJAM_LIMIT);
    found
}

fn dominant_level(members: &[String], lines: &BTreeMap<&str, &TicketLine>) -> String {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for line in members.iter().filter_map(|m| lines.get(m.as_str())) {
        *counts.entry(level_of(line)).or_default() += 1;
    }
    let mut best: Option<(String, usize)> = None;
    for (level, count) in counts {
        if best.as_ref().is_none_or(|(_, top)| count > *top) {
            best = Some((level, count));
        }
    }
    best.map_or_else(|| NOT_RECORDED_LEVEL.to_owned(), |(level, _)| level)
}

fn snapshot(plan: &Plan, lines: &BTreeMap<&str, &TicketLine>) -> Vec<BatchSnapshot> {
    plan.batches
        .iter()
        .map(|batch| BatchSnapshot {
            name: batch.name.clone(),
            state: batch.status.state.clone(),
            members: batch.members.clone(),
            level: dominant_level(&batch.members, lines),
        })
        .collect()
}

fn baseline(rows: &[RiskRow], measure: MeasureName, level: &str) -> Figure<Mean> {
    rows.iter().find(|r| r.level == level).map_or_else(
        || Figure::missing(format!("no ticket at risk level {level}")),
        |row| row.measured(measure).figure.clone(),
    )
}

fn replans(
    number: u64,
    now: &[BatchSnapshot],
    before: &[BatchSnapshot],
    rows: &[RiskRow],
) -> Vec<Replan> {
    let target = |level: &str| Target {
        measure: MeasureName::TimeSeconds,
        risk_level: level.to_owned(),
        baseline: baseline(rows, MeasureName::TimeSeconds, level),
    };
    let make = |batch: &BatchSnapshot, change, detail: String| Replan {
        id: format!("r{number}-replan-{}", batch.name),
        batch: batch.name.clone(),
        change,
        detail,
        target: target(&batch.level),
    };
    let mut found = Vec::new();
    for batch in now {
        match before.iter().find(|b| b.name == batch.name) {
            None => found.push(make(batch, ReplanKind::Added, "new batch".to_owned())),
            Some(was) if was.state != batch.state || was.members != batch.members => {
                let mut parts = Vec::new();
                if was.state != batch.state {
                    parts.push(format!("state {} to {}", was.state, batch.state));
                }
                if was.members != batch.members {
                    parts.push(format!(
                        "members {} to {}",
                        was.members.join(","),
                        batch.members.join(",")
                    ));
                }
                found.push(make(batch, ReplanKind::Changed, parts.join("; ")));
            }
            Some(_) => {}
        }
    }
    for was in before
        .iter()
        .filter(|b| !now.iter().any(|n| n.name == b.name))
    {
        found.push(make(was, ReplanKind::Removed, "batch gone".to_owned()));
    }
    found
}

fn max_row(rows: &[RiskRow], measure: MeasureName) -> Option<(&RiskRow, f64)> {
    rows.iter()
        .filter_map(|r| recorded(&r.measured(measure).figure).map(|m| (r, m.mean)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
}

fn proposals(
    number: u64,
    rows: &[RiskRow],
    logjams: &[Logjam],
) -> Result<Vec<RuleChange>, FlowError> {
    let mut found = Vec::new();
    let id = |found: &Vec<RuleChange>| format!("r{number}-rule-{}", found.len() + 1);
    let target = |measure, level: &str| Target {
        measure,
        risk_level: level.to_owned(),
        baseline: baseline(rows, measure, level),
    };
    if let (Some(jam), Some((row, mean))) =
        (logjams.first(), max_row(rows, MeasureName::TimeSeconds))
    {
        found.push(RuleChange::new(
            id(&found),
            format!("wait in state {}", jam.state),
            format!(
                "shorten or give an owner to the wait in {}: {} waited {} there",
                jam.state,
                jam.ticket,
                duration(jam.waiting_seconds)
            ),
            vec![
                Evidence {
                    measure: format!("logjam waiting_seconds {} {}", jam.ticket, jam.state),
                    value: jam.waiting_seconds as f64,
                },
                Evidence {
                    measure: format!("time_seconds mean at {}", row.level),
                    value: mean,
                },
            ],
            target(MeasureName::TimeSeconds, &row.level),
        )?);
    }
    if let Some((row, rounds)) = max_row(rows, MeasureName::ReviewRounds)
        && rounds >= REVIEW_ROUNDS_FLAG
    {
        let mut evidence = vec![Evidence {
            measure: format!("review_rounds mean at {}", row.level),
            value: rounds,
        }];
        if let Some(findings) = recorded(&row.findings.figure) {
            evidence.push(Evidence {
                measure: format!("findings mean at {}", row.level),
                value: findings.mean,
            });
        }
        found.push(RuleChange::new(
            id(&found),
            format!("review at risk level {}", row.level),
            format!(
                "tighten what a change at risk level {} must show before review: it takes {rounds:.1} rounds on average",
                row.level
            ),
            evidence,
            target(MeasureName::ReviewRounds, &row.level),
        )?);
    }
    Ok(found)
}

fn resolved(history: &[Round], from: u64, item: &str) -> bool {
    history.iter().filter(|r| r.number > from).any(|r| {
        r.effects
            .iter()
            .any(|e| e.item == item && e.verdict != Verdict::NotYetMeasurable)
    })
}

#[implements("FR-087-AC-10")]
fn effects(plan: &Plan, history: &[Round], lines: &BTreeMap<&str, &TicketLine>) -> Vec<Effect> {
    let mut found = Vec::new();
    for round in history {
        let seen: BTreeSet<&str> = round.finished_tickets.iter().map(String::as_str).collect();
        for item in round
            .items()
            .filter(|i| !resolved(history, round.number, i.id))
        {
            let fresh: Vec<&TicketLine> = lines
                .values()
                .copied()
                .filter(|l| {
                    finished(plan, l)
                        && !seen.contains(l.ticket.as_str())
                        && level_of(l) == item.target.risk_level
                })
                .collect();
            let now = mean(&fresh, item.target.measure);
            let samples = recorded(&now).map_or(0, |new| new.samples);
            let verdict = match (recorded(&item.target.baseline), recorded(&now)) {
                (None, _) => Verdict::NoBaseline,
                (Some(base), Some(new)) if new.samples >= MIN_SAMPLES => {
                    let helped = match item.expected_fall {
                        Some(fall) => base.mean - new.mean >= fall,
                        None => new.mean < base.mean,
                    };
                    if helped {
                        Verdict::Helped
                    } else {
                        Verdict::DidNot
                    }
                }
                _ => Verdict::NotYetMeasurable,
            };
            found.push(Effect {
                item: item.id.to_owned(),
                from_round: round.number,
                kind: item.kind,
                target: item.target.clone(),
                now,
                samples,
                minimum: MIN_SAMPLES,
                verdict,
            });
        }
    }
    found
}

/// The round of `program` now: `report` is the batch report over all its batches, `history` the
/// stored rounds oldest first, `now` Unix seconds.
///
/// # Errors
///
/// A proposal was made without evidence.
#[implements("FR-087-AC-1", "FR-087-AC-2", "FR-087-AC-5", "FR-092-AC-7")]
pub fn compute(
    program: &str,
    plan: &Plan,
    report: &batch_report::Report,
    history: &[Round],
    now: i64,
) -> Result<Round, FlowError> {
    let lines: BTreeMap<&str, &TicketLine> = report
        .batches
        .iter()
        .flat_map(|batch| &batch.tickets)
        .map(|line| (line.ticket.as_str(), line))
        .collect();
    let previous = history.last();
    let number = previous.map_or(1, |p| p.number.saturating_add(1));
    let measures = rows(plan, &lines, previous);
    let logjams = logjams(&lines);
    let current = snapshot(plan, &lines);
    let replanned =
        previous.map_or_else(Vec::new, |p| replans(number, &current, &p.plan, &measures));
    let rule_changes = proposals(number, &measures, &logjams)?;
    let effects = effects(plan, history, &lines);
    let effects_note = match previous {
        None => "first round: there is no earlier round, so every effect is not yet measurable"
            .to_owned(),
        Some(p) => format!(
            "{} earlier items checked against round {} and before",
            effects.len(),
            p.number
        ),
    };
    let finished_tickets = lines
        .values()
        .filter(|l| finished(plan, l))
        .map(|l| l.ticket.clone())
        .collect();
    let round = Round {
        format: "flow-round/2".to_owned(),
        program: program.to_owned(),
        number,
        at: time_text(now),
        previous_round: previous.map(|p| p.number),
        measures,
        logjams,
        replanned,
        rule_changes,
        interventions: Vec::new(),
        stalls: Vec::new(),
        effects,
        effects_note,
        plan: current,
        finished_tickets,
        unavailable: report.unavailable.clone(),
    };
    round.validate()?;
    Ok(round)
}

fn figure_text(figure: &Figure<Mean>) -> String {
    match figure {
        Figure::Recorded { value } => format!("{:.1} (over {})", value.mean, value.samples),
        Figure::NotRecorded { reason } => format!("not recorded ({reason})"),
    }
}

fn measured_text(measured: &Measured) -> String {
    match measured.delta {
        Some(delta) => format!("{} change {delta:+.1}", figure_text(&measured.figure)),
        None => figure_text(&measured.figure),
    }
}

impl Round {
    fn render_text(&self) -> String {
        let mut lines = vec![format!(
            "round {} of {} at {}",
            self.number, self.program, self.at
        )];
        for row in &self.measures {
            lines.push(format!("risk {}: {} finished", row.level, row.finished));
            for measure in MeasureName::ALL {
                lines.push(format!(
                    "  {}: {}",
                    measure.label(),
                    measured_text(row.measured(measure))
                ));
            }
        }
        for jam in &self.logjams {
            lines.push(format!(
                "logjam {} in {}: waited {}",
                jam.ticket,
                jam.state,
                duration(jam.waiting_seconds)
            ));
        }
        for replan in &self.replanned {
            lines.push(format!(
                "re-planned {} ({:?}): {}",
                replan.batch, replan.change, replan.detail
            ));
        }
        for rule in &self.rule_changes {
            lines.push(format!("proposal {}: {}", rule.id, rule.proposal));
            for e in &rule.evidence {
                lines.push(format!("  evidence {}: {}", e.measure, e.value));
            }
        }
        for i in &self.interventions {
            lines.push(format!(
                "intervention {}: {} (owner {}); {} at {} from {}, expected fall {}",
                i.id,
                i.action,
                i.owner,
                i.target.measure.label(),
                i.target.risk_level,
                figure_text(&i.target.baseline),
                i.expected_fall
            ));
        }
        lines.push(format!("effects: {}", self.effects_note));
        for effect in &self.effects {
            let verdict = match effect.verdict {
                Verdict::NotYetMeasurable => "insufficient evidence".to_owned(),
                other => format!("{other:?}"),
            };
            lines.push(format!(
                "  {} (round {}): {verdict}, {} of {} tickets since",
                effect.item, effect.from_round, effect.samples, effect.minimum
            ));
        }
        for source in &self.unavailable {
            lines.push(format!("NOT READ {}: {}", source.source, source.reason));
        }
        lines.join("\n")
    }
}

/// Appends `round` to the store when `record` is set; otherwise writes nothing.
///
/// # Errors
///
/// The round carries a proposal with no evidence, or the store cannot be written.
fn save(store: &std::path::Path, record: bool, round: &Round) -> Result<(), FlowError> {
    if record {
        store::append(store, round)?;
    }
    Ok(())
}

/// A text key of the `[flow]` table of `config`, with `{program}` replaced.
fn declared(
    config: Option<&toml::Value>,
    key: &str,
    program: &str,
) -> Result<Option<PathBuf>, FlowError> {
    let Some(value) = config.and_then(|config| config.get("flow")?.get(key)) else {
        return Ok(None);
    };
    value
        .as_str()
        .map(|text| Some(PathBuf::from(text.replace("{program}", program))))
        .ok_or_else(|| {
            FlowError::new(
                FlowCode::Pack,
                format!("[flow] {key} in the configuration file must be a file name"),
            )
        })
}

/// The `[flow]` key `key` as file names: one text or a list of them, with `{program}` replaced.
/// Empty when the key is absent.
fn declared_list(
    config: Option<&toml::Value>,
    key: &str,
    program: &str,
) -> Result<Vec<PathBuf>, FlowError> {
    let Some(value) = config.and_then(|config| config.get("flow")?.get(key)) else {
        return Ok(Vec::new());
    };
    let bad = || {
        FlowError::new(
            FlowCode::Pack,
            format!("[flow] {key} in the configuration file must be a file name or a list of them"),
        )
    };
    let path = |value: &toml::Value| {
        value
            .as_str()
            .map(|text| PathBuf::from(text.replace("{program}", program)))
            .ok_or_else(bad)
    };
    match value.as_array() {
        Some(list) => list.iter().map(path).collect(),
        None => path(value).map(|path| vec![path]),
    }
}

/// `sources` with each one the caller left out filled in, so a scheduled round reads the same
/// figures a hand-run one does: the flag, else the `[flow]` key of the configuration file
/// (`log`, `builds`, `tokens`, and `pack` for the change pack; `{program}` in a value is the
/// program), else for `builds` and `tokens` where ix-build and ix-team-exporter write them.
///
/// # Errors
///
/// A `[flow]` key is not text.
#[implements("FR-087-AC-8")]
pub(super) fn with_defaults(
    mut sources: SourceArgs,
    program: &str,
    config: Option<&toml::Value>,
    home: Option<&Path>,
) -> Result<SourceArgs, FlowError> {
    let under = |tail: &str| home.map(|home| home.join(tail));
    if sources.log.is_none() {
        sources.log = declared(config, "log", program)?;
    }
    if sources.builds.is_empty() {
        sources.builds = declared_list(config, "builds", program)?;
        if sources.builds.is_empty() {
            sources
                .builds
                .extend(under(".ix/ix-build/state/builds.jsonl"));
        }
    }
    if sources.tokens.is_empty() {
        sources.tokens = declared_list(config, "tokens", program)?;
        if sources.tokens.is_empty() {
            sources
                .tokens
                .extend(under(".local/state/ix-team-exporter/session-cost.json"));
        }
    }
    if sources.change_pack.is_none() {
        sources.change_pack = declared(config, "pack", program)?;
    }
    Ok(sources)
}

/// `sources` for `flow ticket-report` and `flow batch-report`: as `with_defaults` fills them, but a
/// default location that holds no file is left out rather than reported unread, so a host that
/// keeps no records still exits 0. The `[flow]` keys fill only when a program is known, since
/// their `{program}` placeholder has no value otherwise.
///
/// # Errors
///
/// A `[flow]` key is not text.
#[implements("FR-084-AC-6")]
pub(super) fn report_sources(
    flags: SourceArgs,
    program: Option<&str>,
) -> Result<SourceArgs, FlowError> {
    let config = match program {
        Some(_) => super::declared_config()?,
        None => None,
    };
    report_sources_in(
        flags,
        program,
        config.as_ref(),
        std::env::home_dir().as_deref(),
    )
}

/// `report_sources` with the configuration and home directory given.
fn report_sources_in(
    flags: SourceArgs,
    program: Option<&str>,
    config: Option<&toml::Value>,
    home: Option<&Path>,
) -> Result<SourceArgs, FlowError> {
    let default_builds = home.map(|home| home.join(".ix/ix-build/state/builds.jsonl"));
    let default_tokens =
        home.map(|home| home.join(".local/state/ix-team-exporter/session-cost.json"));
    let mut sources = with_defaults(flags, program.unwrap_or_default(), config, home)?;
    sources
        .builds
        .retain(|path| Some(path) != default_builds.as_ref() || path.exists());
    sources
        .tokens
        .retain(|path| Some(path) != default_tokens.as_ref() || path.exists());
    Ok(sources)
}

/// The records of the hosts `[flow] hosts` lists, fetched and added to the `builds` and `tokens`
/// the caller did not name by flag. Returns the records that could not be fetched.
///
/// # Errors
///
/// `[flow] hosts` is not a list of plain host names, or the cache cannot be written.
#[implements("FR-087-AC-9")]
fn add_host_files(
    sources: &mut SourceArgs,
    flags: &SourceArgs,
    config: Option<&toml::Value>,
    home: Option<&Path>,
    fetch: &super::hosts::Fetch<'_>,
) -> Result<Vec<Unavailable>, FlowError> {
    add_host_files_in("hosts", sources, flags, config, home, fetch)
}

/// [`add_host_files`] with the directory under `~/.cache/ix-board` the files are kept in, so that
/// two commands that run at one time do not write each other's files.
///
/// # Errors
///
/// As [`add_host_files`].
pub(super) fn add_host_files_in(
    cache: &str,
    sources: &mut SourceArgs,
    flags: &SourceArgs,
    config: Option<&toml::Value>,
    home: Option<&Path>,
    fetch: &super::hosts::Fetch<'_>,
) -> Result<Vec<Unavailable>, FlowError> {
    let hosts: Vec<String> = declared_list(config, "hosts", "")?
        .iter()
        .map(|host| host.to_string_lossy().into_owned())
        .collect();
    let (Some(home), false) = (home, hosts.is_empty()) else {
        return Ok(Vec::new());
    };
    // Both kinds named by flag: nothing fetched would be used, so no host is asked.
    if !flags.builds.is_empty() && !flags.tokens.is_empty() {
        return Ok(Vec::new());
    }
    let cache = home.join(".cache/ix-board").join(cache);
    let gathered = super::hosts::gather(&hosts, &cache, fetch, &mut |note| {
        eprintln!("host records: {note}")
    })?;
    let mut gaps = gathered.gaps;
    if flags.builds.is_empty() {
        sources.builds.extend(gathered.builds);
    } else {
        gaps.retain(|gap| gap.source != super::BUILD_RECORDS);
    }
    if flags.tokens.is_empty() {
        sources.tokens.extend(gathered.tokens);
    } else {
        gaps.retain(|gap| gap.source != super::TOKEN_RECORDS);
    }
    Ok(gaps)
}

/// Builds the round, prints it and, with `--record`, appends it to the store; false when a source
/// named was not read.
///
/// # Errors
///
/// The program is unknown, a batch figure's source is malformed, or the store cannot be read or
/// written.
#[implements("FR-084-AC-7")]
#[implements("FR-092-AC-5", "FR-092-AC-7")]
pub(super) fn run(args: &RoundArgs, json: bool) -> Result<bool, FlowError> {
    let program = resolve_program(&args.program)?;
    let plan = &program.scope().plan;
    let history = store::read(&args.store, &args.program)?;
    if args.record
        && let Some(last) = history.last()
    {
        append_round(&args.program, last)?;
    }
    // A round reads the tracker always: the pull requests of a ticket and its review records are
    // what its risk figures are made of.
    let config = super::declared_config()?;
    let home = std::env::home_dir();
    let mut sources = SourceArgs {
        reviews: true,
        ..with_defaults(
            args.sources.clone(),
            &args.program,
            config.as_ref(),
            home.as_deref(),
        )?
    };
    add_host_files(
        &mut sources,
        &args.sources,
        config.as_ref(),
        home.as_deref(),
        &super::hosts::ssh_cat,
    )?;
    let change_pack = sources.change_pack.clone();
    let report = batch_report::report_of(
        &BatchReportArgs {
            program: args.program.clone(),
            batches: Vec::new(),
            sources,
        },
        plan,
    )?;
    let now = crate::work_scope::now_ms().div_euclid(1000);
    let mut round = compute(&args.program, plan, &report, &history, now)?;
    round.intervene(&args.intervention)?;
    round.stalls = crate::factory::cli::round_stalls(
        &args.program,
        plan,
        change_pack,
        now.saturating_mul(1000),
    )
    .map_err(|error| FlowError::new(FlowCode::Pack, error))?;
    save(&args.store, args.record, &round)?;
    if args.record {
        append_round(&args.program, &round)?;
        if args.intervention.intervene.is_some() {
            let report = crate::plan::authority::outcomes::advance_declared(
                &args.program,
                crate::plan::authority::outcomes::Machine::Improvement,
            )
            .map_err(|error| {
                FlowError::new(FlowCode::Log, format!("Intervention held ({error:?})"))
            })?;
            eprintln!("{report}");
        }
    }
    print(&round, round.render_text(), json);
    Ok(round.unavailable.is_empty())
}

#[implements("FR-092-AC-5", "FR-092-AC-6")]
#[cfg(test)]
fn intervention_events(
    program: &str,
    round: &Round,
    previous: Option<&Round>,
) -> Result<(ProgramId, Timestamp, Vec<NewEvent>), FlowError> {
    let program_id = ProgramId::new(program)
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let at = Timestamp::parse(&round.at)
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let round_number = u32::try_from(round.number)
        .map_err(|_| FlowError::new(FlowCode::Log, "round number exceeds event range"))?;
    let round_id = format!("{program}:r{}", round.number);
    let mut events = vec![NewEvent {
        id: EventId::round_recorded(&round_id)
            .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?,
        host: None,
        subject: Subject::Program(program_id.clone()),
        related: Vec::new(),
        event_time: Some(at),
        time_quality: TimeQuality::Exact,
        payload: Payload::FactoryRoundRecorded(crate::factory::event::RoundRecorded {
            round: round_number,
        }),
    }];
    for intervention in &round.interventions {
        let id = InterventionId::new(intervention.id.clone())
            .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
        let already_stored = previous.is_some_and(|previous| {
            previous
                .interventions
                .iter()
                .any(|old| old.id == intervention.id)
        });
        if !already_stored {
            events.push(NewEvent {
                id: EventId::intervention_applied(&id)
                    .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?,
                host: None,
                subject: Subject::Intervention(id.clone()),
                related: Vec::new(),
                event_time: Some(at),
                time_quality: TimeQuality::Exact,
                payload: Payload::FactoryInterventionApplied(
                    crate::factory::event::InterventionApplied {
                        round: round_number,
                        baseline_recorded: matches!(
                            &intervention.target.baseline,
                            Figure::Recorded { .. }
                        ),
                    },
                ),
            });
        }
    }
    for effect in &round.effects {
        if effect.kind != ItemKind::Intervention || effect.verdict == Verdict::NoBaseline {
            continue;
        }
        let id = InterventionId::new(effect.item.clone())
            .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
        let verdict = match effect.verdict {
            Verdict::Helped => InterventionVerdict::Helped,
            Verdict::DidNot => InterventionVerdict::DidNot,
            Verdict::NotYetMeasurable => InterventionVerdict::NotYetMeasurable,
            Verdict::NoBaseline => continue,
        };
        let source_id = EventId::intervention_outcome(&id, &format!("r{}", round.number))
            .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
        events.push(NewEvent {
            id: source_id,
            host: None,
            subject: Subject::Intervention(id),
            related: Vec::new(),
            event_time: Some(at),
            time_quality: TimeQuality::Exact,
            payload: Payload::FactoryInterventionOutcome(
                crate::factory::event::InterventionOutcome {
                    round: round_number,
                    verdict,
                },
            ),
        });
    }
    Ok((program_id, at, events))
}

fn append_round(program: &str, round: &Round) -> Result<(), FlowError> {
    let mut store = crate::program_registry::connect()
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    crate::program_registry::fetch(&mut store, program)
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let program_id = ProgramId::new(program)
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let at = Timestamp::parse(&round.at)
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let number = u32::try_from(round.number)
        .map_err(|_| FlowError::new(FlowCode::Log, "round number exceeds event range"))?;
    let fact = NewEvent {
        id: EventId::round_recorded(&format!("{program}:r{}", round.number))
            .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?,
        host: None,
        subject: Subject::Program(program_id.clone()),
        related: Vec::new(),
        event_time: Some(at),
        time_quality: TimeQuality::Exact,
        payload: Payload::FactoryRoundRecorded(crate::factory::event::RoundRecorded {
            round: number,
        }),
    };
    append_round_facts(&mut store, program, round, &program_id, vec![fact])
}

/// Persist a round before publishing its intervention events. A retry uses the saved round and
/// the event store's idempotency key, so a failed append can safely be retried from history.
#[cfg(test)]
fn save_and_append_intervention_events(
    path: &Path,
    record: bool,
    program: &str,
    round: &Round,
    previous: Option<&Round>,
    event_store: Option<&mut dyn crate::program_store::ProgramStore>,
) -> Result<(), FlowError> {
    save(path, record, round)?;
    if record {
        let event_store = event_store.ok_or_else(|| {
            FlowError::new(FlowCode::Log, "recording intervention events needs a store")
        })?;
        append_intervention_events_to(event_store, program, round, previous)?;
    }
    Ok(())
}

#[cfg(test)]
fn append_intervention_events_to(
    store: &mut dyn crate::program_store::ProgramStore,
    program: &str,
    round: &Round,
    previous: Option<&Round>,
) -> Result<(), FlowError> {
    let (program_id, _, events) = intervention_events(program, round, previous)?;
    append_round_facts(store, program, round, &program_id, events)
}

fn append_round_facts(
    store: &mut dyn crate::program_store::ProgramStore,
    program: &str,
    round: &Round,
    program_id: &ProgramId,
    events: Vec<NewEvent>,
) -> Result<(), FlowError> {
    let body = serde_json::to_string(round)
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    store
        .put_flow_round(program, round.number, &round.at, &body)
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let observed = Timestamp::from_millis(crate::work_scope::now_ms())
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    let appended = FactoryLog::new(store, program_id)
        .append(events, observed)
        .map_err(|error| FlowError::new(FlowCode::Log, error.to_string()))?;
    if !appended.conflicts.is_empty() || !appended.refused.is_empty() {
        return Err(FlowError::new(
            FlowCode::Log,
            format!("factory log refused round events: {appended:?}"),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
