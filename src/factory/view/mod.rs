// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Read-only factory projections and the shared factory-view/1 contract (FR-089, FR-090).
pub mod builds;
pub mod coverage;
pub mod gantt;
pub(crate) mod intent;
pub mod merge_queue;
mod readings;
pub mod reports;
pub mod stalls;
pub mod timeline;
pub mod waves;
pub mod why_not_moving;

use std::collections::{BTreeMap, BTreeSet};

use builds::Builds;
use coverage::{CoverageReport, Freshness};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
pub(crate) use why_not_moving::{Evidence, eligibility};
pub use why_not_moving::{Hold, Holds};

use super::{
    error::{FactoryError, FactoryErrorCode},
    event::{Event, EventId, Payload},
    fold::{self, Cut, LateRecord, Replay, ReplayReport},
    model::{BuildRef, PullRequestRef, Source, Subject, Timestamp},
};
use crate::{flow::log::Observation, plan::document::Plan};

/// The name on the wire.
pub const FORMAT: &str = "factory-view/1";

/// Repeatable CLI section selector.
#[derive(
    Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Deserialize, Serialize, clap::ValueEnum,
)]
#[serde(rename_all = "snake_case")]
#[value(rename_all = "snake_case")]
pub enum Section {
    /// Adapter evidence.
    Coverage,
    /// Plan batches, tickets and pulls.
    #[value(alias = "batches")]
    Timeline,
    /// Derived plan waves.
    #[value(alias = "batches_waves")]
    Waves,
    /// Dispatch holds.
    #[value(alias = "why-not-moving", alias = "why_not_moving")]
    WhyNotMoving,
    /// Merge order.
    #[value(alias = "merge-queue", alias = "merge_queue")]
    MergeQueue,
    /// What is delivered, what is left and what it waits on.
    Delivery,
    /// Build queue and outcomes.
    Builds,
    /// Baseline comparisons.
    Reports,
    /// Process observations.
    Readings,
    /// Forecast scoring.
    Scoreboard,
    /// Derived scores for matured forecast items.
    ForecastScores,
    /// Live stall evidence.
    Stalls,
    /// Latest interventions.
    Interventions,
}

/// A section, with source warnings kept alongside partial data.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum SectionResult<T> {
    /// Evidence available at this cut.
    Available {
        data: T,
        sources: BTreeMap<Source, Freshness>,
    },
    /// No derivation possible.
    Unavailable {
        code: FactoryErrorCode,
        reason: String,
    },
}

impl<T> SectionResult<T> {
    fn missing(code: FactoryErrorCode, reason: &str) -> Self {
        Self::Unavailable {
            code,
            reason: reason.into(),
        }
    }
}

/// The exact discriminator accepted by the reader.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
pub enum Format {
    /// First version.
    #[serde(rename = "factory-view/1")]
    One,
    /// Operation model projection.
    #[serde(rename = "factory-view/2")]
    Two,
}

/// The process viewer's read contract. Unselected sections are omitted.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct FactoryView {
    /// Versioned discriminator.
    pub format: Format,
    /// Program name.
    pub program: String,
    /// Revision of the intent.
    pub revision: Option<u64>,
    /// Reference time for all ages.
    pub at: Option<Timestamp>,
    /// Knowledge limit, when specified.
    pub known_at: Option<Timestamp>,
    /// Plan visibility.
    pub status: String,
    /// Failure reading the document or log.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<FactoryErrorCode>,
    /// Latest events and missing sources.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coverage: Option<SectionResult<CoverageReport>>,
    /// Recorded and derived state in plan order.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeline: Option<SectionResult<timeline::Timeline>>,
    /// Live Gantt metadata, requested explicitly.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gantt: Option<gantt::Details>,
    /// Current planning passes, lane evidence and tickets outside batches. Opt-in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planning: Option<crate::plan::analysis::PlanningReport>,
    /// Potential and observed concurrency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waves: Option<SectionResult<waves::Schedule>>,
    /// Shared eligibility answers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why_not_moving: Option<SectionResult<Holds>>,
    /// Landing sequence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merge_queue: Option<SectionResult<merge_queue::MergeQueue>>,
    /// Deliverables, milestones, releases and targets, selected explicitly so that the default
    /// factory-view/1 result keeps its shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delivery: Option<SectionResult<crate::plan::delivery::Report>>,
    /// Build evidence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builds: Option<SectionResult<Builds>>,
    /// Comparisons at dispatch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reports: Option<SectionResult<Vec<reports::Comparison>>>,
    /// Viewer observations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readings: Option<SectionResult<Vec<Observation>>>,
    /// Issued forecast ranges, supplied by FR-091.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scoreboard: Option<SectionResult<Vec<super::forecast::Issued>>>,
    /// Derived scores, selected explicitly to preserve the default factory-view/1 bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forecast_scores: Option<SectionResult<super::forecast::Scoreboard>>,
    /// Stall evidence, supplied by FR-092.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stalls: Option<SectionResult<Vec<stalls::Stall>>>,
    /// Latest round outcomes, supplied by FR-092.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interventions: Option<SectionResult<Vec<super::event::InterventionOutcome>>>,
}

impl FactoryView {
    pub(crate) fn select_contract(mut self, operation_model: bool) -> Self {
        if operation_model {
            self.format = Format::Two;
            return self;
        }
        self.format = Format::One;
        if let Some(details) = &mut self.gantt {
            details.handoffs = Default::default();
        }
        if let Some(SectionResult::Available { data, .. }) = &mut self.waves {
            data.plan.handoffs = Default::default();
        }
        fn legacy_holds(holds: &mut Vec<Hold>, at_ms: i64) {
            let (delivery, mut others): (Vec<_>, Vec<_>) =
                std::mem::take(holds).into_iter().partition(|hold| {
                    matches!(
                        hold,
                        Hold::DeliverableOpen { .. } | Hold::MilestoneOpen { .. }
                    )
                });
            let mut first = Vec::new();
            for hold in delivery
                .into_iter()
                .flat_map(|hold| legacy_delivery(hold, at_ms))
            {
                // One ticket may be named by a dependency and by what it delivers.
                let named = |other: &Hold| {
                    matches!((other, &hold),
                        (Hold::DependencyOpen { ticket: a, .. }, Hold::DependencyOpen { ticket: b, .. }) if a == b)
                };
                if !others.iter().chain(&first).any(named) {
                    first.push(hold);
                }
            }
            first.append(&mut others);
            *holds = first;
            for hold in holds {
                if let Hold::NamedHandoff { handoff } = hold {
                    *hold = Hold::ManualHold {
                        wait: crate::plan::document::Wait {
                            kind: None,
                            reason: handoff.to_string(),
                            on: handoff.owner.clone(),
                            since_ms: at_ms,
                            by: "plan".into(),
                            resumes_to: handoff.operation.from.clone(),
                        },
                    };
                }
            }
        }
        /// A hold of the delivery records in the kinds the first contract has.
        #[implements("FR-098-AC-10")]
        fn legacy_delivery(hold: Hold, at_ms: i64) -> Vec<Hold> {
            let (why, tickets, missing) = match hold {
                Hold::DeliverableOpen { need } => {
                    (need.to_string(), need.tickets.clone(), need.missing.clone())
                }
                Hold::MilestoneOpen { milestone } => (
                    format!("waits for milestone {}", milestone.milestone),
                    milestone.tickets.clone(),
                    milestone.missing.clone(),
                ),
                other => return vec![other],
            };
            tickets
                .into_iter()
                .map(|ticket| Hold::DependencyOpen {
                    ticket,
                    state: "open".into(),
                    source: Source::Plan,
                })
                .chain(missing.into_iter().map(|gap| Hold::ManualHold {
                    wait: crate::plan::document::Wait {
                        kind: None,
                        reason: format!("{why} ({gap})"),
                        on: None,
                        since_ms: at_ms,
                        by: "plan".into(),
                        resumes_to: String::new(),
                    },
                }))
                .collect()
        }
        fn legacy_rows(rows: &mut [timeline::Row], at_ms: i64) {
            for row in rows {
                legacy_holds(&mut row.holds, at_ms);
                legacy_rows(&mut row.tickets, at_ms);
            }
        }
        let at_ms = self.at.unwrap_or(Timestamp::EPOCH).millis();
        if let Some(SectionResult::Available { data, .. }) = &mut self.why_not_moving {
            for holds in data.values_mut() {
                legacy_holds(holds, at_ms);
            }
        }
        if let Some(SectionResult::Available { data, .. }) = &mut self.timeline {
            legacy_rows(&mut data.batches, at_ms);
            legacy_rows(&mut data.loose, at_ms);
            legacy_rows(&mut data.groups, at_ms);
        }
        self
    }

    /// Read the strict, shared contract.
    ///
    /// # Errors
    /// Returns the factory code for an invalid or unknown contract.
    #[implements("FR-090-AC-1")]
    pub fn parse(text: &str) -> Result<Self, FactoryError> {
        serde_json::from_str(text)
            .map_err(|error| FactoryError::new(FactoryErrorCode::Payload, error.to_string()))
    }

    pub(super) fn failed(program: &str, sections: &[Section], error: &FactoryError) -> Self {
        let selected = |s| sections.is_empty() || sections.contains(&s);
        Self {
            format: Format::One,
            program: program.into(),
            revision: None,
            at: None,
            known_at: None,
            status: "unavailable".into(),
            error: Some(error.code),
            coverage: selected(Section::Coverage)
                .then(|| SectionResult::missing(error.code, &error.message)),
            timeline: selected(Section::Timeline)
                .then(|| SectionResult::missing(error.code, &error.message)),
            gantt: None,
            planning: None,
            waves: selected(Section::Waves)
                .then(|| SectionResult::missing(error.code, &error.message)),
            why_not_moving: selected(Section::WhyNotMoving)
                .then(|| SectionResult::missing(error.code, &error.message)),
            merge_queue: selected(Section::MergeQueue)
                .then(|| SectionResult::missing(error.code, &error.message)),
            delivery: sections
                .contains(&Section::Delivery)
                .then(|| SectionResult::missing(error.code, &error.message)),
            builds: selected(Section::Builds)
                .then(|| SectionResult::missing(error.code, &error.message)),
            reports: selected(Section::Reports)
                .then(|| SectionResult::missing(error.code, &error.message)),
            readings: selected(Section::Readings)
                .then(|| SectionResult::missing(error.code, &error.message)),
            scoreboard: selected(Section::Scoreboard)
                .then(|| SectionResult::missing(error.code, &error.message)),
            forecast_scores: sections
                .contains(&Section::ForecastScores)
                .then(|| SectionResult::missing(error.code, &error.message)),
            stalls: selected(Section::Stalls)
                .then(|| SectionResult::missing(error.code, &error.message)),
            interventions: selected(Section::Interventions)
                .then(|| SectionResult::missing(error.code, &error.message)),
        }
    }
}

struct Context<'a> {
    plan: &'a Plan,
    revision: Option<u64>,
    events: &'a [&'a Event],
    lane_items: BTreeMap<&'a EventId, Vec<&'a str>>,
    at: Timestamp,
    by_request: BTreeMap<&'a BuildRef, &'a builds::Build>,
    builds: &'a Builds,
    moved: BTreeMap<&'a EventId, Vec<&'a str>>,
    evidence: &'a Evidence,
    holds: &'a Holds,
    rules: &'a super::fold::FoldRules,
    issued: &'a [super::forecast::Issued],
    forecast_issuances: BTreeSet<&'a super::model::ForecastId>,
    forecast_gap: Option<&'a str>,
    fold: &'a ReplayReport,
    late: &'a [LateRecord],
}

fn time(event: &Event) -> Timestamp {
    event.event_time.unwrap_or(event.observed_time)
}

fn pull(event: &Event) -> Option<PullRequestRef> {
    match &event.subject {
        Subject::PullRequest(pr) => Some(pr.clone()),
        Subject::Review(review) => Some(review.pull_request()),
        _ => match &event.payload {
            Payload::ReviewRequested(r) => Some(r.pull_request.clone()),
            Payload::ReviewRecorded(r) => Some(r.pull_request.clone()),
            Payload::ReviewDispositionRecorded(r) => Some(r.pull_request.clone()),
            Payload::ControllerMergeObserved(r) => Some(r.pull_request.clone()),
            _ => None,
        },
    }
}

fn section<T>(data: T, coverage: &CoverageReport, uses: &[Source]) -> SectionResult<T> {
    let sources = coverage
        .sources
        .iter()
        .filter(|(s, row)| uses.contains(s) && row.freshness != Freshness::Fresh)
        .map(|(s, row)| (*s, row.freshness))
        .collect();
    SectionResult::Available { data, sources }
}

fn ordered(events: &[Event], cut: Cut, revision: u64) -> (Vec<&Event>, Vec<LateRecord>) {
    let mut events = events
        .iter()
        .filter(|e| {
            cut.known_at.is_none_or(|t| e.observed_time <= t)
                && cut.at.is_none_or(|t| time(e) <= t)
                && fold::plan_revision(&e.payload).is_none_or(|r| r <= revision)
        })
        .collect::<Vec<_>>();
    let late = fold::lateness(&events)
        .into_iter()
        .map(|(event, delay_seconds)| LateRecord {
            event,
            delay_seconds,
        })
        .collect();
    events.sort_by(|a, b| fold::sort_key(a).cmp(&fold::sort_key(b)));
    (events, late)
}

/// Latest ticket-linked turns within the live observation window.
#[implements("FR-090-AC-2", "FR-090-AC-13")]
pub(crate) fn lane_turns(
    log: &[Event],
    revision: u64,
    now: i64,
) -> Result<BTreeMap<String, BTreeMap<String, i64>>, &'static str> {
    let at = Timestamp::from_millis(now).map_err(|_| "unavailable clock")?;
    let (events, late) = ordered(
        log,
        Cut {
            at: Some(at),
            known_at: Some(at),
        },
        revision,
    );
    let report = coverage::coverage(&events, &late, at);
    match report.sources[&Source::Lane].freshness {
        Freshness::Unavailable => return Err("lane source missing or interrupted"),
        Freshness::Stale => return Err("stale lane evidence"),
        Freshness::Fresh => {}
    }
    let mut turns = BTreeMap::<String, BTreeMap<String, i64>>::new();
    stalls::assigned_activity(events.into_iter(), |id, event| {
        if let (Subject::Lane(lane), Payload::LaneTurnEnded(_), Some(when)) =
            (&event.subject, &event.payload, event.event_time)
            && now.abs_diff(when.millis()) <= report.fresh_for_seconds * 1000
        {
            turns
                .entry(id.to_owned())
                .or_default()
                .insert(lane.as_str().to_owned(), when.millis());
        }
    });
    Ok(turns)
}

/// Event evidence for a live plan queue, read without contacting the adapters.
pub(crate) fn dispatch_evidence(plan: &Plan, events: &[Event], revision: u64) -> Evidence {
    let (events, late) = ordered(events, Cut::default(), revision);
    let at = events
        .iter()
        .map(|e| e.observed_time)
        .max()
        .unwrap_or(Timestamp::EPOCH);
    let coverage = coverage::coverage(&events, &late, at);
    let mut builds = builds::builds(plan, &events);
    if coverage.sources[&Source::Build].freshness != Freshness::Fresh {
        builds.hosts.clear();
    }
    why_not_moving::evidence(plan, &events, &builds, &coverage)
}

/// Derive a deterministic view. There is no write port or ambient clock.
#[must_use]
#[implements(
    "FR-090-AC-1",
    "FR-090-AC-4",
    "FR-090-AC-12",
    "FR-090-AC-14",
    "FR-089-AC-8"
)]
pub fn derive(input: &Replay<'_>, log: &[Event], cut: Cut, sections: &[Section]) -> FactoryView {
    derive_with_history(input, log, cut, sections, Ok(&[]))
}

/// The goals of the newest issued forecast, when it was made for the plan as it is at this cut, or
/// why there are none.
#[implements("FR-100-AC-6")]
fn delivery_forecast(
    newest: Option<&super::model::ForecastId>,
    issued: &[super::forecast::Issued],
    history: Option<&str>,
    revision: Option<u64>,
) -> Result<super::forecast::DeliveryForecast, String> {
    let newest = newest.ok_or("no forecast was issued")?;
    if let Some(reason) = history {
        return Err(format!("the forecast history cannot be read: {reason}"));
    }
    let record = issued
        .iter()
        .find(|record| record.id == *newest)
        .ok_or("the newest forecast is not in the forecast history")?;
    if Some(record.plan_revision) != revision {
        return Err(format!(
            "the newest forecast is for plan revision {}",
            record.plan_revision
        ));
    }
    if record.goals.is_empty() {
        return Err("the newest forecast has nothing left to deliver".to_owned());
    }
    Ok(super::forecast::DeliveryForecast {
        id: record.id.clone(),
        as_of: record.as_of,
        runs: record.runs,
        goals: record.goals.clone(),
        targets: record.targets.clone(),
    })
}

/// Join only the immutable records named by this cut's issuance events.
#[must_use]
#[implements("FR-090-AC-2", "FR-090-AC-4", "FR-090-AC-12")]
pub fn derive_with_history(
    input: &Replay<'_>,
    log: &[Event],
    cut: Cut,
    sections: &[Section],
    history: Result<&[super::forecast::Issued], &str>,
) -> FactoryView {
    derive_with_history_at(
        input,
        log,
        cut,
        sections,
        (super::forecast::ArchiveVersion::Legacy, history),
        None,
        None,
    )
    .select_contract(false)
}

pub(crate) fn derive_with_history_at(
    input: &Replay<'_>,
    log: &[Event],
    cut: Cut,
    sections: &[Section],
    history: (
        super::forecast::ArchiveVersion,
        Result<&[super::forecast::Issued], &str>,
    ),
    live_clock: Option<i64>,
    gantt_snapshot: Option<Result<&crate::WorkspaceSnapshot, &str>>,
) -> FactoryView {
    let selected = |s| sections.is_empty() || sections.contains(&s);
    let (events, late) = ordered(log, cut, input.plan_revision);
    let (version, history) = history;
    let issuances: Vec<_> = events
        .iter()
        .filter_map(|&event| {
            let Subject::Forecast(id) = &event.subject else {
                return None;
            };
            Some((id, event, version.issuance(&event.payload)?))
        })
        .collect();
    let issued: Vec<_> = issuances
        .iter()
        .filter_map(|&(id, event, fact)| {
            history.ok()?.iter().find(|record| {
                record.format == version.format()
                    && record.program.as_str() == input.program
                    && record.id == *id
                    && record.as_of == time(event)
                    && record.cutoff <= record.as_of
                    && fact.items.iter().eq(record.items.keys())
            })
        })
        .cloned()
        .collect();
    let history_complete = issued.len() == issuances.len();
    // Event revisions identify individual writes. The current document's
    // revision cannot identify a snapshot that excludes one of those writes.
    let revision = if cut.at.is_some() || cut.known_at.is_some() {
        events
            .iter()
            .filter_map(|e| fold::plan_revision(&e.payload))
            .max()
    } else {
        Some(input.plan_revision)
    };
    let intent = intent::intent(input.plan, log, &events, cut, input.plan_revision);
    let fold = fold::project_at(
        &Replay {
            plan: intent.as_ref(),
            ..*input
        },
        input.plan,
        log,
        cut,
    );
    let mut intent = intent;
    if !fold.admitted.is_empty() {
        intent.to_mut().handoffs.admitted.clone_from(&fold.admitted);
    }
    let plan = intent.as_ref();
    let projection = Replay { plan, ..*input };
    let at = cut
        .at
        .or(cut.known_at)
        .or_else(|| events.iter().map(|e| time(e).max(e.observed_time)).max())
        .unwrap_or(Timestamp::EPOCH);
    let coverage = coverage::coverage(&events, &late, at);
    let mut builds = builds::builds(plan, &events);
    if coverage.sources[&Source::Build].freshness != Freshness::Fresh {
        builds.hosts.clear();
    }
    let lifecycle = input
        .rules
        .of(fold::FoldKind::Change)
        .map(|kind| &kind.lifecycle);
    let clock = cut
        .at
        .or(cut.known_at)
        .map(Timestamp::millis)
        .or(live_clock)
        .unwrap_or(at.millis());
    let graph = crate::plan::handoff::Graph::new(plan, &plan.handoffs, lifecycle, clock)
        .with_admissions(
            input.rules.of(fold::FoldKind::Batch),
            input.rules.of(fold::FoldKind::Change),
        );
    let mut handoffs = graph.projection();
    if !handoffs.is_empty()
        && let Ok(program) = super::model::ProgramId::new(input.program)
    {
        let cut_at = Timestamp::from_millis(clock).unwrap_or(at);
        handoffs.identity = Some(graph.identity(program, revision, cut_at, cut.known_at));
    }
    for row in &mut handoffs.operations {
        let (kind, id) = if row.operation.subject.is_change() {
            (fold::FoldKind::Change, Some(row.operation.change.as_str()))
        } else {
            (fold::FoldKind::Batch, row.batch.as_deref())
        };
        row.observed_state = fold
            .items
            .iter()
            .find(|item| {
                item.kind == kind
                    && Some(item.id.as_str()) == id
                    && item.stays.iter().any(|stay| stay.entered.is_some())
            })
            .map(|item| item.state.clone());
        row.forecasts = issued
            .iter()
            .filter(|forecast| Some(forecast.plan_revision) == revision)
            .filter_map(|forecast| {
                let placement = forecast
                    .operations
                    .iter()
                    .find(|entry| entry.operation == row.operation)?
                    .clone();
                Some(super::forecast::OperationForecastLink {
                    id: forecast.id.clone(),
                    revision: forecast.plan_revision,
                    as_of: forecast.as_of,
                    placement,
                })
            })
            .collect();
        use crate::plan::handoff::ForecastStatus;
        row.forecast_status = Some(if !row.forecasts.is_empty() {
            ForecastStatus::Joined
        } else if history.is_err() || !history_complete {
            ForecastStatus::ArchiveUnavailable
        } else if issued.is_empty() {
            ForecastStatus::NotIssued
        } else if issued
            .iter()
            .all(|forecast| Some(forecast.plan_revision) != revision)
        {
            ForecastStatus::RevisionMismatch
        } else {
            ForecastStatus::OperationMissing
        });
    }
    let mut evidence = why_not_moving::evidence(plan, &events, &builds, &coverage).at(clock);
    evidence.include_handoffs(&handoffs);
    let holds = why_not_moving::explain(plan, &evidence, input.rules);
    let gantt = gantt_snapshot.map(|snapshot| {
        let mut details = gantt::details(plan, &events, Some(&builds), snapshot);
        details.handoffs = handoffs.clone();
        details
    });
    let mut lane_items: BTreeMap<&EventId, Vec<&str>> = BTreeMap::new();
    stalls::assigned_activity(events.iter().copied(), |id, event| {
        lane_items.entry(&event.id).or_default().push(id);
    });
    // Timeline and stall checks visit each event for each plan row. A single
    // event may move several rows, and a request may serve several subjects.
    let mut moved: BTreeMap<&EventId, Vec<&str>> = BTreeMap::new();
    for step in &fold.moves {
        moved.entry(&step.event).or_default().push(&step.item.id);
    }
    let cx = Context {
        plan,
        revision,
        events: &events,
        lane_items,
        fold: &fold,
        at,
        by_request: builds.requests.iter().map(|b| (&b.request, b)).collect(),
        builds: &builds,
        moved,
        evidence: &evidence,
        holds: &holds,
        rules: input.rules,
        issued: &issued,
        forecast_issuances: issuances.iter().map(|&(id, _, _)| id).collect(),
        forecast_gap: history.err(),
        late: &late,
    };
    use Source::{Build, Controller, Factory, Lane, Plan as Intent, Repo, Review, Token, Tracker};
    let dispatch = &[Intent, Build, Repo, Tracker, Review, Lane];
    let status = if plan.changes.is_empty() && plan.batches.is_empty() {
        "no plan recorded"
    } else {
        "available"
    };
    FactoryView {
        format: Format::One,
        program: input.program.to_owned(),
        revision,
        at: Some(at),
        known_at: cut.known_at,
        status: status.into(),
        error: None,
        coverage: selected(Section::Coverage).then(|| section(coverage.clone(), &coverage, &[])),
        timeline: selected(Section::Timeline)
            .then(|| section(timeline::timeline(&cx), &coverage, &Source::ALL)),
        gantt,
        planning: None,
        waves: selected(Section::Waves).then(|| {
            let mut schedule = waves::schedule(plan, &events, &builds, &holds, evidence.at);
            schedule.plan.handoffs = handoffs;
            section(schedule, &coverage, dispatch)
        }),
        why_not_moving: selected(Section::WhyNotMoving)
            .then(|| section(holds.clone(), &coverage, dispatch)),
        merge_queue: selected(Section::MergeQueue)
            .then(|| section(merge_queue::merge_queue(&cx), &coverage, dispatch)),
        delivery: sections.contains(&Section::Delivery).then(|| {
            let mut report = crate::plan::delivery::report(
                plan,
                input.rules.of(fold::FoldKind::Change),
                Some(clock),
            );
            if !plan.delivery.is_empty() {
                let newest = issuances.last().map(|(id, _, _)| *id);
                match delivery_forecast(newest, &issued, history.err(), revision) {
                    Ok(forecast) => report.forecast = Some(forecast),
                    Err(reason) => report.no_forecast = Some(reason),
                }
            }
            section(report, &coverage, &[Intent])
        }),
        builds: selected(Section::Builds)
            .then(|| section(builds.clone(), &coverage, &[Intent, Build])),
        reports: selected(Section::Reports).then(|| {
            section(
                reports::reports(&cx),
                &coverage,
                &[Intent, Repo, Review, Token, Build, Lane, Tracker],
            )
        }),
        readings: selected(Section::Readings).then(|| {
            section(
                readings::readings(&cx),
                &coverage,
                &[Intent, Tracker, Repo, Review, Build, Controller],
            )
        }),
        scoreboard: selected(Section::Scoreboard).then(|| match history {
            Err(reason) => SectionResult::missing(FactoryErrorCode::SourceUnreadable, reason),
            Ok(_) if issued.is_empty() => {
                SectionResult::missing(FactoryErrorCode::NoEstimate, "no recorded forecast range")
            }
            Ok(_) => section(issued.clone(), &coverage, &[Factory, Intent]),
        }),
        forecast_scores: sections
            .contains(&Section::ForecastScores)
            .then(|| match history {
                Err(reason) => SectionResult::missing(FactoryErrorCode::SourceUnreadable, reason),
                Ok(_) if issued.is_empty() => SectionResult::missing(
                    FactoryErrorCode::NoEstimate,
                    "no recorded forecast range",
                ),
                Ok(_) if !history_complete => SectionResult::missing(
                    FactoryErrorCode::NoEstimate,
                    "issued forecast history is incomplete",
                ),
                Ok(_) => match forecast_scoreboard(&issued, &fold, input.rules, &events) {
                    Ok(board) => section(board, &coverage, &[Factory, Intent]),
                    Err(error) => SectionResult::missing(error.code, &error.message),
                },
            }),
        stalls: selected(Section::Stalls).then(|| live_stalls(&projection, &cx, &coverage)),
        interventions: selected(Section::Interventions).then(|| {
            let last = events.iter().rev().find_map(|e| match &e.payload {
                Payload::FactoryRoundRecorded(r) => Some(r.round),
                _ => None,
            });
            let verdicts = events
                .iter()
                .filter_map(|e| match &e.payload {
                    Payload::FactoryInterventionOutcome(o) if Some(o.round) == last => {
                        Some(o.clone())
                    }
                    _ => None,
                })
                .collect();
            section(verdicts, &coverage, &[Factory])
        }),
    }
}

fn forecast_scoreboard(
    issued: &[super::forecast::Issued],
    fold: &ReplayReport,
    rules: &super::fold::FoldRules,
    events: &[&Event],
) -> Result<super::forecast::Scoreboard, FactoryError> {
    use super::{
        fold::FoldKind,
        forecast::{score, scoreboard},
    };

    let mut scores = Vec::new();
    for forecast in issued {
        for item_id in forecast.items.keys() {
            let voided = events.iter().any(|event| {
                event.subject == Subject::Forecast(forecast.id.clone())
                    && matches!(
                        &event.payload,
                        Payload::FactoryForecastVoided(voided) if voided.item == *item_id
                    )
            });
            if voided {
                continue;
            }
            let Some(item) = fold.items.iter().find(|item| {
                item.id == item_id.as_str()
                    && matches!(item.kind, FoldKind::Change | FoldKind::Batch)
                    && rules
                        .of(item.kind)
                        .is_some_and(|kind| kind.lifecycle.is_final(&item.state))
            }) else {
                continue;
            };
            let Some(actual) = item
                .stays
                .iter()
                .rev()
                .find(|stay| stay.state == item.state && !stay.observed_after && !stay.incomplete)
                .and_then(|stay| stay.entered)
                .filter(|actual| *actual > forecast.cutoff)
            else {
                continue;
            };
            if let Some(score) = score(forecast, item_id, actual)? {
                scores.push(score);
            }
        }
    }
    Ok(scoreboard(scores))
}

fn live_stalls(
    input: &Replay<'_>,
    cx: &Context<'_>,
    coverage: &CoverageReport,
) -> SectionResult<Vec<stalls::Stall>> {
    use super::fold::FoldKind;
    use crate::logjam::{DEFAULT_STUCK_AFTER_SECONDS, LogjamInput};
    let mut timers = Vec::new();
    for kind in [FoldKind::Change, FoldKind::Batch, FoldKind::LandingGroup] {
        let Some(pack) = input.rules.of(kind) else {
            continue;
        };
        match stalls::StateTimer::from_pack(kind, &pack.pack) {
            Ok(items) => timers.extend(items),
            Err(error) => return SectionResult::missing(error.code, &error.message),
        }
    }
    if timers.is_empty() {
        return SectionResult::missing(
            FactoryErrorCode::SourceUnreadable,
            "no lifecycle timers recorded",
        );
    }
    let now = cx.at.millis().div_euclid(1000);
    let snapshot = crate::model::WorkspaceSnapshot {
        issues: Vec::new(),
        projects: Vec::new(),
        fetched_at: now,
    };
    let members = cx.plan.changes.iter().map(|c| c.ticket.clone()).collect();
    let facts = crate::logjam_facts::WaitFacts::default();
    let input = LogjamInput {
        program: input.program,
        snapshot: &snapshot,
        members: &members,
        now,
        stuck_after_seconds: DEFAULT_STUCK_AFTER_SECONDS,
        api_limit_until: None,
        facts: &facts,
    };
    let events = cx.events.iter().map(|e| (*e).clone()).collect::<Vec<_>>();
    section(
        stalls::derive(cx.plan, cx.fold, &events, &timers, &input, cx.at.millis()),
        coverage,
        &Source::ALL,
    )
}
