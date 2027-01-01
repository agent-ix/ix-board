// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Actual source codecs, current authority and native permission boundaries.
use super::*;
use ix_factory_contracts::permission::*;
use ix_trace_rs::implements;
use std::collections::HashSet;

/// Actual authenticated owner boundary. No caller-supplied flag qualifies a fact.
pub trait Owners {
    /// Authenticate the original canonical issuer/event/payload and current handling principal.
    /// Workflow consumption never makes that workflow principal the native fact's issuer.
    fn input(&mut self, command: &Command) -> Result<(), ContractError>;
    /// Read the exact original typed source cut.
    fn read(&mut self, command: &Command) -> Result<Readback, ContractError>;
    /// Authenticate issuer/codec/revision and decoded values of this exact original.
    fn authenticate(
        &mut self,
        command: &Command,
        observation: &Observation,
    ) -> Result<(), ContractError>;
    /// Recompare actual source revisions at the protected local commit boundary.
    fn revalidate(&mut self, command: &Command, cut: &Readback) -> Result<(), ContractError>;
    /// Authenticate current native handling and the immutable captured original cut.
    /// Return the handling authorization audit, never credentials or a renewed old workflow grant.
    fn recover(
        &mut self,
        request: &Recovery,
        command: &Command,
        cut: &Readback,
    ) -> Result<ix_factory_contracts::scope::OriginalEvidence, ContractError>;
    /// Resolve actual native affected domain; None is positive verified non-enrollment.
    fn domain(
        &mut self,
        source: &ix_factory_contracts::identity::SubjectRevision,
    ) -> Result<Option<SourcePermissionDomain>, ContractError>;
    /// Enroll original source through the native permission CAS.
    fn register(&mut self, request: &SourcePermissionRegistration) -> Result<(), ContractError>;
    /// Read/authenticate the original registration, including exact request bytes.
    fn registration(
        &mut self,
        request: &ReadOriginalPermissionDisposition,
    ) -> Result<OriginalPermissionDisposition, ContractError>;
    /// Pend the complete native-resolved domain before first effective source invalidity.
    fn pend(&mut self, request: &PendSourcePermissionDomain) -> Result<(), ContractError>;
    /// Read/authenticate the original complete native group disposition.
    fn original_pend(
        &mut self,
        request: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError>;
}
/// Installed stand-in until owning native adapters are qualified.
pub struct Closed;
fn unavailable() -> ContractError {
    failure(
        ErrorCode::UnsupportedBoundary,
        "qualified cadence/measurement/release owner interface is unavailable",
    )
}
impl Owners for Closed {
    fn input(&mut self, _: &Command) -> Result<(), ContractError> {
        Err(unavailable())
    }
    fn read(&mut self, _: &Command) -> Result<Readback, ContractError> {
        Err(unavailable())
    }
    fn authenticate(&mut self, _: &Command, _: &Observation) -> Result<(), ContractError> {
        Err(unavailable())
    }
    fn revalidate(&mut self, _: &Command, _: &Readback) -> Result<(), ContractError> {
        Err(unavailable())
    }
    fn recover(
        &mut self,
        _: &Recovery,
        _: &Command,
        _: &Readback,
    ) -> Result<ix_factory_contracts::scope::OriginalEvidence, ContractError> {
        Err(unavailable())
    }
    fn domain(
        &mut self,
        _: &ix_factory_contracts::identity::SubjectRevision,
    ) -> Result<Option<SourcePermissionDomain>, ContractError> {
        Err(unavailable())
    }
    fn register(&mut self, _: &SourcePermissionRegistration) -> Result<(), ContractError> {
        Err(unavailable())
    }
    fn registration(
        &mut self,
        _: &ReadOriginalPermissionDisposition,
    ) -> Result<OriginalPermissionDisposition, ContractError> {
        Err(unavailable())
    }
    fn pend(&mut self, _: &PendSourcePermissionDomain) -> Result<(), ContractError> {
        Err(unavailable())
    }
    fn original_pend(
        &mut self,
        _: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError> {
        Err(unavailable())
    }
}
#[implements("FR-1693-AC-1", "FR-1695-AC-1", "FR-1628-AC-2")]
pub(super) fn qualify(c: &Command, p: &mut impl Owners) -> Result<Qualified, ContractError> {
    c.id.validate()?;
    c.subject.validate()?;
    c.actor.validate()?;
    c.original.validate()?;
    if c.model != model(machine(&c.action)) {
        return Err(failure(
            ErrorCode::MismatchedPins,
            "accepted machine revision differs",
        ));
    }
    if serde_json::to_vec(c)
        .map_err(|_| failure(ErrorCode::InvalidInput, "command encoding failed"))?
        .len()
        > ix_factory_contracts::codec::MAX_REQUEST_BYTES
    {
        return Err(failure(
            ErrorCode::InvalidInput,
            "owner command exceeds bound",
        ));
    }
    p.input(c)?;
    let cut = p.read(c)?;
    if cut.command != c.id
        || cut.subject != c.subject
        || cut.revision != c.revision
        || cut.observations.len() > 64
    {
        return Err(failure(
            ErrorCode::MismatchedPins,
            "source cut does not match command",
        ));
    }
    let mut kinds = HashSet::new();
    for o in &cut.observations {
        o.original.validate()?;
        if !kinds.insert(std::mem::discriminant(&o.fact)) {
            return Err(failure(
                ErrorCode::ConflictingOriginals,
                "duplicate source fact",
            ));
        }
        p.authenticate(c, o)?;
        if let Fact::Authority(a) = &o.fact {
            a.principal.validate()?;
            a.subject.validate()?;
            match &a.basis {
                AuthorityBasis::Native {
                    declaration,
                    no_assignment,
                } => {
                    declaration.validate()?;
                    no_assignment.validate()?;
                }
                AuthorityBasis::Workflow { current } => {
                    current.validate()?;
                    if current.holder != a.principal {
                        return Err(failure(
                            ErrorCode::Unauthorized,
                            "current authority holder differs",
                        ));
                    }
                }
            }
        }
    }
    Ok(Qualified { cut })
}
