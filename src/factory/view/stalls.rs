// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Live stalls derived from the factory fold (FR-092).

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::super::event::{BuildSubject, BuildSubjectKind, Event, Payload};
use super::super::fold::{FoldKind, ItemKey, ReplayReport};
use super::super::model::{BuildRef, LaneName, PullRequestRef, Subject, Ticket};
use crate::factory::error::{FactoryError, FactoryErrorCode};
use crate::flow::pack::{MeasureKind, Pack};
use crate::logjam::{Cause, Flag, LogjamInput, NOT_RECORDED};
use crate::model::{Issue, IssueId};
use crate::plan::document::{Kind, Plan, Wait};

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

impl StateTimer {
    /// Reads dwell timers from the pack's loaded measures.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Payload`] when a timer target is negative or a state has two timers.
    pub fn from_pack(kind: FoldKind, pack: &Pack) -> Result<Vec<Self>, FactoryError> {
        let mut timers = Vec::new();
        for measure in &pack.measures {
            if measure.kind != MeasureKind::DwellMax {
                continue;
            }
            let (Some(state), Some(target)) = (&measure.state, measure.target) else {
                continue;
            };
            let seconds = u64::try_from(target).map_err(|_| {
                FactoryError::new(
                    FactoryErrorCode::Payload,
                    format!("timer {} has a negative target {target}", measure.id),
                )
            })?;
            if timers.iter().any(|timer: &Self| timer.state == *state) {
                return Err(FactoryError::new(
                    FactoryErrorCode::Payload,
                    format!(
                        "pack {} declares more than one timer for state {state}",
                        pack.domain
                    ),
                ));
            }
            timers.push(Self {
                kind,
                state: state.clone(),
                seconds,
            });
        }
        Ok(timers)
    }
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
/// `timers` come from the loaded knowledge-base pack. Cause explanations use logjam's first-match
/// rules on every plan ticket, including tickets whose tracker state is Backlog. A wait is omitted
/// only when its named cause no longer matches the current explanation.
#[must_use]
#[implements("FR-092-AC-1", "FR-092-AC-2", "FR-092-AC-3", "FR-092-AC-4")]
pub fn derive(
    plan: &Plan,
    replay: &ReplayReport,
    events: &[Event],
    timers: &[StateTimer],
    logjam: &LogjamInput<'_>,
    now_ms: i64,
) -> Vec<Stall> {
    let mut stalls = Vec::new();
    let by_id: BTreeMap<IssueId, &Issue> = logjam
        .snapshot
        .issues
        .iter()
        .map(|issue| (issue.id.clone(), issue))
        .collect();
    let api_limited = logjam
        .api_limit_until
        .is_some_and(|until| until > now_ms.div_euclid(1000));
    let lane_turns = lane_turn_progress(plan, events, now_ms);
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
        let explanation = item_tickets(plan, &key)
            .iter()
            .filter_map(|ticket| {
                logjam
                    .snapshot
                    .issues
                    .iter()
                    .find(|issue| issue.identifier.eq_ignore_ascii_case(ticket))
            })
            .map(|issue| crate::logjam::explain(issue, &by_id, logjam.facts, api_limited))
            .find(|flag| flag.cause != Cause::NotRecorded)
            .or_else(|| {
                item_tickets(plan, &key)
                    .iter()
                    .filter_map(|ticket| {
                        logjam
                            .snapshot
                            .issues
                            .iter()
                            .find(|issue| issue.identifier.eq_ignore_ascii_case(ticket))
                    })
                    .next()
                    .map(|issue| crate::logjam::explain(issue, &by_id, logjam.facts, api_limited))
            });
        if status
            .wait
            .as_ref()
            .zip(explanation.as_ref())
            .is_some_and(|(wait, flag)| !wait_has_active_cause(wait, flag))
        {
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
        let lane_progress_ms = lane_turns.get(&key).copied();
        let last_progress_ms =
            lane_progress_ms.map_or(last_progress_ms, |lane_at| last_progress_ms.max(lane_at));
        let quiet_millis =
            u64::try_from(now_ms.saturating_sub(last_progress_ms).max(0)).unwrap_or(u64::MAX);
        if u128::from(quiet_millis) <= u128::from(timer.seconds) * 1_000 {
            continue;
        }
        let quiet_seconds = quiet_millis / 1_000;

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

fn item_tickets(plan: &Plan, item: &ItemKey) -> Vec<String> {
    match item.kind {
        FoldKind::Change => vec![item.id.clone()],
        FoldKind::Batch => plan
            .batch(&item.id)
            .map(|batch| batch.members.clone())
            .unwrap_or_default(),
        FoldKind::LandingGroup => plan
            .landing_group(&item.id)
            .into_iter()
            .flat_map(|group| &group.members)
            .filter_map(|member| plan.batch(&member.batch))
            .flat_map(|batch| batch.members.clone())
            .collect(),
        _ => Vec::new(),
    }
}

fn wait_has_active_cause(wait: &Wait, flag: &Flag) -> bool {
    if let Some(kind) = wait.kind {
        return flag.cause == Cause::RecordedWait(kind) || flag.cause == Cause::NotRecorded;
    }
    if flag.cause == Cause::NotRecorded {
        return true;
    }
    if flag.cause == Cause::ApiLimit {
        return true;
    }
    let Some(on) = wait.target() else {
        return false;
    };
    if flag.cause == Cause::WaitingOnOwner {
        return on.eq_ignore_ascii_case(crate::logjam_facts::OWNER);
    }
    flag.evidence
        .iter()
        .any(|evidence| evidence.eq_ignore_ascii_case(on))
}

/// Resolve hooks in the order assignments took effect. A lane in today's plan
/// alone cannot tell us who owned an earlier turn.
#[implements("FR-090-AC-2", "FR-092-AC-1")]
pub(super) fn assigned_activity<'a>(
    events: impl Iterator<Item = &'a Event>,
    mut visit: impl FnMut(&'a str, &'a Event),
) {
    let mut ordered: Vec<_> = events
        .filter(|e| {
            matches!(
                e.payload,
                Payload::LaneAssigned(_)
                    | Payload::PlanAssigned(_)
                    | Payload::PlanRecordTakenBack(_)
                    | Payload::LaneTurnEnded(_)
                    | Payload::LaneWentQuiet(_)
            )
        })
        .collect();
    ordered.sort_by_key(|event| (super::time(event), event.observed_time, &event.id));
    // Preserve dated releases so a later hook cannot restore an old assignment.
    let mut assigned: BTreeMap<&str, Option<&LaneName>> = BTreeMap::new();
    for event in ordered {
        match (&event.subject, &event.payload) {
            (Subject::Lane(lane), Payload::LaneAssigned(payload)) => {
                assigned.insert(payload.item.as_str(), Some(lane));
            }
            (_, Payload::PlanAssigned(payload)) => {
                assigned.insert(payload.item.as_str(), payload.lane.as_ref());
            }
            (_, Payload::PlanRecordTakenBack(payload)) => {
                if assigned
                    .get(payload.item.as_str())
                    .is_none_or(|owner| *owner == Some(&payload.lane))
                {
                    assigned.insert(payload.item.as_str(), None);
                }
            }
            (Subject::Lane(lane), Payload::LaneTurnEnded(_) | Payload::LaneWentQuiet(_)) => {
                // A hook linked by the ledger carries the full membership at its
                // source time, even when --since excluded its assignment event.
                if !event.related.is_empty() {
                    for subject in &event.related {
                        if let Subject::Change(ticket) = subject
                            && assigned
                                .get(ticket.as_str())
                                .is_none_or(|owner| *owner == Some(lane))
                        {
                            visit(ticket.as_str(), event);
                        }
                    }
                } else {
                    for (&id, &owner) in &assigned {
                        if owner == Some(lane) {
                            visit(id, event);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

#[implements("FR-092-AC-1", "FR-092-AC-2")]
fn lane_turn_progress(plan: &Plan, events: &[Event], now_ms: i64) -> BTreeMap<ItemKey, i64> {
    let mut progress = BTreeMap::new();
    let items: Vec<ItemKey> = [
        (Kind::Change, FoldKind::Change),
        (Kind::Batch, FoldKind::Batch),
        (Kind::LandingGroup, FoldKind::LandingGroup),
    ]
    .into_iter()
    .flat_map(|(plan_kind, fold_kind)| {
        plan.ids(plan_kind).into_iter().map(move |id| ItemKey {
            kind: fold_kind,
            id: id.to_owned(),
        })
    })
    .collect();

    assigned_activity(events.iter(), |assigned_id, event| {
        let at_ms = super::time(event).millis();
        // A quiet observation is activity on the timeline, but not progress.
        if at_ms <= now_ms && matches!(event.payload, Payload::LaneTurnEnded(_)) {
            for item in &items {
                if plan_contains_item(plan, item, assigned_id) {
                    progress.insert(item.clone(), at_ms);
                }
            }
        }
    });
    progress
}

fn event_reaches_item(
    event: &Event,
    item: &ItemKey,
    plan: &Plan,
    pull_tickets: &BTreeMap<PullRequestRef, Ticket>,
) -> bool {
    // Only the assignment-aware lane progress pass can credit a turn. Silence
    // remains a timeline observation and never restarts the progress timer.
    if matches!(
        event.payload,
        Payload::LaneTurnEnded(_) | Payload::LaneWentQuiet(_)
    ) {
        return false;
    }
    let names = |subject: &Subject| match (item.kind, subject) {
        (FoldKind::Change, Subject::Change(ticket)) => {
            plan_contains_item(plan, item, ticket.as_str())
        }
        (FoldKind::Batch, Subject::Batch(batch)) => batch.as_str() == item.id,
        (FoldKind::LandingGroup, Subject::LandingGroup(group)) => group.as_str() == item.id,
        (FoldKind::Change, Subject::PullRequest(pull)) => pull_tickets
            .get(pull)
            .is_some_and(|ticket| plan_contains_item(plan, item, ticket.as_str())),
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
        Payload::PlanAssigned(payload) => plan_contains_item(plan, item, payload.item.as_str()),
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
    use std::collections::BTreeSet;
    use std::path::Path;

    use crate::factory::event::{EventId, LaneAssigned, NewEvent, Started, TurnEnded};
    use crate::factory::model::{
        BuildRef, ItemId, LaneName, RequestId, StoreId, TimeQuality, Timestamp,
    };
    use crate::flow::pack::{Measure, MeasureKind};
    use crate::logjam::{DEFAULT_STUCK_AFTER_SECONDS, LogjamInput};
    use crate::logjam_facts::WaitFacts;
    use crate::model::{
        Issue, IssueId, PullRequestFact, PullRequestStatus, TeamKey, WorkflowStateType,
        WorkspaceSnapshot,
    };
    use crate::plan::document::{Change, Status, Wait};
    use ix_trace_rs::trace;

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

    fn replay(state: &str, entered: i64, historical_wait: bool) -> ReplayReport {
        let mut stays = Vec::new();
        if historical_wait {
            stays.push(crate::factory::fold::Stay {
                state: "Waiting".to_owned(),
                entered: Some(timestamp(entered.saturating_sub(2_000))),
                left: Some(timestamp(entered.saturating_sub(1_000))),
                seconds: Some(1),
                incomplete: false,
                observed_after: false,
            });
        }
        stays.push(crate::factory::fold::Stay {
            state: state.to_owned(),
            entered: Some(timestamp(entered)),
            left: None,
            seconds: None,
            incomplete: false,
            observed_after: false,
        });
        ReplayReport {
            format: "factory-replay/1".to_owned(),
            program: "FPC".to_owned(),
            revision: 2,
            items: vec![crate::factory::fold::ItemReport {
                kind: FoldKind::Change,
                id: "SWM-1".to_owned(),
                state: state.to_owned(),
                facts: BTreeMap::new(),
                stays,
            }],
            moves: Vec::new(),
            no_moves: Vec::new(),
            late_events: Vec::new(),
            unapplied: Vec::new(),
            findings: Vec::new(),
            disagreements: Vec::new(),
            admitted: Vec::new(),
        }
    }

    fn timer(state: &str, seconds: u64) -> Vec<StateTimer> {
        vec![StateTimer {
            kind: FoldKind::Change,
            state: state.to_owned(),
            seconds,
        }]
    }

    fn pack_timer(seconds: i64) -> Vec<StateTimer> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-packs/change");
        let mut pack = Pack::load(&dir).expect("load fixture pack");
        pack.measures = vec![Measure {
            id: "building-timer".to_owned(),
            title: "Building timer".to_owned(),
            kind: MeasureKind::DwellMax,
            state: Some("Building".to_owned()),
            rule: None,
            owner: Some("ENGL".to_owned()),
            source: Some("Code Factory run, Timers: build_change".to_owned()),
            target: Some(seconds),
        }];
        StateTimer::from_pack(FoldKind::Change, &pack).expect("read timer from loaded pack")
    }

    fn logjam_input<'a>(
        snapshot: &'a WorkspaceSnapshot,
        members: &'a BTreeSet<String>,
        facts: &'a WaitFacts,
    ) -> LogjamInput<'a> {
        LogjamInput {
            program: "FPC",
            snapshot,
            members,
            now: 62,
            stuck_after_seconds: DEFAULT_STUCK_AFTER_SECONDS,
            api_limit_until: None,
            facts,
        }
    }

    fn issue(identifier: &str, state_type: WorkflowStateType) -> Issue {
        Issue {
            id: IssueId(format!("id-{identifier}")),
            identifier: identifier.to_owned(),
            title: format!("title {identifier}"),
            description: None,
            state: "Backlog".to_owned(),
            state_name: "Backlog".to_owned(),
            state_type,
            parent_id: None,
            team_key: TeamKey("SWM".to_owned()),
            assignee_id: None,
            assignee_name: Some("Ada".to_owned()),
            project_id: None,
            project_milestone_id: None,
            priority: 0.0,
            sort_order: 0.0,
            blocked_by: Vec::new(),
            created_at: None,
            updated_at: None,
            attachment_urls: Vec::new(),
            attachments_complete: true,
            started_at: None,
            completed_at: None,
            pull_requests: Vec::new(),
            labels: Vec::new(),
            labels_complete: true,
        }
    }

    fn logjam_snapshot(issues: Vec<Issue>) -> WorkspaceSnapshot {
        WorkspaceSnapshot {
            projects: Vec::new(),
            issues,
            fetched_at: 62,
        }
    }

    fn member_set() -> BTreeSet<String> {
        BTreeSet::from(["SWM-1".to_owned()])
    }

    fn lane_assigned(at: i64, lane: &str) -> Event {
        let lane = LaneName::new(lane).expect("lane id is valid");
        let event = NewEvent::exact(
            "SWM-1:assigned",
            timestamp(at),
            Subject::Lane(lane),
            Payload::LaneAssigned(LaneAssigned {
                item: ItemId::new("SWM-1").expect("item id is valid"),
            }),
        )
        .expect("assignment event is valid");
        Event {
            fact: event,
            observed_time: timestamp(at),
        }
    }

    fn lane_turn_ended(at: i64, lane: &str) -> Event {
        let lane = LaneName::new(lane).expect("lane id is valid");
        let event = NewEvent::exact(
            "SWM-1:turn-ended",
            timestamp(at),
            Subject::Lane(lane),
            Payload::LaneTurnEnded(TurnEnded { branch: None }),
        )
        .expect("turn event is valid");
        Event {
            fact: event,
            observed_time: timestamp(at),
        }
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
    #[trace("FR-092-AC-1", "FR-092-AC-4")]
    fn quiet_fold_state_is_a_stall_even_when_tracker_state_is_backlog() {
        let plan = make_plan("Backlog", None);
        let replay = replay("Building", 1_000, false);
        let snapshot = logjam_snapshot(Vec::new());
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);
        let result = derive(&plan, &replay, &[], &pack_timer(30), &logjam, 62_000);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].state, "Building");
        assert_eq!(result[0].quiet_seconds, 61);
        assert_eq!(result[0].cause, Cause::NotRecorded);
        assert_eq!(result[0].owner, NOT_RECORDED);
        assert_eq!(result[0].action, NOT_RECORDED);
    }

    #[test]
    #[trace("FR-092-AC-1")]
    fn changing_the_loaded_pack_timer_changes_the_stall_result() {
        let plan = make_plan("Backlog", None);
        let replay = replay("Building", 1_000, false);
        let snapshot = logjam_snapshot(Vec::new());
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);

        let short = derive(&plan, &replay, &[], &pack_timer(60), &logjam, 62_000);
        let long = derive(&plan, &replay, &[], &pack_timer(61), &logjam, 62_000);

        assert_eq!(short.len(), 1);
        assert!(long.is_empty());
    }

    #[test]
    #[trace("FR-092-AC-2")]
    fn running_build_is_progress_and_resolved_wait_is_omitted() {
        let plan = make_plan("Building", None);
        let replay = replay("Building", 1_000, false);
        let snapshot = logjam_snapshot(Vec::new());
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);
        let result = derive(
            &plan,
            &replay,
            &[build_started(2_000)],
            &timer("Building", 30),
            &logjam,
            62_000,
        );
        assert!(result.is_empty());

        let mut reviewed = issue("SWM-1", WorkflowStateType::Backlog);
        reviewed.pull_requests.push(PullRequestFact {
            url: "https://github.com/agent-ix/ix-board/pull/22".to_owned(),
            repo: "ix-board".to_owned(),
            number: 22,
            status: PullRequestStatus::Open,
            draft: false,
            created_at: None,
            merged_at: None,
            updated_at: None,
        });
        let snapshot = logjam_snapshot(vec![reviewed]);
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);
        let resolved = make_plan(
            "Building",
            Some(Wait {
                kind: None,
                reason: "waiting for SWM-2".to_owned(),
                on: Some("SWM-2".to_owned()),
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
            &logjam,
            62_000,
        );
        assert!(result.is_empty());
    }

    #[test]
    #[trace("FR-092-AC-2")]
    fn a_wait_with_a_matching_active_cause_remains_visible() {
        let mut blocked = issue("SWM-1", WorkflowStateType::Backlog);
        blocked.blocked_by = vec![IssueId("id-SWM-2".to_owned())];
        let blocker = issue("SWM-2", WorkflowStateType::Started);
        let snapshot = logjam_snapshot(vec![blocked, blocker]);
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);
        let plan = make_plan(
            "Building",
            Some(Wait {
                kind: None,
                reason: "waiting for SWM-2".to_owned(),
                on: Some("SWM-2".to_owned()),
                since_ms: 1,
                by: "lead".to_owned(),
                resumes_to: "Building".to_owned(),
            }),
        );

        let result = derive(
            &plan,
            &replay("Building", 1_000, false),
            &[],
            &timer("Building", 30),
            &logjam,
            62_000,
        );

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].cause, Cause::Dependency);
    }

    #[test]
    #[trace("FR-092-AC-3")]
    fn a_closed_historical_wait_does_not_replace_the_current_state_entry() {
        let plan = make_plan("Building", None);
        let recent = replay("Building", 60_000, true);
        let overdue = replay("Building", 1_000, true);
        let snapshot = logjam_snapshot(Vec::new());
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);
        let result = derive(&plan, &recent, &[], &timer("Building", 30), &logjam, 62_000);
        assert!(result.is_empty());
        let result = derive(
            &plan,
            &overdue,
            &[],
            &timer("Building", 30),
            &logjam,
            62_000,
        );
        assert_eq!(result.len(), 1);
    }

    #[test]
    #[trace("FR-092-AC-1", "FR-092-AC-2")]
    fn a_linked_idle_or_turn_for_a_replacement_does_not_reset_the_stall_timer() {
        use crate::factory::event::Empty;
        let plan = make_plan("Building", None);
        let replay = replay("Building", 1_000, false);
        let snapshot = logjam_snapshot(Vec::new());
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);
        let mut turn = lane_turn_ended(60_000, "lane-a");
        turn.fact
            .related
            .push(Subject::Change(Ticket::new("SWM-2").unwrap()));
        let mut quiet = lane_turn_ended(59_000, "lane-a");
        quiet.fact.payload = Payload::LaneWentQuiet(Empty {});
        quiet
            .fact
            .related
            .push(Subject::Change(Ticket::new("SWM-1").unwrap()));
        let stalls = derive(
            &plan,
            &replay,
            &[lane_assigned(1_000, "lane-a"), quiet, turn],
            &timer("Building", 30),
            &logjam,
            62_000,
        );
        assert_eq!(stalls.len(), 1);
        assert_eq!(stalls[0].quiet_seconds, 61);
    }

    #[test]
    #[trace("FR-092-AC-3")]
    fn a_lane_turn_refreshes_the_current_assignment_only() {
        let plan = make_plan("Building", None);
        let replay = replay("Building", 1_000, false);
        let snapshot = logjam_snapshot(Vec::new());
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);

        let active = derive(
            &plan,
            &replay,
            &[
                lane_assigned(1_000, "lane-a"),
                lane_turn_ended(60_000, "lane-a"),
            ],
            &timer("Building", 30),
            &logjam,
            62_000,
        );
        assert!(active.is_empty());

        let reassigned = derive(
            &plan,
            &replay,
            &[
                lane_assigned(1_000, "lane-a"),
                lane_assigned(2_000, "lane-b"),
                lane_turn_ended(60_000, "lane-a"),
            ],
            &timer("Building", 30),
            &logjam,
            62_000,
        );
        assert_eq!(reassigned.len(), 1);
    }

    #[test]
    #[trace("FR-092-AC-1")]
    fn the_timer_boundary_uses_milliseconds() {
        let result = derive(
            &make_plan("Backlog", None),
            &replay("Building", 1_000, false),
            &[],
            &pack_timer(30),
            &logjam_input(
                &logjam_snapshot(Vec::new()),
                &member_set(),
                &WaitFacts::default(),
            ),
            31_001,
        );

        assert_eq!(result.len(), 1);
    }

    #[test]
    #[trace("FR-092-AC-4")]
    fn a_backlog_tracker_issue_uses_the_logjam_cause_rules() {
        let mut blocked_issue = issue("SWM-1", WorkflowStateType::Backlog);
        blocked_issue.blocked_by = vec![IssueId("id-SWM-2".to_owned())];
        let mut blocker = issue("SWM-2", WorkflowStateType::Started);
        blocker.assignee_name = Some("Grace".to_owned());
        let snapshot = logjam_snapshot(vec![blocked_issue, blocker]);
        let members = member_set();
        let facts = WaitFacts::default();
        let logjam = logjam_input(&snapshot, &members, &facts);
        let result = derive(
            &make_plan("Backlog", None),
            &replay("Building", 1_000, false),
            &[],
            &timer("Building", 30),
            &logjam,
            62_000,
        );

        assert_eq!(result[0].cause, Cause::Dependency);
        assert_eq!(result[0].evidence, ["SWM-2"]);
        assert_eq!(result[0].owner, "Grace");
    }
}
