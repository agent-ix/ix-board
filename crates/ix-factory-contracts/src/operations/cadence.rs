// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Original schedule, due and run contracts for M57.
use super::Clock;
use crate::{
    identity::{QualifiedRef, SubjectRevision},
    scope::OriginalEvidence,
};
use serde::{Deserialize, Serialize};

/// Complete owner-declared finite schedule terms.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration {
    /// Stable owning job identity and declaration revision.
    pub job: SubjectRevision,
    /// Actual owner, not a display role name.
    pub owner: QualifiedRef,
    /// Exact nonempty host scope.
    pub hosts: Vec<QualifiedRef>,
    /// Finite recurring interval in the owner's clock domain.
    pub interval: u64,
    /// Original maximum lateness after first due.
    pub deadline_bound: u64,
    /// Original claim-start bound.
    pub claim_bound: u64,
    /// Original finite execution bound.
    pub execution_bound: u64,
    /// Retry allowance per period.
    pub retries: u32,
    /// Declared service completion receipt contract.
    pub receipt_kind: SubjectRevision,
    /// Exact executable identity and arguments; no shell evaluation.
    pub command: Vec<String>,
}

/// Original immutable due instance and canonical event/outbox pins.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Due {
    /// Stable committed due-record identity.
    pub id: QualifiedRef,
    /// Exact declaration under which this period became due.
    pub schedule: SubjectRevision,
    /// Control revision observed at the original compare.
    pub control_revision: u64,
    /// Original period identity.
    pub period: QualifiedRef,
    /// Original due instant in the declared clock domain.
    pub due_at: u64,
    /// Original deadline/clock evidence.
    pub clock: Clock,
    /// Original canonical E244 identity.
    pub event: QualifiedRef,
    /// Original protected outbox identity.
    pub outbox: QualifiedRef,
    /// Original immutable evaluation evidence cut.
    pub cut: SubjectRevision,
    /// Original missed predecessor, only for a successor.
    pub prior: Option<QualifiedRef>,
}

/// Actual native due evaluation or exact original-record recovery.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DueEvaluation {
    /// Authenticated first/next window comparison, not a caller elapsed flag.
    Window {
        due: Due,
        previous_receipt: Option<OriginalEvidence>,
        observed: u64,
    },
    /// Actual failed read retained without manufacturing absence.
    Unknown {
        operation: QualifiedRef,
        missing: SubjectRevision,
        failure: OriginalEvidence,
    },
    /// Exact committed original and publication acknowledgement status.
    Original {
        due: Due,
        publication: Option<OriginalEvidence>,
    },
}

/// Exclusive run terms captured at the original claim.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    /// Stable run identity.
    pub id: QualifiedRef,
    /// Original exclusive claim.
    pub claim: QualifiedRef,
    /// Original due instance.
    pub due: Due,
    /// Captured schedule terms, unaffected by later control.
    pub declaration: Declaration,
    /// Authenticated worker execution identity.
    pub worker: QualifiedRef,
    /// Original claim-start bound and arming cause.
    pub start_clock: Clock,
    /// Original execution bound and arming cause.
    pub execution_clock: Clock,
    /// Finite attempt ordinal in this period.
    pub attempt: u32,
}

/// Service-specific exact original completion.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Completion {
    /// Original run and claim.
    pub run: QualifiedRef,
    /// Exact original claim.
    pub claim: QualifiedRef,
    /// Declared success/failure outcome.
    pub outcome: RunOutcome,
    /// Service-specific completion artifact, absent means no completion receipt.
    pub receipt: Option<OriginalEvidence>,
    /// Actual declared completion receipt kind.
    pub receipt_kind: SubjectRevision,
}

/// Closed run outcome.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunOutcome {
    Succeeded,
    Failed,
    Lost,
}

/// Qualified supervisor observation, not absence inferred from a timeout.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Loss {
    /// Exact original run.
    pub run: QualifiedRef,
    /// Exact original claim.
    pub claim: QualifiedRef,
    /// Supervisor's observed worker state.
    pub state: WorkerState,
    /// Original start or execution timer reading.
    pub clock: Clock,
}

/// Supervisor-owned worker disposition.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerState {
    Gone,
    Running,
    Unknown,
}

/// Declared deferral reason and original finite retry timer.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Deferral {
    /// Exact original due instance.
    pub due: QualifiedRef,
    /// Only these canonical owning causes permit deferral.
    pub cause: DeferralCause,
    /// Original retry clock, preserved through recovery.
    pub retry: Clock,
}

/// Declared service-owned reasons for a bounded deferral.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeferralCause {
    ProviderBackoff,
    QueueHeld,
    HostUnavailable,
}

/// Current schedule projection; runs and due history remain independent.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Scheduled,
    NotDue,
    Due,
    Claimed,
    Running,
    Succeeded,
    Failed,
    Deferred,
    Overdue,
    Disabled,
}

/// Durable M57 owner record.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    /// Current accepted schedule declaration.
    pub declaration: Declaration,
    /// Current schedule projection.
    pub state: State,
    /// Latest owner control independently survives a live run.
    pub enabled: bool,
    /// Original latest control change revision.
    pub control_revision: u64,
    /// Immutable original due records, including missed predecessors.
    pub dues: Vec<Due>,
    /// Current due record identity.
    pub current_due: Option<QualifiedRef>,
    /// Current original run, retained after completion.
    pub run: Option<Run>,
    /// Exact original completions.
    pub completions: Vec<Completion>,
    /// Original deferral and retry clock.
    pub deferral: Option<Deferral>,
    /// Exact missed-period identities.
    pub missed: Vec<QualifiedRef>,
}

/// Closed M57 operations; no caller guard or row selector.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Declare {
        declaration: Declaration,
    },
    EvaluateDue,
    RetryDue,
    SuccessorDue,
    RecoverDue,
    Claim {
        run: Box<Run>,
    },
    Defer,
    Overdue,
    Start {
        run: QualifiedRef,
        claim: QualifiedRef,
    },
    Finish {
        completion: Completion,
    },
    Lost,
    Control {
        enabled: bool,
    },
    ProjectCompletion,
}
