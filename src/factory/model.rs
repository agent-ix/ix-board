// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The shared types of the factory contracts (FR-089): one newtype for each identity, closed
//! enums for the sources, kinds and subjects, and the time type of an event.

pub mod delivery;
pub mod dependency;
pub mod handoff;

use chrono::{DateTime, SecondsFormat, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};

use super::error::{FactoryError, FactoryErrorCode};

/// Longest text of an identity.
const MAX_ID_BYTES: usize = 512;

fn check_text(kind: &str, text: &str) -> Result<(), FactoryError> {
    if text.is_empty() || text.len() > MAX_ID_BYTES || text.chars().any(char::is_control) {
        return Err(FactoryError::new(
            FactoryErrorCode::Payload,
            format!("a {kind} is 1 to {MAX_ID_BYTES} bytes of text with no control character"),
        ));
    }
    Ok(())
}

/// Declares an identity: a text that is never confused with another identity's.
macro_rules! identity {
    ($(#[$meta:meta])* $name:ident, $kind:literal) => {
        $(#[$meta])*
        #[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// The identity of `text`.
            ///
            /// # Errors
            ///
            /// [`FactoryErrorCode::Payload`] when the text is empty, too long or holds a control
            /// character.
            pub fn new(text: impl Into<String>) -> Result<Self, FactoryError> {
                let text = text.into();
                check_text($kind, &text)?;
                Ok(Self(text))
            }

            /// The text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                Self::new(String::deserialize(deserializer)?).map_err(D::Error::custom)
            }
        }
    };
}

identity!(
    /// A program, which names its log file.
    ProgramId,
    "program"
);
identity!(
    /// A ticket: the identity of a change.
    Ticket,
    "ticket"
);
identity!(
    /// A batch.
    BatchName,
    "batch"
);
identity!(
    /// A landing group.
    GroupName,
    "landing group"
);
identity!(
    /// A lane.
    LaneName,
    "lane"
);
identity!(
    /// A host.
    HostName,
    "host"
);
identity!(
    /// A repository, `owner/name`.
    Repository,
    "repository"
);
identity!(
    /// A commit.
    CommitId,
    "commit"
);
identity!(
    /// A forecast.
    ForecastId,
    "forecast"
);
identity!(
    /// A declared delivery wave within a program.
    WaveId,
    "delivery wave"
);
identity!(
    /// An environment resource that can carry exclusive reservations.
    EnvironmentId,
    "environment resource"
);
identity!(
    /// An independent execution or acceptance case.
    CaseId,
    "case"
);
identity!(
    /// An intervention.
    InterventionId,
    "intervention"
);
identity!(
    /// A token usage series.
    TokenSeries,
    "token series"
);
identity!(
    /// A review method, such as `code-review`.
    ReviewMethod,
    "review method"
);
identity!(
    /// The store an ix-build request is in.
    StoreId,
    "store"
);
identity!(
    /// An ix-build request in its store.
    RequestId,
    "request"
);
identity!(
    /// The record of a review.
    RecordId,
    "review record"
);
identity!(
    /// An item of the plan: a ticket, a batch or a landing group. Convert it to the identity of
    /// its kind with [`ItemId::to_ticket`], [`ItemId::to_batch`] or [`ItemId::to_group`].
    ItemId,
    "plan item"
);

impl ItemId {
    /// The item as a ticket.
    ///
    /// # Errors
    ///
    /// Never for an item that passed [`ItemId::new`]; the signature keeps the conversion named.
    pub fn to_ticket(&self) -> Result<Ticket, FactoryError> {
        Ticket::new(self.0.clone())
    }

    /// The item as a batch.
    ///
    /// # Errors
    ///
    /// As [`ItemId::to_ticket`].
    pub fn to_batch(&self) -> Result<BatchName, FactoryError> {
        BatchName::new(self.0.clone())
    }

    /// The item as a landing group.
    ///
    /// # Errors
    ///
    /// As [`ItemId::to_ticket`].
    pub fn to_group(&self) -> Result<GroupName, FactoryError> {
        GroupName::new(self.0.clone())
    }
}

impl ProgramId {
    /// A program name that is safe in a file name: letters, digits, `.`, `_` and `-`, and not
    /// `.` or `..`.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Store`] for any other name.
    pub fn for_file(text: &str) -> Result<Self, FactoryError> {
        let plain = !text.is_empty()
            && text != "."
            && text != ".."
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
        if !plain {
            return Err(FactoryError::store(format!(
                "program {text:?} cannot name a log file"
            )));
        }
        Self::new(text)
    }
}

/// A moment, in Unix milliseconds, written as RFC 3339 UTC.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Timestamp(i64);

impl Timestamp {
    /// The first moment: 1970-01-01T00:00:00Z.
    pub const EPOCH: Self = Self(0);

    /// The moment `ms` Unix milliseconds after the epoch.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Payload`] when the moment is outside the years RFC 3339 text can
    /// spell, so a stored time can always be read back.
    pub fn from_millis(ms: i64) -> Result<Self, FactoryError> {
        DateTime::<Utc>::from_timestamp_millis(ms)
            .map(|_| Self(ms))
            .ok_or_else(|| {
                FactoryError::new(
                    FactoryErrorCode::Payload,
                    format!("{ms} milliseconds is not a time that can be written"),
                )
            })
    }

    /// Unix milliseconds.
    #[must_use]
    pub fn millis(self) -> i64 {
        self.0
    }

    /// The moment RFC 3339 `text` names.
    ///
    /// # Errors
    ///
    /// [`FactoryErrorCode::Payload`] when it is not RFC 3339.
    pub fn parse(text: &str) -> Result<Self, FactoryError> {
        DateTime::parse_from_rfc3339(text)
            .map(|time| Self(time.timestamp_millis()))
            .map_err(|_| {
                FactoryError::new(
                    FactoryErrorCode::Payload,
                    format!("{text:?} is not an RFC 3339 time"),
                )
            })
    }

    /// RFC 3339 UTC text with milliseconds.
    #[must_use]
    pub fn text(self) -> String {
        DateTime::<Utc>::from_timestamp_millis(self.0).map_or_else(
            || "1970-01-01T00:00:00.000Z".to_owned(),
            |time| time.to_rfc3339_opts(SecondsFormat::Millis, true),
        )
    }
}

impl std::fmt::Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text())
    }
}

impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.text())
    }
}

impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Self::parse(&String::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

/// Where a fact comes from.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    /// The plan's own commands.
    Plan,
    /// The code host.
    Repo,
    /// The tracker.
    Tracker,
    /// Review records.
    Review,
    /// The build service.
    Build,
    /// The token collector.
    Token,
    /// The lanes.
    Lane,
    /// The controller.
    Controller,
    /// The factory's own forecasts and interventions.
    Factory,
    /// The log itself.
    Log,
}

impl Source {
    /// Every source.
    pub const ALL: [Self; 10] = [
        Self::Plan,
        Self::Repo,
        Self::Tracker,
        Self::Review,
        Self::Build,
        Self::Token,
        Self::Lane,
        Self::Controller,
        Self::Factory,
        Self::Log,
    ];

    /// The name as events and triggers spell it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Repo => "repo",
            Self::Tracker => "tracker",
            Self::Review => "review",
            Self::Build => "build",
            Self::Token => "token",
            Self::Lane => "lane",
            Self::Controller => "controller",
            Self::Factory => "factory",
            Self::Log => "log",
        }
    }

    /// The source named `name`.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|source| source.as_str() == name)
    }
}

impl std::fmt::Display for Source {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How well an event's time is known.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeQuality {
    /// The source recorded the time.
    Exact,
    /// The fact was seen after it happened; the time is the earliest the source allows.
    ObservedAfter,
    /// The time is not known and `event_time` is null.
    Unknown,
}

/// The kinds of event, each of one source.
macro_rules! kinds {
    ($( $variant:ident => ($source:ident, $wire:literal) ),+ $(,)?) => {
        /// One kind of event of a source. The wire name is unique only within its source, so a
        /// kind is always read together with the event's source.
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub enum EventKind {
            $(
                #[doc = concat!("`", $wire, "`")]
                $variant,
            )+
        }

        impl EventKind {
            /// Every kind.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The source of this kind.
            #[must_use]
            pub fn source(self) -> Source {
                match self { $(Self::$variant => Source::$source),+ }
            }

            /// The name of this kind within its source.
            #[must_use]
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $wire),+ }
            }

            /// The kind `name` of `source`.
            #[must_use]
            pub fn parse(source: Source, name: &str) -> Option<Self> {
                Self::ALL
                    .iter()
                    .copied()
                    .find(|kind| kind.source() == source && kind.as_str() == name)
            }
        }
    };
}

kinds! {
    PlanItemAdded => (Plan, "item_added"),
    PlanActivityRecorded => (Plan, "activity_recorded"),
    PlanOwnerRecorded => (Plan, "owner_recorded"),
    PlanDeliveryRecorded => (Plan, "delivery_recorded"),
    PlanHandoffRecorded => (Plan, "handoff_recorded"),
    PlanMoved => (Plan, "moved"),
    PlanAssigned => (Plan, "assigned"),
    PlanOrderSet => (Plan, "order_set"),
    PlanWaitsSet => (Plan, "waits_set"),
    PlanRadiusSet => (Plan, "radius_set"),
    PlanVerifySet => (Plan, "verify_set"),
    PlanDispatchRecorded => (Plan, "dispatch_recorded"),
    PlanReconciled => (Plan, "reconciled"),
    PlanHoldSet => (Plan, "hold_set"),
    PlanHoldReleased => (Plan, "hold_released"),
    PlanRecordTakenBack => (Plan, "record_taken_back"),
    RepoPullOpened => (Repo, "pull_opened"),
    RepoDraftChanged => (Repo, "draft_changed"),
    RepoPushed => (Repo, "pushed"),
    RepoPullMerged => (Repo, "pull_merged"),
    RepoPullClosed => (Repo, "pull_closed"),
    RepoConflictChanged => (Repo, "conflict_changed"),
    RepoChecksChanged => (Repo, "checks_changed"),
    TrackerTicketStateChanged => (Tracker, "ticket_state_changed"),
    TrackerBlockerAdded => (Tracker, "blocker_added"),
    TrackerBlockerRemoved => (Tracker, "blocker_removed"),
    TrackerTicketClosed => (Tracker, "ticket_closed"),
    ReviewRequested => (Review, "review_requested"),
    ReviewRecorded => (Review, "review_recorded"),
    ReviewDispositionRecorded => (Review, "disposition_recorded"),
    BuildQueued => (Build, "queued"),
    BuildAdmitted => (Build, "admitted"),
    BuildStarted => (Build, "started"),
    BuildEnded => (Build, "ended"),
    BuildCapacitySampled => (Build, "capacity_sampled"),
    TokenUsageRecorded => (Token, "usage_recorded"),
    LaneAssigned => (Lane, "assigned"),
    LaneTurnEnded => (Lane, "turn_ended"),
    LaneWentQuiet => (Lane, "went_quiet"),
    ControllerMergeObserved => (Controller, "merge_observed"),
    ControllerCloseObserved => (Controller, "close_observed"),
    FactoryForecastIssued => (Factory, "forecast_issued"),
    FactoryOperationForecastIssued => (Factory, "operation_forecast_issued"),
    FactoryForecastVoided => (Factory, "forecast_voided"),
    FactoryInterventionApplied => (Factory, "intervention_applied"),
    FactoryInterventionOutcome => (Factory, "intervention_outcome"),
    FactoryRoundRecorded => (Factory, "round_recorded"),
    LogRepoDisposition => (Log, "repo_disposition"),
    LogSourceGap => (Log, "source_gap"),
    LogSourceResumed => (Log, "source_resumed"),
    LogSourceConflict => (Log, "source_conflict"),
}

impl EventKind {
    /// The trigger name of the kind: `<source>.<kind>`.
    #[must_use]
    pub fn trigger(self) -> String {
        format!("{}.{}", self.source(), self.as_str())
    }
}

/// A pull request.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PullRequestRef {
    /// The repository.
    pub repository: Repository,
    /// Its number.
    pub number: u64,
}

/// A build: the store and the request in it.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuildRef {
    /// The id of the store the request is in.
    pub store_id: StoreId,
    /// The request.
    pub request_id: RequestId,
}

/// A review of a pull request at a head by one method.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewRef {
    /// The repository.
    pub repository: Repository,
    /// The pull request number.
    pub number: u64,
    /// The head the review covers.
    pub head: CommitId,
    /// The method.
    pub method: ReviewMethod,
    /// The id of the review record.
    pub record_id: RecordId,
}

impl ReviewRef {
    /// The pull request the review is of.
    #[must_use]
    pub fn pull_request(&self) -> PullRequestRef {
        PullRequestRef {
            repository: self.repository.clone(),
            number: self.number,
        }
    }
}

/// What an event is about, with the typed id of its kind.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(
    tag = "kind",
    content = "id",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Subject {
    /// The program.
    Program(ProgramId),
    /// A change, by its ticket.
    Change(Ticket),
    /// A batch.
    Batch(BatchName),
    /// A landing group.
    LandingGroup(GroupName),
    /// A pull request.
    PullRequest(PullRequestRef),
    /// A build.
    Build(BuildRef),
    /// A review.
    Review(ReviewRef),
    /// A lane.
    Lane(LaneName),
    /// A host.
    Host(HostName),
    /// A forecast.
    Forecast(ForecastId),
    /// An intervention.
    Intervention(InterventionId),
}

/// A kind of resource the factory schedules (FR-089).
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Resource {
    /// Slots of a lane.
    Lane,
    /// Units of a host.
    HostUnits,
    /// Bytes of memory of a host.
    HostMemory,
    /// Reviewers of a role and model.
    Reviewer,
    /// One landing test at a time for each repository.
    MergeSlot,
    /// Tokens of a provider and model until a reset.
    TokenBudget,
    /// An exclusive environment window.
    Environment,
}

/// What is known of a resource's capacity. Unknown never means unlimited.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "coverage", content = "capacity", rename_all = "snake_case")]
pub enum Coverage {
    /// The capacity is known.
    Known(u64),
    /// The capacity is not known; a view reports it so and takes no limit from it.
    Unknown,
}

impl Coverage {
    /// The capacity, or `None` when it is unknown. There is no value that stands for unlimited.
    #[must_use]
    pub fn capacity(self) -> Option<u64> {
        match self {
            Self::Known(capacity) => Some(capacity),
            Self::Unknown => None,
        }
    }
}
