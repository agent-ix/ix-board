// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Exact M45/M46 originals retained for Quoin's in-process owner readback.

use super::*;
use ix_factory_contracts::{
    error::{ContractError, ErrorCode},
    identity::{QualifiedRef, SubjectRevision},
    review::Source,
};
use ix_trace_rs::{implements, trace};
use quoin_core::{
    error::{CoreError, CoreErrorCode},
    runtime::design_approval::owners::{
        BoardBinding, EventId as QuoinEventId, Finding as QuoinFinding, FindingAnswer,
        FindingsReadback, OpenFinding, OriginalMember, OwnerCut, OwnerQuery, OwnerSource,
        PeerEvent, Principal as QuoinPrincipal, Review as QuoinReview, ReviewAcceptance,
        ReviewReadback, ReviewRecording, Revision,
    },
};
use serde_json::{Value, json};
use std::path::Path;

struct OwnerReadLock<'a> {
    connection: &'a rusqlite::Connection,
    active: bool,
}

impl<'a> OwnerReadLock<'a> {
    fn begin(connection: &'a rusqlite::Connection) -> Result<Self, CoreError> {
        connection
            .execute_batch("BEGIN IMMEDIATE")
            .map_err(|_| owner_error("Board protected owner write lock is unavailable"))?;
        Ok(Self {
            connection,
            active: true,
        })
    }

    fn commit(mut self) -> Result<(), CoreError> {
        self.connection
            .execute_batch("COMMIT")
            .map_err(|_| owner_error("Board protected owner snapshot could not close"))?;
        self.active = false;
        Ok(())
    }
}

impl Drop for OwnerReadLock<'_> {
    fn drop(&mut self) {
        if self.active {
            let _ = self.connection.execute_batch("ROLLBACK");
        }
    }
}

const M45_MODEL: &str = "35c79953d3a2661d7d2524ff33f8bed0f5478fcb";
const M46_MODEL: &str = "41f48ac162370be75959a8ef48259690cb5130a1";

fn invalid(message: &'static str) -> ContractError {
    ContractError::new(ErrorCode::InvalidInput, message)
}

/// Run Quoin's embedded M02 owner comparison against the persistent Board owner store.
/// All paths and the authority UID are supplied by the embedding host, never by the request.
#[implements("FR-1685-AC-5", "FR-1686-AC-4")]
pub fn dispatch_quoin_embedded(
    operation: &str,
    request: &Value,
    settings: &quoin_core::runtime::RuntimeSettings,
    enrollment_path: &Path,
    authority_uid: u32,
    owner_database: &Path,
) -> Result<quoin_core::protocol::Response, CoreError> {
    let store = store::Store::open(owner_database).map_err(|_| {
        CoreError::new(CoreErrorCode::Io, "Board review owner store is unavailable")
    })?;
    quoin_core::runtime::design_approval::dispatch_embedded(
        operation,
        request,
        settings,
        enrollment_path,
        authority_uid,
        &store,
    )
}

fn event_id(reference: &QualifiedRef) -> Value {
    json!({"issuer": reference.issuer, "event_id": reference.issued_id})
}

fn principal(reference: &QualifiedRef) -> Value {
    json!({"issuer": reference.issuer, "id": reference.issued_id})
}

fn coordinate(reference: &QualifiedRef, revision: &str) -> Value {
    json!({"subject": reference, "revision": revision})
}

fn source_coordinate(q: &Qualified, owner: Source) -> Option<Value> {
    q.sources
        .iter()
        .find(|source| source.owner == owner)
        .map(|source| serde_json::to_value(&source.original.source).ok())
        .flatten()
}

/// Construct the immutable FR-020 original from the same authenticated cut as its owner write.
#[implements("FR-1685-AC-5", "FR-1686-AC-4")]
pub(super) fn envelope(
    c: &Command,
    q: &Qualified,
    publication: &Publication,
) -> Result<(QualifiedRef, Vec<u8>), ContractError> {
    if !canonical_uuid(&c.scope.review.issued_id) {
        return Err(invalid(
            "Quoin-facing review identity must be a canonical non-nil UUID",
        ));
    }
    let encoded = serde_json::to_value(publication)
        .map_err(|_| invalid("event payload cannot be encoded"))?;
    let payload = encoded
        .get("body")
        .cloned()
        .ok_or_else(|| invalid("event payload body is absent"))?;
    let kind = encoded
        .get("event")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("event kind is absent"))?;
    let (
        event_ref,
        producer,
        producer_identity,
        subject_id,
        subject_revision,
        authority_owner,
        model,
    ) = match publication {
        Publication::E191 { body } => (
            transition::event_ref("E191", &c.scope.review, c.scope.round),
            "review_authority",
            json!({"issuer":"ix://agent-ix/ix-board","id":"board-review-authority"}),
            json!({"id":c.scope.review.issued_id}),
            json!({"id":c.scope.review.issued_id,"head":body.exact_head.hash}),
            Source::Posting,
            M45_MODEL,
        ),
        Publication::E192 { body } => (
            c.id.clone(),
            "reviewer",
            principal(
                &q.facts
                    .actor
                    .as_ref()
                    .ok_or_else(|| {
                        ContractError::new(ErrorCode::Unauthorized, "E192 actor is unavailable")
                    })?
                    .principal,
            ),
            serde_json::to_value(&body.finding.id)
                .map_err(|_| invalid("E192 finding cannot be encoded"))?,
            json!({"id":body.finding.id,"revision":"current-finding"}),
            Source::Assignment,
            M46_MODEL,
        ),
        Publication::E193 { body } => (
            c.id.clone(),
            "proposal_authority",
            principal(
                &q.facts
                    .actor
                    .as_ref()
                    .ok_or_else(|| {
                        ContractError::new(ErrorCode::Unauthorized, "E193 actor is unavailable")
                    })?
                    .principal,
            ),
            serde_json::to_value(&body.finding.id)
                .map_err(|_| invalid("E193 finding cannot be encoded"))?,
            json!({"id":body.finding.id,"revision":"current-finding"}),
            Source::Proposal,
            M46_MODEL,
        ),
        Publication::E194 { body } => (
            c.id.clone(),
            "verification_request",
            principal(
                &q.facts
                    .actor
                    .as_ref()
                    .ok_or_else(|| {
                        ContractError::new(ErrorCode::Unauthorized, "E194 actor is unavailable")
                    })?
                    .principal,
            ),
            serde_json::to_value(&body.finding.id)
                .map_err(|_| invalid("E194 finding cannot be encoded"))?,
            json!({"id":body.finding.id,"revision":"current-finding"}),
            Source::Proposal,
            M46_MODEL,
        ),
        Publication::E195 { body } => (
            c.id.clone(),
            "independent_reviewer",
            principal(
                &q.facts
                    .actor
                    .as_ref()
                    .ok_or_else(|| {
                        ContractError::new(ErrorCode::Unauthorized, "E195 actor is unavailable")
                    })?
                    .principal,
            ),
            serde_json::to_value(&body.finding.id)
                .map_err(|_| invalid("E195 finding cannot be encoded"))?,
            json!({"id":body.finding.id,"revision":"current-finding"}),
            Source::Proposal,
            M46_MODEL,
        ),
        Publication::E196 { body: _ } => (
            transition::event_ref("E196", &c.scope.review, c.scope.round),
            "review_authority",
            json!({"issuer":"ix://agent-ix/ix-board","id":"board-review-authority"}),
            json!({"id":c.scope.review.issued_id}),
            json!({"id":c.scope.review.issued_id,"head":c.scope.subject.anchor}),
            Source::Retirement,
            M45_MODEL,
        ),
        Publication::E420 { .. } => (
            transition::event_ref("E420", &c.scope.review, c.scope.round),
            "review_withdrawal",
            json!({"issuer":"ix://agent-ix/ix-board","id":"board-review-authority"}),
            json!({"id":c.scope.review.issued_id}),
            json!({"id":c.scope.review.issued_id,"head":c.scope.subject.anchor}),
            Source::Retirement,
            M45_MODEL,
        ),
    };
    if !store::canonical_event_ref(&event_ref)
        || !store::valid_event_ref(&c.original.source.subject)
    {
        return Err(ContractError::new(
            ErrorCode::InvalidInput,
            "event identity or exact cause is not a canonical issuer-qualified event UUID",
        ));
    }
    let authority_reference = source_coordinate(q, authority_owner).ok_or_else(|| {
        ContractError::new(ErrorCode::Unavailable, "event authority source is absent")
    })?;
    let actor = q.facts.actor.as_ref().ok_or_else(|| {
        ContractError::new(
            ErrorCode::Unauthorized,
            "authenticated M12 actor is unavailable",
        )
    })?;
    if c.scope.program_revision.as_ref() != Some(&actor.program_revision) {
        return Err(ContractError::new(
            ErrorCode::MismatchedPins,
            "M12 program revision differs from the protected event scope",
        ));
    }
    let occurred_at = payload
        .get("occurred_at")
        .and_then(Value::as_str)
        .ok_or_else(|| invalid("event occurrence timestamp is absent"))?;
    let observed_at =
        chrono::DateTime::<chrono::Utc>::from_timestamp_millis(crate::work_scope::now_ms())
            .ok_or_else(|| invalid("Board clock is outside RFC 3339 range"))?
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let evidence_references = q
        .sources
        .iter()
        .map(|source| source.original.source.subject.clone())
        .collect::<Vec<_>>();
    let envelope = json!({
        "event_id": event_id(&event_ref),
        "event_kind": kind,
        "schema_version": "1",
        "producer": producer,
        "producer_identity": producer_identity,
        "subject_kind": if kind == "E191" || kind == "E196" {"review"} else {"finding"},
        "subject_id": subject_id,
        "subject_revision": subject_revision,
        "occurred_at": {
            "clock": {"kind":"clock","issuer":"ix://agent-ix/ix-board","issued_id":"unix-ms"},
            "timestamp": occurred_at,
        },
        "observed_at": observed_at,
        "authority_reference": authority_reference,
        "model_revision": coordinate(
            &QualifiedRef {kind:"model_revision".into(),issuer:"ix://agent-ix/ix-board".into(),issued_id:kind_model(kind).into()},
            model,
        ),
        "correlation_id": c.scope.review.issued_id,
        "causation_event_id": event_id(&c.original.source.subject),
        "evidence_references": evidence_references,
        "payload": payload,
        "program_revision": c.scope.program_revision,
        "case_revision": c.scope.case,
        "assignment_epoch": coordinate(&c.scope.assignment.subject, &c.scope.epoch),
    });
    let bytes =
        serde_json::to_vec(&envelope).map_err(|_| invalid("event envelope cannot be encoded"))?;
    Ok((event_ref, bytes))
}

fn kind_model(kind: &str) -> &'static str {
    if kind == "E191" || kind == "E196" {
        "M45"
    } else {
        "M46"
    }
}

fn owner_error(message: impl Into<String>) -> CoreError {
    CoreError::new(CoreErrorCode::Refused, message)
}

fn as_object(value: &Value) -> Result<serde_json::Map<String, Value>, CoreError> {
    value
        .as_object()
        .cloned()
        .ok_or_else(|| owner_error("stored Board event member is not an object"))
}

fn original_member<T: serde::de::DeserializeOwned>(
    value: &Value,
) -> Result<OriginalMember<T>, CoreError> {
    Ok(OriginalMember {
        raw: as_object(value)?,
        value: serde_json::from_value(value.clone())
            .map_err(|_| owner_error("stored Board event member fails its owner codec"))?,
    })
}

fn revision_matches(record: &Record, query: &Revision) -> bool {
    revision_matches_scope(&record.scope, query)
}

fn revision_matches_scope(scope: &ReviewScope, query: &Revision) -> bool {
    scope
        .subject
        .members
        .iter()
        .filter(|member| member_matches_revision(member, query))
        .count()
        == 1
}

fn member_matches_revision(member: &Member, query: &Revision) -> bool {
    member.candidate.subject.issuer == query.specification.repository
        && member.candidate.subject.issued_id == query.specification.specification_id
        && member.candidate.revision == query.revision
}

fn event_member_matches(
    members: &[Member],
    event_kind: &str,
    payload: &Value,
    query: &Revision,
) -> Result<bool, CoreError> {
    if !matches!(event_kind, "E192" | "E193" | "E194" | "E195") {
        return Ok(members
            .iter()
            .filter(|member| member_matches_revision(member, query))
            .count()
            == 1);
    }
    let Some(value) = payload.get("finding") else {
        return Err(owner_error("finding event has no original finding"));
    };
    let finding: Finding = serde_json::from_value(value.clone())
        .map_err(|_| owner_error("finding event fails the Board owner codec"))?;
    let matches = members
        .iter()
        .filter(|member| member_matches_revision(member, query))
        .collect::<Vec<_>>();
    Ok(matches.len() == 1 && matches[0] == &finding.member)
}

fn record_has_event(record: &Record, event: &QualifiedRef) -> bool {
    record.submission.as_ref() == Some(event)
        || record.recorded_event.as_ref() == Some(event)
        || record
            .supersession
            .as_ref()
            .is_some_and(|original| original.source.subject == *event)
        || record.findings.iter().any(|finding| {
            finding.original_event.as_ref() == Some(event)
                || finding
                    .proposal_events
                    .iter()
                    .flatten()
                    .any(|original| original == event)
                || finding.verification_event.as_ref() == Some(event)
                || finding.disposition_event.as_ref() == Some(event)
        })
}

fn quoin_event(reference: &QualifiedRef) -> Result<QuoinEventId, CoreError> {
    if !store::valid_event_ref(reference) {
        return Err(owner_error("original event identity is not canonical"));
    }
    Ok(QuoinEventId {
        issuer: reference.issuer.clone(),
        event_id: reference.issued_id.clone(),
    })
}

fn canonical_uuid(value: &str) -> bool {
    uuid::Uuid::parse_str(value)
        .is_ok_and(|id| !id.is_nil() && id.hyphenated().to_string() == value)
}

impl OwnerSource for store::Store {
    /// Return a stored immutable original only when its exact scope covers the query.
    #[implements("FR-1685-AC-5", "FR-1686-AC-4")]
    fn event(&self, query: &OwnerQuery) -> Result<Option<PeerEvent>, CoreError> {
        let transaction = self
            .connection
            .unchecked_transaction()
            .map_err(|_| owner_error("Board protected event snapshot is unavailable"))?;
        let event = QualifiedRef {
            kind: "event".into(),
            issuer: query.original.issuer.clone(),
            issued_id: query.original.event_id.clone(),
        };
        let Some(raw) = self
            .original_event(&event)
            .map_err(|_| owner_error("Board original event store is unavailable"))?
        else {
            return Ok(None);
        };
        let record = self
            .record_for_event(&event)
            .map_err(|_| owner_error("Board original event owner record is unavailable"))?;
        let record = match record {
            Some(record) => record,
            None => {
                let Some(command) = self
                    .staged_command_for_event(&event)
                    .map_err(|_| owner_error("staged E192 owner record is unavailable"))?
                else {
                    return Ok(None);
                };
                if command.scope.program_revision.as_ref() != Some(&query.program_revision)
                    || !revision_matches_scope(&command.scope, &query.revision)
                    || !canonical_uuid(&command.scope.review.issued_id)
                {
                    return Ok(None);
                }
                let current = self
                    .read(&command)
                    .map_err(|_| owner_error("staged E192 M45 scope is unavailable"))?
                    .ok_or_else(|| owner_error("staged E192 has no current M45 review"))?;
                if current
                    .posting
                    .as_ref()
                    .and_then(|posting| posting.record.as_ref())
                    .is_none()
                {
                    return Err(owner_error(
                        "staged E192 original has no authenticated M45 provider receipt yet",
                    ));
                }
                current
            }
        };
        if record.scope.program_revision.as_ref() != Some(&query.program_revision)
            || !revision_matches(&record, &query.revision)
            || !canonical_uuid(&record.scope.review.issued_id)
        {
            return Ok(None);
        }
        let original: Value = serde_json::from_slice(&raw)
            .map_err(|_| owner_error("persisted Board event envelope is unreadable"))?;
        let persisted_id: QuoinEventId = original
            .get("event_id")
            .cloned()
            .ok_or_else(|| owner_error("persisted Board event identity is absent"))
            .and_then(|value| {
                serde_json::from_value(value)
                    .map_err(|_| owner_error("persisted Board event identity is invalid"))
            })?;
        if persisted_id != query.original {
            return Ok(None);
        }
        let payload = original
            .get("payload")
            .ok_or_else(|| owner_error("persisted Board event payload is absent"))?;
        let subject = original
            .get("subject_id")
            .ok_or_else(|| owner_error("persisted Board event subject is absent"))?;
        let subject_revision = as_object(
            original
                .get("subject_revision")
                .ok_or_else(|| owner_error("persisted Board event revision is absent"))?,
        )?;
        let principal: QuoinPrincipal = serde_json::from_value(
            original
                .get("producer_identity")
                .cloned()
                .ok_or_else(|| owner_error("persisted Board event principal is absent"))?,
        )
        .map_err(|_| owner_error("persisted Board event principal is invalid"))?;
        let event_kind = original
            .get("event_kind")
            .and_then(Value::as_str)
            .ok_or_else(|| owner_error("persisted Board event kind is absent"))?;
        if !event_member_matches(
            &record.scope.subject.members,
            event_kind,
            &payload,
            &query.revision,
        )? {
            return Ok(None);
        }
        serde_json::from_value::<Publication>(json!({
            "event": event_kind,
            "body": payload,
        }))
        .map_err(|_| owner_error("persisted Board event fails the strict catalogue codec"))?;
        let (binding, provider_receipt) = match event_kind {
            "E191" => {
                let review = payload
                    .get("review")
                    .ok_or_else(|| owner_error("E191 review is absent"))?;
                let head = payload
                    .get("exact_head")
                    .ok_or_else(|| owner_error("E191 exact head is absent"))?;
                let author = payload
                    .get("author")
                    .ok_or_else(|| owner_error("E191 author is absent"))?;
                let receipt = payload
                    .get("record_id")
                    .ok_or_else(|| owner_error("E191 provider receipt is absent"))?;
                let subject_value = subject
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| owner_error("E191 subject identity is invalid"))?
                    .to_owned();
                let head_value = head
                    .get("hash")
                    .and_then(Value::as_str)
                    .ok_or_else(|| owner_error("E191 exact head is invalid"))?
                    .to_owned();
                let review_value = review
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| owner_error("E191 review identity is invalid"))?
                    .to_owned();
                let receipt_value = serde_json::from_value(receipt.clone())
                    .map_err(|_| owner_error("E191 provider receipt is invalid"))?;
                (
                    BoardBinding::Review {
                        review: OriginalMember {
                            raw: as_object(review)?,
                            value: review_value,
                        },
                        head: OriginalMember {
                            raw: as_object(head)?,
                            value: head_value,
                        },
                        author: original_member(author)?,
                        receipt: original_member(receipt)?,
                        subject: OriginalMember {
                            raw: as_object(subject)?,
                            value: subject_value,
                        },
                        subject_revision,
                    },
                    receipt_value,
                )
            }
            "E192" => {
                let review = payload
                    .get("review")
                    .ok_or_else(|| owner_error("E192 review is absent"))?;
                let finding_value = payload
                    .get("finding")
                    .ok_or_else(|| owner_error("E192 finding is absent"))?;
                let finding: Finding = serde_json::from_value(finding_value.clone())
                    .map_err(|_| owner_error("E192 finding fails its Board owner codec"))?;
                let finding = QuoinFinding {
                    id: finding.id,
                    record: as_object(finding_value)?,
                };
                let provider = record
                    .posting
                    .as_ref()
                    .and_then(|posting| posting.record.as_ref())
                    .map(|evidence| evidence.source.subject.clone())
                    .ok_or_else(|| owner_error("E192 has no authenticated provider receipt"))?;
                let review_value = review
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| owner_error("E192 review identity is invalid"))?
                    .to_owned();
                (
                    BoardBinding::Finding {
                        review: OriginalMember {
                            raw: as_object(review)?,
                            value: review_value,
                        },
                        finding,
                        subject: OriginalMember {
                            raw: as_object(subject)?,
                            value: serde_json::from_value(subject.clone())
                                .map_err(|_| owner_error("E192 subject identity is invalid"))?,
                        },
                        subject_revision,
                    },
                    provider,
                )
            }
            "E194" => {
                let finding_value = payload
                    .get("finding")
                    .ok_or_else(|| owner_error("E194 finding is absent"))?;
                let finding: Finding = serde_json::from_value(finding_value.clone())
                    .map_err(|_| owner_error("E194 finding fails its Board owner codec"))?;
                let finding = QuoinFinding {
                    id: finding.id,
                    record: as_object(finding_value)?,
                };
                let head = payload
                    .get("correction_head")
                    .ok_or_else(|| owner_error("E194 correction head is absent"))?;
                let proposal: QuoinEventId = original
                    .get("causation_event_id")
                    .cloned()
                    .ok_or_else(|| owner_error("E194 proposal cause is absent"))
                    .and_then(|value| {
                        serde_json::from_value(value)
                            .map_err(|_| owner_error("E194 proposal cause is invalid"))
                    })?;
                let provider = record
                    .posting
                    .as_ref()
                    .and_then(|posting| posting.record.as_ref())
                    .map(|evidence| evidence.source.subject.clone())
                    .ok_or_else(|| owner_error("E194 has no authenticated provider receipt"))?;
                let head_value = head
                    .get("hash")
                    .and_then(Value::as_str)
                    .ok_or_else(|| owner_error("E194 correction head is invalid"))?
                    .to_owned();
                (
                    BoardBinding::Verification {
                        finding,
                        head: OriginalMember {
                            raw: as_object(head)?,
                            value: head_value,
                        },
                        proposal,
                        subject: OriginalMember {
                            raw: as_object(subject)?,
                            value: serde_json::from_value(subject.clone())
                                .map_err(|_| owner_error("E194 subject identity is invalid"))?,
                        },
                        subject_revision,
                    },
                    provider,
                )
            }
            "E196" => {
                return Err(owner_error(
                    "Quoin OwnerSource has no typed E196 supersession binding",
                ));
            }
            _ => return Ok(None),
        };
        let result = PeerEvent {
            original,
            revision: query.revision.clone(),
            principal,
            provider_receipt,
            binding,
        };
        transaction
            .commit()
            .map_err(|_| owner_error("Board protected event snapshot could not close"))?;
        Ok(Some(result))
    }

    /// Publish the exact M45 record and only positively complete M46 inventory.
    #[implements("FR-1685-AC-5", "FR-1686-AC-4")]
    fn compare(
        &self,
        query: &OwnerQuery,
        visit: &mut dyn FnMut(&OwnerCut) -> Result<(), CoreError>,
    ) -> Result<(), CoreError> {
        let snapshot = OwnerReadLock::begin(&self.connection)?;
        let mut statement = self
            .connection
            .prepare("SELECT payload FROM review_current ORDER BY id")
            .map_err(|_| owner_error("Board current review index is unavailable"))?;
        let records = statement
            .query_map([], |row| row.get::<_, Vec<u8>>(0))
            .map_err(|_| owner_error("Board current review index is unreadable"))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| owner_error("Board current review index is unreadable"))?;
        drop(statement);
        let mut selected = None;
        let query_submission = QualifiedRef {
            kind: "event".into(),
            issuer: query.original.issuer.clone(),
            issued_id: query.original.event_id.clone(),
        };
        for bytes in records {
            let record: Record = serde_json::from_slice(&bytes)
                .map_err(|_| owner_error("Board current review record is unreadable"))?;
            // A subject match is not event lineage. Approval, submission and
            // withdrawal inputs require their own typed owner records; never
            // select a review merely because an unknown event names its subject.
            let exact_event = record_has_event(&record, &query_submission);
            if exact_event
                && record.scope.program_revision.as_ref() == Some(&query.program_revision)
                && revision_matches(&record, &query.revision)
            {
                let original = self
                    .original_event(&query_submission)
                    .map_err(|_| owner_error("Board original event lookup failed"))?
                    .ok_or_else(|| {
                        owner_error("Board original event envelope is unavailable for comparison")
                    })?;
                let original: Value = serde_json::from_slice(&original)
                    .map_err(|_| owner_error("Board original event is unreadable"))?;
                let kind = original
                    .get("event_kind")
                    .and_then(Value::as_str)
                    .ok_or_else(|| owner_error("Board original event kind is absent"))?;
                let payload = original
                    .get("payload")
                    .ok_or_else(|| owner_error("Board original event payload is absent"))?;
                if !event_member_matches(
                    &record.scope.subject.members,
                    kind,
                    payload,
                    &query.revision,
                )? {
                    continue;
                }
                if selected.is_some() {
                    return Err(owner_error(
                        "Board current review cut is ambiguous for the requested revision",
                    ));
                }
                selected = Some(record);
            }
        }
        let Some(record) = selected else {
            return Err(owner_error(
                "Board has no exact current review for this cut",
            ));
        };
        let pending_fence: bool = self
            .connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM review_source_fence WHERE source=?1)",
                [serde_json::to_vec(&record.source())
                    .map_err(|_| owner_error("Board review source key cannot be encoded"))?],
                |row| row.get(0),
            )
            .map_err(|_| owner_error("Board source fence index is unavailable"))?;
        if pending_fence {
            return Err(owner_error(
                "Board review source has an unsettled native invalidation",
            ));
        }
        let submission = record
            .submission
            .as_ref()
            .ok_or_else(|| owner_error("original M02 submission identity is unknown"))?;
        let submission_envelope = self
            .original_event(submission)
            .map_err(|_| owner_error("original M02 submission lookup failed"))?
            .ok_or_else(|| owner_error("Board admission has no authenticated M02 E016 original"))?;
        let submission_envelope: Value = serde_json::from_slice(&submission_envelope)
            .map_err(|_| owner_error("original M02 submission envelope is unreadable"))?;
        if submission_envelope
            .get("event_kind")
            .and_then(Value::as_str)
            != Some("E016")
        {
            return Err(owner_error(
                "Board admission source is not the original M02 E016 submission",
            ));
        }
        let assigned = record.reviewer.as_ref().map(|actor| QuoinPrincipal {
            issuer: actor.principal.issuer.clone(),
            id: actor.principal.issued_id.clone(),
        });
        let current = if record.recorded {
            let original = record
                .recorded_event
                .as_ref()
                .ok_or_else(|| owner_error("legacy E191 event identity is unknown"))?;
            let posting = record
                .posting
                .as_ref()
                .ok_or_else(|| owner_error("recorded review posting is unavailable"))?;
            if !record.applicable || posting.disposition != PostingDisposition::RecordedCurrent {
                return Err(owner_error(
                    "stale or superseded posting cannot qualify as the current review",
                ));
            }
            let reviewer = QuoinPrincipal {
                issuer: posting.reviewer.issuer.clone(),
                id: posting.reviewer.issued_id.clone(),
            };
            if assigned.as_ref() != Some(&reviewer) {
                return Err(owner_error(
                    "recorded reviewer no longer matches the current assignment",
                ));
            }
            let method = posting.method.clone();
            let findings = record
                .findings
                .iter()
                .map(|finding| {
                    let value = serde_json::to_value(&finding.original)
                        .map_err(|_| owner_error("finding owner record cannot be encoded"))?;
                    Ok(QuoinFinding {
                        id: finding.original.id.clone(),
                        record: as_object(&value)?,
                    })
                })
                .collect::<Result<Vec<_>, CoreError>>()?;
            Some(QuoinReview {
                id: record.scope.review.issued_id.clone(),
                original: quoin_event(original)?,
                revision: query.revision.clone(),
                reviewer,
                methods: vec![serde_json::Map::from_iter([(
                    "id".into(),
                    Value::String(method),
                )])],
                findings,
            })
        } else {
            None
        };
        let provider_receipt = record
            .posting
            .as_ref()
            .and_then(|posting| posting.record.as_ref())
            .map(|receipt| receipt.source.subject.clone());
        let recording = match (
            record.recording_cause.as_ref(),
            record.recording_authority.as_ref(),
        ) {
            (Some(cause), Some(authority)) => Some(ReviewRecording {
                cause: quoin_event(cause)?,
                authority: authority.clone(),
            }),
            _ => None,
        };
        let acceptance = if record.recorded
            && record.applicable
            && matches!(
                record.review_state,
                ReviewState::FindingsOpen | ReviewState::Resolved
            ) {
            let recorded = record
                .recorded_event
                .as_ref()
                .ok_or_else(|| owner_error("legacy E191 identity is unknown"))?;
            let provider = provider_receipt
                .clone()
                .ok_or_else(|| owner_error("recorded review has no provider receipt"))?;
            Some(ReviewAcceptance {
                review_id: record.scope.review.issued_id.clone(),
                recorded: quoin_event(recorded)?,
                provider,
                disposition: record.source(),
                accepted: true,
            })
        } else {
            None
        };
        let review = ReviewReadback {
            revision: query.revision.clone(),
            current,
            recording,
            acceptance,
            assigned,
            provider_receipt,
            fence: record.scope.subject.revision.clone(),
            authors: vec![QuoinPrincipal {
                issuer: record.scope.author.issuer.clone(),
                id: record.scope.author.issued_id.clone(),
            }],
            submission: quoin_event(submission)?,
        };
        let mut cut = OwnerCut::default();
        cut.review = Some(review);
        if record.scope.prior.is_some()
            && record
                .findings
                .iter()
                .any(|finding| finding.proposal.is_some())
        {
            // The durable Board record has the E189 admission and the original
            // E193/E194 chain, but not the authenticated E016 resubmission ID.
            // Do not mislabel the current verification query as that resubmission.
            return Err(owner_error(
                "delta proposal cut lacks its authenticated E016 resubmission original",
            ));
        }
        if let Some(posting) = record.posting.as_ref()
            && posting.complete
            && record.recorded
        {
            if posting.findings.len() != record.findings.len()
                || posting
                    .findings
                    .iter()
                    .zip(&record.findings)
                    .any(|(posted, stored)| posted != &stored.original)
            {
                return Err(owner_error(
                    "complete M46 intake and current finding inventory disagree",
                ));
            }
            let mut blocking = Vec::with_capacity(record.findings.len());
            let mut answers = Vec::new();
            for finding in &record.findings {
                let original = finding
                    .original_event
                    .as_ref()
                    .ok_or_else(|| owner_error("original E192 identity is unknown"))?;
                let envelope = self
                    .original_event(original)
                    .map_err(|_| owner_error("original E192 envelope is unavailable"))?
                    .ok_or_else(|| owner_error("original E192 envelope is absent"))?;
                let envelope: Value = serde_json::from_slice(&envelope)
                    .map_err(|_| owner_error("original E192 envelope is unreadable"))?;
                let cause: QuoinEventId = envelope
                    .get("causation_event_id")
                    .cloned()
                    .ok_or_else(|| owner_error("original E192 cause is unknown"))
                    .and_then(|value| {
                        serde_json::from_value(value)
                            .map_err(|_| owner_error("original E192 cause is invalid"))
                    })?;
                let finding_value = serde_json::to_value(&finding.original)
                    .map_err(|_| owner_error("finding owner record cannot be encoded"))?;
                blocking.push(OpenFinding {
                    original: quoin_event(original)?,
                    cause,
                    finding: QuoinFinding {
                        id: finding.original.id.clone(),
                        record: as_object(&finding_value)?,
                    },
                });
                if let (Some(proposal), Some(verification), Some(disposition)) = (
                    finding.proposal.as_ref(),
                    finding.verification.as_ref(),
                    finding.disposition.as_ref(),
                ) {
                    let proposal_event = finding
                        .proposal_events
                        .last()
                        .and_then(Option::as_ref)
                        .ok_or_else(|| owner_error("current E193 identity is unknown"))?;
                    let verification_event = finding
                        .verification_event
                        .as_ref()
                        .ok_or_else(|| owner_error("current E194 identity is unknown"))?;
                    let disposition_event = finding
                        .disposition_event
                        .as_ref()
                        .ok_or_else(|| owner_error("current E195 identity is unknown"))?;
                    if verification.0 == proposal.revision {
                        answers.push(FindingAnswer {
                            finding: finding.original.id.clone(),
                            proposal: SubjectRevision {
                                subject: finding.original.id.clone(),
                                revision: proposal.revision.to_string(),
                            },
                            proposal_original: quoin_event(proposal_event)?,
                            applicable_head: verification.1.clone(),
                            verification: quoin_event(verification_event)?,
                            disposition: quoin_event(disposition_event)?,
                            answered: *disposition != Disposition::StillOpen,
                        });
                    }
                }
            }
            cut.findings = Some(FindingsReadback {
                revision: query.revision.clone(),
                review_id: record.scope.review.issued_id.clone(),
                complete_index: record.source(),
                blocking,
                answers,
                resubmission: (!cut.proposals.is_empty()).then(|| query.original.clone()),
            });
        }
        visit(&cut)?;
        snapshot.commit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(kind: &str, issued_id: &str) -> QualifiedRef {
        QualifiedRef {
            issuer: "ix://test/specs".into(),
            kind: kind.into(),
            issued_id: issued_id.into(),
        }
    }

    fn member(name: &str, revision: &str, head: &str) -> Member {
        Member {
            candidate: SubjectRevision {
                subject: reference("specification", name),
                revision: revision.into(),
            },
            head: head.into(),
            freeze: OriginalEvidence {
                source: SubjectRevision {
                    subject: reference("freeze", name),
                    revision: "1".into(),
                },
                bytes: name.as_bytes().to_vec(),
            },
            tests: vec![],
        }
    }

    fn query(name: &str, revision: &str) -> Revision {
        Revision {
            specification: quoin_core::runtime::design_approval::owners::SpecRef {
                repository: "ix://test/specs".into(),
                specification_id: name.into(),
            },
            revision: revision.into(),
        }
    }

    #[trace("FR-1685-AC-2")]
    #[test]
    fn finding_event_matches_only_its_exact_batch_member_revision() {
        let member_a = member("a", "rev-a", "a".repeat(40).as_str());
        let member_b = member("b", "rev-b", "b".repeat(40).as_str());
        let finding = Finding {
            id: reference("finding", "finding-a"),
            member: member_a.clone(),
            author: reference("principal", "author"),
            severity: "low".into(),
            evidence: vec![],
        };
        let payload = json!({ "finding": finding });
        let members = vec![member_a, member_b];
        assert!(event_member_matches(&members, "E192", &payload, &query("a", "rev-a")).unwrap());
        assert!(!event_member_matches(&members, "E192", &payload, &query("b", "rev-b")).unwrap());
    }
}
