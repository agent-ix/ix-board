// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! M64 original series, sealed sample set and publication attempt contracts.
use super::cadence::Run;
use crate::{
    identity::{QualifiedRef, SubjectRevision},
    scope::OriginalEvidence,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Complete producer-owned series declaration.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    /// Exact M57 declaration revision whose live run owns this period.
    pub job: SubjectRevision,
    /// Stable series identity/revision.
    pub series: SubjectRevision,
    /// Exact owner permitted to declare this series.
    pub owner: QualifiedRef,
    /// Exact publication target selected when the series is declared.
    pub target: QualifiedRef,
    /// Declared sample producer identities.
    pub producers: Vec<QualifiedRef>,
    /// Every required source/host pair for coverage.
    pub required: Vec<Source>,
    /// Exact series labels.
    pub labels: BTreeMap<String, String>,
    /// Original period identity.
    pub period: QualifiedRef,
    /// Inclusive start in the declared clock domain.
    pub starts_at: u64,
    /// Exclusive end in the declared clock domain.
    pub ends_at: u64,
    /// Original data expiry in the same clock domain.
    pub expires_at: u64,
    /// Declared clock domain.
    pub domain: String,
}

/// One required producer source/host coordinate.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Named original source.
    pub source: QualifiedRef,
    /// Exact declared host.
    pub host: QualifiedRef,
}

/// Positive M57 exclusive claim ownership for the exact period.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    /// Exact series and period.
    pub series: SubjectRevision,
    /// Actual original M57 claim/run.
    pub run: Run,
    /// Original live-claim readback.
    pub original: OriginalEvidence,
}

/// Original immutable producer sample.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    /// Stable original sample key.
    pub id: QualifiedRef,
    /// Actual original producer.
    pub producer: QualifiedRef,
    /// Exact source and host.
    pub source: Source,
    /// Original period identity.
    pub period: QualifiedRef,
    /// Exact declared labels.
    pub labels: BTreeMap<String, String>,
    /// Producer timestamp; missing stays an explicit coverage gap.
    pub collected_at: Option<u64>,
    /// Original timestamp domain.
    pub domain: String,
    /// Exact immutable payload reference.
    pub payload: OriginalEvidence,
}

/// Sealed sample set result, retained through publication.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Coverage {
    Complete,
    Partial,
}

/// Original publication attempt; all data-age and target pins are immutable.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Attempt {
    /// Original operation identity, never replaced on uncertain outcome.
    pub id: QualifiedRef,
    /// Exact series declaration and period.
    pub series: SubjectRevision,
    /// Original period identity.
    pub period: QualifiedRef,
    /// Sealed owner sample-set revision.
    pub sealed_revision: u64,
    /// Exact immutable sample set pinned by this publication attempt.
    pub samples: Vec<Sample>,
    /// Original evidence cut.
    pub cut: SubjectRevision,
    /// Original immutable rendered payload.
    pub payload: OriginalEvidence,
    /// Exact target identity.
    pub target: QualifiedRef,
    /// Expected target current-slot CAS revision.
    pub expected_target_revision: u64,
    /// Original monotonic period ordering key.
    pub ordering: u64,
    /// Original collection time; never publication time.
    pub collected_at: u64,
    /// Original expiry; never refreshed by retries.
    pub expires_at: u64,
    /// Complete or explicitly labelled partial data.
    pub coverage: Coverage,
    /// Exact named coverage gaps visible in the published form.
    pub gaps: Vec<Source>,
}

/// Independent exact target readback after the original attempt.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TargetReceipt {
    /// Complete original attempted tuple.
    pub attempt: Attempt,
    /// Exact immutable provider receipt.
    pub receipt: OriginalEvidence,
    /// Actual target revision after the protected compare.
    pub target_revision: u64,
    /// Actual current target ordering, possibly newer than this historical attempt.
    pub current_ordering: u64,
}

/// Authenticated current M55 target slot read before an original publication write.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TargetSlot {
    /// Exact registered target identity.
    pub target: QualifiedRef,
    /// Current target revision used by the publication CAS.
    pub revision: u64,
    /// Current slot ordering key.
    pub ordering: u64,
    /// Attempt that currently owns the slot, if any.
    pub current_attempt: Option<QualifiedRef>,
}

/// Original M55 admission of this exact domain fact; never a fabricated E240.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct JournalReceipt {
    /// Exact original publication attempt.
    pub attempt: QualifiedRef,
    /// Exact target receipt accepted by M55.
    pub target_receipt: OriginalEvidence,
    /// Original domain fact and journal receipt.
    pub original: OriginalEvidence,
}

/// M64 owning state.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Scheduled,
    Collecting,
    Complete,
    Partial,
    Publishing,
    Published,
    Failed,
    Expired,
}

/// Durable exact-period record and immutable publication custody.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// Original current declaration.
    pub declaration: Declaration,
    /// Current owner phase.
    pub state: State,
    /// Exclusive original run and claim.
    pub claim: Option<Claim>,
    /// Accepted original samples only.
    pub samples: Vec<Sample>,
    /// Retained refused/untimed originals for coverage and diagnostics.
    pub refused: Vec<Sample>,
    /// Sealed revision, absent while collecting.
    pub sealed_revision: Option<u64>,
    /// Exact owner revision that sealed the sample set.
    pub sealed_cut: Option<SubjectRevision>,
    /// Original complete/partial classification.
    pub coverage: Option<Coverage>,
    /// Exact missing/invalid source coordinates.
    pub gaps: Vec<Source>,
    /// One immutable publication attempt while unsettled.
    pub attempt: Option<Attempt>,
    /// Original verified target result.
    pub publication: Option<TargetReceipt>,
    /// Original M55 receipt joined to the target result.
    pub journal: Option<JournalReceipt>,
    /// Original attributable observations with no authority effect.
    pub annotations: Vec<OriginalEvidence>,
}

/// Only accepted native event families, with no arbitrary event string.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    E243,
    E246,
    E079,
    E260,
    E080,
    E254,
    E256,
    E482,
    E083,
    E247,
    E248,
    E483,
    E261,
    E484,
    E262,
    E081,
    E082,
    E253,
    E255,
    E244,
    E245,
}

/// Closed M64 input operations.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Declare { declaration: Declaration },
    Start { event: Event },
    Collect { event: Event, sample: Sample },
    Seal { event: Event },
    Finish { outcome: Finish },
    Publish { attempt: Attempt },
    ObservePublication,
    PublicationFailed { outcome: Failure },
    Expire,
    Annotate { event: Event },
    Overdue,
}

/// Scheduler completion has distinct successful, failed and cancelled meanings.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Finish {
    Succeeded,
    Failed,
    Cancelled,
}

/// Known failed write and uncertain outcome retain different custody.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    Certain,
    Uncertain,
    Interrupted,
}
