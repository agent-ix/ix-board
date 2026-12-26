// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Live stalls derived from the factory fold (FR-092).

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::super::event::{BuildSubject, BuildSubjectKind, Event, Payload};
use super::super::fold::{FoldKind, ItemKey, ReplayReport};
use super::super::model::{BuildRef, PullRequestRef, Subject, Ticket};
use crate::logjam::{Cause, Flag, NOT_RECORDED};
use crate::plan::document::Plan;

/// A timer supplied by the knowledge-base pack for one lifecycle state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateTimer {
    /// The plan item kind.
    pub kind: FoldKind,
    /// The lifecycle state the timer applies to.
    pub state: String,
    /// The allowed quiet time, in seconds.
    pub seconds: u64,
}

/// One live stall from the current fold.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Stall {
    /// The open plan item.
    pub item: ItemKey,
    /// Its current fold state.
    pub state: String,
    /// Its cause, or `not_recorded` when no source explains it.
    pub cause: Cause,
    /// Evidence for the cause.
    pub evidence: Vec<String>,
    /// The owner named by the cause source.
    pub owner: String,
    /// The next action named by the cause source.
    pub action: String,
    /// Whole seconds since the last progress event or state entry.
    pub quiet_seconds: u64,
}

/// Derives live stalls from the open plan items and the replayed event stream.
///
/// `timers` are the state timers read from the knowledge-base pack. `causes` contains existing
/// FR-085 logjam flags. A wait is omitted when its cause has resolved and therefore has no flag;
/// an unresolved wait without a known cause has a `not_recorded` flag.
#[must_use]
#[implements("FR-092-AC-1", "FR-092-AC-2", "FR-092-AC-3", "FR-092-AC-4")]
pub fn derive(
    plan: &Plan,
    replay: &ReplayReport,
    events: &[Event],
    timers: &[StateTimer],
    causes: &[Flag],
    now_ms: i64,
) -> Vec<Stall> {
    let mut stalls = Vec::new();
    let pull_tickets: BTreeMap<PullRequestRef, Ticket> = events
        .iter()
        .filter_map(|event| match (&event.subject, &event.payload) {
            (Subject::PullRequest(pull), Payload::RepoPullOpened(opened)) => {
                opened.ticket.clone().map(|ticket| (pull.clone(), ticket))
            }
            _ => None,
        })
        .collect();
    for item in &replay.items {
        if !matches!(
            item.kind,
            FoldKind::Change | FoldKind::Batch | FoldKind::LandingGroup
        ) {
            continue;
        }
        let Some(status) = plan.status(&item.id) else {
            continue;
        };
        if status.ended {
            continue;
        }
        let Some(timer) = timers
            .iter()
            .find(|timer| timer.kind == item.kind && timer.state == item.state)
        else {
            continue;
        };
        let key = ItemKey {
            kind: item.kind,
            id: item.id.clone(),
        };
        let explanation = causes
            .iter()
            .find(|flag| flag.ticket.eq_ignore_ascii_case(&item.id));
        if status.wait.is_some() && explanation.is_none() {
            continue;
        }

        let mut last_progress_ms = item
            .stays
            .iter()
            .rev()
            .find(|stay| stay.state == item.state && stay.left.is_none())
            .and_then(|stay| stay.entered)
            .map(|entered| entered.millis());
        let mut active_builds: BTreeMap<BuildRef, (i64, bool)> = BTreeMap::new();
        for event in events {
            let at_ms = event.event_time.unwrap_or(event.observed_time).millis();
            if at_ms > now_ms || !event_reaches_item(event, &key, plan, &pull_tickets) {
                continue;
            }
            last_progress_ms = Some(last_progress_ms.map_or(at_ms, |last| last.max(at_ms)));
            if let (Subject::Build(build), Payload::BuildStarted(started)) =
                (&event.subject, &event.payload)
                && serves_item(&started.subjects, &key, plan)
            {
                update_build(&mut active_builds, build, at_ms, true);
            }
            if let (Subject::Build(build), Payload::BuildEnded(ended)) =
                (&event.subject, &event.payload)
                && serves_item(&ended.subjects, &key, plan)
            {
                update_build(&mut active_builds, build, at_ms, false);
            }
        }
        if active_builds.values().any(|(_, active)| *active) {
            continue;
        }
        let Some(last_progress_ms) = last_progress_ms else {
            continue;
        };
        let quiet_seconds = u64::try_from(now_ms.saturating_sub(last_progress_ms).max(0) / 1000)
            .unwrap_or(u64::MAX);
        if quiet_seconds <= timer.seconds {
            continue;
        }

        let (cause, evidence, owner, action) = explanation.map_or_else(
            || {
                (
                    Cause::NotRecorded,
                    Vec::new(),
                    NOT_RECORDED.to_owned(),
                    NOT_RECORDED.to_owned(),
                )
            },
            |explanation| {
                (
                    explanation.cause,
                    explanation.evidence.clone(),
                    explanation.owner.clone(),
                    explanation.action.clone(),
                )
            },
        );
        stalls.push(Stall {
            item: key,
            state: item.state.clone(),
            cause,
            evidence,
            owner,
            action,
            quiet_seconds,
        });
    }
    stalls.sort_by(|left, right| {
        right
            .quiet_seconds
            .cmp(&left.quiet_seconds)
            .then_with(|| left.item.cmp(&right.item))
    });
    stalls
}

fn event_reaches_item(
    event: &Event,
    item: &ItemKey,
    plan: &Plan,
    pull_tickets: &BTreeMap<PullRequestRef, Ticket>,
) -> bool {
    let names = |subject: &Subject| match (item.kind, subject) {
        (FoldKind::Change, Subject::Change(ticket)) => {
            plan_contains_item(plan, item, ticket.as_str())
        }
        (FoldKind::Batch, Subject::Batch(batch)) => batch.as_str() == item.id,
        (FoldKind::LandingGroup, Subject::LandingGroup(group)) => group.as_str() == item.id,
        (FoldKind::Change, Subject::PullRequest(pull)) => pull_tickets
            .get(pull)
            .is_some_and(|ticket| ticket.as_str() == item.id),
        _ => false,
    };
    if names(&event.subject) || event.related.iter().any(names) {
        return true;
    }
    match &event.payload {
        Payload::BuildQueued(payload) => serves_item(&payload.subjects, item, plan),
        Payload::BuildAdmitted(payload) => serves_item(&payload.subjects, item, plan),
        Payload::BuildStarted(payload) => serves_item(&payload.subjects, item, plan),
        Payload::BuildEnded(payload) => serves_item(&payload.subjects, item, plan),
        Payload::LaneAssigned(payload) => plan_contains_item(plan, item, payload.item.as_str()),
        _ => false,
    }
}

fn plan_contains_item(plan: &Plan, item: &ItemKey, id: &str) -> bool {
    match item.kind {
        FoldKind::Change => item.id == id,
        FoldKind::Batch => {
            item.id == id
                || plan
                    .batch(&item.id)
                    .is_some_and(|batch| batch.members.iter().any(|member| member == id))
        }
        FoldKind::LandingGroup => {
            item.id == id
                || plan.landing_group(&item.id).is_some_and(|group| {
                    group.members.iter().any(|member| {
                        member.batch == id
                            || plan.batch(&member.batch).is_some_and(|batch| {
                                batch.members.iter().any(|ticket| ticket == id)
                            })
                    })
                })
        }
        _ => false,
    }
}

fn serves_item(subjects: &[BuildSubject], item: &ItemKey, plan: &Plan) -> bool {
    subjects.iter().any(|subject| match subject.kind {
        BuildSubjectKind::Ticket => plan_contains_item(plan, item, subject.id.as_str()),
        BuildSubjectKind::Batch => match item.kind {
            FoldKind::Batch => subject.id.as_str() == item.id,
            FoldKind::LandingGroup => plan_contains_item(plan, item, subject.id.as_str()),
            _ => false,
        },
        BuildSubjectKind::LandingGroup => {
            item.kind == FoldKind::LandingGroup && subject.id.as_str() == item.id
        }
    })
}

fn update_build(
    active: &mut BTreeMap<BuildRef, (i64, bool)>,
    build: &BuildRef,
    at_ms: i64,
    running: bool,
) {
    if active
        .get(build)
        .is_none_or(|(previous, _)| at_ms >= *previous)
    {
        active.insert(build.clone(), (at_ms, running));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::factory::event::{EventId, NewEvent, Started};
    use crate::factory::model::{BuildRef, ItemId, RequestId, StoreId, TimeQuality, Timestamp};
    use crate::plan::document::{Change, Status, Wait};

    fn timestamp(millis: i64) -> Timestamp {
        Timestamp::from_millis(millis).expect("timestamp is valid")
    }

    fn make_plan(state: &str, wait: Option<Wait>) -> Plan {
        Plan {
            changes: vec![Change {
                ticket: "SWM-1".to_owned(),
                repository: "agent-ix/ix-board".to_owned(),
                radius: None,
                status: Status {
                    lifecycle: "SM-CODE-FACTORY-CHANGE".to_owned(),
                    state: state.to_owned(),
                    since_ms: 0,
                    lane: None,
                    wait,
                    ended: false,
                },
            }],
            ..Plan::default()
        }
    }

    fn replay(state: &str, entered: i64, closed_wait: bool) -> ReplayReport {
        ReplayReport {
            format: "factory-replay/1".to_owned(),
            program: "FPC".to_owned(),
            revision: 2,
            items: vec![crate::factory::fold::ItemReport {
                kind: FoldKind::Change,
                id: "SWM-1".to_owned(),
                state: state.to_owned(),
                facts: BTreeMap::new(),
                stays: vec![crate::factory::fold::Stay {
                    state: if closed_wait { "Waiting" } else { state }.to_owned(),
                    entered: Some(timestamp(entered)),
                    left: closed_wait.then(|| timestamp(entered + 1_000)),
                    seconds: Some(1),
                    incomplete: false,
                    observed_after: false,
                }],
            }],
            moves: Vec::new(),
            no_moves: Vec::new(),
            late_events: Vec::new(),
            unapplied: Vec::new(),
            findings: Vec::new(),
            disagreements: Vec::new(),
        }
    }

    fn timer(state: &str, seconds: u64) -> Vec<StateTimer> {
        vec![StateTimer {
            kind: FoldKind::Change,
            state: state.to_owned(),
            seconds,
        }]
    }

    fn build_started(at: i64) -> Event {
        let store = StoreId::new("store").expect("store id is valid");
        let request = RequestId::new("request").expect("request id is valid");
        let ticket = ItemId::new("SWM-1").expect("item id is valid");
        let subject = BuildSubject {
            kind: BuildSubjectKind::Ticket,
            id: ticket,
            head: None,
            base: None,
        };
        Event {
            fact: NewEvent {
                id: EventId::new(crate::factory::model::Source::Build, "request:started")
                    .expect("event id is valid"),
                host: None,
                subject: Subject::Build(BuildRef {
                    store_id: store,
                    request_id: request,
                }),
                related: Vec::new(),
                event_time: Some(timestamp(at)),
                time_quality: TimeQuality::Exact,
                payload: Payload::BuildStarted(Started {
                    subjects: vec![subject],
                }),
            },
            observed_time: timestamp(at),
        }
    }

    #[test]
    fn quiet_fold_state_is_a_stall_even_when_tracker_state_is_backlog() {
        let plan = make_plan("Backlog", None);
        let replay = replay("Building", 1_000, false);
        let result = derive(
            &plan,
            &replay,
            &[],
            &timer("Building", 30),
            &[],
            62_000,
        );

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].state, "Building");
        assert_eq!(result[0].quiet_seconds, 61);
        assert_eq!(result[0].cause, Cause::NotRecorded);
        assert_eq!(result[0].owner, NOT_RECORDED);
        assert_eq!(result[0].action, NOT_RECORDED);
    }

    #[test]
    fn running_build_is_progress_and_resolved_wait_is_omitted() {
        let plan = make_plan("Building", None);
        let replay = replay("Building", 1_000, false);
        let result = derive(
            &plan,
            &replay,
            &[build_started(2_000)],
            &timer("Building", 30),
            &[],
            62_000,
        );
        assert!(result.is_empty());

        let resolved = make_plan(
            "Building",
            Some(Wait {
                reason: "waiting for review".to_owned(),
                on: None,
                since_ms: 1,
                by: "lead".to_owned(),
                resumes_to: "Building".to_owned(),
            }),
        );
        let result = derive(
            &resolved,
            &replay,
            &[],
            &timer("Building", 30),
            &[],
            62_000,
        );
        assert!(result.is_empty());
    }

    #[test]
    fn a_closed_historical_wait_does_not_replace_the_current_state_entry() {
        let mut plan = make_plan("Building", None);
        plan.changes[0].status.since_ms = 60_000;
        let replay = replay("Building", 60_000, true);
        let result = derive(
            &plan,
            &replay,
            &[],
            &timer("Building", 30),
            &[],
            62_000,
        );
        assert!(result.is_empty());
    }

    #[test]
    fn causes_supply_the_existing_logjam_explanation() {
        let plan = make_plan("Building", None);
        let replay = replay("Building", 1_000, false);
        let causes = vec![Flag {
            ticket: "SWM-1".to_owned(),
            title: "SWM-1".to_owned(),
            idle_seconds: 61,
            stuck_since_ms: 31_000,
            cause: Cause::Dependency,
            evidence: vec!["SWM-2".to_owned()],
            owner: "Ada".to_owned(),
            action: "land SWM-2".to_owned(),
        }];
        let result = derive(&plan, &replay, &[], &timer("Building", 30), &causes, 62_000);

        assert_eq!(result[0].cause, Cause::Dependency);
        assert_eq!(result[0].evidence, ["SWM-2"]);
        assert_eq!(result[0].owner, "Ada");
        assert_eq!(result[0].action, "land SWM-2");
    }
}
