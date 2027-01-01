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

/// Epoch of the exact assignment whose member is named in the request.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AssignmentEpoch {
    /// Assignment identity.
    pub assignment: QualifiedRef,
    /// Custody epoch, separate from the assignment order revision.
    pub epoch: u64,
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
