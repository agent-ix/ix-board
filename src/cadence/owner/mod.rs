// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Durable M57/M64/M74 owner execution; unbound source ports grant no authority.
pub mod ports;
pub mod store;
#[cfg(test)]
mod tests;
mod transition;

pub use ix_factory_contracts::operations::*;
use ix_factory_contracts::{
    Validate,
    error::{ContractError, ErrorCode},
    identity::QualifiedRef,
};
use ix_trace_rs::implements;
use sha2::{Digest, Sha256};

/// Compiled accepted model content, independent of KB files or installed policy.
#[implements("FR-1693-AC-1", "FR-1695-AC-1", "FR-1628-AC-1")]
pub fn model(machine: Machine) -> String {
    let bytes: &[u8] = match machine {
        Machine::Cadence => {
            include_bytes!("../../../spec/machines/M57-cadence-and-scheduled-execution.md")
        }
        Machine::Measurement => {
            include_bytes!("../../../spec/machines/M64-measurement-and-publishing.md")
        }
        Machine::Release => include_bytes!("../../../spec/machines/machine_m74.md"),
    };
    format!("{:x}", Sha256::digest(bytes))
}
/// Exact machine selected by a closed input payload.
pub fn machine(action: &Action) -> Machine {
    match action {
        Action::Cadence(_) => Machine::Cadence,
        Action::Measurement(_) => Machine::Measurement,
        Action::Release(_) => Machine::Release,
    }
}
pub(crate) fn failure(code: ErrorCode, message: &'static str) -> ContractError {
    ContractError::new(code, message)
}
pub(crate) fn refused(r: Refusal) -> ContractError {
    failure(
        match r {
            Refusal::UnknownEvidence => ErrorCode::Unavailable,
            Refusal::Conflict => ErrorCode::ConflictingOriginals,
            Refusal::StaleRevision => ErrorCode::MismatchedPins,
            _ => ErrorCode::Unauthorized,
        },
        "owner transition refused",
    )
    .with_context("reason", r.as_str())
}
pub(crate) struct Qualified {
    cut: Readback,
}
impl Qualified {
    pub(crate) fn fact<T>(&self, f: impl Fn(&Fact) -> Option<&T>) -> Result<&T, Refusal> {
        self.cut
            .observations
            .iter()
            .find_map(|o| f(&o.fact))
            .ok_or(Refusal::UnknownEvidence)
    }
    pub(crate) fn authority(&self, c: &Command, cap: Capability) -> Result<&Authority, Refusal> {
        let a = self.fact(|f| {
            if let Fact::Authority(v) = f {
                Some(v)
            } else {
                None
            }
        })?;
        if a.principal != c.actor || a.subject != c.subject || a.revision != c.revision {
            return Err(Refusal::WrongScope);
        }
        if !a.capabilities.contains(&cap) {
            return Err(Refusal::Unauthorized);
        }
        Ok(a)
    }
    pub(crate) fn native(&self, c: &Command, cap: Capability) -> Result<&Authority, Refusal> {
        let a = self.authority(c, cap)?;
        if !matches!(a.basis, AuthorityBasis::Native { .. }) {
            return Err(Refusal::Unauthorized);
        }
        Ok(a)
    }
    pub(crate) fn evidence(&self) -> Vec<ix_factory_contracts::scope::OriginalEvidence> {
        self.cut
            .observations
            .iter()
            .map(|o| o.original.clone())
            .collect()
    }
}
#[implements("FR-1693-AC-3", "FR-1695-AC-3", "FR-1628-AC-7")]
pub(crate) fn same_clock(original: &Clock, read: &Clock) -> bool {
    original.owner == read.owner
        && original.domain == read.domain
        && original.instance == read.instance
        && original.policy == read.policy
        && original.arming == read.arming
        && original.deadline == read.deadline
}
#[implements("FR-1693-AC-1", "FR-1628-AC-7")]
pub(crate) fn clock_valid(c: &Clock) -> bool {
    c.owner.validate().is_ok()
        && c.instance.validate().is_ok()
        && c.policy.validate().is_ok()
        && c.arming.validate().is_ok()
        && !c.domain.trim().is_empty()
        && c.deadline > 0
}
#[implements("FR-1693-AC-2", "FR-1695-AC-4", "FR-1628-AC-6")]
pub(crate) fn output(
    c: &Command,
    q: &Qualified,
    row: u16,
    next: Option<Record>,
    refusal: Option<Refusal>,
    events: &[&str],
    effects: Vec<Effect>,
) -> Result<Decision, Refusal> {
    let prefix = match machine(&c.action) {
        Machine::Cadence => "M57",
        Machine::Measurement => "M64",
        Machine::Release => "M74",
    };
    let revision = if next.is_some() {
        c.revision.checked_add(1).ok_or(Refusal::Conflict)?
    } else {
        c.revision
    };
    let publications = events
        .iter()
        .map(|kind| {
            Ok(Publication {
                id: QualifiedRef {
                    issuer: "Board".into(),
                    kind: "owner-outbox".into(),
                    issued_id: format!("{}:{kind}", c.id.issued_id),
                },
                kind: (*kind).into(),
                cause: c.id.clone(),
                subject: c.subject.clone(),
                record: next.clone().ok_or(Refusal::WrongPhase)?,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(Decision {
        row: format!("{prefix}-T{row:02}"),
        model: c.model.clone(),
        revision,
        next,
        refusal,
        publications,
        effects,
        evidence: q.evidence(),
    })
}
