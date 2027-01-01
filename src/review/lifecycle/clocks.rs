// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Exact post-commit M14 clock projection, independent of core acceptance.
use super::*;
use ix_factory_contracts::{
    Validate,
    error::{ContractError, ErrorCode},
    identity::SubjectRevision,
};
use ix_trace_rs::implements;
use rusqlite::{OptionalExtension, TransactionBehavior, params};

/// Closed original clock domain.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ClockKind {
    ReviewDue,
    Unanswered,
    Verification,
}
/// Exact original owner action, already applied/read back by M14.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ClockAction {
    Arm,
    Settle,
}
/// One original clock readback, not a request to invent or change a deadline.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClockRead {
    /// The owner whose authenticated original record was read.
    pub owner: QualifiedRef,
    /// Original clock domain.
    pub domain: String,
    /// Exact original instance and captured policy revision.
    pub instance: SubjectRevision,
    /// Finite original deadline; an unset policy produces no readback.
    pub deadline: u64,
    /// Domain/action discriminator.
    pub kind: ClockKind,
    /// Original applied arm or settlement.
    pub action: ClockAction,
    /// Original durably committed source command.
    pub source_command: QualifiedRef,
    /// Protected original source revision.
    pub source_revision: u64,
    /// Current independently qualified original source scope.
    pub scope: ReviewScope,
    /// Original finding/proposal when applicable.
    pub finding: Option<QualifiedRef>,
    /// Applicable original proposal version.
    pub proposal: Option<u64>,
    /// Original applied M14 owner disposition, including exact original duty key.
    pub original: OriginalEvidence,
}
/// M14 authenticates its own original clock and exact same-duty applicability.
pub trait ClockOwner {
    /// None is verified unset/not configured, never a default duration.
    fn read(
        &mut self,
        command: &Command,
        kind: ClockKind,
        action: ClockAction,
    ) -> Result<Option<ClockRead>, ContractError>;
}
/// Durable local clock publication and normalized source row.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClockReceipt {
    pub row: String,
    pub event: String,
    pub original: ClockRead,
}
fn reject() -> ContractError {
    ContractError::new(
        ErrorCode::MismatchedPins,
        "clock owner readback does not match original source commit",
    )
}
fn db(_: rusqlite::Error) -> ContractError {
    ContractError::new(ErrorCode::Unavailable, "clock projection unavailable")
}
impl store::Store {
    /// Project only an authenticated applied original M14 clock after its exact source commit.
    #[implements("FR-1685-AC-6", "FR-1686-AC-5")]
    pub fn project_clock(
        &mut self,
        c: &Command,
        kind: ClockKind,
        action: ClockAction,
        p: &mut impl ClockOwner,
    ) -> Result<Option<ClockReceipt>, ContractError> {
        let Some(read) = p.read(c, kind, action)? else {
            return Ok(None);
        };
        read.original.validate()?;
        read.instance.validate()?;
        if read.owner.issuer != "Board"
            || read.owner.issued_id != "M14"
            || read.domain.is_empty()
            || read.deadline == 0
            || read.source_command != c.id
            || read.scope != c.scope
            || read.finding != c.finding
            || read.kind != kind
            || read.action != action
        {
            return Err(reject());
        }
        let original = self
            .connection
            .query_row(
                "SELECT result FROM review_commands WHERE id=?1",
                [serde_json::to_vec(&c.id).map_err(|_| reject())?],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(db)?
            .ok_or_else(reject)?;
        let decision: Decision = serde_json::from_slice(&original).map_err(|_| reject())?;
        if decision.refusal.is_some() || read.source_revision != decision.next.revision {
            return Err(reject());
        }
        let (row, event) =
            match (kind, action) {
                (ClockKind::ReviewDue, ClockAction::Arm) if decision.row == "M45-Admission" => {
                    ("M45-ReviewDueOpened", "M45-ReviewDueOpened")
                }
                (ClockKind::ReviewDue, ClockAction::Settle)
                    if matches!(
                        decision.next.review_state,
                        ReviewState::FindingsOpen
                            | ReviewState::Resolved
                            | ReviewState::Superseded
                            | ReviewState::Withdrawn
                    ) && (decision.next.applicable
                        || matches!(
                            decision.next.review_state,
                            ReviewState::Superseded | ReviewState::Withdrawn
                        )) =>
                {
                    ("M45-ReviewDueClosed", "M45-ReviewDueClosed")
                }
                (ClockKind::Unanswered, ClockAction::Arm)
                    if decision.next.findings.iter().any(|f| {
                        Some(&f.original.id) == c.finding.as_ref()
                            && f.exposed
                            && f.state == FindingState::Open
                    }) =>
                {
                    (
                        "M46-FindingClockProjection-T01",
                        "M46-FindingUnansweredArmed",
                    )
                }
                (ClockKind::Verification, ClockAction::Arm)
                    if decision.next.findings.iter().any(|f| {
                        Some(&f.original.id) == c.finding.as_ref()
                            && f.state == FindingState::AwaitingVerification
                            && f.verification.as_ref().map(|v| v.0) == read.proposal
                    }) =>
                {
                    (
                        "M46-FindingClockProjection-T02",
                        "M46-FindingVerificationArmed",
                    )
                }
                (ClockKind::Unanswered, ClockAction::Settle)
                    if decision.next.findings.iter().any(|f| {
                        Some(&f.original.id) == c.finding.as_ref() && f.state.terminal()
                    }) =>
                {
                    ("M46-FindingClockProjection-T03", "M46-FindingSettled")
                }
                (ClockKind::Verification, ClockAction::Settle)
                    if decision.next.findings.iter().any(|f| {
                        Some(&f.original.id) == c.finding.as_ref()
                            && f.state.terminal()
                            && f.verification.as_ref().map(|v| v.0) == read.proposal
                    }) =>
                {
                    ("M46-FindingClockProjection-T04", "M46-FindingSettled")
                }
                _ => return Err(reject()),
            };
        let key = serde_json::to_vec(&(&read.owner, &read.domain, &read.instance, kind, action))
            .map_err(|_| reject())?;
        let request = serde_json::to_vec(&read).map_err(|_| reject())?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db)?;
        let old = tx
            .query_row(
                "SELECT request,receipt FROM review_clock WHERE id=?1",
                [&key],
                |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((prior, receipt)) = old {
            if prior != request {
                return Err(ContractError::new(
                    ErrorCode::ConflictingOriginals,
                    "clock projection key has another source commit",
                ));
            }
            return serde_json::from_slice(&receipt)
                .map(Some)
                .map_err(|_| reject());
        }
        let receipt = ClockReceipt {
            row: row.into(),
            event: event.into(),
            original: read,
        };
        let bytes = serde_json::to_vec(&receipt).map_err(|_| reject())?;
        tx.execute(
            "INSERT INTO review_clock VALUES (?1,?2,?3)",
            params![&key, request, &bytes],
        )
        .map_err(db)?;
        tx.execute(
            "INSERT INTO review_outbox VALUES (?1,?2)",
            params![&key, bytes],
        )
        .map_err(db)?;
        tx.commit().map_err(db)?;
        Ok(Some(receipt))
    }
}
