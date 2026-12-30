// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Evidence supplied by the adapter. False is proven inapplicability. Null and omission are unknown.
pub(crate) type Facts = BTreeMap<String, Option<bool>>;

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Input {
    Case {
        state: String,
        facts: Facts,
        triggers: Facts,
    },
    Child {
        facts: Facts,
        unbound_children: Vec<String>,
    },
    Lane {
        facts: Facts,
        scope: Vec<String>,
        #[serde(default)]
        unbound_children: Vec<String>,
        #[serde(default)]
        case_moves: BTreeMap<String, Vec<String>>,
        #[serde(default)]
        missing_case_evidence: BTreeMap<String, String>,
        #[serde(default)]
        missing_halt: Vec<String>,
        #[serde(default)]
        due_stop_tickets: Vec<String>,
        #[serde(default)]
        missing_lane_source: Option<String>,
    },
    Build {
        phase: BuildPhase,
        state: String,
        facts: Facts,
        expected: BuildIdentity,
        observed: BuildIdentity,
    },
    RequestBuild {
        phase: BuildPhase,
        state: String,
        facts: Facts,
        expected: RequestBuildIdentity,
        observed: RequestBuildIdentity,
    },
}

impl Input {
    pub(super) fn facts(&self) -> &Facts {
        match self {
            Self::Case { facts, .. }
            | Self::Child { facts, .. }
            | Self::Lane { facts, .. }
            | Self::Build { facts, .. }
            | Self::RequestBuild { facts, .. } => facts,
        }
    }
}

/// The exact identities observed by the independent build and registration sources.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BuildIdentity {
    pub(crate) case_id: String,
    pub(crate) ticket: String,
    pub(crate) parent_session: String,
    pub(crate) assignment_generation: String,
    pub(crate) job_id: String,
    pub(crate) attempt_id: String,
}

impl BuildIdentity {
    pub(super) fn field(&self, field: IdentityField) -> Option<&str> {
        Some(match field {
            IdentityField::CaseId => &self.case_id,
            IdentityField::Ticket => &self.ticket,
            IdentityField::ParentSession => &self.parent_session,
            IdentityField::AssignmentGeneration => &self.assignment_generation,
            IdentityField::JobId => &self.job_id,
            IdentityField::AttemptId => &self.attempt_id,
            IdentityField::RequestId => return None,
        })
    }
}

/// V2 matches the provider's request ID. Admission can bind one complete pair later.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RequestBuildIdentity {
    pub(crate) case_id: String,
    pub(crate) ticket: String,
    pub(crate) parent_session: String,
    pub(crate) assignment_generation: String,
    pub(crate) request_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) job_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) attempt_id: Option<String>,
}

impl RequestBuildIdentity {
    pub(super) fn field(&self, field: IdentityField) -> Option<&str> {
        Some(match field {
            IdentityField::CaseId => &self.case_id,
            IdentityField::Ticket => &self.ticket,
            IdentityField::ParentSession => &self.parent_session,
            IdentityField::AssignmentGeneration => &self.assignment_generation,
            IdentityField::RequestId => &self.request_id,
            IdentityField::JobId | IdentityField::AttemptId => return None,
        })
    }

    pub(super) fn admission_pair(&self) -> Result<Option<(&str, &str)>, ()> {
        match (self.job_id.as_deref(), self.attempt_id.as_deref()) {
            (None, None) => Ok(None),
            (Some(job), Some(attempt)) if !job.is_empty() && !attempt.is_empty() => {
                Ok(Some((job, attempt)))
            }
            _ => Err(()),
        }
    }
}

macro_rules! wire_enum {
    ($name:ident { $($variant:ident),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
        #[serde(rename_all = "snake_case")]
        pub(crate) enum $name { $($variant),+ }
    };
}

wire_enum!(BuildPhase {
    Register,
    Stop,
    Admit,
    Wake
});
wire_enum!(EffectResult {
    AwaitAssignment,
    Unassigned,
    Hold,
    Move,
    Handoff,
    Settled,
    Wait,
    Allow,
    RegisterWait,
    BindBuildAttempt,
    Wake
});
wire_enum!(Instruction {
    VerifyLaneAssignment,
    DeclareChildBinding,
    SelectedCaseMove,
    VerifyCaseEvidence,
    DeclareHalt,
    CorrectStopDeclaration,
    InspectBuildResult,
});
wire_enum!(Disposition {
    Done,
    Cancelled,
    Blocked,
    Waiting
});
wire_enum!(Substate {
    RegisteredBuildWait,
    EndRegisteredBuildWait
});
wire_enum!(Lifecycle { Retain });
wire_enum!(Delivery { ClaimOnce });
wire_enum!(TrackerRead { None });
wire_enum!(ResumeEvent {
    BlockerCleared,
    OwnerDecision
});
wire_enum!(IdentityField {
    CaseId,
    Ticket,
    ParentSession,
    AssignmentGeneration,
    JobId,
    AttemptId,
    RequestId
});
wire_enum!(Selector {
    VerifiedEmptyLane,
    MissingLaneSource,
    NativeChildIdByteOrder,
    ScopeTicketOrder
});
wire_enum!(Independence {
    DeclaredDependencies
});
wire_enum!(OperationMode { Advisory });
wire_enum!(Resolution {
    Matched,
    CaseFallback,
    OnUnknown,
    OnAmbiguity,
    LaneFallback,
    ChildNoMatch,
    BuildRefused,
});

impl BuildPhase {
    pub(super) fn result(self) -> EffectResult {
        match self {
            Self::Register => EffectResult::RegisterWait,
            Self::Stop => EffectResult::Wait,
            Self::Admit => EffectResult::BindBuildAttempt,
            Self::Wake => EffectResult::Wake,
        }
    }
}

impl IdentityField {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::CaseId => "case_id",
            Self::Ticket => "ticket",
            Self::ParentSession => "parent_session",
            Self::AssignmentGeneration => "assignment_generation",
            Self::JobId => "job_id",
            Self::AttemptId => "attempt_id",
            Self::RequestId => "request_id",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub(crate) enum PolicyFormat {
    #[serde(rename = "lifecycle-lead-stop/1")]
    V1,
    #[serde(rename = "lifecycle-lead-stop/2")]
    V2,
}

impl PolicyFormat {
    #[allow(dead_code, reason = "called by the shared build-time conformance gate")]
    pub(crate) fn checks_format(self) -> &'static str {
        match self {
            Self::V1 => "lifecycle-lead-stop-checks/1",
            Self::V2 => "lifecycle-lead-stop-checks/2",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Owner {
    Planner,
    #[serde(rename = "code-lead")]
    CodeLead,
    Coder,
    Reviewer,
    ResumeOwner,
}

/// Declarative answer. The evaluator has no provider side effects.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Effect {
    pub(crate) result: EffectResult,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) operation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) instruction: Option<Instruction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) operation_mode: Option<OperationMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) owner: Option<Owner>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) disposition: Option<Disposition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) rule: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) select: Option<Selector>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) on_ambiguity: Option<Instruction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) independence: Option<Independence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) resume_event: Option<ResumeEvent>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) substate: Option<Substate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) lifecycle: Option<Lifecycle>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) delivery: Option<Delivery>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) tracker_read: Option<TrackerRead>,
    #[serde(default, rename = "match", skip_serializing_if = "Vec::is_empty")]
    pub(crate) matching: Vec<IdentityField>,
}

/// One evaluated answer and its exact selected subject, if any.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Decision {
    pub(crate) rule_id: Option<String>,
    pub(crate) resolution: Resolution,
    pub(crate) effect: Effect,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) ticket: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) child_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) missing_fact: Option<String>,
}

impl Decision {
    pub(super) fn new(rule: Option<&Rule>, effect: &Effect, resolution: Resolution) -> Self {
        Self {
            rule_id: rule.map(|rule| rule.id.clone()),
            resolution,
            effect: effect.clone(),
            ticket: None,
            child_id: None,
            missing_fact: None,
        }
    }
}

wire_enum!(FactType { Boolean });
wire_enum!(FactSource {
    ProtectedCase,
    LaneScope,
    LifecycleGuard,
    Tracker,
    ProviderPull,
    ReviewReceipt,
    BuildReceipt,
    RelayDispatch,
    NativeJournal,
    IxBuild,
    WakeRegistry,
});
wire_enum!(ResumeField { ResumesTo });
wire_enum!(CaseTriggerProducer {
    ProtectedVerifiedMerge
});
wire_enum!(CaseTriggerIdentity {
    CaseId,
    Ticket,
    Program,
    Lane,
    NativeBinding,
    AssignmentEpoch,
    SourceRepository,
    PullRequestNumber,
    MergeCommit,
});

/// Exact protected source that may establish a recorded case trigger.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CaseTriggerSource {
    pub(crate) case_rule: String,
    pub(super) producer: CaseTriggerProducer,
    #[serde(rename = "match")]
    pub(super) matching: Vec<CaseTriggerIdentity>,
    pub(crate) facts: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CaseTransitionProducer {
    pub(super) accepted_phases: Vec<String>,
    pub(super) before_submission: String,
    pub(super) binding_input: String,
    pub(super) binding_producer: String,
    pub(super) binding_version: u8,
    pub(super) commit: String,
    pub(super) from: String,
    #[serde(rename = "match")]
    pub(super) matching: Vec<String>,
    pub(super) on_ambiguity: String,
    pub(super) on_conflict: String,
    pub(super) on_ineligible_request: String,
    pub(super) on_replay: String,
    pub(super) on_uncertain_submission: String,
    pub(super) on_unknown: String,
    pub(super) owner: Owner,
    pub(super) producer: String,
    pub(super) readback: Vec<String>,
    pub(super) request_source: FactSource,
    pub(super) requires: Vec<String>,
    pub(super) to: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Fact {
    #[serde(rename = "type")]
    pub(super) kind: FactType,
    pub(super) sources: Vec<FactSource>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OperationEvidence {
    pub(crate) owner: Owner,
    pub(crate) producer: FactSource,
    pub(crate) requires: Vec<String>,
    pub(crate) resume_field: Option<ResumeField>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CaseSelection {
    pub(super) applicability: String,
    pub(super) evidence: String,
    pub(super) resolution: String,
    pub(super) fallback: String,
    pub(super) on_unknown: Effect,
    pub(super) on_ambiguity: Effect,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Branch {
    pub(super) requires: Vec<String>,
    pub(super) effect: Effect,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rule {
    pub(super) id: String,
    pub(super) state: Option<String>,
    pub(super) branches: Vec<Branch>,
    #[serde(default)]
    pub(super) overlays: BTreeSet<Substate>,
}

/// A validated export from the declared lifecycle source.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Policy {
    pub(super) format: PolicyFormat,
    pub(super) lifecycle: String,
    pub(super) process: String,
    pub(super) role: String,
    pub(super) facts: BTreeMap<String, Fact>,
    pub(super) case_move_selection: CaseSelection,
    #[serde(default)]
    pub(super) case_trigger_sources: BTreeMap<String, CaseTriggerSource>,
    #[serde(default)]
    pub(super) case_transition_producers: BTreeMap<String, CaseTransitionProducer>,
    pub(super) operation_evidence: BTreeMap<String, OperationEvidence>,
    pub(super) case_rules: Vec<Rule>,
    pub(super) child_rule: Rule,
    pub(super) lane_rules: Vec<Rule>,
    pub(super) lane_fallback: Effect,
    pub(super) build_wait_rules: Vec<Rule>,
    #[serde(skip)]
    pub(super) authority: Option<ValidatedAuthority>,
}

#[derive(Debug)]
pub(super) struct ValidatedAuthority {
    pub(super) lifecycle: LifecycleAuthority,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LifecycleAuthority {
    pub(super) format: String,
    pub(super) id: String,
    pub(super) title: String,
    pub(super) states: Vec<String>,
    pub(super) moves: Vec<Transition>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Transition {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) operation: String,
    pub(crate) guard: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExecutionAuthority {
    pub(super) format: String,
    pub(super) compensation: BTreeMap<String, BTreeMap<String, String>>,
    pub(super) lifecycles: BTreeMap<String, Execution>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Execution {
    pub(super) roles: BTreeMap<String, ExecutionRole>,
    pub(super) operations: BTreeMap<String, ExecutionOperation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExecutionRole {
    pub(crate) owned: Vec<String>,
    pub(crate) wait: Vec<String>,
    pub(crate) resume_owner_field: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ExecutionOperation {
    pub(super) compensation: String,
    pub(super) bindings: Vec<ExecutionBinding>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ExecutionBinding {
    pub(crate) role: String,
    pub(crate) command_or_producer: String,
    pub(crate) evidence: String,
}
