// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
//! Shared FR-020 event envelope representation for the E093 v1 message request.
//!
//! The timestamp type supplies an RFC 3339 codec. Decoding checks the representation
//! and coordinates. The consuming owner still has to qualify original authority.

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};

use crate::{
    Validate,
    error::{ContractError, ErrorCode},
    identity::{QualifiedRef, SubjectRevision},
    text,
};

/// Catalogue E093 within the shared event envelope.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessageRequestedEnvelope<T> {
    /// Immutable identity assigned by the producing authority.
    pub event_id: QualifiedRef,
    /// Catalogue identifier.
    pub event_kind: MessageRequestedKind,
    /// String payload schema version.
    pub schema_version: MessageRequestedVersion,
    /// Catalogue producer role.
    pub producer: MessageRequestedProducer,
    /// Exact original sender identity.
    pub producer_identity: QualifiedRef,
    /// Catalogue subject kind.
    pub subject_kind: MessageRequestedSubject,
    /// Reserved request, distinct from a delivered message.
    pub subject_id: QualifiedRef,
    /// Exact revision of the reserved request.
    pub subject_revision: SubjectRevision,
    /// Producer timestamp and its clock domain.
    pub occurred_at: Occurrence<T>,
    /// First observation at the producing owner.
    pub observed_at: T,
    /// Scoped origin authority.
    pub authority_reference: EvidenceReference,
    /// Exact producing machine definition.
    pub model_revision: QualifiedRef,
    /// Stable correlation for the original request group.
    pub correlation_id: String,
    /// Original causal event.
    pub causation_event_id: QualifiedRef,
    /// Sequence of independently attributable originals.
    pub evidence_references: Vec<EvidenceReference>,
    /// Exact v1 message request payload.
    pub payload: MessageRequested<T>,
    /// Program scope for a governed request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_revision: Option<SubjectRevision>,
    /// Exact case when the request is case-scoped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_revision: Option<SubjectRevision>,
    /// Assignment custody when the request is assignment-scoped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignment_epoch: Option<AssignmentEpoch>,
}

/// E093's versioned catalogue kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MessageRequestedKind {
    /// `ix://agent-ix/dev-team/E093`.
    E093,
}

/// E093's wire version.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MessageRequestedVersion {
    /// Version one, written as a string.
    #[serde(rename = "1")]
    V1,
}

/// E093's catalogue producer.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MessageRequestedProducer {
    /// The exact authorized sender identified by the producer identity.
    #[serde(rename = "Authorized sender")]
    AuthorizedSender,
}

/// E093's catalogue subject.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum MessageRequestedSubject {
    /// Reserved message request.
    #[serde(rename = "message_request")]
    MessageRequest,
}

/// Original event time and its attributable producer clock.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Occurrence<T> {
    /// RFC 3339 occurrence time.
    pub timestamp: T,
    /// Clock domain named by the producer.
    pub clock_domain: String,
}

/// Original evidence with the exact subject and revision it attests.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceReference {
    /// Original observation, receipt or event.
    pub reference: QualifiedRef,
    /// Scope attested for this message request.
    pub scope: SubjectRevision,
}

impl Validate for EvidenceReference {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        self.reference.validate()?;
        self.scope.validate()
    }
}

/// Flat source representation named by the ix-build E406 producer codec.
///
/// This is not the canonical E406 payload or a registration acceptance. The host agent and
/// queue must preserve the original source and qualify it against the canonical event contract.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct E406BuildCodecV1 {
    /// Original shared-envelope occurrence, projected as RFC 3339 by the producer.
    pub occurred_at: String,
    /// Authenticated host identity from the host agent's registration source.
    pub host_identity: String,
    /// Monotonic generation assigned by the host agent.
    pub agent_generation: u64,
    /// Boot identity from the original local journal.
    pub boot_id: String,
    /// Exact running binary version.
    pub binary_version: String,
    /// Independently declared queue/agent protocol version.
    pub protocol_version: String,
    /// Declared capability identities, in producer order.
    pub capabilities: Vec<String>,
    /// Revision of the policy that produced the registration source.
    pub policy_revision: String,
    /// Identity of the local durable journal.
    pub journal_identity: String,
    /// Exact local custody claims. An empty list is valid only with completeness true.
    pub custody_claim_references: Vec<String>,
    /// Distinguishes complete-empty custody from an unavailable inventory.
    pub custody_claims_complete: bool,
}

impl Validate for E406BuildCodecV1 {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        for value in [
            &self.occurred_at,
            &self.host_identity,
            &self.boot_id,
            &self.binary_version,
            &self.protocol_version,
            &self.policy_revision,
            &self.journal_identity,
        ] {
            text(value)?;
        }
        if self.capabilities.is_empty() {
            return Err(ContractError::invalid(
                "E406 requires at least one declared capability",
            ));
        }
        for capability in &self.capabilities {
            text(capability)?;
        }
        for reference in &self.custody_claim_references {
            text(reference)?;
        }
        Ok(())
    }
}

/// Epoch of the exact assignment whose member is named in the request.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssignmentEpoch {
    /// Assignment identity.
    pub assignment: QualifiedRef,
    /// Custody epoch, separate from the assignment order revision.
    pub epoch: u64,
}

/// E163/E403 version-two generic managed-case binding from Board M12 readback.
///
/// This DTO preserves the logical FR-1546 field names. It is not a provider wire codec and
/// does not authenticate the references; the M12 owner must select and qualify one committed
/// AssignmentCaseBinding before constructing it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuildCaseBindingV2 {
    /// Exact committed Board assignment identity.
    pub assignment: QualifiedRef,
    /// Immutable revision of that assignment record.
    pub assignment_revision: String,
    /// Exact issuer-qualified selected case member.
    pub case: QualifiedRef,
    /// Applicable owner-issued case revision.
    pub case_revision: String,
    /// Exact role declaration selected by the committed binding.
    pub role_definition: QualifiedRef,
    /// Governing immutable role declaration revision.
    pub role_definition_revision: String,
    /// Exact task-kind declaration selected by the committed binding.
    pub task_kind_definition: QualifiedRef,
    /// Governing immutable task-kind declaration revision.
    pub task_kind_definition_revision: String,
    /// Current Board-issued epoch for this assignment member.
    pub assignment_epoch: AssignmentEpoch,
    /// Authenticated outer requester, copied from the original request owner evidence.
    pub requester: QualifiedRef,
    /// Protected operation of the original request.
    pub operation: QualifiedRef,
    /// Governing program revision when this assignment is program-scoped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_revision: Option<SubjectRevision>,
    /// Real ticket only when the declared kind/profile and operation require it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ticket: Option<QualifiedRef>,
    /// Native worktree only when the declared kind/profile and operation require it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worktree: Option<QualifiedRef>,
}

/// M12-owned portion of an E163/E403 v2 case binding, read from the committed assignment log.
///
/// Requester and operation are deliberately absent: M12 does not authenticate the ix-build
/// request and cannot certify those Build-owned coordinates.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssignmentCaseBindingReadbackV2 {
    /// Exact committed Board assignment identity.
    pub assignment: QualifiedRef,
    /// Immutable M12 assignment order revision.
    pub assignment_revision: String,
    /// Exact issuer-qualified selected case member.
    pub case: QualifiedRef,
    /// Case revision pinned by the committed member.
    pub case_revision: String,
    /// Exact role declaration selected by the committed member.
    pub role_definition: QualifiedRef,
    /// Immutable governing role revision.
    pub role_definition_revision: String,
    /// Exact task-kind declaration selected by the committed member.
    pub task_kind_definition: QualifiedRef,
    /// Immutable governing task-kind revision.
    pub task_kind_definition_revision: String,
    /// Current Board-issued epoch for this assignment member.
    pub assignment_epoch: AssignmentEpoch,
    /// Governing program revision when the assignment is program-scoped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub program_revision: Option<SubjectRevision>,
}

impl Validate for AssignmentCaseBindingReadbackV2 {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        for reference in [
            &self.assignment,
            &self.case,
            &self.role_definition,
            &self.task_kind_definition,
        ] {
            reference.validate()?;
        }
        for revision in [
            &self.assignment_revision,
            &self.case_revision,
            &self.role_definition_revision,
            &self.task_kind_definition_revision,
        ] {
            text(revision)?;
        }
        self.assignment_epoch.assignment.validate()?;
        if self.assignment_epoch.assignment != self.assignment {
            return Err(ContractError::invalid(
                "M12 case binding epoch names a different assignment",
            ));
        }
        if let Some(program_revision) = &self.program_revision {
            program_revision.validate()?;
        }
        Ok(())
    }
}

impl Validate for BuildCaseBindingV2 {
    #[implements("FR-1592-AC-6")]
    fn validate(&self) -> Result<(), ContractError> {
        for reference in [
            &self.assignment,
            &self.case,
            &self.role_definition,
            &self.task_kind_definition,
            &self.requester,
            &self.operation,
        ] {
            reference.validate()?;
        }
        for revision in [
            &self.assignment_revision,
            &self.case_revision,
            &self.role_definition_revision,
            &self.task_kind_definition_revision,
        ] {
            text(revision)?;
        }
        self.assignment_epoch.assignment.validate()?;
        if self.assignment_epoch.assignment != self.assignment {
            return Err(ContractError::invalid(
                "E163 case binding epoch names a different assignment",
            ));
        }
        if let Some(program_revision) = &self.program_revision {
            program_revision.validate()?;
        }
        if let Some(ticket) = &self.ticket {
            ticket.validate()?;
        }
        if let Some(worktree) = &self.worktree {
            worktree.validate()?;
        }
        Ok(())
    }
}

/// E093 version-one payload.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MessageRequested<T> {
    /// Timestamp projection of the shared envelope's occurrence.
    pub occurred_at: T,
    /// Owner-defined message draft.
    pub message: Map<String, Value>,
    /// Resolved address of the intended recipient.
    pub destination: LaneAddress,
    /// Declared send intent.
    pub intent: MessageIntent,
    /// Stable original send idempotency key.
    pub deduplication_key: String,
}

/// Structured Relay lane address.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaneAddress {
    /// Relay server label.
    pub server: String,
    /// Workspace label on the server.
    pub workspace: String,
    /// Exact recipient tab.
    pub tab: String,
}

/// Declared intent of the message request.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum MessageIntent {
    /// M21 offer of an exact assignment member to another lane.
    AssignmentOffer,
}

impl<T: Eq> Validate for MessageRequestedEnvelope<T> {
    #[implements("FR-1584-AC-7")]
    fn validate(&self) -> Result<(), ContractError> {
        for reference in [
            &self.event_id,
            &self.producer_identity,
            &self.subject_id,
            &self.model_revision,
            &self.causation_event_id,
        ] {
            reference.validate()?;
        }
        self.subject_revision.validate()?;
        for evidence in std::iter::once(&self.authority_reference).chain(&self.evidence_references)
        {
            evidence.reference.validate()?;
            evidence.scope.validate()?;
            if evidence.scope != self.subject_revision {
                return Err(ContractError::invalid(
                    "E093 evidence does not match the request revision",
                ));
            }
        }
        for revision in self.program_revision.iter().chain(&self.case_revision) {
            revision.validate()?;
        }
        for value in [
            &self.occurred_at.clock_domain,
            &self.correlation_id,
            &self.payload.destination.server,
            &self.payload.destination.workspace,
            &self.payload.destination.tab,
            &self.payload.deduplication_key,
        ] {
            text(value)?;
        }
        if let Some(epoch) = &self.assignment_epoch {
            epoch.assignment.validate()?;
            if epoch.assignment.kind != "assignment" || epoch.epoch == 0 {
                return Err(ContractError::invalid(
                    "invalid assignment epoch coordinate",
                ));
            }
        }
        if self.event_id.kind != "event"
            || self.causation_event_id.kind != "event"
            || self.authority_reference.reference != self.causation_event_id
            || self.producer_identity.kind != "lane_address"
            || self.subject_id.kind != "message_request"
            || self.subject_revision.subject != self.subject_id
            || self.model_revision.kind != "model_revision"
            || self.payload.occurred_at != self.occurred_at.timestamp
        {
            return Err(ContractError::invalid(
                "inconsistent E093 envelope coordinates",
            ));
        }
        Ok(())
    }
}

impl<T: DeserializeOwned + Eq> MessageRequestedEnvelope<T> {
    /// Decode the shared E093 wire. This does not confer authority to send.
    #[implements("FR-1584-AC-7")]
    pub fn decode(bytes: &[u8]) -> Result<Self, ContractError> {
        if bytes.len() > crate::codec::MAX_REQUEST_BYTES {
            return Err(ContractError::new(
                ErrorCode::Unreadable,
                "event exceeds its byte bound",
            ));
        }
        let event: Self = serde_json::from_slice(bytes)
            .map_err(|_| ContractError::new(ErrorCode::Unreadable, "invalid E093 envelope"))?;
        event.validate()?;
        Ok(event)
    }
}
