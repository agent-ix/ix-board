// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M21 offer decisions and their immutable Board owner records (FR-1584).
use ix_factory_contracts::{
    Validate,
    event::{
        AssignmentEpoch, EvidenceReference, LaneAddress, MessageIntent, MessageRequested,
        MessageRequestedEnvelope, MessageRequestedKind, MessageRequestedProducer,
        MessageRequestedSubject, MessageRequestedVersion, Occurrence,
    },
    identity::{QualifiedRef, SubjectRevision},
    scope::DeclarationBinding,
};
use ix_trace_rs::implements;

use super::*;
use crate::factory::model::Timestamp;

const OFFER_DEADLINE_MS: Option<i64> = None;

/// An immutable handoff identity and revision.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Binding {
    pub(super) id: Original,
    pub(super) revision: String,
}

/// The distinct recipient and its M16 registration at a qualified cut.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Recipient {
    pub(super) lane: String,
    pub(super) session: QualifiedRef,
    pub(super) generation: QualifiedRef,
    pub(super) registration: SubjectRevision,
    pub(super) declarations: DeclarationBinding,
}

impl Recipient {
    fn valid(&self) -> bool {
        !self.lane.trim().is_empty()
            && self.session.validate().is_ok()
            && self.generation.validate().is_ok()
            && self.registration.subject.issuer == "M16"
            && self.registration.validate().is_ok()
            && self.declarations.validate().is_ok()
    }
}

/// Independently qualified transfer approval policy. Absence of this
/// evidence cannot be decoded as permission to omit the approval.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum ApprovalRule {
    NoSeparateApproval,
    Separate(SubjectRevision),
}

/// Coordinator request whose scope is committed with the predecessor fence.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TransferRequest {
    pub(super) offer: Binding,
    pub(super) coordinator: String,
    pub(super) sender: String,
    pub(super) recipient: Recipient,
    pub(super) successor: Original,
    pub(super) route: assignment::Route,
    pub(super) member: SubjectRevision,
    pub(super) epoch: u64,
    pub(super) case_owner: String,
    pub(super) send: Original,
    pub(super) approval: ApprovalRule,
}

impl TransferRequest {
    pub(super) fn valid(&self) -> bool {
        self.offer.id.issuer == "M21"
            && self.offer.id.valid()
            && !self.offer.revision.trim().is_empty()
            && !self.sender.trim().is_empty()
            && !self.coordinator.trim().is_empty()
            && self.recipient.valid()
            && self.successor.issuer == "M12"
            && self.successor.valid()
            && self.member.validate().is_ok()
            && self.epoch > 0
            && !self.case_owner.trim().is_empty()
            && self.send.issuer == "M17"
            && self.send.valid()
            && match &self.approval {
                ApprovalRule::NoSeparateApproval => true,
                ApprovalRule::Separate(approval) => {
                    approval.subject.issuer == "M05" && approval.validate().is_ok()
                }
            }
    }
}

/// The Board owner retains the authenticated E076 and the exact old epoch.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Origin {
    pub(super) operation: Original,
    pub(super) fence: Original,
    pub(super) authorization: OriginAuthority,
    pub(super) predecessor: Original,
    pub(super) predecessor_lane: String,
    pub(super) order: u64,
    pub(super) request: TransferRequest,
}

/// Independently watched originals used to authorize the M12 fence.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct OriginAuthority {
    pub(super) coordinator: Original,
    pub(super) declaration: Original,
    pub(super) case: Original,
    pub(super) registration: Original,
}

/// Offer transport authority. Every receipt locates one original request and
/// delivery. Consumption and acceptance carry separate originals.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DeliveryScope {
    pub(super) send: Original,
    pub(super) message: Original,
    pub(super) attempt: Original,
    pub(super) recipient: Recipient,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Observation {
    Queued {
        send: SendLink,
        message: Original,
        recipient: String,
    },
    SendRefused {
        send: SendLink,
    },
    Delivered(DeliveryScope),
    Consumed {
        delivery: DeliveryScope,
        delivered: Original,
        managed: Original,
    },
    DeadLetter(DeliveryScope),
    Acted {
        delivery: DeliveryScope,
        read: Original,
        registration: Recipient,
    },
    Declined {
        delivery: DeliveryScope,
        reason: String,
        registration: Recipient,
    },
    Rebound {
        delivery: DeliveryScope,
        next: Recipient,
        successor: RegistrationSuccessor,
    },
    Competing {
        issue: Original,
    },
    WaitRequested {
        recipient: Recipient,
    },
    WaitEnded {
        adoption: Original,
        binding: Issued,
        recipient: Recipient,
    },
}

impl Observation {
    fn owner(&self) -> (&'static str, &'static str) {
        match self {
            Self::Queued { .. } => ("E094", "Relay"),
            Self::SendRefused { .. } => ("E095", "Relay"),
            Self::Delivered(_) => ("E098", "Relay"),
            Self::Consumed { .. } => ("E101", "Relay"),
            Self::DeadLetter(_) => ("E104", "Relay"),
            Self::Acted { .. } => ("E105", "Relay"),
            Self::Declined { .. } => ("E372", "Relay"),
            Self::Rebound { .. } => ("E107", "Relay"),
            Self::Competing { .. } => ("E106", "Relay"),
            Self::WaitRequested { .. } => ("E121", "Runtime"),
            Self::WaitEnded { .. } => ("E127", "Runtime"),
        }
    }
}

/// Readback of one authenticated external occurrence or one Board clock.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) enum Request {
    Observe {
        offer: Binding,
        observation: Box<Observation>,
    },
    Expire {
        offer: Binding,
        instance: Original,
    },
    AdoptionConflict {
        original: Original,
        content: Original,
        observation: Original,
    },
}

/// The original E105 and E101, and the applicable registration at issuance.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Acceptance {
    pub(super) read: Original,
    pub(super) acted: Original,
    pub(super) registration: Recipient,
    delivery: DeliveryScope,
    managed: Original,
    delivered: Original,
    consumption_owner: Original,
    acted_owner: Original,
}

impl Acceptance {
    pub(super) fn matches_offer_consumption(&self, message: &Original, proof: &Original) -> bool {
        self.delivery.message == *message || self.read == *proof
    }
}

/// Exact M12 successor reference retained by issuance and adoption.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Issued {
    pub(super) event: Original,
    pub(super) operation: Original,
    pub(super) assignment: Original,
    pub(super) order: u64,
    pub(super) member: SubjectRevision,
    pub(super) epoch: u64,
}

/// The offered branch of the M12 issued basis.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Basis {
    pub(super) origin: Origin,
    pub(super) acceptance: Acceptance,
    pub(super) registration: Original,
    relay: Original,
    pub(super) issued: Issued,
    pub(super) approval: Option<TransferSettlement>,
}

/// A distinct transfer-approval spend, committed with the exact issue.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TransferSettlement {
    pub(super) approval: SubjectRevision,
    evidence: Original,
    receipt: Original,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Phase {
    Offered,
    DeliveryPending,
    Delivered,
    Read,
    Accepted,
    Adopted,
    Declined,
    Withdrawn,
    Expired,
    Superseded,
}

impl Phase {
    fn open(self) -> bool {
        matches!(
            self,
            Self::Offered | Self::DeliveryPending | Self::Delivered | Self::Read | Self::Accepted
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Deadline {
    instance: Original,
    defining: Original,
    due_at_ms: i64,
}

/// Durable outgoing intent. Publication needs a separate consuming owner.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Intent {
    Send(Box<SendEnvelope>),
    Reconcile {
        operation: Original,
        cause: Original,
    },
    Notify {
        operation: Original,
        cause: Original,
    },
    Divergence {
        operation: Original,
        cause: Original,
    },
}

/// The same M17 request identity must accompany either queued or refused
/// settlement, even after M17 recovers a lost reply.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SendLink {
    pub(super) request: Original,
    pub(super) operation: Original,
    pub(super) deduplication_key: String,
}

type SendEnvelope = MessageRequestedEnvelope<Timestamp>;

#[derive(Serialize)]
struct SendReadback<'a> {
    request: &'a SendEnvelope,
    settlement: Option<&'a Original>,
    pending: bool,
}

/// M16 certifies a forward edge from the exact previous registration.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RegistrationSuccessor {
    pub(super) prior: SubjectRevision,
    pub(super) next: SubjectRevision,
    pub(super) original: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Consumption {
    original: Original,
    delivery: DeliveryScope,
    delivered: Original,
    managed: Original,
    owner: Original,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Offer {
    origin: Origin,
    revision: u64,
    phase: Phase,
    recipient: Recipient,
    generations: BTreeSet<QualifiedRef>,
    send: SendLink,
    deadline: Option<Deadline>,
    message: Option<Original>,
    delivered: Option<(Original, DeliveryScope)>,
    read: Option<Consumption>,
    accepted: Option<Acceptance>,
    issued: Option<Issued>,
    adoption: Option<Original>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Row {
    T01,
    T02,
    T03,
    T04,
    T05,
    T06,
    T07,
    T08,
    T09,
    T10,
    T11a,
    T11b,
    T12,
    T13,
    T14,
    T15,
    T16,
    T17,
    T18,
}

/// The reducer's recorded input, selected row, resulting projection and intent.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Transition {
    original: Original,
    row: Row,
    offer: Offer,
    input: Option<Request>,
    intent: Option<Intent>,
    expiry: Option<Expiry>,
}

/// The durable due-time record. The v1 defining reference is an original
/// occurrence, so E073/E074 are still decodable historical values.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Expiry {
    version: u8,
    payload: ExpiredV1,
    deadline: Deadline,
    preceding_revision: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExpiredV1 {
    occurred_at: crate::factory::model::Timestamp,
    handoff: QualifiedRef,
    offer_revision: String,
    deadline: ClockInstanceV1,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_receipt: Option<QualifiedRef>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ClockInstanceV1 {
    rule: ClockRule,
    clock_domain: String,
    instance_id: String,
    defining_event: DefiningEventV1,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum ClockRule {
    P20,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DefiningEventV1 {
    kind: EventReferenceKind,
    event_kind: DefiningEventKind,
    issuer: String,
    issued_id: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum EventReferenceKind {
    Event,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum DefiningEventKind {
    #[serde(rename = "ix://agent-ix/ix-board/E073")]
    E073,
    #[serde(rename = "ix://agent-ix/ix-board/E074")]
    E074,
    #[serde(rename = "ix://agent-ix/ix-board/E076")]
    E076,
}

impl Expiry {
    #[implements("FR-1584-AC-2")]
    fn original(&self) -> Result<Original, Hold> {
        let payload = &self.payload;
        let clock = &payload.deadline;
        if self.version != 1
            || clock.defining_event.event_kind != DefiningEventKind::E076
            || clock.defining_event.issued_id != self.deadline.defining.id
            || clock.instance_id != self.deadline.instance.id
            || self.deadline.defining.issuer != "E076"
            || payload.occurred_at.millis() < self.deadline.due_at_ms
        {
            return Err(Hold::Unverified("M21 exact live E373 due-time record"));
        }
        journal::key(
            "E373",
            &(&payload.handoff, &payload.offer_revision, &self.deadline),
        )
    }
}

/// Case owner comparison of one offered adoption attempt.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct AdoptionRefusal {
    pub(super) occurred_at: crate::factory::model::Timestamp,
    pub(super) offer: Binding,
    pub(super) issued: Issued,
    pub(super) adoption: Original,
    pub(super) attempted: SubjectRevision,
    pub(super) observed: SubjectRevision,
    pub(super) case_owner: CaseOwnerProof,
}

/// The original case-owner read and its checked Board compare authority.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CaseOwnerProof {
    pub(super) original: Original,
    pub(super) fence: Original,
}

fn transitions(rows: &[journal::Record]) -> impl DoubleEndedIterator<Item = &Transition> {
    records(rows).filter_map(|(_, record)| match &record.movement {
        Movement::Handoff(transition) => Some(transition.as_ref()),
        _ => None,
    })
}

fn current<'a>(rows: &'a [journal::Record], binding: &Binding) -> Result<&'a Offer, Hold> {
    transitions(rows)
        .rev()
        .find(|step| step.offer.origin.request.offer.id == binding.id)
        .map(|step| &step.offer)
        .filter(|offer| offer.origin.request.offer == *binding)
        .ok_or(Hold::Unverified("original handoff offer"))
}

/// Resolve the exact open offer and applicable assignment under the same
/// owner snapshot, including an issuance with E077 queued.
pub(super) fn withdrawable<'a>(
    rows: &'a [journal::Record],
    binding: &Binding,
) -> Result<(&'a Origin, Option<&'a Issued>), Hold> {
    let offer = current(rows, binding)?;
    if !offer.phase.open() {
        return Err(Hold::Refused("M21 exact open offer for withdrawal"));
    }
    Ok((
        &offer.origin,
        assignment::issued_for_offer(rows, &offer.origin),
    ))
}

pub(super) fn send_link(origin: &Origin) -> Result<SendLink, Hold> {
    let request = &origin.request;
    let stable = (
        &origin.operation,
        &request.offer,
        &request.send,
        &request.sender,
    );
    Ok(SendLink {
        request: request.send.clone(),
        operation: journal::key("E093", &stable)?,
        deduplication_key: journal::key("M17", &stable)?.id,
    })
}

#[implements("FR-1584-AC-4", "FR-1584-AC-7")]
fn send_envelope(
    program: &ProgramDefinition,
    origin: &Origin,
    send: &SendLink,
    now: i64,
) -> Result<SendEnvelope, Hold> {
    let request = &origin.request;
    if !request
        .sender
        .parse::<relay_core::Address>()
        .is_ok_and(|sender| sender.tab().is_some())
    {
        return Err(Hold::Unverified("M17 exact sender lane"));
    }
    let destination = request
        .recipient
        .lane
        .parse::<relay_core::Address>()
        .map_err(|_| Hold::Unverified("M17 exact destination"))?;
    let timestamp = Timestamp::from_millis(now).map_err(|_| Hold::Stale)?;
    let reference = |kind: &str, issuer: &str, id: &str| QualifiedRef {
        kind: kind.into(),
        issuer: issuer.into(),
        issued_id: id.into(),
    };
    let subject_id = reference("message_request", &send.request.issuer, &send.request.id);
    let subject_revision = SubjectRevision {
        subject: subject_id.clone(),
        revision: request.offer.revision.clone(),
    };
    let causation_event_id = reference("event", "M12", &origin.operation.id);
    let authorities = &origin.authorization;
    let evidence_references = [
        &authorities.coordinator,
        &authorities.declaration,
        &authorities.case,
        &authorities.registration,
    ]
    .into_iter()
    .map(|evidence| EvidenceReference {
        reference: reference("observation", &evidence.issuer, &evidence.id),
        scope: subject_revision.clone(),
    })
    .collect();
    let serde_json::Value::Object(message) =
        serde_json::to_value(origin).map_err(|_| Hold::Conflict)?
    else {
        return Err(Hold::Conflict);
    };
    let model_revision = digest(&(
        include_str!("../../../../spec/machines/machine_m21.md"),
        include_str!("../../../../spec/machines/FR-1584.md"),
    ))?;
    let envelope = SendEnvelope {
        event_id: reference("event", "M21", &send.operation.id),
        event_kind: MessageRequestedKind::E093,
        schema_version: MessageRequestedVersion::V1,
        producer: MessageRequestedProducer::AuthorizedSender,
        producer_identity: reference("lane_address", "Relay", &request.sender),
        subject_kind: MessageRequestedSubject::MessageRequest,
        subject_id,
        authority_reference: EvidenceReference {
            reference: causation_event_id.clone(),
            scope: subject_revision.clone(),
        },
        subject_revision,
        occurred_at: Occurrence {
            timestamp,
            clock_domain: "Board.utc".into(),
        },
        observed_at: timestamp,
        model_revision: reference(
            "model_revision",
            "ix://agent-ix/ix-board/machine_m21",
            &model_revision,
        ),
        correlation_id: request.offer.id.id.clone(),
        causation_event_id,
        evidence_references,
        program_revision: Some(SubjectRevision {
            subject: reference("program", "Board", program.name()),
            revision: program.revision().to_string(),
        }),
        case_revision: Some(request.member.clone()),
        assignment_epoch: Some(AssignmentEpoch {
            assignment: reference("assignment", "Board", &origin.predecessor.id),
            epoch: request.epoch,
        }),
        payload: MessageRequested {
            occurred_at: timestamp,
            message,
            destination: LaneAddress {
                server: destination.server().into(),
                workspace: destination.workspace().into(),
                tab: destination
                    .tab()
                    .ok_or(Hold::Unverified("M17 exact destination tab"))?
                    .into(),
            },
            intent: MessageIntent::AssignmentOffer,
            deduplication_key: send.deduplication_key.clone(),
        },
    };
    envelope
        .validate()
        .map_err(|_| Hold::Unverified("E093 envelope coordinates"))?;
    Ok(envelope)
}

/// Read the original E093 as a locally authenticated, Relay-delegated M17
/// consumer. The selector alone cannot read another program's send intent.
#[implements("FR-1584-AC-4", "FR-1584-AC-7")]
pub(crate) fn read_send(name: &str, selector: &str) -> Result<String, Hold> {
    let caller = crate::program_registry::caller_address()
        .map_err(|_| Hold::Unverified("M17 authenticated reader"))?;
    let id = selector
        .strip_prefix("E076:")
        .filter(|id| !id.trim().is_empty())
        .ok_or(Hold::Conflict)?;
    let original = Original {
        issuer: "E076".into(),
        id: id.into(),
    };
    let mut store =
        crate::program_registry::connect().map_err(|_| Hold::Unverified("program store"))?;
    let program = crate::program_registry::fetch(&mut store, name).map_err(|_| Hold::Stale)?;
    read_send_original(
        &mut Journal::recover(&mut store, &program)?,
        &original,
        &caller,
    )
}

#[implements("FR-1584-AC-4", "FR-1584-AC-7")]
pub(super) fn read_send_original(
    j: &mut Journal<'_>,
    original: &Original,
    caller: &str,
) -> Result<String, Hold> {
    ingress::require(j, "Relay", &("M17.read_e093", original, caller))?;
    let step = transitions(&j.rows)
        .find(|step| step.row == Row::T01 && &step.original == original)
        .ok_or(Hold::Unverified("M21 original E093 send"))?;
    let Some(Intent::Send(envelope)) = &step.intent else {
        return Err(Hold::Conflict);
    };
    envelope
        .validate()
        .map_err(|_| Hold::Unverified("E093 envelope coordinates"))?;
    let head = current(&j.rows, &step.offer.origin.request.offer)?;
    let settlement = transitions(&j.rows)
        .find(|item| {
            item.offer.origin == step.offer.origin && matches!(item.row, Row::T02 | Row::T03)
        })
        .map(|item| &item.original);
    serde_json::to_string(&SendReadback {
        request: envelope,
        settlement,
        pending: settlement.is_none() && head.phase == Phase::Offered,
    })
    .map_err(|_| Hold::Conflict)
}

impl Offer {
    #[implements("FR-1584-AC-2", "FR-1584-AC-7")]
    fn open(
        program: &ProgramDefinition,
        origin: Origin,
        now: i64,
        duration: Option<i64>,
    ) -> Result<Transition, Hold> {
        let request = &origin.request;
        let send = send_link(&origin)?;
        let intent = Intent::Send(Box::new(send_envelope(program, &origin, &send, now)?));
        let deadline = duration
            .map(|ms| {
                Ok(Deadline {
                    instance: journal::key("P20", &(&request.offer, &origin.operation))?,
                    defining: origin.operation.clone(),
                    due_at_ms: now
                        .checked_add(ms)
                        .filter(|due| *due > now)
                        .ok_or(Hold::Conflict)?,
                })
            })
            .transpose()?;
        Ok(Transition {
            original: origin.operation.clone(),
            row: Row::T01,
            offer: Self {
                recipient: request.recipient.clone(),
                generations: BTreeSet::from([request.recipient.generation.clone()]),
                send,
                origin,
                revision: 1,
                phase: Phase::Offered,
                deadline,
                message: None,
                delivered: None,
                read: None,
                accepted: None,
                issued: None,
                adoption: None,
            },
            input: None,
            intent: Some(intent),
            expiry: None,
        })
    }

    fn transport(&self, delivery: &DeliveryScope) -> bool {
        delivery.send == self.origin.request.send
            && self.message.as_ref() == Some(&delivery.message)
            && delivery.attempt.valid()
            && delivery.recipient == self.recipient
            && self
                .delivered
                .as_ref()
                .is_none_or(|(_, stored)| stored == delivery)
    }

    fn registration(&self, recipient: &Recipient) -> bool {
        recipient.valid()
            && recipient.lane == self.recipient.lane
            && recipient.declarations == self.recipient.declarations
    }

    fn terminal(&mut self, phase: Phase) {
        self.phase = phase;
        self.deadline = None;
    }

    fn transition(&self, original: &Original, row: Row) -> Result<Transition, Hold> {
        let mut offer = self.clone();
        offer.revision = self.revision.checked_add(1).ok_or(Hold::Stale)?;
        Ok(Transition {
            original: original.clone(),
            row,
            offer,
            input: None,
            intent: None,
            expiry: None,
        })
    }

    #[implements("FR-1584-AC-1", "FR-1584-AC-3", "FR-1584-AC-4", "FR-1584-AC-8")]
    fn observe(
        &self,
        original: &Original,
        observation: &Observation,
        authority: &Original,
    ) -> Result<Transition, Hold> {
        use Observation as Input;
        use Phase::*;
        let row = match (self.phase, observation) {
            (
                Offered,
                Input::Queued {
                    send,
                    message,
                    recipient,
                },
            ) if send == &self.send && message.valid() && recipient == &self.recipient.lane => {
                Row::T02
            }
            (Offered, Input::SendRefused { send }) if send == &self.send => Row::T03,
            (DeliveryPending, Input::Delivered(scope)) if self.transport(scope) => Row::T04,
            (
                DeliveryPending | Delivered,
                Input::Consumed {
                    delivery,
                    delivered,
                    managed,
                },
            ) if self.transport(delivery)
                && managed.issuer == "M20"
                && managed.valid()
                && delivered.issuer == "E098"
                && delivered.valid()
                && self
                    .delivered
                    .as_ref()
                    .is_none_or(|(event, _)| event == delivered) =>
            {
                Row::T05
            }
            (DeliveryPending | Delivered, Input::DeadLetter(scope)) if self.transport(scope) => {
                Row::T06
            }
            (
                Read | Accepted,
                Input::Acted {
                    delivery,
                    read,
                    registration,
                },
            ) if self.registration(registration)
                && self.read.as_ref().is_some_and(|stored| {
                    &stored.original == read && &stored.delivery == delivery
                }) =>
            {
                if registration != &delivery.recipient {
                    Row::T17
                } else if self.phase == Read {
                    Row::T07
                } else {
                    return Err(Hold::Conflict);
                }
            }
            (
                Read,
                Input::Declined {
                    delivery,
                    reason,
                    registration,
                },
            ) if self.transport(delivery)
                && registration == &self.recipient
                && !reason.trim().is_empty() =>
            {
                Row::T08
            }
            (
                Delivered | Read | Accepted,
                Input::Rebound {
                    delivery,
                    next,
                    successor,
                },
            ) if self.transport(delivery)
                && self.registration(next)
                && !self.generations.contains(&next.generation)
                && successor.prior == self.recipient.registration
                && successor.next == next.registration
                && successor.original.issuer == "M16"
                && successor.original.valid() =>
            {
                Row::T14
            }
            (Read, Input::WaitRequested { recipient }) if recipient == &self.recipient => Row::T15,
            (
                Adopted,
                Input::WaitEnded {
                    adoption, binding, ..
                },
            ) if self.adoption.as_ref() == Some(adoption)
                && self.issued.as_ref() == Some(binding) =>
            {
                Row::T16
            }
            (Declined | Withdrawn | Expired | Superseded, Input::Acted { delivery, .. })
                if self.transport(delivery) =>
            {
                Row::T18
            }
            _ => {
                return Err(Hold::Refused(
                    "M21 occurrence outside its qualified state or scope",
                ));
            }
        };
        let mut step = self.transition(original, row)?;
        match observation {
            Input::Queued { message, .. } => {
                step.offer.phase = DeliveryPending;
                step.offer.message = Some(message.clone());
            }
            Input::SendRefused { .. } => {
                step.offer.terminal(Withdrawn);
                step.intent = Some(reconcile(original)?);
            }
            Input::Delivered(scope) => {
                step.offer.phase = Delivered;
                step.offer.delivered = Some((original.clone(), scope.clone()));
            }
            Input::Consumed {
                delivery,
                delivered,
                managed,
            } => {
                step.offer.phase = Read;
                step.offer.read = Some(Consumption {
                    original: original.clone(),
                    delivery: delivery.clone(),
                    delivered: delivered.clone(),
                    managed: managed.clone(),
                    owner: authority.clone(),
                });
            }
            Input::DeadLetter(_) => step.intent = Some(reconcile(original)?),
            Input::Acted {
                delivery,
                read,
                registration,
            } => match row {
                Row::T07 => {
                    let consumption = self.read.as_ref().ok_or(Hold::Conflict)?;
                    step.offer.phase = Accepted;
                    step.offer.accepted = Some(Acceptance {
                        read: read.clone(),
                        acted: original.clone(),
                        registration: registration.clone(),
                        delivery: delivery.clone(),
                        managed: consumption.managed.clone(),
                        delivered: consumption.delivered.clone(),
                        consumption_owner: consumption.owner.clone(),
                        acted_owner: authority.clone(),
                    });
                }
                Row::T17 => step.intent = Some(divergence(original)?),
                Row::T18 => step.intent = Some(notify(original)?),
                _ => return Err(Hold::Conflict),
            },
            Input::Declined { .. } => {
                step.offer.terminal(Declined);
                step.intent = Some(reconcile(original)?);
            }
            Input::Rebound { next, .. } => {
                step.offer.phase = DeliveryPending;
                step.offer.recipient = next.clone();
                step.offer.generations.insert(next.generation.clone());
                step.offer.delivered = None;
                step.offer.read = None;
                step.offer.accepted = None;
            }
            Input::WaitRequested { .. } | Input::WaitEnded { .. } => {}
            Input::Competing { .. } => return Err(Hold::Conflict),
        }
        Ok(step)
    }
}

fn reconcile(cause: &Original) -> Result<Intent, Hold> {
    Ok(Intent::Reconcile {
        operation: journal::key("M14", cause)?,
        cause: cause.clone(),
    })
}

fn divergence(cause: &Original) -> Result<Intent, Hold> {
    Ok(Intent::Divergence {
        operation: journal::key("M32", cause)?,
        cause: cause.clone(),
    })
}

fn notify(cause: &Original) -> Result<Intent, Hold> {
    Ok(Intent::Notify {
        operation: journal::key("M17", cause)?,
        cause: cause.clone(),
    })
}

fn save(j: &mut Journal<'_>, step: Transition) -> Result<(), Hold> {
    let operation = journal::key("M21", &(&step.original, &step.offer.origin.request.offer))?;
    let disposition = step.row;
    let phase = step.offer.phase;
    commit(j, &operation, Movement::Handoff(Box::new(step)))?;
    result(disposition, phase)
}

/// Resolve a successor and its registration from the same owner cut as the
/// transfer write. The accepted receipt cannot authorize a different proposal.
#[implements("FR-1584-AC-5", "FR-1584-AC-6", "FR-1584-AC-8", "FR-1584-AC-9")]
pub(super) fn qualify_issue(
    j: &mut Journal<'_>,
    op: &Original,
    custody: &Original,
    acted: &Original,
    predecessor: &assignment::Move,
    successor: &assignment::Proposal,
) -> Result<Basis, Hold> {
    let offer = transitions(&j.rows)
        .find(|step| step.row == Row::T07 && &step.original == acted)
        .map(|step| &step.offer.origin.request.offer)
        .ok_or(Hold::Unverified("M21 original E105"))?;
    let offer = current(&j.rows, offer)?.clone();
    let origin = &offer.origin;
    let accepted = offer
        .accepted
        .as_ref()
        .ok_or(Hold::Unverified("M21 current acceptance"))?;
    let [member] = successor.members.as_slice() else {
        return Err(Hold::Refused("M21 exact offered member"));
    };
    if op.issuer != "M21"
        || offer.phase != Phase::Accepted
        || &accepted.acted != acted
        || accepted.registration != offer.recipient
        || !assignment::fences_offer(&j.rows, origin)
        || !assignment::is_offer_predecessor(predecessor, origin)
        || successor.id != origin.request.successor
        || successor.route != origin.request.route
        || successor.lane != origin.request.recipient.lane
        || member.case != origin.request.member
        || member.epoch <= origin.request.epoch
        || member.declarations != offer.recipient.declarations
    {
        return Err(Hold::Unverified("M21 exact offered issuance cut"));
    }
    let registration = ingress::require(j, "Seat", &(origin, &offer.recipient))?;
    let relay = ingress::require(
        j,
        "Relay",
        &issuance_receipts(op, &origin.request.offer, accepted),
    )?;
    let issued = issued_binding(op, custody, origin, accepted, successor, member)?;
    let approval = match &origin.request.approval {
        ApprovalRule::NoSeparateApproval => None,
        ApprovalRule::Separate(approval) => {
            if assignment::approval_already_settled(&j.rows, &approval.subject) {
                return Err(Hold::Conflict);
            }
            let subject = ("M05.transfer_approval", approval, origin, &issued, custody);
            let evidence = ingress::require(j, "Planner", &subject)?;
            Some(TransferSettlement {
                approval: approval.clone(),
                evidence,
                receipt: journal::key("M05", &subject)?,
            })
        }
    };
    Ok(Basis {
        origin: origin.clone(),
        acceptance: accepted.clone(),
        registration,
        relay,
        issued,
        approval,
    })
}

fn issuance_receipts<'a>(
    op: &'a Original,
    binding: &'a Binding,
    acceptance: &'a Acceptance,
) -> (&'static str, &'a Original, &'a Binding, &'a Acceptance) {
    ("M21.qualify_issue", op, binding, acceptance)
}

#[cfg(test)]
pub(super) fn witness_relay_issue(
    db: &mut crate::program_store::MemoryStore,
    name: &str,
    issue: &Original,
    binding: &Binding,
) {
    let p = crate::program_registry::fetch(db, name).unwrap();
    let j = Journal::open(db, &p).unwrap();
    let offer = current(&j.rows, binding).unwrap();
    if let Some(accepted) = offer.accepted.clone() {
        ingress::witness(
            db,
            name,
            &["Relay"],
            &issuance_receipts(issue, binding, &accepted),
        );
    }
}

fn issued_binding(
    op: &Original,
    custody: &Original,
    origin: &Origin,
    accepted: &Acceptance,
    proposal: &assignment::Proposal,
    member: &assignment::Member,
) -> Result<Issued, Hold> {
    Ok(Issued {
        event: journal::key("E077", &(op, custody, origin, accepted, proposal))?,
        operation: op.clone(),
        assignment: proposal.id.clone(),
        order: 1,
        member: member.case.clone(),
        epoch: member.epoch,
    })
}

#[cfg(test)]
pub(super) fn witness_approval(
    db: &mut crate::program_store::MemoryStore,
    name: &str,
    movement: (&Original, &Original, &Binding),
    proposal: &assignment::Proposal,
    approval: &SubjectRevision,
) {
    let (op, custody, binding) = movement;
    let p = crate::program_registry::fetch(db, name).unwrap();
    let j = Journal::open(db, &p).unwrap();
    let offer = current(&j.rows, binding).unwrap();
    let issued = issued_binding(
        op,
        custody,
        &offer.origin,
        offer.accepted.as_ref().unwrap(),
        proposal,
        &proposal.members[0],
    )
    .unwrap();
    let origin = offer.origin.clone();
    ingress::witness(
        db,
        name,
        &["Planner"],
        &("M05.transfer_approval", approval, &origin, &issued, custody),
    );
}

#[cfg(test)]
pub(super) fn open_with_test_deadline(j: &mut Journal<'_>, operation: &Original) -> Original {
    let origin = assignment::offer_origin(&j.rows, operation).unwrap();
    let step = Offer::open(&j.program, origin.clone(), 10, Some(10)).unwrap();
    let instance = step.offer.deadline.as_ref().unwrap().instance.clone();
    save(j, step).unwrap();
    instance
}

#[cfg(test)]
pub(super) fn witness_rows(
    rows: &[journal::Record],
    binding: &Binding,
) -> Vec<(&'static str, Original)> {
    transitions(rows)
        .filter(|step| &step.offer.origin.request.offer == binding)
        .map(|step| {
            let row = match step.row {
                Row::T01 => "T01",
                Row::T02 => "T02",
                Row::T03 => "T03",
                Row::T04 => "T04",
                Row::T05 => "T05",
                Row::T06 => "T06",
                Row::T07 => "T07",
                Row::T08 => "T08",
                Row::T09 => "T09",
                Row::T10 => "T10",
                Row::T11a => "T11a",
                Row::T11b => "T11b",
                Row::T12 => "T12",
                Row::T13 => "T13",
                Row::T14 => "T14",
                Row::T15 => "T15",
                Row::T16 => "T16",
                Row::T17 => "T17",
                Row::T18 => "T18",
            };
            (row, step.original.clone())
        })
        .collect()
}

#[cfg(test)]
#[derive(Debug, Eq, PartialEq)]
pub(super) struct ProjectedWitness {
    pub(super) phase: String,
    pub(super) original: Original,
    pub(super) effect: Option<(Original, Original)>,
    pub(super) clock: Option<Original>,
}

#[cfg(test)]
pub(super) fn projected_witness(rows: &[journal::Record], binding: &Binding) -> ProjectedWitness {
    let step = transitions(rows)
        .rev()
        .find(|step| &step.offer.origin.request.offer == binding)
        .unwrap();
    ProjectedWitness {
        phase: format!("{:?}", step.offer.phase),
        original: step.original.clone(),
        effect: match &step.intent {
            Some(Intent::Reconcile { operation, cause })
            | Some(Intent::Notify { operation, cause })
            | Some(Intent::Divergence { operation, cause }) => {
                Some((operation.clone(), cause.clone()))
            }
            Some(Intent::Send(_)) => {
                Some((step.offer.send.operation.clone(), step.original.clone()))
            }
            None => None,
        },
        clock: step
            .offer
            .deadline
            .as_ref()
            .map(|deadline| deadline.instance.clone()),
    }
}

/// Resolve Board originals or prior handoff dispositions without using the
/// mutable Controller slot. A fresh external input still needs its owner.
#[implements("FR-1584-AC-4", "FR-1584-AC-6")]
pub(super) fn advance_retained(
    j: &mut Journal<'_>,
    original: &Original,
) -> Option<Result<(), Hold>> {
    match original.issuer.as_str() {
        "E076" if assignment::offer_origin(&j.rows, original).is_some() => {
            return Some(open(j, original));
        }
        "E076" if j.get(original, "coordination.v1").is_some() => {
            return Some(Err(Hold::Unverified("M12 authenticated E076")));
        }
        "E077" | "E078" => return Some(project_m12(j, original)),
        "E075" if assignment::original_adoption(&j.rows, original).is_some() => {
            return Some(project_adoption(j, original));
        }
        "M12-AdoptionCompareRefused" => return Some(project_refusal(j, original)),
        "M12-AdoptionRequested" if assignment::retained_adoption_refusal(&j.rows, original) => {
            return Some(result(Row::T10, Phase::Accepted));
        }
        _ => {}
    }
    transitions(&j.rows)
        .find(|step| {
            &step.original == original
                || step
                    .expiry
                    .as_ref()
                    .is_some_and(|e| &e.deadline.instance == original)
        })
        .map(|step| replay(j, step))
}

#[implements("FR-1584-AC-2", "FR-1584-AC-4", "FR-1584-AC-6")]
fn replay(j: &Journal<'_>, step: &Transition) -> Result<(), Hold> {
    if let Some(expiry) = &step.expiry
        && (expiry.original()? != step.original
            || expiry.payload.deadline.clock_domain != j.program.name()
            || expiry.deadline.defining != step.offer.origin.operation
            || expiry.payload.handoff.issued_id != step.offer.origin.request.offer.id.id
            || expiry.payload.handoff.issuer != step.offer.origin.request.offer.id.issuer
            || expiry.payload.offer_revision != step.offer.origin.request.offer.revision)
    {
        return Err(Hold::Conflict);
    }
    if step.row == Row::T07 {
        let head = current(&j.rows, &step.offer.origin.request.offer)?;
        if head.phase == Phase::Adopted {
            let event = head.adoption.as_ref().ok_or(Hold::Conflict)?;
            let basis = assignment::original_adoption(&j.rows, event).ok_or(Hold::Conflict)?;
            if basis.acceptance.acted != step.original
                || step.offer.accepted.as_ref() != Some(&basis.acceptance)
            {
                return Err(Hold::Conflict);
            }
        }
    }
    result(step.row, step.offer.phase)
}

pub(super) fn has_external_input(rows: &[journal::Record], original: &Original) -> bool {
    transitions(rows).any(|step| &step.original == original && step.input.is_some())
}

#[implements("FR-1584-AC-7")]
fn open(j: &mut Journal<'_>, original: &Original) -> Result<(), Hold> {
    let origin = assignment::offer_origin(&j.rows, original)
        .ok_or(Hold::Unverified("M12 authenticated E076"))?;
    if let Some(prior) = transitions(&j.rows).find(|step| {
        step.row == Row::T01 && step.offer.origin.request.offer.id == origin.request.offer.id
    }) {
        return if prior.offer.origin == *origin {
            Ok(())
        } else {
            Err(Hold::Conflict)
        };
    }
    if j.phase != "Active" || !assignment::fences_offer(&j.rows, origin) {
        return Err(Hold::Unverified("M12 original predecessor fence"));
    }
    let step = Offer::open(
        &j.program,
        origin.clone(),
        crate::work_scope::now_ms(),
        OFFER_DEADLINE_MS,
    )?;
    save(j, step)
}

#[implements("FR-1584-AC-2", "FR-1584-AC-3", "FR-1584-AC-4", "FR-1584-AC-8")]
fn project_m12(j: &mut Journal<'_>, original: &Original) -> Result<(), Hold> {
    let mut candidates = BTreeMap::new();
    for step in transitions(&j.rows) {
        candidates.insert(step.offer.origin.request.offer.id.clone(), &step.offer);
    }
    let own = assignment::offered_issue(&j.rows, original);
    let mut steps = Vec::new();
    for offer in candidates.into_values().filter(|offer| offer.phase.open()) {
        if let Some(basis) = own.filter(|basis| basis.origin == offer.origin) {
            if offer.issued.as_ref() == Some(&basis.issued) {
                continue;
            }
            if offer.phase != Phase::Accepted || offer.accepted.as_ref() != Some(&basis.acceptance)
            {
                return Err(Hold::Conflict);
            }
            let mut step = offer.transition(original, Row::T11a)?;
            step.offer.issued = Some(basis.issued.clone());
            step.offer.deadline = None;
            steps.push(step);
        } else if original.issuer == "E077"
            && assignment::displaced(&j.rows, original, &offer.origin)
        {
            let mut step = offer.transition(original, Row::T11b)?;
            step.offer.terminal(Phase::Superseded);
            steps.push(step);
        } else if original.issuer == "E078" {
            let issued = assignment::issued_for_offer(&j.rows, &offer.origin);
            if !assignment::withdrew(&j.rows, original, &offer.origin, issued) {
                continue;
            }
            let mut step = offer.transition(original, Row::T12)?;
            step.offer.terminal(Phase::Withdrawn);
            step.offer.issued = issued.cloned();
            step.intent = Some(notify(original)?);
            steps.push(step);
        }
    }
    if steps.is_empty() {
        return if transitions(&j.rows).any(|step| &step.original == original)
            || own.is_some_and(|basis| {
                current(&j.rows, &basis.origin.request.offer)
                    .is_ok_and(|record| record.issued.as_ref() == Some(&basis.issued))
            }) {
            Ok(())
        } else {
            Err(Hold::Unverified("M12 original issuance or withdrawal"))
        };
    }
    for step in steps {
        save(j, step)?;
    }
    Ok(())
}

#[implements("FR-1584-AC-4", "FR-1584-AC-6")]
fn project_adoption(j: &mut Journal<'_>, original: &Original) -> Result<(), Hold> {
    if transitions(&j.rows).any(|step| step.row == Row::T09 && &step.original == original) {
        return Ok(());
    }
    let basis = assignment::original_adoption(&j.rows, original)
        .ok_or(Hold::Unverified("M12 original adoption"))?;
    let offer = current(&j.rows, &basis.origin.request.offer)?;
    if offer.phase != Phase::Accepted
        || offer.origin != basis.origin
        || offer.accepted.as_ref() != Some(&basis.acceptance)
        || offer
            .issued
            .as_ref()
            .is_some_and(|issued| issued != &basis.issued)
    {
        return Err(Hold::Conflict);
    }
    let mut step = offer.transition(original, Row::T09)?;
    step.offer.issued = Some(basis.issued.clone());
    step.offer.adoption = Some(original.clone());
    step.offer.terminal(Phase::Adopted);
    save(j, step)
}

#[implements("FR-1584-AC-3", "FR-1584-AC-4", "FR-1584-AC-5")]
fn project_refusal(j: &mut Journal<'_>, original: &Original) -> Result<(), Hold> {
    if transitions(&j.rows).any(|step| step.row == Row::T10 && &step.original == original) {
        return result(Row::T10, Phase::Accepted);
    }
    let refusal = records(&j.rows)
        .find_map(|(id, row)| match &row.movement {
            Movement::AdoptionRefused(refusal) if id == original => Some(refusal),
            _ => None,
        })
        .ok_or(Hold::Unverified("M12 original adoption compare refusal"))?;
    let basis = assignment::offered_issue(&j.rows, &refusal.issued.event)
        .ok_or(Hold::Unverified("M12 original issuance"))?;
    let offer = current(&j.rows, &refusal.offer)?;
    if offer.phase != Phase::Accepted
        || offer.origin != basis.origin
        || offer.accepted.as_ref() != Some(&basis.acceptance)
        || basis.issued != refusal.issued
        || refusal.attempted == refusal.observed
    {
        return Err(Hold::Conflict);
    }
    let step = offer.transition(original, Row::T10)?;
    save(j, step)
}

/// Only the watched Board owner cut can prove that the exact predecessor
/// remains unissued. A retained issue has already consumed this fence.
#[implements("FR-1584-AC-9")]
fn require_unissued(j: &mut Journal<'_>, offer: &Offer) -> Result<(), Hold> {
    j.pin()?;
    if offer.issued.is_some() || !assignment::fences_offer(&j.rows, &offer.origin) {
        return Err(Hold::Unverified("M12 exact issuance absence"));
    }
    Ok(())
}

#[implements("FR-1584-AC-2", "FR-1584-AC-9")]
fn expire(
    j: &mut Journal<'_>,
    original: &Original,
    binding: &Binding,
    instance: &Original,
    now: i64,
) -> Result<Transition, Hold> {
    let offer = current(&j.rows, binding)?.clone();
    let deadline = offer
        .deadline
        .as_ref()
        .ok_or(Hold::Unverified("M21 approved P20"))?;
    if !offer.phase.open()
        || &deadline.instance != instance
        || original != instance
        || deadline.defining != offer.origin.operation
        || deadline.defining.issuer != "E076"
        || now < deadline.due_at_ms
    {
        return Err(Hold::Stale);
    }
    require_unissued(j, &offer)?;
    let payload = ExpiredV1 {
        occurred_at: crate::factory::model::Timestamp::from_millis(now).map_err(|_| Hold::Stale)?,
        handoff: QualifiedRef {
            kind: "handoff".into(),
            issuer: binding.id.issuer.clone(),
            issued_id: binding.id.id.clone(),
        },
        offer_revision: binding.revision.clone(),
        deadline: ClockInstanceV1 {
            rule: ClockRule::P20,
            clock_domain: j.program.name().into(),
            instance_id: deadline.instance.id.clone(),
            defining_event: DefiningEventV1 {
                kind: EventReferenceKind::Event,
                event_kind: DefiningEventKind::E076,
                issuer: "Board".into(),
                issued_id: deadline.defining.id.clone(),
            },
        },
        last_receipt: offer.accepted.as_ref().map(|receipt| QualifiedRef {
            kind: "provider_receipt".into(),
            issuer: "Relay".into(),
            issued_id: receipt.acted.id.clone(),
        }),
    };
    let expiry = Expiry {
        version: 1,
        payload,
        deadline: deadline.clone(),
        preceding_revision: offer.revision,
    };
    let event = expiry.original()?;
    let mut step = offer.transition(&event, Row::T13)?;
    step.offer.terminal(Phase::Expired);
    step.intent = Some(reconcile(&event)?);
    step.expiry = Some(expiry);
    Ok(step)
}

#[implements("FR-1584-AC-5", "FR-1584-AC-8", "FR-1584-AC-9")]
fn observe(
    j: &mut Journal<'_>,
    original: &Original,
    binding: &Binding,
    observation: &Observation,
) -> Result<Transition, Hold> {
    let (issuer, owner) = observation.owner();
    if original.issuer != issuer || !original.valid() {
        return Err(Hold::Conflict);
    }
    let authority = ingress::require(j, owner, &(original, binding, observation))?;
    let offer = current(&j.rows, binding)?.clone();
    match observation {
        Observation::Consumed {
            delivery,
            delivered,
            managed,
        } => {
            ingress::require(
                j,
                "Runtime",
                &(original, binding, delivery, delivered, managed),
            )?;
            ingress::require(j, "Seat", &(binding, &delivery.recipient))?;
        }
        Observation::Acted { registration, .. } | Observation::Declined { registration, .. }
            if offer.phase.open() =>
        {
            require_unissued(j, &offer)?;
            ingress::require(j, "Seat", &(binding, registration))?;
        }
        Observation::Rebound {
            delivery,
            next,
            successor,
        } => {
            require_unissued(j, &offer)?;
            ingress::require(j, "Seat", &(binding, &delivery.recipient, next, successor))?;
        }
        Observation::WaitEnded {
            adoption,
            recipient,
            ..
        } if !assignment::adoption_recipient(&j.rows, adoption, recipient) => {
            return Err(Hold::Unverified("M12 adopted recipient"));
        }
        Observation::Competing { issue } => {
            if !offer.phase.open()
                || !assignment::displaced(&j.rows, issue, &offer.origin)
                || assignment::offered_issue(&j.rows, issue)
                    .is_some_and(|b| b.origin == offer.origin)
            {
                return Err(Hold::Unverified("M12 independently competing issue"));
            }
            let mut step = offer.transition(original, Row::T11b)?;
            step.offer.terminal(Phase::Superseded);
            return Ok(step);
        }
        _ => {}
    }
    if let Observation::Acted {
        delivery,
        read,
        registration,
    } = observation
        && matches!(offer.phase, Phase::Read | Phase::Accepted)
        && delivery.recipient != *registration
        && offer.registration(registration)
        && transitions(&j.rows).any(|step| {
            step.offer.origin == offer.origin
                && step.row == Row::T05
                && step
                    .offer
                    .read
                    .as_ref()
                    .is_some_and(|stored| &stored.original == read && &stored.delivery == delivery)
        })
    {
        let mut step = offer.transition(original, Row::T17)?;
        step.intent = Some(divergence(original)?);
        return Ok(step);
    }
    offer.observe(original, observation, &authority)
}

/// Commit a new original or compare a repeated externally supplied body.
#[implements("FR-1584-AC-4")]
pub(super) fn accept(j: &mut Journal<'_>, op: &Original, request: Request) -> Result<(), Hold> {
    let prior = transitions(&j.rows).find(|step| &step.original == op);
    if let Some(prior) = prior {
        return if prior.input.as_ref() == Some(&request) {
            replay(j, prior)
        } else {
            Err(Hold::Conflict)
        };
    }
    let mut step = match &request {
        Request::Observe { offer, observation } => observe(j, op, offer, observation)?,
        Request::Expire { offer, instance } => {
            if let Some(prior) = transitions(&j.rows).find(|step| {
                step.expiry
                    .as_ref()
                    .is_some_and(|expiry| &expiry.deadline.instance == op)
            }) {
                return if prior.input.as_ref() == Some(&request) {
                    Ok(())
                } else {
                    Err(Hold::Conflict)
                };
            }
            expire(j, op, offer, instance, crate::work_scope::now_ms())?
        }
        Request::AdoptionConflict {
            original,
            content,
            observation,
        } => {
            let basis = assignment::original_adoption(&j.rows, original)
                .ok_or(Hold::Unverified("M12 original adoption"))?;
            if observation.issuer != "Board"
                || !observation.valid()
                || content.issuer != "E075-content"
                || !content.valid()
                || (*op != journal::key("M21-AdoptionConflict", &(original, content))?)
                || assignment::adoption_content(&j.rows, original)?.as_ref() == Some(content)
            {
                return Err(Hold::Conflict);
            }
            let binding = basis.origin.request.offer.clone();
            ingress::require(j, "Case", &(op, &request))?;
            let mut step = current(&j.rows, &binding)?.transition(op, Row::T17)?;
            step.intent = Some(divergence(op)?);
            step
        }
    };
    step.input = Some(request);
    save(j, step)
}

fn result(row: Row, phase: Phase) -> Result<(), Hold> {
    match row {
        Row::T10 => Err(Hold::Refused("M12 adoption case revision moved")),
        Row::T15 => Err(Hold::Refused("M21 wait needs an adopted case")),
        Row::T17 => Err(Hold::Conflict),
        Row::T18 => Err(Hold::Refused(match phase {
            Phase::Declined => "M21 offer declined",
            Phase::Withdrawn => "M21 offer withdrawn",
            Phase::Expired => "M21 offer expired",
            Phase::Superseded => "M21 offer superseded",
            _ => return Err(Hold::Conflict),
        })),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-1584-AC-2", "FR-1584-AC-7")]
    fn m21_e373_v1_decodes_legacy_origins_and_only_e076_can_be_live() {
        let timestamp = crate::factory::model::Timestamp::from_millis(30).unwrap();
        let instance = journal::key("P20", &"offer-one").unwrap();
        let mut payload = ExpiredV1 {
            occurred_at: timestamp,
            handoff: QualifiedRef {
                kind: "handoff".into(),
                issuer: "M21".into(),
                issued_id: "offer-one".into(),
            },
            offer_revision: "1".into(),
            deadline: ClockInstanceV1 {
                rule: ClockRule::P20,
                clock_domain: "program".into(),
                instance_id: instance.id.clone(),
                defining_event: DefiningEventV1 {
                    kind: EventReferenceKind::Event,
                    event_kind: DefiningEventKind::E076,
                    issuer: "Board".into(),
                    issued_id: "transfer-one".into(),
                },
            },
            last_receipt: None,
        };
        let deadline = Deadline {
            instance,
            defining: Original {
                issuer: "E076".into(),
                id: "transfer-one".into(),
            },
            due_at_ms: 20,
        };
        for (kind, live) in [
            (DefiningEventKind::E073, false),
            (DefiningEventKind::E074, false),
            (DefiningEventKind::E076, true),
        ] {
            payload.deadline.defining_event.event_kind = kind;
            let bytes = serde_json::to_vec(&payload).unwrap();
            let decoded = serde_json::from_slice::<ExpiredV1>(&bytes).unwrap();
            assert_eq!(decoded, payload);
            let record = Expiry {
                version: 1,
                payload: decoded,
                deadline: deadline.clone(),
                preceding_revision: 1,
            };
            assert_eq!(record.original().is_ok(), live);
        }
        payload.occurred_at = crate::factory::model::Timestamp::from_millis(19).unwrap();
        let early = Expiry {
            version: 1,
            payload,
            deadline,
            preceding_revision: 1,
        };
        assert!(early.original().is_err());
    }
}
