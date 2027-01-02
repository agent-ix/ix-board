// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Authenticated owner seams. No constructor, decoder or failed port grants authority.
use super::*;
use ix_factory_contracts::{
    Validate,
    error::{ContractError, ErrorCode},
    permission::*,
};
use ix_trace_rs::implements;
use std::collections::BTreeSet;

/// Owning adapters must obtain authenticated originals and decode the named facts from them.
/// Implementations cannot use caller fields or transport acknowledgement as owner evidence.
pub trait Owners {
    /// Read an exact source cut under the original command's scope and before revision.
    fn read(&mut self, command: &Command) -> Result<Readback, ContractError>;
    /// Authenticate and compare this exact owner original to its decoded factual values.
    fn authenticate(
        &mut self,
        source: &SourceFact,
        readback: &Readback,
    ) -> Result<(), ContractError>;
    /// Resolve actual enrolled native affected domain. None is verified non-enrollment.
    fn domain(&mut self, record: &Record) -> Result<Option<SourcePermissionDomain>, ContractError>;
    /// Register an actual original member at the native owner.
    fn register(&mut self, request: &SourcePermissionRegistration) -> Result<(), ContractError>;
    /// Read/authenticate the original native registration CAS, never a newly inferred grant.
    fn registration(
        &mut self,
        request: &ReadOriginalPermissionDisposition,
    ) -> Result<OriginalPermissionDisposition, ContractError>;
    /// Pend the actual native-resolved affected group before local invalidity takes effect.
    fn pend(&mut self, request: &PendSourcePermissionDomain) -> Result<(), ContractError>;
    /// Independently read and authenticate the original native group CAS and membership.
    fn original_pend(
        &mut self,
        request: &ReadOriginalGroupPermissionDisposition,
    ) -> Result<OriginalGroupPermissionDisposition, ContractError>;
}
/// Installed default for later owner interfaces; no inferred live identity or permission.
pub struct Closed;
fn unavailable() -> ContractError {
    ContractError::new(
        ErrorCode::UnsupportedBoundary,
        "qualified review owner interface is not installed",
    )
}
impl Owners for Closed {
    fn read(&mut self, _: &Command) -> Result<Readback, ContractError> {
        Err(unavailable())
    }
    fn authenticate(&mut self, _: &SourceFact, _: &Readback) -> Result<(), ContractError> {
        Err(unavailable())
    }
    fn domain(&mut self, _: &Record) -> Result<Option<SourcePermissionDomain>, ContractError> {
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
#[implements("FR-1685-AC-2", "FR-1686-AC-2")]
fn required(f: &Facts) -> BTreeSet<Source> {
    let mut s = BTreeSet::new();
    if f.methods.is_some() {
        s.insert(Source::Methods);
    }
    if f.actor.is_some() {
        s.insert(Source::Assignment);
    }
    if f.subject.is_some() {
        s.insert(Source::Subject);
    }
    if f.design.is_some() {
        s.insert(Source::Design);
    }
    if f.rule_unchanged.is_some() || f.rule_reviewer.is_some() {
        s.insert(Source::RuleAttestation);
    }
    if f.native.is_some() {
        s.insert(Source::Native);
    }
    if f.posting.is_some() || f.custody.is_some() {
        s.insert(Source::Posting);
    }
    if f.inventory.is_some() {
        s.insert(Source::Inventory);
    }
    if f.retirement.is_some() || f.retirement_kind.is_some() || f.supersession_disposition.is_some()
    {
        s.insert(Source::Retirement);
    }
    if f.proposal.is_some() {
        s.insert(Source::Proposal);
    }
    if f.head.is_some() || f.correction.is_some() {
        s.insert(Source::Candidate);
    }
    if f.tests.is_some() || f.test_head.is_some() {
        s.insert(Source::Tests);
    }
    if f.linked_work.is_some() {
        s.insert(Source::LinkedWork);
    }
    if f.prior.is_some() {
        s.insert(Source::PriorReview);
    }
    s
}
#[implements("FR-1685-AC-2", "FR-1686-AC-2")]
pub(super) fn qualify(c: &Command, p: &mut impl Owners) -> Result<Qualified, ContractError> {
    c.validate()?;
    chrono::DateTime::parse_from_rfc3339(&c.occurred_at).map_err(|_| {
        ContractError::new(ErrorCode::InvalidInput, "invalid original occurrence time")
    })?;
    let r = p.read(c)?;
    if r.sources.len() > 32 {
        return Err(ContractError::new(
            ErrorCode::InvalidInput,
            "too many review evidence owners",
        ));
    }
    if r.scope != c.scope || r.revision != c.revision {
        return Err(ContractError::new(
            ErrorCode::MismatchedPins,
            "owner cut is stale or outside the command",
        ));
    }
    let mut found = BTreeSet::new();
    for s in &r.sources {
        s.original.validate()?;
        if !found.insert(s.owner) {
            return Err(ContractError::new(
                ErrorCode::ConflictingOriginals,
                "duplicate fact owner",
            ));
        }
        p.authenticate(s, &r)?;
    }
    if !required(&r.facts).is_subset(&found) {
        return Err(ContractError::new(
            ErrorCode::Unauthorized,
            "a populated fact lacks its authenticated owner",
        ));
    }
    if let Some(subject) = &r.facts.subject {
        subject.validate()?;
    }
    if let Some(a) = &r.facts.actor {
        a.principal.validate()?;
        a.assignment.validate()?;
        a.generation.validate()?;
    }
    if let Some(posting) = &r.facts.posting {
        posting.scope.validate()?;
        posting.intent.validate()?;
        posting.operation.validate()?;
        posting.attempt.validate()?;
        posting.key.validate()?;
        posting.generation.validate()?;
        posting.reviewer.validate()?;
        if posting.findings.len() > 256 {
            return Err(ContractError::new(
                ErrorCode::InvalidInput,
                "finding inventory exceeds its bound",
            ));
        }
        for finding in &posting.findings {
            finding.validate()?;
        }
        for original in posting.record.iter().chain(&posting.dispatch) {
            original.validate()?;
        }
    }
    if let Some(inventory) = &r.facts.inventory {
        if inventory.findings.len() > 256 || inventory.carried.len() > 256 {
            return Err(ContractError::new(
                ErrorCode::InvalidInput,
                "finding projection exceeds its bound",
            ));
        }
        for (id, _) in &inventory.findings {
            id.validate()?;
        }
        for carry in &inventory.carried {
            carry.finding.validate()?;
            carry.original.validate()?;
        }
    }
    if let Some(proposal) = &r.facts.proposal {
        proposal.validate()?;
    }
    for original in r.facts.retirement.iter().chain(&r.facts.correction) {
        original.validate()?;
    }
    if let Some(tests) = &r.facts.tests {
        for test in tests {
            test.validate()?;
        }
    }
    for head in r.facts.head.iter().chain(&r.facts.test_head) {
        if !ix_factory_contracts::review::head(head) {
            return Err(ContractError::new(
                ErrorCode::InvalidInput,
                "invalid exact evidence head",
            ));
        }
    }
    Ok(Qualified {
        facts: r.facts,
        evidence: r.sources.iter().map(|s| s.original.clone()).collect(),
        sources: r.sources,
    })
}

/// M31 is the only publication authority. An unavailable binding performs no provider call.
pub(crate) fn publication_unavailable() -> super::super::ReviewError {
    super::super::ReviewError::new(
        super::super::Code::Tracker,
        "M45/M46 publication requires the original authorized M31 owner operation; qualified adapter unavailable",
    )
}

/// Current operating consumers hold until the exact owner interface is installed.
#[implements("FR-1685-AC-7")]
pub(crate) fn require_current_owner() -> Result<(), ContractError> {
    Err(unavailable())
}
