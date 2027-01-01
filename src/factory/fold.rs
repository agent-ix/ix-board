// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The replay fold (FR-088): the events of a log folded, in time order, into the state of every
//! subject that has a lifecycle. Nothing here names a state, a move or a guard; each is read
//! from the lifecycle and the rule pack of the subject's kind.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::{
    error::{FactoryError, FactoryErrorCode},
    event::{
        BuildOutcome, BuildSubject, BuildSubjectKind, Event, EventId, Origin, Payload,
        ReviewVerdict,
    },
    model::{CommitId, EventKind, PullRequestRef, Source, Subject, Ticket, TimeQuality, Timestamp},
};
use crate::{
    flow::{
        FlowError,
        fsl::{Job, Verdict},
        pack::{FactValue, Operation, Rule, Trigger},
    },
    plan::{
        document::{Kind, Plan},
        handoff,
        lifecycle::Move,
        rules::{KindRules, RuleRunner},
    },
};

/// The fields of [`ReplayReport`], so that an unknown one is told from another mismatch.
const REPLAY_FIELDS: [&str; 10] = [
    "format",
    "program",
    "revision",
    "items",
    "moves",
    "no_moves",
    "late_events",
    "unapplied",
    "findings",
    "disagreements",
];

fn lifecycle_trigger(event: &Event) -> String {
    match event.kind() {
        EventKind::FactoryOperationForecastIssued => EventKind::FactoryForecastIssued.trigger(),
        kind => kind.trigger(),
    }
}

/// The format of the output of `factory replay`.
pub const REPLAY_FORMAT: &str = "factory-replay/1";

/// The kinds of subject that have a lifecycle.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FoldKind {
    /// A change.
    Change,
    /// A batch.
    Batch,
    /// A landing group.
    LandingGroup,
    /// A build.
    Build,
    /// A review.
    Review,
    /// A forecast.
    Forecast,
    /// An intervention.
    Intervention,
}

/// The pack and lifecycle of each kind of subject.
#[derive(Debug, Default)]
pub struct FoldRules {
    pub(super) kinds: BTreeMap<FoldKind, KindRules>,
}

impl FoldRules {
    /// Rules with no pack.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the pack of `kind`.
    #[must_use]
    pub fn with(mut self, kind: FoldKind, rules: KindRules) -> Self {
        self.kinds.insert(kind, rules);
        self
    }

    pub(super) fn of(&self, kind: FoldKind) -> Option<&KindRules> {
        self.kinds.get(&kind)
    }
}

/// What a replay reads besides the events.
pub struct Replay<'a> {
    /// The lifecycles and packs.
    pub rules: &'a FoldRules,
    /// The plan: which tickets a batch holds and which batches a group holds.
    pub plan: &'a Plan,
    /// The program the log belongs to.
    pub program: &'a str,
    /// The revision the plan is at. A plan event naming a later one never moved the plan.
    pub plan_revision: u64,
    /// Runs the rules a guard names.
    pub runner: &'a dyn RuleRunner,
}

/// Which events a replay takes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cut {
    /// Events whose `event_time` is not after this.
    pub at: Option<Timestamp>,
    /// Events the log had appended by this time; without it, all.
    pub known_at: Option<Timestamp>,
}

/// The identity of a subject with a lifecycle.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ItemKey {
    /// Its kind.
    pub kind: FoldKind,
    /// Its id.
    pub id: String,
}

fn key(kind: FoldKind, id: &str) -> ItemKey {
    ItemKey {
        kind,
        id: id.to_owned(),
    }
}

/// One stay in a state.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Stay {
    /// The state.
    pub state: String,
    /// When it was entered; null for the starting state and for an event with no time.
    pub entered: Option<Timestamp>,
    /// When it was left; null while the stay is open.
    pub left: Option<Timestamp>,
    /// Whole seconds of a closed stay whose both times are known and that is not incomplete;
    /// the only figure a duration sample may take.
    pub seconds: Option<i64>,
    /// Whether a source that could have ended it had a gap during it.
    pub incomplete: bool,
    /// Whether the move that entered it was seen after the fact.
    pub observed_after: bool,
}

/// A subject at the end of the replay.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ItemReport {
    /// Its kind.
    pub kind: FoldKind,
    /// Its id.
    pub id: String,
    /// Its state.
    pub state: String,
    /// The facts it holds, derived ones included.
    pub facts: BTreeMap<String, bool>,
    /// Its stays, oldest first.
    pub stays: Vec<Stay>,
}

impl ItemReport {
    /// When it entered the state that it is in, where the log knows the moment.
    pub(super) fn entered(&self) -> Option<Timestamp> {
        let mut stays = self.stays.iter().rev();
        stays
            .find(|stay| stay.state == self.state && !stay.observed_after && !stay.incomplete)?
            .entered
    }
}

/// A move the fold made.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MoveRecord {
    /// The event that made it.
    pub event: EventId,
    /// The subject.
    pub item: ItemKey,
    /// The operation.
    pub operation: String,
    /// The state left.
    pub from: String,
    /// The state reached.
    pub to: String,
    /// The event's time.
    pub at: Option<Timestamp>,
    /// Whether it is a late discovery.
    pub observed_after: bool,
}

/// An event that made no move, and why.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NoMoveRecord {
    /// The event.
    pub event: EventId,
    /// The subject, when the event reached one.
    pub item: Option<ItemKey>,
    /// The stable code.
    pub code: FactoryErrorCode,
    /// The reason.
    pub reason: String,
}

/// A late event that changed a result.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LateRecord {
    /// The event.
    pub event: EventId,
    /// How much earlier than an event of the same subject already in the log it happened.
    pub delay_seconds: i64,
}

/// A rule the state a late discovery reached breaks.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    /// The subject.
    pub item: ItemKey,
    /// The event.
    pub event: EventId,
    /// The rule's clause.
    pub rule: String,
    /// What the rule says.
    pub title: String,
}

/// A merge the sources show and the lifecycle's moves do not.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Disagreement {
    /// The subject.
    pub item: ItemKey,
    /// The event.
    pub event: EventId,
    /// The state the fold holds.
    pub state: String,
    /// What the source shows.
    pub observed: String,
}

/// The result of a replay.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReplayReport {
    /// `factory-replay/1`.
    pub format: String,
    /// The program.
    pub program: String,
    /// The revision of the plan the replay ran against.
    pub revision: u64,
    /// Every subject, by kind then id.
    pub items: Vec<ItemReport>,
    /// The moves, in the order they were made.
    pub moves: Vec<MoveRecord>,
    /// The events that made none, with their reasons.
    pub no_moves: Vec<NoMoveRecord>,
    /// The late events that changed a result.
    pub late_events: Vec<LateRecord>,
    /// The plan events that name a revision the plan never reached.
    pub unapplied: Vec<EventId>,
    /// The rules broken by a late discovery.
    pub findings: Vec<Finding>,
    /// The merges no declared move covers.
    pub disagreements: Vec<Disagreement>,
    /// Member admissions proven by the selected events.
    #[serde(skip)]
    pub(crate) admitted: Vec<handoff::Operation>,
}

#[derive(Clone, Debug)]
struct ReviewAt {
    head: CommitId,
    resolved: bool,
}

#[derive(Clone, Debug)]
struct Item {
    state: String,
    resumes_to: Option<String>,
    facts: BTreeMap<String, bool>,
    entered: Option<Timestamp>,
    entered_after: bool,
    stays: Vec<Stay>,
    head: Option<CommitId>,
    review: Option<ReviewAt>,
    tested: BTreeMap<String, CommitId>,
    forecast_items: Vec<String>,
    review_ref: Option<(PullRequestRef, CommitId)>,
}

impl Item {
    fn new_at(state: &str, entered: Option<Timestamp>) -> Self {
        Self {
            entered,
            ..Self::new(state)
        }
    }

    fn new(state: &str) -> Self {
        Self {
            state: state.to_owned(),
            resumes_to: None,
            facts: BTreeMap::new(),
            entered: None,
            entered_after: false,
            stays: Vec::new(),
            head: None,
            review: None,
            tested: BTreeMap::new(),
            forecast_items: Vec::new(),
            review_ref: None,
        }
    }
}

/// Interpret only evidence visible at the caller's event and knowledge cut.
/// An unlinked prospective publication is inert even if its wire shape is valid.
#[derive(Default)]
pub(super) struct RepoHistory<'a> {
    pub(super) intervals: Vec<(&'a Event, Option<Timestamp>)>,
    pub(super) accepted: BTreeSet<&'a EventId>,
    pub(super) unresolved: bool,
}

impl<'a> RepoHistory<'a> {
    #[implements("FR-088-AC-6", "FR-088-AC-32")]
    pub(super) fn read(events: impl IntoIterator<Item = &'a Event>) -> Self {
        let mut selected: Vec<_> = events
            .into_iter()
            .filter(|e| {
                matches!(&e.payload,
            Payload::LogSourceGap(g) if g.source==Source::Repo)
                    || matches!(&e.payload, Payload::LogRepoDisposition(_))
                    || matches!(&e.payload,Payload::LogSourceResumed(r) if r.source==Source::Repo)
            })
            .collect();
        selected.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
        let mut history = Self::default();
        let mut actions = Vec::new();
        let mut first = 0;
        for event in selected {
            match &event.payload {
                Payload::LogSourceGap(_) => {
                    history.intervals.push((event, None));
                    history.unresolved = true;
                }
                Payload::LogRepoDisposition(_) => actions.push(event),
                Payload::LogSourceResumed(r) => {
                    let open = &mut history.intervals[first..];
                    if let Some(boundary) = &r.prospective
                        && !linked_baseline(event, boundary, &r.receipts, open, &actions)
                    {
                        history.unresolved = true;
                        continue;
                    }
                    for (marker, end) in open {
                        let at = event.event_time.unwrap_or(event.observed_time);
                        *end = Some(match (&marker.payload, &r.prospective) {
                            (Payload::LogSourceGap(g), Some(b)) if g.repo.is_none() => b.start,
                            _ => at,
                        });
                    }
                    history.accepted.insert(&event.id);
                    history.unresolved = false;
                    first = history.intervals.len();
                    actions.clear();
                }
                _ => {}
            }
        }
        history
    }

    pub(super) fn open(&self) -> impl Iterator<Item = &'a Event> + '_ {
        self.intervals
            .iter()
            .filter_map(|(e, end)| end.is_none().then_some(*e))
    }
}

fn linked_baseline(
    publication: &Event,
    b: &super::event::RepoBaseline,
    receipts: &[String],
    open: &[(&Event, Option<Timestamp>)],
    actions: &[&Event],
) -> bool {
    if !matches!(publication.subject, Subject::Program(_))
        || b.instance.trim().is_empty()
        || b.seal.trim().is_empty()
        || b.cut.trim().is_empty()
        || b.taken > b.start
        || b.start > b.through
        || publication
            .event_time
            .is_none_or(|at| at < b.through || at > publication.observed_time)
        || actions.is_empty()
        || b.dispositions.len() != actions.len()
    {
        return false;
    }
    let mut originals = BTreeMap::new();
    let mut scoped = 0;
    for (event, _) in open {
        let Payload::LogSourceGap(gap) = &event.payload else {
            return false;
        };
        if event.subject != publication.subject || event.observed_time > publication.observed_time {
            return false;
        }
        if let Some(scope) = &gap.repo {
            if scope.repositories.is_empty() {
                return false;
            }
            scoped += scope.repositories.len();
        } else if originals.insert(&event.id, *event).is_some() {
            return false;
        }
    }
    if scoped != receipts.len()
        || receipts.iter().any(|r| r.trim().is_empty())
        || receipts.iter().collect::<BTreeSet<_>>().len() != scoped
    {
        return false;
    }
    let mut references = BTreeSet::new();
    for event in actions {
        let Payload::LogRepoDisposition(action) = &event.payload else {
            return false;
        };
        let Some(original) = originals.remove(&action.marker) else {
            return false;
        };
        if event.subject != publication.subject
            || action.instance != b.instance
            || event.event_time != Some(action.at)
            || original.event_time.is_none_or(|at| at >= action.at)
            || original.observed_time >= action.at
            || action.at > event.observed_time
            || event.observed_time >= b.taken
            || [&action.actor, &action.grant, &action.reason]
                .iter()
                .any(|s| s.trim().is_empty())
            || !references.insert(&event.id)
        {
            return false;
        }
    }
    originals.is_empty() && references.into_iter().eq(&b.dispositions)
}

struct Gap {
    source: Source,
    from: Timestamp,
    until: Option<Timestamp>,
}

// One replay fixes a pack per kind and a rule per clause. Keep only the typed
// facts that rule reads, shared across the folds that omit one late event.
type RuleFacts = BTreeMap<String, FactValue>;
type Verdicts = BTreeMap<(FoldKind, String), Vec<(RuleFacts, Verdict)>>;

struct Fold<'a, 'cache> {
    input: &'a Replay<'a>,
    verdicts: &'cache mut Verdicts,
    items: BTreeMap<ItemKey, Item>,
    pr_ticket: BTreeMap<PullRequestRef, Ticket>,
    merged: BTreeSet<PullRequestRef>,
    merge_holds: BTreeSet<String>,
    closed: BTreeSet<String>,
    gaps: Vec<Gap>,
    report: ReplayReport,
    handoff_plan: Option<Plan>,
}

pub(super) fn sort_key(event: &Event) -> (bool, Timestamp, Timestamp, &EventId) {
    (
        event.event_time.is_none(),
        event.event_time.unwrap_or(Timestamp::EPOCH),
        event.observed_time,
        &event.id,
    )
}

/// Folds `events` into the state of every subject.
#[must_use]
#[implements("FR-088-AC-4", "FR-088-AC-5", "FR-088-AC-7")]
pub fn replay(input: &Replay<'_>, events: &[Event], cut: Cut) -> ReplayReport {
    let mut taken = selected(events, cut);
    let late = lateness(&taken);
    taken.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
    let mut verdicts = Verdicts::new();
    let handoff_plan = handoff_baseline(input.plan, input.plan_revision, events);
    let mut report = fold_all(input, &taken, &mut verdicts, &handoff_plan);
    // A late event is named when the result is not what it would be without it.
    for (id, delay_seconds) in late {
        let without: Vec<&Event> = taken
            .iter()
            .copied()
            .filter(|event| event.id != id)
            .collect();
        if fold_all(input, &without, &mut verdicts, &handoff_plan).items != report.items {
            report.late_events.push(LateRecord {
                event: id,
                delay_seconds,
            });
        }
    }
    report
}

fn selected(events: &[Event], cut: Cut) -> Vec<&Event> {
    events
        .iter()
        .filter(|event| {
            cut.known_at
                .is_none_or(|known| event.observed_time <= known)
        })
        .filter(|event| match (cut.at, event.event_time) {
            (Some(at), Some(time)) => time <= at,
            (Some(at), None) => event.observed_time <= at,
            (None, _) => true,
        })
        .collect()
}

/// Only full replay publishes which omissions change the result. Consumers of
/// state and moves can skip that analysis. The view counts late arrivals separately.
#[implements("FR-088-AC-4", "FR-088-AC-5")]
pub(super) fn project(input: &Replay<'_>, events: &[Event], cut: Cut) -> ReplayReport {
    project_at(input, input.plan, events, cut)
}

pub(super) fn project_at(
    input: &Replay<'_>,
    current: &Plan,
    events: &[Event],
    cut: Cut,
) -> ReplayReport {
    let mut taken = selected(events, cut);
    taken.sort_by(|a, b| sort_key(a).cmp(&sort_key(b)));
    fold_all(
        input,
        &taken,
        &mut Verdicts::new(),
        &handoff_baseline(current, input.plan_revision, events),
    )
}

#[implements("FR-088-AC-25")]
fn handoff_baseline(current: &Plan, revision: u64, log: &[Event]) -> Option<Plan> {
    let mut entries: Vec<_> = log
        .iter()
        .filter_map(|event| {
            plan_revision(&event.payload)
                .filter(|named| *named <= revision)
                .map(|named| (named, &event.payload))
        })
        .collect();
    if current.handoffs.is_empty() && current.delivery.is_empty() && !entries.iter().any(|(_, payload)| {
        matches!(payload, Payload::PlanHandoffRecorded(_))
            || matches!(payload, Payload::PlanActivityRecorded(p) if handoff::is_activity(&p.activity))
    }) {
        return None;
    }
    entries.sort_by_key(|(revision, _)| *revision);
    let mut plan = current.clone();
    for (_, payload) in entries.into_iter().rev() {
        match payload {
            Payload::PlanHandoffRecorded(p) => p.apply(&mut plan, false),
            Payload::PlanActivityRecorded(p) => {
                handoff::apply_activity(&mut plan, &p.activity, false)
            }
            Payload::PlanAssigned(p) => {
                if let Some(status) = plan.status_mut(p.item.as_str()) {
                    status.lane = None;
                }
            }
            Payload::PlanMoved(p) => {
                if let Some(status) = plan.status_mut(p.item.as_str()) {
                    status.state.clone_from(&p.from);
                    status.ended = false;
                }
            }
            _ => {}
        }
    }
    Some(plan)
}

#[implements("FR-088-AC-4", "FR-088-AC-5")]
fn fold_all(
    input: &Replay<'_>,
    ordered: &[&Event],
    verdicts: &mut Verdicts,
    handoff_plan: &Option<Plan>,
) -> ReplayReport {
    let mut fold = Fold::start(input, verdicts);
    fold.handoff_plan.clone_from(handoff_plan);
    fold.seed_topology_batches();
    fold.collect_gaps(ordered);
    for event in ordered {
        fold.step(event);
    }
    fold.finish()
}

/// The events that happened before an event of the same subject that was appended earlier,
/// with the delay in whole seconds.
#[implements("FR-088-AC-5")]
pub(super) fn lateness(events: &[&Event]) -> BTreeMap<EventId, i64> {
    let mut newest: BTreeMap<&Subject, Timestamp> = BTreeMap::new();
    let mut late = BTreeMap::new();
    for event in events {
        let Some(time) = event.event_time else {
            continue;
        };
        match newest.get(&event.subject) {
            Some(seen) if time < *seen => {
                late.insert(event.id.clone(), (seen.millis() - time.millis()) / 1000);
            }
            _ => {
                newest.insert(&event.subject, time);
            }
        }
    }
    late
}

impl<'a, 'cache> Fold<'a, 'cache> {
    fn start(input: &'a Replay<'a>, verdicts: &'cache mut Verdicts) -> Self {
        let mut items = BTreeMap::new();
        let plan = input.plan;
        for (kind, ids) in [
            (
                FoldKind::Change,
                plan.changes
                    .iter()
                    .map(|c| c.ticket.clone())
                    .collect::<Vec<_>>(),
            ),
            (
                FoldKind::Batch,
                plan.batches.iter().map(|b| b.name.clone()).collect(),
            ),
            (
                FoldKind::LandingGroup,
                plan.landing_groups.iter().map(|g| g.name.clone()).collect(),
            ),
        ] {
            if let Some(rules) = input.rules.of(kind) {
                for id in ids {
                    items.insert(key(kind, &id), Item::new(rules.lifecycle.start()));
                }
            }
        }
        Self {
            input,
            verdicts,
            handoff_plan: None,
            items,
            pr_ticket: BTreeMap::new(),
            merged: BTreeSet::new(),
            merge_holds: BTreeSet::new(),
            closed: BTreeSet::new(),
            gaps: Vec::new(),
            report: ReplayReport {
                format: REPLAY_FORMAT.to_owned(),
                program: input.program.to_owned(),
                revision: input.plan_revision,
                items: Vec::new(),
                moves: Vec::new(),
                no_moves: Vec::new(),
                late_events: Vec::new(),
                unapplied: Vec::new(),
                findings: Vec::new(),
                disagreements: Vec::new(),
                admitted: Vec::new(),
            },
        }
    }

    fn collect_gaps(&mut self, ordered: &[&Event]) {
        for (event, until) in RepoHistory::read(ordered.iter().copied()).intervals {
            if let Payload::LogSourceGap(gap) = &event.payload {
                self.gaps.push(Gap {
                    source: Source::Repo,
                    from: gap.since,
                    until,
                });
            }
        }
        for event in ordered {
            let at = event.event_time.unwrap_or(event.observed_time);
            match &event.payload {
                Payload::LogSourceGap(gap) if gap.source != Source::Repo => {
                    if !self
                        .gaps
                        .iter()
                        .any(|open| open.source == gap.source && open.until.is_none())
                    {
                        self.gaps.push(Gap {
                            source: gap.source,
                            from: gap.since,
                            until: None,
                        });
                    }
                }
                Payload::LogSourceResumed(resumed) if resumed.source != Source::Repo => {
                    if let Some(open) = self
                        .gaps
                        .iter_mut()
                        .find(|open| open.source == resumed.source && open.until.is_none())
                    {
                        open.until = Some(at);
                    }
                }
                _ => {}
            }
        }
    }

    fn finish(mut self) -> ReplayReport {
        if let Some(plan) = &mut self.handoff_plan {
            self.report.admitted = std::mem::take(&mut plan.handoffs.admitted);
        }
        let items = std::mem::take(&mut self.items);
        let mut out = Vec::new();
        for (key, item) in &items {
            let mut stays = item.stays.clone();
            stays.push(Stay {
                state: item.state.clone(),
                entered: item.entered,
                left: None,
                seconds: None,
                incomplete: false,
                observed_after: item.entered_after,
            });
            for stay in &mut stays {
                self.judge_stay(key.kind, stay);
            }
            let mut facts = item.facts.clone();
            for (name, value) in self.derived(&items, key, item) {
                if let FactValue::Boolean(value) = value {
                    facts.insert(name, value);
                }
            }
            out.push(ItemReport {
                kind: key.kind,
                id: key.id.clone(),
                state: item.state.clone(),
                facts,
                stays,
            });
        }
        self.report.items = out;
        self.report
    }

    /// Marks a stay incomplete when a source that could end it had a gap during it, and gives a
    /// closed complete stay its duration.
    #[implements("FR-088-AC-6", "FR-088-AC-10")]
    fn judge_stay(&self, kind: FoldKind, stay: &mut Stay) {
        let Some(entered) = stay.entered else { return };
        if let Some(rules) = self.input.rules.of(kind) {
            let sources = ending_sources(rules, &stay.state);
            let end = stay.left.map(Timestamp::millis);
            stay.incomplete = self.gaps.iter().any(|gap| {
                sources.contains(&gap.source)
                    && gap.until.is_none_or(|until| until > entered)
                    && end.is_none_or(|end| gap.from.millis() < end)
            });
        }
        stay.seconds = match stay.left {
            Some(left) if !stay.incomplete => Some((left.millis() - entered.millis()) / 1000),
            _ => None,
        };
    }

    fn effective_plan(&self) -> &Plan {
        self.handoff_plan.as_ref().unwrap_or(self.input.plan)
    }

    fn seed_topology_batches(&mut self) {
        if let Some(plan) = &self.handoff_plan
            && self.input.rules.of(FoldKind::Batch).is_some()
        {
            for batch in &plan.batches {
                self.items
                    .entry(key(FoldKind::Batch, &batch.name))
                    .or_insert_with(|| Item::new(&batch.status.state));
            }
        }
    }

    fn ticket_batch(&self, ticket: &str) -> Option<&str> {
        self.effective_plan()
            .batches
            .iter()
            .find(|batch| batch.members.iter().any(|member| member == ticket))
            .map(|batch| batch.name.as_str())
    }

    fn batch_group(&self, batch: &str) -> Option<&str> {
        self.effective_plan()
            .landing_groups
            .iter()
            .find(|group| group.members.iter().any(|member| member.batch == batch))
            .map(|group| group.name.as_str())
    }

    fn members_of(&self, key: &ItemKey) -> Vec<String> {
        let plan = self.effective_plan();
        match key.kind {
            FoldKind::Batch => plan
                .batch(&key.id)
                .map(|batch| batch.members.clone())
                .unwrap_or_default(),
            FoldKind::LandingGroup => plan
                .landing_group(&key.id)
                .into_iter()
                .flat_map(|group| &group.members)
                .filter_map(|member| plan.batch(&member.batch))
                .flat_map(|batch| batch.members.clone())
                .collect(),
            _ => Vec::new(),
        }
    }

    #[implements("FR-088-AC-16")]
    fn ticket_merged(&self, ticket: &str) -> bool {
        if self.merge_holds.contains(ticket) {
            return false;
        }
        self.items
            .get(&key(FoldKind::Change, ticket))
            .is_some_and(|item| item.facts.get("merged") == Some(&true))
            || self
                .pr_ticket
                .iter()
                .any(|(pr, owner)| owner.as_str() == ticket && self.merged.contains(pr))
    }

    /// The facts the fold derives from the log and the plan, as they are now.
    fn derived(
        &self,
        items: &BTreeMap<ItemKey, Item>,
        key: &ItemKey,
        item: &Item,
    ) -> BTreeMap<String, FactValue> {
        let mut facts = BTreeMap::new();
        let mut put = |name: &str, value: bool| {
            facts.insert(name.to_owned(), FactValue::Boolean(value));
        };
        match key.kind {
            FoldKind::Change => {
                let review = review_now(item);
                put("merged", self.ticket_merged(&key.id));
                put("closed", self.closed.contains(&key.id));
                put("review_recorded", review.is_some());
                put("findings_resolved", review.is_some_and(|at| at.resolved));
            }
            FoldKind::Batch | FoldKind::LandingGroup => {
                let members = self.members_of(key);
                let changes: Vec<Option<&Item>> = members
                    .iter()
                    .map(|member| items.get(&self::key(FoldKind::Change, member)))
                    .collect();
                let all = |test: &dyn Fn(&Item) -> bool| {
                    !members.is_empty() && changes.iter().all(|change| change.is_some_and(test))
                };
                put(
                    "all_members_merged",
                    !members.is_empty() && members.iter().all(|member| self.ticket_merged(member)),
                );
                put(
                    "review_recorded",
                    all(&|change| review_now(change).is_some()),
                );
                put(
                    "findings_resolved",
                    all(&|change| review_now(change).is_some_and(|at| at.resolved)),
                );
                put(
                    "tested_head",
                    !members.is_empty()
                        && members.iter().zip(&changes).all(|(member, change)| {
                            change
                                .and_then(|change| change.head.as_ref())
                                .is_some_and(|head| item.tested.get(member) == Some(head))
                        }),
                );
                facts.insert(
                    "members".to_owned(),
                    FactValue::Integer(i64::try_from(members.len()).unwrap_or(i64::MAX)),
                );
            }
            FoldKind::Forecast => {
                let ended = !item.forecast_items.is_empty()
                    && item
                        .forecast_items
                        .iter()
                        .all(|id| self.plan_item_final(items, id));
                put("all_items_ended", ended);
            }
            FoldKind::Build | FoldKind::Review | FoldKind::Intervention => {}
        }
        facts
    }

    fn plan_item_final(&self, items: &BTreeMap<ItemKey, Item>, id: &str) -> bool {
        [FoldKind::Change, FoldKind::Batch, FoldKind::LandingGroup]
            .into_iter()
            .any(|kind| {
                items.get(&key(kind, id)).is_some_and(|item| {
                    self.input
                        .rules
                        .of(kind)
                        .is_some_and(|rules| rules.lifecycle.is_final(&item.state))
                })
            })
    }

    fn no_move(
        &mut self,
        event: &Event,
        item: Option<ItemKey>,
        code: FactoryErrorCode,
        why: String,
    ) {
        self.report.no_moves.push(NoMoveRecord {
            event: event.id.clone(),
            item,
            code,
            reason: why,
        });
    }

    /// Handles one event: the facts it states, the subjects it reaches, the moves it makes.
    #[implements("FR-088-AC-18", "FR-091-AC-10")]
    fn step(&mut self, event: &Event) {
        if plan_revision(&event.payload).is_some_and(|named| named > self.input.plan_revision) {
            self.report.unapplied.push(event.id.clone());
            return;
        }
        if matches!(&event.payload,Payload::PlanMoved(moved) if moved.origin == Origin::Advance) {
            return;
        }
        if let Some(plan) = &mut self.handoff_plan {
            match &event.payload {
                Payload::PlanHandoffRecorded(p) => {
                    p.apply(plan, true);
                    self.seed_topology_batches();
                    return;
                }
                Payload::PlanActivityRecorded(p) if handoff::is_activity(&p.activity) => {
                    handoff::apply_activity(plan, &p.activity, true);
                    self.seed_topology_batches();
                    return;
                }
                Payload::PlanAssigned(p) => {
                    if let Some(status) = plan.status_mut(p.item.as_str()) {
                        status.lane = p.lane.as_ref().map(ToString::to_string);
                    }
                }
                _ => {}
            }
        }
        self.update_facts(event);
        let reached = self.route(event);
        for target in &reached {
            if self.attempt(event, target) {
                self.void_cancelled(event, target);
            }
        }
        if reached.is_empty() && reaches_lifecycles(event) {
            self.no_move(
                event,
                None,
                FactoryErrorCode::NoMove,
                "no subject".to_owned(),
            );
        }
    }

    /// A cancellation precedes any maturity triggered by the same fact. While write-back
    /// is off there may never be a plan event for it. Run the forecast pack with the same
    /// typed payload the command would append, keeping the actual cause and time as evidence.
    #[implements("FR-091-AC-10")]
    fn void_cancelled(&mut self, event: &Event, target: &ItemKey) {
        if !matches!(
            target.kind,
            FoldKind::Change | FoldKind::Batch | FoldKind::LandingGroup
        ) {
            return;
        }
        let Some(step) = self.report.moves.last() else {
            return;
        };
        if !self
            .input
            .rules
            .of(target.kind)
            .and_then(|rules| rules.pack.operations.get(&step.operation))
            .is_some_and(|operation| operation.cancels)
        {
            return;
        }
        let Ok(item) = super::model::ItemId::new(target.id.clone()) else {
            return;
        };
        let mut cause = event.clone();
        cause.fact.payload = Payload::FactoryForecastVoided(super::event::ForecastVoided { item });
        for forecast in self.open_naming(std::slice::from_ref(&target.id)) {
            self.attempt(&cause, &forecast);
        }
    }

    fn ticket_of(&self, event: &Event, pr: &PullRequestRef) -> Option<Ticket> {
        self.pr_ticket.get(pr).cloned().or_else(|| {
            event.related.iter().find_map(|subject| match subject {
                Subject::Change(ticket) => Some(ticket.clone()),
                _ => None,
            })
        })
    }

    /// Records what an event states that is not a move.
    fn update_facts(&mut self, event: &Event) {
        let pr_of = |subject: &Subject| match subject {
            Subject::PullRequest(pr) => Some(pr.clone()),
            _ => None,
        };
        match &event.payload {
            Payload::PlanItemAdded(added) if self.input.plan.handoffs.operation_model => {
                let kind = match added.item_kind {
                    Kind::Change => FoldKind::Change,
                    Kind::Batch => FoldKind::Batch,
                    Kind::LandingGroup => FoldKind::LandingGroup,
                };
                if event.time_quality == TimeQuality::Exact
                    && let Some(rules) = self.input.rules.of(kind)
                {
                    let start = rules.lifecycle.start();
                    let item = self
                        .items
                        .entry(key(kind, added.item.as_str()))
                        .or_insert_with(|| Item::new(start));
                    if item.state == start && item.stays.is_empty() && item.entered.is_none() {
                        item.entered = event.event_time;
                    }
                }
            }
            Payload::RepoPullOpened(opened) => {
                if let Some(pr) = pr_of(&event.subject) {
                    let ticket = opened.ticket.clone().or_else(|| self.ticket_of(event, &pr));
                    if let Some(ticket) = ticket {
                        self.change_mut(&ticket).head = Some(opened.head.clone());
                        self.pr_ticket.insert(pr, ticket);
                    }
                }
            }
            Payload::RepoPushed(pushed) => {
                if let Some(pr) = pr_of(&event.subject)
                    && let Some(ticket) = self.ticket_of(event, &pr)
                {
                    self.pr_ticket.insert(pr, ticket.clone());
                    self.change_mut(&ticket).head = Some(pushed.head.clone());
                }
            }
            Payload::RepoPullMerged(_) => {
                if let Some(pr) = pr_of(&event.subject) {
                    if let Some(ticket) = self.ticket_of(event, &pr) {
                        self.pr_ticket.insert(pr.clone(), ticket);
                    }
                    self.merged.insert(pr);
                }
            }
            Payload::ControllerMergeObserved(observed) => {
                if let Some(ticket) = self.ticket_of(event, &observed.pull_request) {
                    self.pr_ticket.insert(observed.pull_request.clone(), ticket);
                }
                self.merged.insert(observed.pull_request.clone());
            }
            Payload::TrackerTicketClosed(_) => {
                if let Subject::Change(ticket) = &event.subject {
                    self.closed.insert(ticket.as_str().to_owned());
                }
            }
            Payload::ControllerCloseObserved(observed) => {
                self.closed.insert(observed.ticket.as_str().to_owned());
            }
            Payload::ReviewRecorded(recorded) => {
                if let Some(ticket) = self.ticket_of(event, &recorded.pull_request) {
                    self.pr_ticket
                        .insert(recorded.pull_request.clone(), ticket.clone());
                    let change = self.change_mut(&ticket);
                    if change.head.is_none() {
                        change.head = Some(recorded.head.clone());
                    }
                    if change.head.as_ref() == Some(&recorded.head) {
                        change.review = Some(ReviewAt {
                            head: recorded.head.clone(),
                            resolved: recorded.verdict == ReviewVerdict::Clean,
                        });
                    }
                }
            }
            Payload::ReviewDispositionRecorded(disposed) => {
                if let Some(ticket) = self.ticket_of(event, &disposed.pull_request) {
                    let change = self.change_mut(&ticket);
                    if let Some(review) = change.review.as_mut()
                        && review.head == disposed.head
                    {
                        review.resolved = disposed.resolved;
                    }
                }
            }
            Payload::FactoryForecastIssued(issued)
            | Payload::FactoryOperationForecastIssued(issued) => {
                if let Subject::Forecast(id) = &event.subject {
                    let rules = self.input.rules.of(FoldKind::Forecast);
                    let start = rules.map(|rules| rules.lifecycle.start().to_owned());
                    if let Some(start) = start {
                        let item = self
                            .items
                            .entry(key(FoldKind::Forecast, id.as_str()))
                            .or_insert_with(|| Item::new_at(&start, event.event_time));
                        item.forecast_items = issued
                            .items
                            .iter()
                            .map(|id| id.as_str().to_owned())
                            .collect();
                    }
                }
            }
            _ => {}
        }
    }

    fn change_mut(&mut self, ticket: &Ticket) -> &mut Item {
        let start = self
            .input
            .rules
            .of(FoldKind::Change)
            .map_or("", |rules| rules.lifecycle.start());
        self.items
            .entry(key(FoldKind::Change, ticket.as_str()))
            .or_insert_with(|| Item::new(start))
    }

    /// The subjects with a lifecycle an event reaches, by the route table of FR-088.
    #[implements("FR-088-AC-15")]
    fn route(&mut self, event: &Event) -> Vec<ItemKey> {
        let mut reached: Vec<ItemKey> = Vec::new();
        let add = |reached: &mut Vec<ItemKey>, key: ItemKey| {
            if !reached.contains(&key) {
                reached.push(key);
            }
        };
        match &event.subject {
            Subject::PullRequest(pr) => {
                if let Some(ticket) = self.ticket_of(event, pr) {
                    self.add_ticket_chain(&mut reached, ticket.as_str());
                }
                if matches!(event.payload, Payload::RepoPushed(_)) {
                    for (key, item) in &self.items {
                        if key.kind == FoldKind::Review
                            && item
                                .review_ref
                                .as_ref()
                                .is_some_and(|(owner, _)| owner == pr)
                        {
                            reached.push(key.clone());
                        }
                    }
                }
            }
            Subject::Build(build) => {
                let id = format!("{}/{}", build.store_id, build.request_id);
                if let Some(start) = self
                    .input
                    .rules
                    .of(FoldKind::Build)
                    .map(|rules| rules.lifecycle.start().to_owned())
                {
                    self.items
                        .entry(key(FoldKind::Build, &id))
                        .or_insert_with(|| Item::new_at(&start, event.event_time));
                    add(&mut reached, key(FoldKind::Build, &id));
                }
                if let Some(subjects) = event.payload.build_subjects() {
                    self.add_served(&mut reached, event, subjects);
                }
            }
            Subject::Review(review) => {
                let id = format!(
                    "{}#{}@{}:{}:{}",
                    review.repository, review.number, review.head, review.method, review.record_id
                );
                if let Some(start) = self
                    .input
                    .rules
                    .of(FoldKind::Review)
                    .map(|rules| rules.lifecycle.start().to_owned())
                {
                    let item = self
                        .items
                        .entry(key(FoldKind::Review, &id))
                        .or_insert_with(|| Item::new_at(&start, event.event_time));
                    item.review_ref = Some((review.pull_request(), review.head.clone()));
                    add(&mut reached, key(FoldKind::Review, &id));
                }
                if let Some(ticket) = self.ticket_of(event, &review.pull_request()) {
                    let ticket = ticket.as_str().to_owned();
                    add(&mut reached, key(FoldKind::Change, &ticket));
                    if let Some(batch) = self.ticket_batch(&ticket) {
                        add(&mut reached, key(FoldKind::Batch, batch));
                    }
                }
            }
            Subject::Change(ticket) => add(&mut reached, key(FoldKind::Change, ticket.as_str())),
            Subject::Batch(batch) => add(&mut reached, key(FoldKind::Batch, batch.as_str())),
            Subject::LandingGroup(group) => {
                add(&mut reached, key(FoldKind::LandingGroup, group.as_str()));
            }
            Subject::Forecast(id) => {
                if let Some(start) = self
                    .input
                    .rules
                    .of(FoldKind::Forecast)
                    .map(|rules| rules.lifecycle.start().to_owned())
                {
                    self.items
                        .entry(key(FoldKind::Forecast, id.as_str()))
                        .or_insert_with(|| Item::new_at(&start, event.event_time));
                    add(&mut reached, key(FoldKind::Forecast, id.as_str()));
                }
            }
            Subject::Intervention(id) => {
                if let Some(start) = self
                    .input
                    .rules
                    .of(FoldKind::Intervention)
                    .map(|rules| rules.lifecycle.start().to_owned())
                {
                    self.items
                        .entry(key(FoldKind::Intervention, id.as_str()))
                        .or_insert_with(|| Item::new_at(&start, event.event_time));
                    add(&mut reached, key(FoldKind::Intervention, id.as_str()));
                }
            }
            Subject::Program(_) | Subject::Lane(_) | Subject::Host(_) => {}
        }
        // The plan's own events about an item reach it even when it was named by a related
        // change; keep only subjects the fold holds.
        reached.retain(|key| self.items.contains_key(key));
        for forecast in self.forecasts_naming(event) {
            if !reached.contains(&forecast) {
                reached.push(forecast);
            }
        }
        reached
    }

    fn add_ticket_chain(&self, reached: &mut Vec<ItemKey>, ticket: &str) {
        reached.push(key(FoldKind::Change, ticket));
        if let Some(batch) = self.ticket_batch(ticket) {
            reached.push(key(FoldKind::Batch, batch));
            if let Some(group) = self.batch_group(batch) {
                reached.push(key(FoldKind::LandingGroup, group));
            }
        }
    }

    /// The subjects a build served whose named head is the head held now.
    #[implements("FR-088-AC-15", "FR-088-AC-17")]
    fn add_served(&mut self, reached: &mut Vec<ItemKey>, event: &Event, subjects: &[BuildSubject]) {
        let succeeded = matches!(
            &event.payload,
            Payload::BuildEnded(ended) if ended.outcome == BuildOutcome::Succeeded
        );
        let heads_now = |this: &Self, ticket: &str| {
            this.items
                .get(&key(FoldKind::Change, ticket))
                .and_then(|change| change.head.clone())
        };
        for subject in subjects {
            match subject.kind {
                BuildSubjectKind::Ticket => {
                    let ticket = subject.id.as_str();
                    if subject.head.is_some() && subject.head == heads_now(self, ticket) {
                        reached.push(key(FoldKind::Change, ticket));
                    }
                }
                BuildSubjectKind::Batch | BuildSubjectKind::LandingGroup => {
                    let kind = if subject.kind == BuildSubjectKind::Batch {
                        FoldKind::Batch
                    } else {
                        let group = self.input.plan.landing_group(subject.id.as_str());
                        if !group.is_some_and(|group| subject.tests_group(group)) {
                            continue;
                        }
                        FoldKind::LandingGroup
                    };
                    let target = key(kind, subject.id.as_str());
                    let members = self.members_of(&target);
                    // A batch or group has no commit of its own: it is covered when the build
                    // names every member ticket at the head the change holds now.
                    let covered: Option<BTreeMap<String, CommitId>> = (!members.is_empty())
                        .then(|| {
                            members
                                .iter()
                                .map(|member| {
                                    let named = subjects.iter().find(|other| {
                                        other.kind == BuildSubjectKind::Ticket
                                            && other.id.as_str() == member
                                    });
                                    let head = named.and_then(|named| named.head.clone())?;
                                    (heads_now(self, member).as_ref() == Some(&head))
                                        .then(|| (member.clone(), head))
                                })
                                .collect()
                        })
                        .flatten();
                    if let Some(covered) = covered
                        && self.items.contains_key(&target)
                    {
                        if succeeded && let Some(item) = self.items.get_mut(&target) {
                            item.tested = covered;
                        }
                        reached.push(target);
                    }
                }
            }
        }
    }

    /// The open forecasts that name the item a plan move or a merge is about.
    fn forecasts_naming(&self, event: &Event) -> Vec<ItemKey> {
        let named: Vec<String> = match &event.payload {
            Payload::PlanMoved(moved) if moved.r#final => vec![moved.item.as_str().to_owned()],
            Payload::RepoPullMerged(_) => match &event.subject {
                Subject::PullRequest(pr) => self
                    .pr_ticket
                    .get(pr)
                    .map(|ticket| vec![ticket.as_str().to_owned()])
                    .unwrap_or_default(),
                _ => Vec::new(),
            },
            _ => return Vec::new(),
        };
        self.open_naming(&named)
    }

    fn open_naming(&self, named: &[String]) -> Vec<ItemKey> {
        let Some(rules) = self.input.rules.of(FoldKind::Forecast) else {
            return Vec::new();
        };
        self.items
            .iter()
            .filter(|(key, item)| {
                key.kind == FoldKind::Forecast
                    && !rules.lifecycle.is_final(&item.state)
                    && item.forecast_items.iter().any(|id| named.contains(id))
            })
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// Makes the one move `event` calls for on `target`, or records why not. Whether a move was
    /// made is returned.
    #[implements(
        "FR-088-AC-7",
        "FR-088-AC-8",
        "FR-088-AC-14",
        "FR-088-AC-16",
        "FR-088-AC-9"
    )]
    fn attempt(&mut self, event: &Event, target: &ItemKey) -> bool {
        let Some(rules) = self.input.rules.of(target.kind) else {
            return false;
        };
        let Some(item) = self.items.get(target) else {
            return false;
        };
        let state = item.state.clone();
        let trigger = lifecycle_trigger(event);
        let payload = event.payload.to_value();
        let own_plan_move = match &event.payload {
            Payload::PlanMoved(moved)
                if matches!(
                    target.kind,
                    FoldKind::Change | FoldKind::Batch | FoldKind::LandingGroup
                ) =>
            {
                Some(moved)
            }
            _ => None,
        };
        if let Some(moved) = own_plan_move
            && moved.item.as_str() != target.id
        {
            return false;
        }
        let facts = self.fact_map(target);
        // The operations the event calls for, in the lifecycle's order.
        let (candidates, command): (Vec<String>, bool) = match own_plan_move {
            Some(moved) => (vec![moved.operation.clone()], true),
            None => (
                rules
                    .lifecycle
                    .operations(&state)
                    .into_iter()
                    .filter(|operation| {
                        rules
                            .pack
                            .operations
                            .get(*operation)
                            .is_some_and(|declared| {
                                declared.on.iter().any(|on| on.matches(&trigger, &payload))
                            })
                    })
                    .map(str::to_owned)
                    .collect(),
                false,
            ),
        };
        let mut refusal: Option<(FactoryErrorCode, String)> = None;
        for operation in &candidates {
            let declared = rules.pack.operations.get(operation);
            let moves: Vec<&Move> = rules.lifecycle.moves(&state, operation).collect();
            if moves.is_empty() {
                refusal = Some((
                    FactoryErrorCode::NoMove,
                    format!("{operation} is not declared from {state}"),
                ));
                continue;
            }
            if !command
                && let Some(declared) = declared
                && let Some((name, _)) = declared
                    .when
                    .iter()
                    .find(|(name, wanted)| facts.get(*name) != Some(&FactValue::Boolean(**wanted)))
            {
                refusal = Some((
                    FactoryErrorCode::NoMove,
                    format!("{operation} waits for {name}, which does not hold"),
                ));
                continue;
            }
            let returns = declared.is_some_and(|declared| declared.returns_to_previous);
            let item = &self.items[target];
            let step = match pick(&moves, returns, item.resumes_to.as_deref()) {
                Ok(step) => step,
                Err(reason) => {
                    refusal = Some((FactoryErrorCode::NoMove, reason));
                    continue;
                }
            };
            if !command && let Some(clause) = &step.guard {
                let mut after = facts.clone();
                if let Some(declared) = declared {
                    for (name, value) in &declared.sets {
                        after.insert(name.clone(), FactValue::Boolean(*value));
                    }
                }
                if let Some(reason) = self.guard_fails(target.kind, rules, clause, &after) {
                    refusal = Some((FactoryErrorCode::Guard, reason));
                    continue;
                }
            }
            let sets = declared
                .map(|declared| declared.sets.clone())
                .unwrap_or_default();
            let to = step.to.clone();
            if !returns && self.refuse_handoff(event, target, &state, operation, &to) {
                return false;
            }
            self.apply(event, target, operation, &to, &sets, false);
            return true;
        }
        self.after_refusal(event, target, rules, &facts, &state, refusal)
    }

    /// With no declared move, makes the late discovery the pack declares, if it applies.
    #[implements("FR-088-AC-8", "FR-088-AC-16")]
    fn after_refusal(
        &mut self,
        event: &Event,
        target: &ItemKey,
        rules: &KindRules,
        facts: &BTreeMap<String, FactValue>,
        state: &str,
        refusal: Option<(FactoryErrorCode, String)>,
    ) -> bool {
        let trigger = lifecycle_trigger(event);
        let payload = event.payload.to_value();
        let late = rules.pack.late_discovery.iter().find(|entry| {
            // A completed reconcile names the discovery in plan.moved. The pack's
            // source triggers need not name that command. Match the whole edge so
            // a different state, destination or operation cannot authorize it.
            let observed = match &event.payload {
                Payload::PlanMoved(moved) => {
                    moved.origin == Origin::Command
                        && moved.item.as_str() == target.id
                        && moved.from == state
                        && moved.operation == entry.operation
                        && moved.to == entry.to
                }
                _ => entry.on.iter().any(|on| on.matches(&trigger, &payload)),
            };
            entry.from.iter().any(|from| from == state)
                && observed
                && entry
                    .when
                    .iter()
                    .all(|(name, wanted)| facts.get(name) == Some(&FactValue::Boolean(*wanted)))
        });
        if let Some(entry) = late {
            let sets = entry.sets.clone();
            let (operation, to) = (entry.operation.clone(), entry.to.clone());
            if self.refuse_handoff(event, target, state, &operation, &to) {
                return false;
            }
            self.apply(event, target, &operation, &to, &sets, true);
            self.find_findings(event, target, rules);
            return true;
        }
        let merge_seen = matches!(
            event.kind(),
            EventKind::RepoPullMerged | EventKind::ControllerMergeObserved
        );
        let covers_all = match target.kind {
            FoldKind::Change => true,
            FoldKind::Batch | FoldKind::LandingGroup => {
                facts.get("all_members_merged") == Some(&FactValue::Boolean(true))
            }
            _ => false,
        };
        if merge_seen && covers_all && rules.pack.late_discovery.is_empty() {
            self.report.disagreements.push(Disagreement {
                item: target.clone(),
                event: event.id.clone(),
                state: state.to_owned(),
                observed: "merged".to_owned(),
            });
        }
        let (code, reason) = refusal.unwrap_or_else(|| {
            (
                FactoryErrorCode::NoMove,
                format!("no move from {state} for {trigger}"),
            )
        });
        self.no_move(event, Some(target.clone()), code, reason);
        false
    }

    #[implements("FR-088-AC-25")]
    fn refuse_handoff(
        &mut self,
        event: &Event,
        target: &ItemKey,
        from: &str,
        operation: &str,
        to: &str,
    ) -> bool {
        let Some(plan) = self.handoff_plan.as_ref() else {
            return false;
        };
        if !matches!(target.kind, FoldKind::Change | FoldKind::Batch) {
            return false;
        }
        let rules = self.input.rules.of(target.kind);
        if rules.is_some_and(|rules| {
            rules
                .pack
                .operations
                .get(operation)
                .is_some_and(|entry| entry.cancels)
        }) {
            return false;
        }
        let change = self.input.rules.of(FoldKind::Change);
        let lifecycle = change.map(|kind| &kind.lifecycle);
        let graph = handoff::Graph::new(
            plan,
            &plan.handoffs,
            lifecycle,
            event.event_time.unwrap_or(event.observed_time).millis(),
        )
        .with_admissions(self.input.rules.of(FoldKind::Batch), change);
        let hold = if target.kind == FoldKind::Batch {
            plan.batch(&target.id).and_then(|batch| {
                graph.member_hold(&batch.members, |op| {
                    op.from == from && op.operation == operation && op.to == to
                })
            })
        } else {
            graph
                .holds(&handoff::Operation {
                    change: target.id.clone(),
                    subject: handoff::OperationSubject::Change,
                    from: from.to_owned(),
                    operation: operation.to_owned(),
                    to: to.to_owned(),
                })
                .into_iter()
                .next()
        };
        let merge = matches!(
            event.kind(),
            EventKind::RepoPullMerged | EventKind::ControllerMergeObserved
        );
        if let Some(hold) = hold {
            if merge {
                self.merge_holds.insert(target.id.clone());
            }
            self.report.disagreements.push(Disagreement {
                item: target.clone(),
                event: event.id.clone(),
                state: from.to_owned(),
                observed: format!("{operation} observed while {hold}"),
            });
            self.no_move(
                event,
                Some(target.clone()),
                FactoryErrorCode::Guard,
                hold.to_string(),
            );
            return true;
        }
        if merge
            || matches!(&event.payload, Payload::PlanMoved(moved) if moved.origin == Origin::Command && moved.source.is_some())
        {
            self.merge_holds.remove(&target.id);
        }
        false
    }

    /// The facts of a subject as a rule reads them: the ones moves set, then the derived ones.
    fn fact_map(&self, target: &ItemKey) -> BTreeMap<String, FactValue> {
        let item = &self.items[target];
        let mut facts: BTreeMap<String, FactValue> = item
            .facts
            .iter()
            .map(|(name, value)| (name.clone(), FactValue::Boolean(*value)))
            .collect();
        facts.extend(self.derived(&self.items, target, item));
        facts
    }

    fn verdict(
        &mut self,
        kind: FoldKind,
        rules: &KindRules,
        rule: &Rule,
        read: RuleFacts,
    ) -> Result<Option<Verdict>, FlowError> {
        let prior = self
            .verdicts
            .entry((kind, rule.clause.clone()))
            .or_default();
        if let Some((_, verdict)) = prior.iter().find(|(facts, _)| *facts == read) {
            return Ok(Some(*verdict));
        }
        let job = Job { rule, facts: &read };
        let answers = self.input.runner.run(&rules.pack, &[job])?;
        let verdict = answers.first().map(|answer| answer.verdict);
        if let Some(answer @ (Verdict::Holds | Verdict::Broken)) = verdict {
            prior.push((read, answer));
        }
        Ok(verdict)
    }

    /// Why the guard `clause` does not hold on `facts`, or `None` when it does.
    #[implements("FR-088-AC-7")]
    fn guard_fails(
        &mut self,
        kind: FoldKind,
        rules: &KindRules,
        clause: &str,
        facts: &BTreeMap<String, FactValue>,
    ) -> Option<String> {
        let Some(rule) = rules.pack.rules.iter().find(|rule| rule.clause == clause) else {
            return Some(format!("the pack has no rule {clause}"));
        };
        let read: BTreeMap<String, FactValue> = facts
            .iter()
            .filter(|(name, _)| rule.facts.contains_key(*name))
            .map(|(name, value)| (name.clone(), *value))
            .collect();
        let missing: Vec<&String> = rule
            .facts
            .keys()
            .filter(|fact| !read.contains_key(*fact))
            .collect();
        if !missing.is_empty() {
            return Some(format!(
                "guard {clause} cannot be told: the fold has no fact {}",
                missing
                    .iter()
                    .map(|m| m.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        match self.verdict(kind, rules, rule, read) {
            Ok(Some(Verdict::Holds)) => None,
            Ok(Some(Verdict::Broken)) => Some(format!("guard {clause} did not hold")),
            Ok(Some(Verdict::CannotTell) | None) => {
                Some(format!("guard {clause} could not be told"))
            }
            Err(error) => Some(format!("guard {clause} could not be run: {error}")),
        }
    }

    /// The rules the state a late discovery reached breaks.
    #[implements("FR-088-AC-8")]
    fn find_findings(&mut self, event: &Event, target: &ItemKey, rules: &KindRules) {
        let facts = self.fact_map(target);
        for rule in rules.pack.rules.iter().filter(|rule| rule.limit.is_none()) {
            if rule.facts.keys().all(|fact| facts.contains_key(fact)) {
                let read: BTreeMap<String, FactValue> = facts
                    .iter()
                    .filter(|(name, _)| rule.facts.contains_key(*name))
                    .map(|(name, value)| (name.clone(), *value))
                    .collect();
                if let Ok(Some(Verdict::Broken)) = self.verdict(target.kind, rules, rule, read) {
                    self.report.findings.push(Finding {
                        item: target.clone(),
                        event: event.id.clone(),
                        rule: rule.clause.clone(),
                        title: rule.title.clone(),
                    });
                }
            }
        }
    }

    fn apply(
        &mut self,
        event: &Event,
        target: &ItemKey,
        operation: &str,
        to: &str,
        sets: &BTreeMap<String, bool>,
        observed_after: bool,
    ) {
        if target.kind == FoldKind::Change && sets.get("merged") == Some(&true) {
            self.merge_holds.remove(&target.id);
        }
        let waits = self
            .input
            .rules
            .of(target.kind)
            .is_some_and(|rules| rules.lifecycle.return_operation(to).is_some());
        if target.kind == FoldKind::Batch
            && let (Some(plan), Some(item)) = (&mut self.handoff_plan, self.items.get(target))
        {
            handoff::record_admission(plan, &target.id, |op| {
                op.from == item.state && op.operation == operation && op.to == to
            });
        }
        if matches!(target.kind, FoldKind::Change | FoldKind::Batch)
            && let Some(status) = self
                .handoff_plan
                .as_mut()
                .and_then(|plan| plan.status_mut(&target.id))
        {
            status.state = to.to_owned();
            status.ended = self
                .input
                .rules
                .of(target.kind)
                .is_some_and(|rules| rules.lifecycle.is_final(to));
        }
        let at = event.event_time;
        let Some(item) = self.items.get_mut(target) else {
            return;
        };
        let from = item.state.clone();
        item.stays.push(Stay {
            state: from.clone(),
            entered: item.entered,
            left: at,
            seconds: None,
            incomplete: false,
            observed_after: item.entered_after,
        });
        item.resumes_to = waits.then(|| from.clone());
        item.state = to.to_owned();
        item.entered = at;
        item.entered_after = observed_after || event.time_quality == TimeQuality::ObservedAfter;
        for (name, value) in sets {
            item.facts.insert(name.clone(), *value);
        }
        self.report.moves.push(MoveRecord {
            event: event.id.clone(),
            item: target.clone(),
            operation: operation.to_owned(),
            from,
            to: to.to_owned(),
            at,
            observed_after,
        });
    }
}

fn review_now(item: &Item) -> Option<&ReviewAt> {
    item.review
        .as_ref()
        .filter(|review| item.head.as_ref() == Some(&review.head))
}

pub(super) fn plan_revision(payload: &Payload) -> Option<u64> {
    match payload {
        Payload::PlanItemAdded(p) => Some(p.revision),
        Payload::PlanMoved(p) => Some(p.revision),
        Payload::PlanAssigned(p) => Some(p.revision),
        Payload::PlanOrderSet(p) => Some(p.revision),
        Payload::PlanWaitsSet(p) => Some(p.revision),
        Payload::PlanRadiusSet(p) => Some(p.revision),
        Payload::PlanVerifySet(p) => Some(p.revision),
        Payload::PlanDispatchRecorded(p) => Some(p.revision),
        Payload::PlanReconciled(p) => Some(p.revision),
        Payload::PlanHoldSet(p) => Some(p.revision),
        Payload::PlanHoldReleased(p) => Some(p.revision),
        Payload::PlanRecordTakenBack(p) => Some(p.revision),
        Payload::PlanActivityRecorded(p) if handoff::is_activity(&p.activity) => Some(p.revision),
        Payload::PlanHandoffRecorded(p) => Some(p.revision),
        _ => None,
    }
}

/// Whether an event is one that is meant to reach a subject with a lifecycle, so that reaching
/// none is worth saying.
fn reaches_lifecycles(event: &Event) -> bool {
    !matches!(event.source(), Source::Token | Source::Lane | Source::Log)
        && event.kind() != EventKind::BuildCapacitySampled
}

/// The one move of `moves` an operation makes: its only one, or the one that returns to where
/// the item waited from.
fn pick<'m>(
    moves: &[&'m Move],
    returns_to_previous: bool,
    resumes_to: Option<&str>,
) -> Result<&'m Move, String> {
    match (moves, returns_to_previous) {
        ([only], false) => Ok(only),
        (_, true) => resumes_to
            .and_then(|previous| moves.iter().copied().find(|step| step.to == previous))
            .ok_or_else(|| {
                "it returns to the state before the wait, and none is recorded".to_owned()
            }),
        _ => Err("the operation leads to several states and nothing picks one".to_owned()),
    }
}

/// The sources whose events could end a stay in `state`.
fn ending_sources(rules: &KindRules, state: &str) -> BTreeSet<Source> {
    let mut sources = BTreeSet::new();
    let mut from = |declared: &Operation| {
        for trigger in &declared.on {
            if let Some((name, _)) = trigger.event().split_once('.')
                && let Some(source) = Source::parse(name)
            {
                sources.insert(source);
            }
        }
    };
    for operation in rules.lifecycle.operations(state) {
        if let Some(declared) = rules.pack.operations.get(operation) {
            from(declared);
        }
    }
    for entry in rules
        .pack
        .late_discovery
        .iter()
        .filter(|entry| entry.from.iter().any(|name| name == state))
    {
        for trigger in &entry.on {
            if let Some((name, _)) = trigger.event().split_once('.')
                && let Some(source) = Source::parse(name)
            {
                sources.insert(source);
            }
        }
    }
    sources
}

/// Refuses a pack in which two operations from one state can match one event (the fold would
/// have to choose between them, and an event makes the one move its value names), and one in
/// which an operation with triggers leads to several targets and does not return to the state
/// before a wait.
///
/// # Errors
///
/// The text naming the state, the two operations and the event kind.
#[implements("FR-088-AC-14", "FR-088-AC-21")]
pub fn check_unambiguous(rules: &KindRules) -> Result<(), String> {
    for state in &rules.lifecycle.states {
        let operations = rules.lifecycle.operations(state);
        for operation in &operations {
            let Some(declared) = rules.pack.operations.get(*operation) else {
                continue;
            };
            let mut targets: Vec<&str> = rules
                .lifecycle
                .moves(state, operation)
                .map(|step| step.to.as_str())
                .collect();
            targets.sort_unstable();
            targets.dedup();
            if !declared.on.is_empty() && targets.len() > 1 && !declared.returns_to_previous {
                return Err(format!(
                    "operation {operation} from {state} has triggers and leads to {}: a payload or `when` selects an operation, never a target; declare `returns_to_previous` or take the triggers off",
                    targets.join(" or ")
                ));
            }
        }
        for (index, first) in operations.iter().enumerate() {
            for second in &operations[index + 1..] {
                let (Some(a), Some(b)) = (
                    rules.pack.operations.get(*first),
                    rules.pack.operations.get(*second),
                ) else {
                    continue;
                };
                let apart = a
                    .when
                    .iter()
                    .any(|(name, wanted)| b.when.get(name).is_some_and(|other| other != wanted));
                if apart {
                    continue;
                }
                for left in &a.on {
                    for right in &b.on {
                        if triggers_overlap(left, right) {
                            return Err(format!(
                                "operations {first} and {second} from {state} can both match one \
                                 {} event: tell them apart by a payload value or by `when`",
                                left.event()
                            ));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn triggers_overlap(left: &Trigger, right: &Trigger) -> bool {
    if left.event() != right.event() {
        return false;
    }
    let (Some(a), Some(b)) = (trigger_values(left), trigger_values(right)) else {
        return true;
    };
    a.iter().all(|(field, values)| {
        b.get(field)
            .is_none_or(|other| values.iter().any(|value| other.contains(value)))
    })
}

/// The values each payload field of a trigger may take, or `None` for a trigger of a whole kind.
fn trigger_values(trigger: &Trigger) -> Option<BTreeMap<&str, Vec<serde_json::Value>>> {
    match trigger {
        Trigger::Kind(_) => None,
        Trigger::Payload(payload) => Some(
            payload
                .payload
                .iter()
                .map(|(field, value)| {
                    let values = match value {
                        serde_json::Value::Array(list) => list.clone(),
                        single => vec![single.clone()],
                    };
                    (field.as_str(), values)
                })
                .collect(),
        ),
    }
}

impl ReplayReport {
    /// Reads the output of `factory replay`.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Format`] for another `format`, [`FactoryErrorCode::UnknownField`] for a
    /// field the contract does not name.
    pub fn parse(text: &str) -> Result<Self, FactoryError> {
        let value: serde_json::Value = serde_json::from_str(text)
            .map_err(|error| FactoryError::new(FactoryErrorCode::Payload, error.to_string()))?;
        let object = value.as_object().ok_or_else(|| {
            FactoryError::new(FactoryErrorCode::Payload, "a replay is a JSON object")
        })?;
        if object.get("format").and_then(serde_json::Value::as_str) != Some(REPLAY_FORMAT) {
            return Err(FactoryError::new(
                FactoryErrorCode::Format,
                format!("the format is not {REPLAY_FORMAT}"),
            ));
        }
        if let Some(unknown) = object
            .keys()
            .find(|key| !REPLAY_FIELDS.contains(&key.as_str()))
        {
            return Err(FactoryError::new(
                FactoryErrorCode::UnknownField,
                format!("{unknown} is not a field of {REPLAY_FORMAT}"),
            ));
        }
        serde_json::from_value(value)
            .map_err(|error| FactoryError::new(FactoryErrorCode::Payload, error.to_string()))
    }
}
