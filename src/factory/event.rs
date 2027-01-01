// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `factory-event/1` (FR-088): one JSON object on one line, with a typed payload for each kind.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};

use super::{
    error::{FactoryError, FactoryErrorCode},
    model::{
        BuildRef, CommitId, EventKind, ForecastId, HostName, InterventionId, ItemId, LaneName,
        PullRequestRef, Repository, RequestId, ReviewMethod, Source, StoreId, Subject, Ticket,
        TimeQuality, Timestamp, TokenSeries,
    },
};
use crate::plan::document::{Kind as ItemKind, LandingGroup, Radius, Verification};

/// The format of an event.
pub const EVENT_FORMAT: &str = "factory-event/1";
const OPERATION_EVENT_FORMAT: &str = "factory-event/2";

/// Longest line of the log, in bytes.
pub const MAX_LINE_BYTES: usize = 64 * 1024;

/// The identity and dedupe key of an event: `<source>:<source_id>`.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct EventId(String);

impl EventId {
    /// The id the source gives the fact `source_id`.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Payload`] for an empty or oversized id, or a control character.
    pub fn new(source: Source, source_id: &str) -> Result<Self, FactoryError> {
        let id = format!("{source}:{source_id}");
        Self::checked(source, id)
    }

    fn checked(source: Source, id: String) -> Result<Self, FactoryError> {
        let named = id
            .strip_prefix(source.as_str())
            .and_then(|rest| rest.strip_prefix(':'))
            .is_some_and(|rest| !rest.is_empty());
        if !named || id.len() > 1024 || id.chars().any(char::is_control) {
            return Err(FactoryError::new(
                FactoryErrorCode::Payload,
                format!("event id {id:?} is not <source>:<source_id> of source {source}"),
            ));
        }
        Ok(Self(id))
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The ids FR-088 fixes for the facts of a source that gives none, so that two facts of one record
/// that differ get two ids and one fact read twice gets one.
impl EventId {
    /// `repo:<repository>#<number>:pushed:<head>`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn pushed(pull: &PullRequestRef, head: &CommitId) -> Result<Self, FactoryError> {
        Self::new(
            Source::Repo,
            &format!("{}:pushed:{}", pull_text(pull), head.as_str()),
        )
    }

    /// `repo:<repository>#<number>:draft_changed:<draft>:<updated_at>`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn draft_changed(
        pull: &PullRequestRef,
        draft: bool,
        updated_at: Timestamp,
    ) -> Result<Self, FactoryError> {
        Self::new(
            Source::Repo,
            &format!("{}:draft_changed:{draft}:{updated_at}", pull_text(pull)),
        )
    }

    /// `repo:<repository>#<number>:checks_changed:<head>:<state>:<completed_at>`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn checks_changed(
        pull: &PullRequestRef,
        head: &CommitId,
        state: &str,
        completed_at: Timestamp,
    ) -> Result<Self, FactoryError> {
        Self::new(
            Source::Repo,
            &format!(
                "{}:checks_changed:{}:{state}:{completed_at}",
                pull_text(pull),
                head.as_str()
            ),
        )
    }

    /// `repo:<repository>#<number>:pull_merged:<merge_commit>`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn pull_merged(
        pull: &PullRequestRef,
        merge_commit: &CommitId,
    ) -> Result<Self, FactoryError> {
        Self::new(
            Source::Repo,
            &format!("{}:pull_merged:{}", pull_text(pull), merge_commit.as_str()),
        )
    }

    /// `tracker:<ticket>:ticket_state_changed:<state>:<at>`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn ticket_state_changed(
        ticket: &Ticket,
        state: &str,
        at: Timestamp,
    ) -> Result<Self, FactoryError> {
        Self::new(
            Source::Tracker,
            &format!("{}:ticket_state_changed:{state}:{at}", ticket.as_str()),
        )
    }

    /// `tracker:<ticket>:blocker_added:<blocker>:<at>`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn blocker_added(
        ticket: &Ticket,
        blocker: &Ticket,
        at: Timestamp,
    ) -> Result<Self, FactoryError> {
        Self::new(
            Source::Tracker,
            &format!(
                "{}:blocker_added:{}:{at}",
                ticket.as_str(),
                blocker.as_str()
            ),
        )
    }

    /// `factory:<forecast_id>:issued`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn forecast_issued(forecast: &ForecastId) -> Result<Self, FactoryError> {
        Self::new(Source::Factory, &format!("{}:issued", forecast.as_str()))
    }

    /// `factory:<forecast_id>:voided:<item>`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn forecast_voided(forecast: &ForecastId, item: &ItemId) -> Result<Self, FactoryError> {
        Self::new(
            Source::Factory,
            &format!("{}:voided:{}", forecast.as_str(), item.as_str()),
        )
    }

    /// `factory:<intervention_id>:applied`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn intervention_applied(intervention: &InterventionId) -> Result<Self, FactoryError> {
        Self::new(
            Source::Factory,
            &format!("{}:applied", intervention.as_str()),
        )
    }

    /// `factory:<intervention_id>:outcome:<round>`: the round that judged it, so a
    /// `not_yet_measurable` judged again by a later round is a new event.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn intervention_outcome(
        intervention: &InterventionId,
        round: &str,
    ) -> Result<Self, FactoryError> {
        Self::new(
            Source::Factory,
            &format!("{}:outcome:{round}", intervention.as_str()),
        )
    }

    /// `factory:<round_id>:round_recorded`.
    ///
    /// # Errors
    ///
    /// As [`EventId::new`].
    pub fn round_recorded(round: &str) -> Result<Self, FactoryError> {
        Self::new(Source::Factory, &format!("{round}:round_recorded"))
    }
}

fn pull_text(pull: &PullRequestRef) -> String {
    format!("{}#{}", pull.repository.as_str(), pull.number)
}

impl std::fmt::Display for EventId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The payload fields a type names, so that an unknown field is told from another mismatch.
pub trait Fields {
    /// The wire names.
    const FIELDS: &'static [&'static str];
}

macro_rules! payloads {
    ($( $(#[$meta:meta])* $name:ident { $( $(#[$fmeta:meta])* $field:ident : $ty:ty ),* $(,)? } )+) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
            #[serde(deny_unknown_fields)]
            pub struct $name {
                $( $(#[$fmeta])* pub $field: $ty, )*
            }

            impl Fields for $name {
                const FIELDS: &'static [&'static str] = &[ $( stringify!($field) ),* ];
            }
        )+
    };
}

/// Who made a `plan.moved`.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// The plan's own command.
    Command,
    /// `factory advance`, following a move the fold had already made.
    Advance,
}

/// The stage a dispatch is for.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// The spec.
    Spec,
    /// The code.
    Code,
}

/// What a review found.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewVerdict {
    /// No findings.
    Clean,
    /// Findings.
    Findings,
}

/// How a build ended.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildOutcome {
    /// It passed.
    Succeeded,
    /// It failed.
    Failed,
    /// It timed out.
    TimedOut,
    /// It was cancelled.
    Cancelled,
}

/// What a round decided of an intervention.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InterventionVerdict {
    /// It helped.
    Helped,
    /// It did not.
    DidNot,
    /// Too little evidence yet.
    NotYetMeasurable,
}

/// The state of a pull request's checks.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChecksState {
    /// Running.
    Pending,
    /// All passed.
    Passing,
    /// One failed.
    Failing,
}

/// The kind of thing a build serves.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildSubjectKind {
    /// A ticket.
    Ticket,
    /// A batch.
    Batch,
    /// A landing group.
    LandingGroup,
}

/// One thing a build served, with the commit the submitter says was tested.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuildSubject {
    /// The kind.
    pub kind: BuildSubjectKind,
    /// The ticket, batch or group.
    pub id: ItemId,
    /// The commit tested; absent when the submitter gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<CommitId>,
    /// The commit it was tested against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<CommitId>,
}

impl BuildSubject {
    #[implements("FR-088-AC-15", "FR-088-AC-17", "FR-090-AC-10")]
    pub(super) fn tests_group(&self, group: &LandingGroup) -> bool {
        let Some(base) = group.base.as_deref() else {
            return false;
        };
        self.kind == BuildSubjectKind::LandingGroup
            && self.id.as_str() == group.name
            && self
                .base
                .as_ref()
                .is_some_and(|tested| tested.as_str() == base)
    }
}

payloads! {
    /// A payload with no field.
    Empty {}
    /// `plan.activity_recorded`: the document history entry, retained in the append-only log.
    ActivityRecorded { revision: u64, activity: crate::plan::document::Event }
    /// `plan.item_added`.
    ItemAdded { revision: u64, item: ItemId, item_kind: ItemKind, repository: Option<Repository> }
    /// `plan.moved`.
    Moved {
        revision: u64,
        item: ItemId,
        operation: String,
        from: String,
        to: String,
        guard_not_checked: Option<String>,
        r#final: bool,
        origin: Origin,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        source: Option<String>,
    }
    /// `plan.assigned`.
    Assigned { revision: u64, item: ItemId, lane: Option<LaneName> }
    /// `plan.order_set`.
    OrderSet { revision: u64, item: ItemId, order: Vec<ItemId> }
    /// `plan.waits_set`.
    WaitsSet { revision: u64, item: ItemId, waits_on: Vec<ItemId> }
    /// `plan.radius_set`.
    RadiusSet { revision: u64, ticket: Ticket, radius: Radius }
    /// `plan.verify_set`.
    VerifySet { revision: u64, item: ItemId, verification: Verification }
    /// `plan.dispatch_recorded`.
    DispatchRecorded { revision: u64, item: ItemId, stage: Stage, lane: LaneName }
    /// `plan.reconciled`.
    Reconciled { revision: u64, item: ItemId, operation: String, source: Option<String> }
    /// `plan.hold_set`.
    HoldSet {
        revision: u64, item: ItemId, reason: String, on: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<crate::plan::document::WaitKind>
    }
    /// `plan.hold_released`.
    HoldReleased { revision: u64, item: ItemId }
    /// `plan.record_taken_back`: `fleet assign` took back the record of an assignment that was
    /// refused.
    TakenBack { revision: u64, item: ItemId, lane: LaneName }
    /// `repo.pull_opened`.
    PullOpened { ticket: Option<Ticket>, head: CommitId, draft: bool }
    /// `repo.draft_changed`.
    DraftChanged { draft: bool }
    /// `repo.pushed`.
    Pushed { head: CommitId }
    /// `repo.pull_merged`.
    PullMerged { merge_commit: CommitId, head: CommitId }
    /// `repo.conflict_changed`.
    ConflictChanged { conflicting: bool }
    /// `repo.checks_changed`.
    ChecksChanged { head: CommitId, state: ChecksState, completed_at: Option<Timestamp> }
    /// `tracker.ticket_state_changed`.
    TicketStateChanged { state: String }
    /// `tracker.blocker_added` and `tracker.blocker_removed`.
    Blocker { blocker: Ticket }
    /// `review.review_requested`.
    ReviewRequested { pull_request: PullRequestRef, head: CommitId, method: ReviewMethod }
    /// `review.review_recorded`.
    ReviewRecorded {
        pull_request: PullRequestRef,
        head: CommitId,
        method: ReviewMethod,
        verdict: ReviewVerdict,
        findings: u32,
    }
    /// `review.disposition_recorded`.
    DispositionRecorded {
        pull_request: PullRequestRef,
        head: CommitId,
        method: ReviewMethod,
        resolved: bool,
    }
    /// `build.queued`.
    Queued {
        subjects: Vec<BuildSubject>,
        class: Option<String>,
        units: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        memory_bytes: Option<u64>,
        queue_position: u32,
    }
    /// `build.admitted`.
    Admitted { subjects: Vec<BuildSubject>, wait_cause: Option<String> }
    /// `build.started`.
    Started { subjects: Vec<BuildSubject> }
    /// `build.ended`.
    Ended {
        subjects: Vec<BuildSubject>,
        outcome: BuildOutcome,
        ran: bool,
        failure_code: Option<String>,
    }
    /// `build.capacity_sampled`.
    CapacitySampled {
        units_total: u32,
        units_used: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        memory_total: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        memory_used: Option<u64>,
    }
    /// `token.usage_recorded`.
    UsageRecorded {
        series: TokenSeries,
        role: String,
        model: String,
        input_tokens: u64,
        output_tokens: u64,
        tickets: Vec<Ticket>,
    }
    /// `lane.assigned`.
    LaneAssigned { item: ItemId }
    /// `lane.turn_ended`.
    TurnEnded { branch: Option<String> }
    /// `controller.merge_observed`.
    MergeObserved { pull_request: PullRequestRef, merge_commit: CommitId }
    /// `controller.close_observed`.
    CloseObserved { ticket: Ticket }
    /// `factory.forecast_issued`.
    ForecastIssued { items: Vec<ItemId> }
    /// `factory.forecast_voided`.
    ForecastVoided { item: ItemId }
    /// `factory.intervention_applied`.
    InterventionApplied { round: u32, baseline_recorded: bool }
    /// `factory.intervention_outcome`.
    InterventionOutcome { round: u32, verdict: InterventionVerdict }
    /// `factory.round_recorded`.
    RoundRecorded { round: u32 }
    /// `log.source_gap`.
    SourceGap {
        source: Source,
        since: Timestamp,
        code: FactoryErrorCode,
        /// Original GitHub observation request. Absent on legacy or unscoped gaps.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        repo: Option<RepoGap>
    }
    /// Protected prospective action for one original unscoped Repo gap.
    RepoDisposition {
        marker: EventId,
        instance: String,
        actor: String,
        grant: String,
        at: Timestamp,
        reason: String
    }
    /// Aggregate recovery projection.
    SourceResumed {
        /// Only after a new post-disposition cut has been independently sealed.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        prospective: Option<RepoBaseline>,
        source: Source,
        /// Scoped M54 receipt references on the aggregate Repo transition.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        receipts: Vec<String>
    }
    /// `log.source_conflict`: the id that arrived twice, the payload kept and the one refused.
    SourceConflict { conflicting: EventId, first: Value, other: Value }
}

/// Durable projected boundary on the single Repo publication.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RepoBaseline {
    /// Exact original operator record ids.
    pub dispositions: Vec<EventId>,
    /// Non-reused program incarnation.
    pub instance: String,
    /// New qualified controller cut.
    pub cut: String,
    /// Time the controller took the new cut, independent of seal completion.
    pub taken: Timestamp,
    /// Lower bound of independently verified new history.
    pub start: Timestamp,
    /// End of the qualified observation.
    pub through: Timestamp,
    /// Owner's immutable seal reference.
    pub seal: String,
}

/// Requested GitHub interval in the program named by the event subject.
/// Repository names describe the requested scope. They grant no provider identity.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RepoGap {
    /// Program revision from which the repository set was selected.
    pub revision: u64,
    /// Sorted, distinct repository selectors, including repositories not yet visited.
    pub repositories: Vec<Repository>,
    /// Inclusive source-time lower bound, or the entire history.
    pub since: Option<Timestamp>,
    /// Observation bound fixed before reading the first repository.
    pub through: Timestamp,
}

/// A revision-checked handoff record and its prior value for historical replay.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HandoffRecorded {
    /// Revision of the plan transaction.
    pub revision: u64,
    /// Verified editor identity.
    pub issuer: String,
    pub(crate) before: crate::plan::handoff::HandoffRecord,
    pub(crate) after: crate::plan::handoff::HandoffRecord,
}

impl HandoffRecorded {
    pub(crate) fn apply(&self, plan: &mut crate::plan::document::Plan, forward: bool) {
        if forward { &self.after } else { &self.before }
            .clone()
            .apply(plan);
    }
}

impl Fields for HandoffRecorded {
    const FIELDS: &'static [&'static str] = &["revision", "issuer", "before", "after"];
}

/// The typed payload of an event; each variant is the payload of one kind.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Payload {
    /// `plan.activity_recorded`.
    PlanActivityRecorded(ActivityRecorded),
    /// Typed original retained by the program owner, separate from plan history.
    PlanOwnerRecorded(Box<OwnerRecorded>),
    /// Original event committed by one Board delivery machine.
    PlanDeliveryRecorded(Box<crate::plan::authority::delivery::Publication>),
    /// `plan.handoff_recorded`.
    PlanHandoffRecorded(Box<HandoffRecorded>),
    /// `plan.item_added`.
    PlanItemAdded(ItemAdded),
    /// `plan.moved`.
    PlanMoved(Moved),
    /// `plan.assigned`.
    PlanAssigned(Assigned),
    /// `plan.order_set`.
    PlanOrderSet(OrderSet),
    /// `plan.waits_set`.
    PlanWaitsSet(WaitsSet),
    /// `plan.radius_set`.
    PlanRadiusSet(Box<RadiusSet>),
    /// `plan.verify_set`.
    PlanVerifySet(VerifySet),
    /// `plan.dispatch_recorded`.
    PlanDispatchRecorded(DispatchRecorded),
    /// `plan.reconciled`.
    PlanReconciled(Reconciled),
    /// `plan.hold_set`.
    PlanHoldSet(HoldSet),
    /// `plan.hold_released`.
    PlanHoldReleased(HoldReleased),
    /// `plan.record_taken_back`.
    PlanRecordTakenBack(TakenBack),
    /// `repo.pull_opened`.
    RepoPullOpened(PullOpened),
    /// `repo.draft_changed`.
    RepoDraftChanged(DraftChanged),
    /// `repo.pushed`.
    RepoPushed(Pushed),
    /// `repo.pull_merged`.
    RepoPullMerged(PullMerged),
    /// `repo.pull_closed`.
    RepoPullClosed(Empty),
    /// `repo.conflict_changed`.
    RepoConflictChanged(ConflictChanged),
    /// `repo.checks_changed`.
    RepoChecksChanged(ChecksChanged),
    /// `tracker.ticket_state_changed`.
    TrackerTicketStateChanged(TicketStateChanged),
    /// `tracker.blocker_added`.
    TrackerBlockerAdded(Blocker),
    /// `tracker.blocker_removed`.
    TrackerBlockerRemoved(Blocker),
    /// `tracker.ticket_closed`.
    TrackerTicketClosed(Empty),
    /// `review.review_requested`.
    ReviewRequested(ReviewRequested),
    /// `review.review_recorded`.
    ReviewRecorded(ReviewRecorded),
    /// `review.disposition_recorded`.
    ReviewDispositionRecorded(DispositionRecorded),
    /// `build.queued`.
    BuildQueued(Queued),
    /// `build.admitted`.
    BuildAdmitted(Admitted),
    /// `build.started`.
    BuildStarted(Started),
    /// `build.ended`.
    BuildEnded(Ended),
    /// `build.capacity_sampled`.
    BuildCapacitySampled(CapacitySampled),
    /// `token.usage_recorded`.
    TokenUsageRecorded(UsageRecorded),
    /// `lane.assigned`.
    LaneAssigned(LaneAssigned),
    /// `lane.turn_ended`.
    LaneTurnEnded(TurnEnded),
    /// `lane.went_quiet`.
    LaneWentQuiet(Empty),
    /// `controller.merge_observed`.
    ControllerMergeObserved(MergeObserved),
    /// `controller.close_observed`.
    ControllerCloseObserved(CloseObserved),
    /// `factory.forecast_issued`.
    FactoryForecastIssued(ForecastIssued),
    /// `factory.operation_forecast_issued`.
    FactoryOperationForecastIssued(ForecastIssued),
    /// `factory.forecast_voided`.
    FactoryForecastVoided(ForecastVoided),
    /// `factory.intervention_applied`.
    FactoryInterventionApplied(InterventionApplied),
    /// `factory.intervention_outcome`.
    FactoryInterventionOutcome(InterventionOutcome),
    /// `factory.round_recorded`.
    FactoryRoundRecorded(RoundRecorded),
    /// `log.source_gap`.
    LogSourceGap(SourceGap),
    /// Protected operator action with no direct freshness effect.
    LogRepoDisposition(RepoDisposition),
    /// `log.source_resumed`.
    LogSourceResumed(SourceResumed),
    /// `log.source_conflict`.
    LogSourceConflict(SourceConflict),
}

/// Reads `value` as `T`, telling a field `T` does not name from any other mismatch.
fn typed<T: DeserializeOwned + Fields>(value: Value) -> Result<T, FactoryError> {
    if let Value::Object(object) = &value
        && let Some(unknown) = object.keys().find(|key| {
            !T::FIELDS
                .iter()
                .any(|field| field.trim_start_matches("r#") == *key)
        })
    {
        return Err(FactoryError::new(
            FactoryErrorCode::UnknownField,
            format!("payload field {unknown:?} is not named by its kind"),
        ));
    }
    serde_json::from_value(value).map_err(|error| {
        FactoryError::new(
            FactoryErrorCode::Payload,
            format!("the payload does not match its kind: {error}"),
        )
    })
}

impl Payload {
    pub(super) fn build_subjects(&self) -> Option<&[BuildSubject]> {
        match self {
            Self::BuildQueued(p) => Some(&p.subjects),
            Self::BuildAdmitted(p) => Some(&p.subjects),
            Self::BuildStarted(p) => Some(&p.subjects),
            Self::BuildEnded(p) => Some(&p.subjects),
            _ => None,
        }
    }

    /// The kind of event this payload belongs to.
    #[must_use]
    pub fn kind(&self) -> EventKind {
        match self {
            Self::PlanActivityRecorded(_) => EventKind::PlanActivityRecorded,
            Self::PlanOwnerRecorded(_) => EventKind::PlanOwnerRecorded,
            Self::PlanDeliveryRecorded(_) => EventKind::PlanDeliveryRecorded,
            Self::PlanHandoffRecorded(_) => EventKind::PlanHandoffRecorded,
            Self::PlanItemAdded(_) => EventKind::PlanItemAdded,
            Self::PlanMoved(_) => EventKind::PlanMoved,
            Self::PlanAssigned(_) => EventKind::PlanAssigned,
            Self::PlanOrderSet(_) => EventKind::PlanOrderSet,
            Self::PlanWaitsSet(_) => EventKind::PlanWaitsSet,
            Self::PlanRadiusSet(_) => EventKind::PlanRadiusSet,
            Self::PlanVerifySet(_) => EventKind::PlanVerifySet,
            Self::PlanDispatchRecorded(_) => EventKind::PlanDispatchRecorded,
            Self::PlanReconciled(_) => EventKind::PlanReconciled,
            Self::PlanHoldSet(_) => EventKind::PlanHoldSet,
            Self::PlanHoldReleased(_) => EventKind::PlanHoldReleased,
            Self::PlanRecordTakenBack(_) => EventKind::PlanRecordTakenBack,
            Self::RepoPullOpened(_) => EventKind::RepoPullOpened,
            Self::RepoDraftChanged(_) => EventKind::RepoDraftChanged,
            Self::RepoPushed(_) => EventKind::RepoPushed,
            Self::RepoPullMerged(_) => EventKind::RepoPullMerged,
            Self::RepoPullClosed(_) => EventKind::RepoPullClosed,
            Self::RepoConflictChanged(_) => EventKind::RepoConflictChanged,
            Self::RepoChecksChanged(_) => EventKind::RepoChecksChanged,
            Self::TrackerTicketStateChanged(_) => EventKind::TrackerTicketStateChanged,
            Self::TrackerBlockerAdded(_) => EventKind::TrackerBlockerAdded,
            Self::TrackerBlockerRemoved(_) => EventKind::TrackerBlockerRemoved,
            Self::TrackerTicketClosed(_) => EventKind::TrackerTicketClosed,
            Self::ReviewRequested(_) => EventKind::ReviewRequested,
            Self::ReviewRecorded(_) => EventKind::ReviewRecorded,
            Self::ReviewDispositionRecorded(_) => EventKind::ReviewDispositionRecorded,
            Self::BuildQueued(_) => EventKind::BuildQueued,
            Self::BuildAdmitted(_) => EventKind::BuildAdmitted,
            Self::BuildStarted(_) => EventKind::BuildStarted,
            Self::BuildEnded(_) => EventKind::BuildEnded,
            Self::BuildCapacitySampled(_) => EventKind::BuildCapacitySampled,
            Self::TokenUsageRecorded(_) => EventKind::TokenUsageRecorded,
            Self::LaneAssigned(_) => EventKind::LaneAssigned,
            Self::LaneTurnEnded(_) => EventKind::LaneTurnEnded,
            Self::LaneWentQuiet(_) => EventKind::LaneWentQuiet,
            Self::ControllerMergeObserved(_) => EventKind::ControllerMergeObserved,
            Self::ControllerCloseObserved(_) => EventKind::ControllerCloseObserved,
            Self::FactoryForecastIssued(_) => EventKind::FactoryForecastIssued,
            Self::FactoryOperationForecastIssued(_) => EventKind::FactoryOperationForecastIssued,
            Self::FactoryForecastVoided(_) => EventKind::FactoryForecastVoided,
            Self::FactoryInterventionApplied(_) => EventKind::FactoryInterventionApplied,
            Self::FactoryInterventionOutcome(_) => EventKind::FactoryInterventionOutcome,
            Self::FactoryRoundRecorded(_) => EventKind::FactoryRoundRecorded,
            Self::LogRepoDisposition(_) => EventKind::LogRepoDisposition,
            Self::LogSourceGap(_) => EventKind::LogSourceGap,
            Self::LogSourceResumed(_) => EventKind::LogSourceResumed,
            Self::LogSourceConflict(_) => EventKind::LogSourceConflict,
        }
    }

    /// The payload as the JSON a trigger matches against.
    #[must_use]
    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Reads `value` as the payload of `kind`.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::UnknownField`] for a field the kind does not name,
    /// [`FactoryErrorCode::Payload`] for any other mismatch.
    #[allow(clippy::too_many_lines)]
    pub fn parse(kind: EventKind, value: Value) -> Result<Self, FactoryError> {
        Ok(match kind {
            EventKind::PlanActivityRecorded => Self::PlanActivityRecorded(typed(value)?),
            EventKind::PlanOwnerRecorded => Self::PlanOwnerRecorded(Box::new(typed(value)?)),
            EventKind::PlanDeliveryRecorded => Self::PlanDeliveryRecorded(Box::new(typed(value)?)),
            EventKind::PlanHandoffRecorded => Self::PlanHandoffRecorded(Box::new(typed(value)?)),
            EventKind::PlanItemAdded => Self::PlanItemAdded(typed(value)?),
            EventKind::PlanMoved => Self::PlanMoved(typed(value)?),
            EventKind::PlanAssigned => Self::PlanAssigned(typed(value)?),
            EventKind::PlanOrderSet => Self::PlanOrderSet(typed(value)?),
            EventKind::PlanWaitsSet => Self::PlanWaitsSet(typed(value)?),
            EventKind::PlanRadiusSet => Self::PlanRadiusSet(Box::new(typed(value)?)),
            EventKind::PlanVerifySet => Self::PlanVerifySet(typed(value)?),
            EventKind::PlanDispatchRecorded => Self::PlanDispatchRecorded(typed(value)?),
            EventKind::PlanReconciled => Self::PlanReconciled(typed(value)?),
            EventKind::PlanHoldSet => Self::PlanHoldSet(typed(value)?),
            EventKind::PlanHoldReleased => Self::PlanHoldReleased(typed(value)?),
            EventKind::PlanRecordTakenBack => Self::PlanRecordTakenBack(typed(value)?),
            EventKind::RepoPullOpened => Self::RepoPullOpened(typed(value)?),
            EventKind::RepoDraftChanged => Self::RepoDraftChanged(typed(value)?),
            EventKind::RepoPushed => Self::RepoPushed(typed(value)?),
            EventKind::RepoPullMerged => Self::RepoPullMerged(typed(value)?),
            EventKind::RepoPullClosed => Self::RepoPullClosed(typed(value)?),
            EventKind::RepoConflictChanged => Self::RepoConflictChanged(typed(value)?),
            EventKind::RepoChecksChanged => Self::RepoChecksChanged(typed(value)?),
            EventKind::TrackerTicketStateChanged => Self::TrackerTicketStateChanged(typed(value)?),
            EventKind::TrackerBlockerAdded => Self::TrackerBlockerAdded(typed(value)?),
            EventKind::TrackerBlockerRemoved => Self::TrackerBlockerRemoved(typed(value)?),
            EventKind::TrackerTicketClosed => Self::TrackerTicketClosed(typed(value)?),
            EventKind::ReviewRequested => Self::ReviewRequested(typed(value)?),
            EventKind::ReviewRecorded => Self::ReviewRecorded(typed(value)?),
            EventKind::ReviewDispositionRecorded => Self::ReviewDispositionRecorded(typed(value)?),
            EventKind::BuildQueued => Self::BuildQueued(typed(value)?),
            EventKind::BuildAdmitted => Self::BuildAdmitted(typed(value)?),
            EventKind::BuildStarted => Self::BuildStarted(typed(value)?),
            EventKind::BuildEnded => Self::BuildEnded(typed(value)?),
            EventKind::BuildCapacitySampled => Self::BuildCapacitySampled(typed(value)?),
            EventKind::TokenUsageRecorded => Self::TokenUsageRecorded(typed(value)?),
            EventKind::LaneAssigned => Self::LaneAssigned(typed(value)?),
            EventKind::LaneTurnEnded => Self::LaneTurnEnded(typed(value)?),
            EventKind::LaneWentQuiet => Self::LaneWentQuiet(typed(value)?),
            EventKind::ControllerMergeObserved => Self::ControllerMergeObserved(typed(value)?),
            EventKind::ControllerCloseObserved => Self::ControllerCloseObserved(typed(value)?),
            EventKind::FactoryForecastIssued => Self::FactoryForecastIssued(typed(value)?),
            EventKind::FactoryOperationForecastIssued => {
                Self::FactoryOperationForecastIssued(typed(value)?)
            }
            EventKind::FactoryForecastVoided => Self::FactoryForecastVoided(typed(value)?),
            EventKind::FactoryInterventionApplied => {
                Self::FactoryInterventionApplied(typed(value)?)
            }
            EventKind::FactoryInterventionOutcome => {
                Self::FactoryInterventionOutcome(typed(value)?)
            }
            EventKind::FactoryRoundRecorded => Self::FactoryRoundRecorded(typed(value)?),
            EventKind::LogRepoDisposition => Self::LogRepoDisposition(typed(value)?),
            EventKind::LogSourceGap => Self::LogSourceGap(typed(value)?),
            EventKind::LogSourceResumed => Self::LogSourceResumed(typed(value)?),
            EventKind::LogSourceConflict => Self::LogSourceConflict(typed(value)?),
        })
    }
}

/// A fact as a writer gives it to the log. The log adds `observed_time`; a writer cannot set it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewEvent {
    /// The identity and dedupe key.
    pub id: EventId,
    /// The host the fact came from.
    pub host: Option<HostName>,
    /// What the event is about.
    pub subject: Subject,
    /// Other things it names.
    pub related: Vec<Subject>,
    /// When it happened, as the source recorded it.
    pub event_time: Option<Timestamp>,
    /// How well that time is known.
    pub time_quality: TimeQuality,
    /// The typed payload, which fixes the kind and the source.
    pub payload: Payload,
}

impl NewEvent {
    /// An event with an exact time of `payload`'s kind about `subject`. `source_id` is the id the
    /// source gives the fact.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Payload`] for an unusable id.
    pub fn exact(
        source_id: &str,
        at: Timestamp,
        subject: Subject,
        payload: Payload,
    ) -> Result<Self, FactoryError> {
        Ok(Self {
            id: EventId::new(payload.kind().source(), source_id)?,
            host: None,
            subject,
            related: Vec::new(),
            event_time: Some(at),
            time_quality: TimeQuality::Exact,
            payload,
        })
    }

    /// The kind.
    #[must_use]
    pub fn kind(&self) -> EventKind {
        self.payload.kind()
    }

    /// The source.
    #[must_use]
    pub fn source(&self) -> Source {
        self.kind().source()
    }
}

/// An event of the log.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Event {
    /// What the writer gave.
    pub fact: NewEvent,
    /// When the log appended it.
    pub observed_time: Timestamp,
}

impl std::ops::Deref for Event {
    type Target = NewEvent;

    fn deref(&self) -> &NewEvent {
        &self.fact
    }
}

/// The wire form, in the order its fields are written.
#[derive(Serialize)]
struct Wire<'a> {
    format: &'static str,
    id: &'a EventId,
    source: Source,
    #[serde(skip_serializing_if = "Option::is_none")]
    host: &'a Option<HostName>,
    kind: &'static str,
    subject: &'a Subject,
    related: &'a Vec<Subject>,
    event_time: Option<Timestamp>,
    time_quality: TimeQuality,
    #[serde(skip_serializing_if = "Option::is_none")]
    observed_time: Option<Timestamp>,
    payload: &'a Payload,
}

const KEYS: [&str; 11] = [
    "format",
    "id",
    "source",
    "host",
    "kind",
    "subject",
    "related",
    "event_time",
    "time_quality",
    "observed_time",
    "payload",
];

fn wire_error(code: FactoryErrorCode, message: impl Into<String>) -> FactoryError {
    FactoryError::new(code, message)
}

fn take<T: DeserializeOwned>(
    object: &mut Map<String, Value>,
    key: &str,
) -> Result<T, FactoryError> {
    let value = object
        .remove(key)
        .ok_or_else(|| wire_error(FactoryErrorCode::Payload, format!("field {key} is missing")))?;
    serde_json::from_value(value)
        .map_err(|error| wire_error(FactoryErrorCode::Payload, format!("field {key}: {error}")))
}

/// Reads a subject, telling an unknown kind or field from another mismatch.
fn subject(value: Value) -> Result<Subject, FactoryError> {
    const SUBJECTS: [&str; 11] = [
        "program",
        "change",
        "batch",
        "landing_group",
        "pull_request",
        "build",
        "review",
        "lane",
        "host",
        "forecast",
        "intervention",
    ];
    if let Value::Object(object) = &value {
        if let Some(key) = object
            .keys()
            .find(|key| !matches!(key.as_str(), "kind" | "id"))
        {
            return Err(wire_error(
                FactoryErrorCode::UnknownField,
                format!("subject field {key:?} is not named"),
            ));
        }
        if let Some(Value::String(kind)) = object.get("kind")
            && !SUBJECTS.contains(&kind.as_str())
        {
            return Err(wire_error(
                FactoryErrorCode::UnknownKind,
                format!("subject kind {kind:?} is not declared"),
            ));
        }
    }
    serde_json::from_value(value)
        .map_err(|error| wire_error(FactoryErrorCode::Payload, format!("subject: {error}")))
}

impl Event {
    /// The line the log stores.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::TooLarge`] over [`MAX_LINE_BYTES`], [`FactoryErrorCode::Store`] when it
    /// cannot be written as JSON.
    pub fn line(&self) -> Result<String, FactoryError> {
        line_of(&self.fact, Some(self.observed_time))
    }

    /// Reads one stored line.
    ///
    /// # Errors
    ///
    /// The code of the first thing wrong with the line; see [`NewEvent::parse`].
    pub fn parse(line: &str) -> Result<Self, FactoryError> {
        parse_line(line, true).map(|(fact, observed)| Self {
            fact,
            observed_time: observed.unwrap_or(Timestamp::EPOCH),
        })
    }
}

fn event_format(kind: EventKind) -> &'static str {
    match kind {
        EventKind::PlanHandoffRecorded | EventKind::FactoryOperationForecastIssued => {
            OPERATION_EVENT_FORMAT
        }
        _ => EVENT_FORMAT,
    }
}

fn line_of(fact: &NewEvent, observed: Option<Timestamp>) -> Result<String, FactoryError> {
    let wire = Wire {
        format: event_format(fact.kind()),
        id: &fact.id,
        source: fact.source(),
        host: &fact.host,
        kind: fact.kind().as_str(),
        subject: &fact.subject,
        related: &fact.related,
        event_time: fact.event_time,
        time_quality: fact.time_quality,
        observed_time: observed,
        payload: &fact.payload,
    };
    let line = serde_json::to_string(&wire)
        .map_err(|error| FactoryError::store(format!("an event cannot be written: {error}")))?;
    if line.len() > MAX_LINE_BYTES {
        return Err(FactoryError::new(
            FactoryErrorCode::TooLarge,
            format!("an event of {} bytes is over {MAX_LINE_BYTES}", line.len()),
        ));
    }
    Ok(line)
}

fn parse_line(line: &str, stored: bool) -> Result<(NewEvent, Option<Timestamp>), FactoryError> {
    if line.len() > MAX_LINE_BYTES {
        return Err(wire_error(
            FactoryErrorCode::TooLarge,
            format!("a line of {} bytes is over {MAX_LINE_BYTES}", line.len()),
        ));
    }
    let value: Value = serde_json::from_str(line)
        .map_err(|error| wire_error(FactoryErrorCode::Payload, format!("not JSON: {error}")))?;
    let Value::Object(mut object) = value else {
        return Err(wire_error(
            FactoryErrorCode::Payload,
            "an event is a JSON object",
        ));
    };
    if let Some(key) = object
        .keys()
        .find(|key| !KEYS.contains(&key.as_str()) || (!stored && *key == "observed_time"))
    {
        return Err(wire_error(
            FactoryErrorCode::UnknownField,
            format!("field {key:?} is not named by {EVENT_FORMAT}"),
        ));
    }
    let format: String = take(&mut object, "format")?;
    if format != EVENT_FORMAT && format != OPERATION_EVENT_FORMAT {
        return Err(wire_error(
            FactoryErrorCode::Format,
            format!("format {format:?} is not {EVENT_FORMAT}"),
        ));
    }
    let source_name: String = take(&mut object, "source")?;
    let source = Source::parse(&source_name).ok_or_else(|| {
        wire_error(
            FactoryErrorCode::UnknownKind,
            format!("source {source_name:?} is not declared"),
        )
    })?;
    let kind_name: String = take(&mut object, "kind")?;
    let kind = EventKind::parse(source, &kind_name).ok_or_else(|| {
        wire_error(
            FactoryErrorCode::UnknownKind,
            format!("{source} has no kind {kind_name:?}"),
        )
        .from_source(source)
    })?;
    if format != event_format(kind) {
        return Err(wire_error(
            FactoryErrorCode::Format,
            format!("{source}.{kind_name} is unavailable in {format}"),
        ));
    }
    let id: String = take(&mut object, "id")?;
    let id = EventId::checked(source, id)?;
    let host: Option<HostName> = match object.remove("host") {
        None | Some(Value::Null) => None,
        Some(value) => Some(serde_json::from_value(value).map_err(|error| {
            wire_error(FactoryErrorCode::Payload, format!("field host: {error}"))
        })?),
    };
    let subject_value = object
        .remove("subject")
        .ok_or_else(|| wire_error(FactoryErrorCode::Payload, "field subject is missing"))?;
    let subject = subject(subject_value)?;
    let related = match object.remove("related") {
        Some(Value::Array(items)) => items
            .into_iter()
            .map(self::subject)
            .collect::<Result<_, _>>()?,
        _ => {
            return Err(wire_error(
                FactoryErrorCode::Payload,
                "field related is a list",
            ));
        }
    };
    let event_time: Option<Timestamp> = take(&mut object, "event_time")?;
    let time_quality: TimeQuality = take(&mut object, "time_quality")?;
    if event_time.is_none() != (time_quality == TimeQuality::Unknown) {
        return Err(wire_error(
            FactoryErrorCode::Payload,
            "time_quality is unknown exactly when event_time is null",
        ));
    }
    let observed = if stored {
        Some(take::<Timestamp>(&mut object, "observed_time")?)
    } else {
        None
    };
    let payload_value = object
        .remove("payload")
        .ok_or_else(|| wire_error(FactoryErrorCode::Payload, "field payload is missing"))?;
    let payload = Payload::parse(kind, payload_value).map_err(|error| error.from_source(source))?;
    Ok((
        NewEvent {
            id,
            host,
            subject,
            related,
            event_time,
            time_quality,
            payload,
        },
        observed,
    ))
}

impl NewEvent {
    /// Reads one line a source gives, which cannot carry `observed_time`.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::TooLarge`] over the limit, [`FactoryErrorCode::UnknownField`] for a
    /// field (also `observed_time`) the format does not name, [`FactoryErrorCode::Format`] for
    /// another format, [`FactoryErrorCode::UnknownKind`] for an undeclared source or kind and
    /// [`FactoryErrorCode::Payload`] for any other mismatch, a payload of another kind included.
    pub fn parse(line: &str) -> Result<Self, FactoryError> {
        parse_line(line, false).map(|(fact, _)| fact)
    }

    /// The line a source would give for this event, without `observed_time`.
    ///
    /// # Errors
    ///
    /// As [`Event::line`].
    pub fn line(&self) -> Result<String, FactoryError> {
        line_of(self, None)
    }
}

/// The build a `build` event is about.
///
/// # Errors
///
/// [`FactoryErrorCode::Payload`] for an empty or oversized id.
pub fn build_subject(store_id: &str, request_id: &str) -> Result<Subject, FactoryError> {
    Ok(Subject::Build(BuildRef {
        store_id: StoreId::new(store_id)?,
        request_id: RequestId::new(request_id)?,
    }))
}

/// A protected original in the program stream, never recoverable from plan history.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerRecorded {
    pub(crate) revision: u64,
    pub(crate) issuer: String,
    pub(crate) original: OwnerOriginal,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum OwnerOriginal {
    Board(Box<crate::plan::authority::journal::Record>),
    Program(crate::program_registry::lifecycle::Receipt),
    Plan(crate::plan::authority::satisfaction::Record),
}
impl Fields for OwnerRecorded {
    const FIELDS: &'static [&'static str] = &["revision", "issuer", "original"];
}
