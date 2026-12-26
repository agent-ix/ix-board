// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The rule packs of the three kinds and the limit check. A limit is a rule of the pack, run by
//! its evaluator; ix-board only supplies the facts.

use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::Args;
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::document::{Kind, Status};
use super::lifecycle::Lifecycle;
use super::observe::Observations;
use super::{PlanCode, PlanError};
use crate::flow::FlowError;
use crate::flow::fsl::{Evaluation, Evaluator, Job, Verdict};
use crate::flow::pack::{FactValue, Pack};

/// Where the packs and the evaluator are.
#[derive(Args, Clone, Debug)]
pub struct PackDirs {
    /// Rule pack directory of changes.
    #[arg(
        long,
        global = true,
        value_name = "DIR",
        env = "IX_BOARD_PLAN_CHANGE_PACK"
    )]
    pub change_pack: Option<PathBuf>,
    /// Rule pack directory of batches.
    #[arg(
        long,
        global = true,
        value_name = "DIR",
        env = "IX_BOARD_PLAN_BATCH_PACK"
    )]
    pub batch_pack: Option<PathBuf>,
    /// Rule pack directory of landing groups.
    #[arg(
        long,
        global = true,
        value_name = "DIR",
        env = "IX_BOARD_PLAN_LANDING_PACK"
    )]
    pub landing_pack: Option<PathBuf>,
    /// The fsl binary that checks the limits: a path, or a name on PATH.
    #[arg(
        long,
        global = true,
        value_name = "PATH",
        env = "IX_BOARD_FSL",
        default_value = "fsl"
    )]
    pub fsl: PathBuf,
}

/// Runs pack rules on facts.
pub trait RuleRunner {
    /// Answers every job, in order.
    ///
    /// # Errors
    ///
    /// The evaluator cannot be run or gave no answer.
    fn run(&self, pack: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError>;
}

/// The `fsl` binary, opened when a rule is run.
#[derive(Clone, Debug)]
pub struct Fsl(pub PathBuf);

impl RuleRunner for Fsl {
    fn run(&self, pack: &Pack, jobs: &[Job<'_>]) -> Result<Vec<Evaluation>, FlowError> {
        Evaluator::open(&self.0)?.run_all(pack, jobs)
    }
}

/// The pack of one kind with its lifecycle.
#[derive(Clone, Debug)]
pub struct KindRules {
    /// The pack.
    pub pack: Pack,
    /// The lifecycle it names.
    pub lifecycle: Lifecycle,
}

/// A limit rule that could not be told.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Untold {
    /// The container it was run for.
    pub item: String,
    /// The rule's clause.
    pub rule: String,
    /// The facts the plan does not supply.
    pub missing: Vec<String>,
}

/// The packs a command has, and what runs their rules.
pub struct Rules {
    kinds: BTreeMap<Kind, KindRules>,
    runner: Box<dyn RuleRunner>,
    observations: Option<Box<dyn Observations>>,
}

impl Rules {
    /// Loads every pack that is named.
    ///
    /// # Errors
    ///
    /// A named pack or its lifecycle is missing or malformed.
    #[implements("FR-075-AC-4")]
    pub fn load(dirs: &PackDirs, runner: Box<dyn RuleRunner>) -> Result<Self, PlanError> {
        let mut kinds = BTreeMap::new();
        for (kind, dir) in [
            (Kind::Change, &dirs.change_pack),
            (Kind::Batch, &dirs.batch_pack),
            (Kind::LandingGroup, &dirs.landing_pack),
        ] {
            if let Some(dir) = dir {
                let pack = Pack::load(dir)?;
                let lifecycle = Lifecycle::load(&pack)?;
                kinds.insert(kind, KindRules { pack, lifecycle });
            }
        }
        Ok(Self::from_kinds(kinds, runner))
    }

    /// Use the very lifecycles whose cases and triggers were checked before a replay.
    pub(crate) fn from_kinds(
        kinds: BTreeMap<Kind, KindRules>,
        runner: Box<dyn RuleRunner>,
    ) -> Self {
        Self {
            kinds,
            runner,
            observations: None,
        }
    }

    /// Names where facts outside the plan are read. Without it a fact that needs one is missing.
    #[must_use]
    pub fn with_observations(mut self, observations: Box<dyn Observations>) -> Self {
        self.observations = Some(observations);
        self
    }

    /// The source of facts outside the plan, when there is one.
    #[must_use]
    pub fn observations(&self) -> Option<&dyn Observations> {
        self.observations.as_deref()
    }

    /// The pack of `kind`.
    ///
    /// # Errors
    ///
    /// None was named.
    #[implements("FR-075-AC-4")]
    pub fn of(&self, kind: Kind) -> Result<&KindRules, PlanError> {
        self.kinds.get(&kind).ok_or_else(|| {
            let (flag, variable) = match kind {
                Kind::Change => ("--change-pack", "IX_BOARD_PLAN_CHANGE_PACK"),
                Kind::Batch => ("--batch-pack", "IX_BOARD_PLAN_BATCH_PACK"),
                Kind::LandingGroup => ("--landing-pack", "IX_BOARD_PLAN_LANDING_PACK"),
            };
            PlanError::new(
                PlanCode::Rules,
                format!(
                    "no rule pack for a {}: name its directory with {flag} or {variable}",
                    kind.as_str()
                ),
            )
        })
    }

    /// The lifecycle of an item of `kind` with this status.
    ///
    /// # Errors
    ///
    /// No pack is named, or the item has another lifecycle or a state it does not list.
    #[implements("FR-075-AC-4")]
    pub fn lifecycle(
        &self,
        kind: Kind,
        id: &str,
        status: &Status,
    ) -> Result<&Lifecycle, PlanError> {
        let lifecycle = &self.of(kind)?.lifecycle;
        if lifecycle.id != status.lifecycle {
            return Err(PlanError::new(
                PlanCode::Rules,
                format!(
                    "{id} follows lifecycle {}, but the pack of a {} is for {}",
                    status.lifecycle,
                    kind.as_str(),
                    lifecycle.id
                ),
            ));
        }
        if !lifecycle.states.contains(&status.state) {
            return Err(PlanError::new(
                PlanCode::Rules,
                format!(
                    "{id} is in state {}, which lifecycle {} does not list",
                    status.state, lifecycle.id
                ),
            ));
        }
        Ok(lifecycle)
    }

    /// Runs the rule `clause` of the pack of `kind` on the facts it reads out of `facts`. The
    /// names of the facts it needs and `facts` lacks come with the verdict.
    ///
    /// # Errors
    ///
    /// The pack has no such rule, or the evaluator gave no answer.
    pub(super) fn check_rule(
        &self,
        kind: Kind,
        clause: &str,
        facts: &BTreeMap<String, FactValue>,
    ) -> Result<(Verdict, Vec<String>), PlanError> {
        let pack = &self.of(kind)?.pack;
        let rule = pack
            .rules
            .iter()
            .find(|rule| rule.clause == clause)
            .ok_or_else(|| {
                PlanError::new(
                    PlanCode::Rules,
                    format!("rule pack {} has no rule {clause}", pack.dir.display()),
                )
            })?;
        let read = facts
            .iter()
            .filter(|(name, _)| rule.facts.contains_key(*name))
            .map(|(name, value)| (name.clone(), *value))
            .collect::<BTreeMap<_, _>>();
        let missing = rule
            .facts
            .keys()
            .filter(|fact| !read.contains_key(*fact))
            .cloned()
            .collect();
        let jobs = [Job { rule, facts: &read }];
        let answer = self.runner.run(pack, &jobs)?.into_iter().next();
        let verdict = answer.map_or(Verdict::CannotTell, |answer| answer.verdict);
        Ok((verdict, missing))
    }

    /// Runs the pack's limit rules on `facts` of `item`. Returns those that cannot be told.
    ///
    /// # Errors
    ///
    /// [`PlanCode::Limit`] for a broken one, naming its limit and source, or the evaluator gave
    /// no answer.
    #[implements("FR-075-AC-12")]
    pub(super) fn check_limits(
        &self,
        kind: Kind,
        item: &str,
        facts: &BTreeMap<String, FactValue>,
    ) -> Result<Vec<Untold>, PlanError> {
        let pack = &self.of(kind)?.pack;
        let jobs = pack
            .rules
            .iter()
            .filter(|rule| rule.limit.is_some())
            .map(|rule| Job { rule, facts })
            .collect::<Vec<_>>();
        if jobs.is_empty() {
            return Ok(Vec::new());
        }
        let answers = self.runner.run(pack, &jobs)?;
        let mut untold = Vec::new();
        for (job, answer) in jobs.iter().zip(answers) {
            match answer.verdict {
                Verdict::Holds => {}
                Verdict::Broken => {
                    let limit = pack
                        .limit(job.rule)
                        .map(|limit| format!("{} is {}", limit.name, limit.amount))
                        .unwrap_or_default();
                    return Err(PlanError::new(
                        PlanCode::Limit,
                        format!(
                            "{item} would break {}: {}. The limit {limit}, declared in {} and \
                             read from {}",
                            job.rule.clause,
                            job.rule.title,
                            pack.process,
                            pack.dir.display()
                        ),
                    ));
                }
                Verdict::CannotTell => untold.push(Untold {
                    item: item.to_owned(),
                    rule: job.rule.clause.clone(),
                    missing: job
                        .rule
                        .facts
                        .keys()
                        .filter(|fact| !facts.contains_key(*fact))
                        .cloned()
                        .collect(),
                }),
            }
        }
        Ok(untold)
    }
}
