// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Original source evidence enters through enrolled owner ports.

use ix_factory_contracts::{Validate, identity::QualifiedRef};
use serde::{Deserialize, Serialize};

use super::{Command, Data, Hold, journal::Journal, obligation, one_shot};
use crate::plan::authority::{Original, coordination::ingress};

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Witness {
    /// This owner has signed the exact command evidence and scope.
    record: QualifiedRef,
    /// Exact original attributable fact being evaluated.
    original: QualifiedRef,
    /// Exact scoped subject of the owner's authority.
    subject: QualifiedRef,
    #[serde(default)]
    overdue: Option<SchedulerOverdue>,
}

#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SchedulerOverdue {
    original: ix_factory_contracts::scope::OriginalEvidence,
    period: obligation::Period,
    occurred: ix_factory_contracts::machine::forecast::ClockInstant,
    due_original: ix_factory_contracts::identity::SubjectRevision,
    missing_receipt: QualifiedRef,
}

/// Native handler permission for one scoped owner read or recovery.
#[derive(Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::plan::authority) struct ReadScope {
    pub program: String,
    pub machine: super::Machine,
    pub subject: String,
    pub caller: String,
}

pub(super) fn native_read(journal: &mut Journal<'_>, scope: &ReadScope) -> Result<(), Hold> {
    if journal.program.name() != scope.program || scope.subject.is_empty() {
        return Err(Hold::Conflict);
    }
    ingress::require_delivery(journal, "Relay", scope)?;
    Ok(())
}

pub(super) fn ports(command: &Command) -> &'static [&'static str] {
    use super::{feature, forecast, improvement, obligation, one_shot};
    match &command.data {
        Data::Forecast(event) => match event.as_ref() {
            forecast::Event::Issue(_) => &["Planner", "Declaration"],
            forecast::Event::Item(_) | forecast::Event::ItemUnknown => &["Case"],
            forecast::Event::Mature
            | forecast::Event::MatureUnknown
            | forecast::Event::ForeignMaturity(_) => &["Case", "Declaration"],
            forecast::Event::Void(_) | forecast::Event::VoidUnknown => &["Case", "Declaration"],
            forecast::Event::Horizon(_) => &["Clock"],
            forecast::Event::Interrupted(_)
            | forecast::Event::Replay { .. }
            | forecast::Event::ReadOriginal(_) => &["Reconciliation"],
        },
        Data::Improvement(event) => match event.as_ref() {
            improvement::Event::Propose(_) => &["Declaration"],
            improvement::Event::Apply(_)
            | improvement::Event::MissingBaseline
            | improvement::Event::ApplyRefused => &["Operator", "Capacity", "Declaration"],
            improvement::Event::Samples(_) => &["Capacity"],
            improvement::Event::Verdict(_) => &["Review", "Declaration"],
            improvement::Event::WindowElapsed { .. } => &["Clock"],
            improvement::Event::IssueJudgement(_) => &["Declaration", "Obligation"],
            improvement::Event::ReadJudgement { .. }
            | improvement::Event::Interrupted
            | improvement::Event::ReadOriginal(_) => &["Reconciliation"],
        },
        Data::Obligation(event) => match event.as_ref() {
            obligation::Event::Declare { .. }
            | obligation::Event::StaleDeclaration
            | obligation::Event::UnknownMissPolicy => &["Declaration"],
            obligation::Event::Due { .. } | obligation::Event::Overdue { .. } => &["Clock"],
            obligation::Event::Assign { .. } | obligation::Event::Unstaffed => {
                &["Declaration", "Obligation"]
            }
            obligation::Event::Wait { .. } | obligation::Event::UnregisteredWait => &["Runtime"],
            obligation::Event::Accept(_)
            | obligation::Event::UnverifiedAcceptance
            | obligation::Event::Return { .. } => &["Review", "Obligation"],
            obligation::Event::Close { .. } | obligation::Event::Lapse { .. } => {
                &["Obligation", "Custody"]
            }
            obligation::Event::Retire {
                binding: ix_factory_contracts::machine::obligation::Principal::Runtime { .. },
                ..
            } => &["Runtime", "Custody"],
            obligation::Event::Retire { .. } => &["Obligation", "Custody"],
            obligation::Event::ReadOriginal(_) | obligation::Event::Late(_) => &["Reconciliation"],
            obligation::Event::Waive(_) => &["Operator", "Custody"],
            obligation::Event::Assessment(_) => &["Review"],
            obligation::Event::OneShot(event) => {
                match (&event.command, event.request.method.is_some()) {
                    (one_shot::Command::Admit { .. }, true) => {
                        &["Clock", "Declaration", "Obligation"]
                    }
                    (one_shot::Command::RetireUnadmitted, true) => &["Obligation"],
                    (one_shot::Command::Admit { .. }, false) => {
                        &["Clock", "Declaration", "Obligation"]
                    }
                    (one_shot::Command::Cancel { .. }, _) => &["Operator", "Custody", "Clock"],
                    (one_shot::Command::Deadline { .. }, _) => &["Clock", "Obligation"],
                    (one_shot::Command::Read { .. }, _) => &["Obligation"],
                    _ => &["Obligation", "Custody"],
                }
            }
            _ => &["Obligation"],
        },
        Data::Feature(event) => match event.as_ref() {
            feature::Event::Found(_) | feature::Event::Rework { .. } => &["Planner", "Tracker"],
            feature::Event::Delivered { .. } | feature::Event::Cancelled { .. } => {
                &["Tracker", "Delivery", "Case"]
            }
            feature::Event::Prepare { .. } => &["Delivery", "Declaration"],
            feature::Event::Duty(_)
            | feature::Event::Waive { .. }
            | feature::Event::SettleClock { .. } => &["Obligation"],
            feature::Event::Arm(_) | feature::Event::Due { .. } => &["Obligation", "Clock"],
            feature::Event::Open(_)
            | feature::Event::Evidence { .. }
            | feature::Event::Check { .. } => &["Review"],
            feature::Event::CloseAccepted { .. } | feature::Event::CloseRejected { .. } => {
                &["Operator", "Review"]
            }
        },
    }
}

pub(super) fn owner_read(
    journal: &mut Journal<'_>,
    command: &Command,
) -> Result<Vec<Original>, Hold> {
    let mut evidence = Vec::new();
    for owner in ports(command) {
        let witness: Witness = ingress::attestation(journal, owner, command)?;
        if witness.record.validate().is_err()
            || witness.record.issuer != *owner
            || witness.subject != command.subject
            || witness.original != command.original.source.subject
        {
            return Err(Hold::Unverified(owner));
        }
        if *owner == "Clock"
            && let Data::Obligation(event) = &command.data
            && let obligation::Event::Overdue { period, at, .. } = event.as_ref()
            && witness.overdue.as_ref().is_none_or(|readback| {
                readback.original != command.original
                    || &readback.period != period
                    || &readback.occurred != at
                    || readback.due_original.subject.kind != "E244"
                    || readback.due_original.validate().is_err()
                    || readback.missing_receipt.validate().is_err()
            })
        {
            return Err(Hold::Unverified(
                "original Scheduler E248 projection and due fence",
            ));
        }
        evidence.push(ingress::require_delivery(journal, owner, command)?);
    }
    Ok(evidence)
}

pub(super) fn due_original(
    journal: &mut Journal<'_>,
    command: &Command,
) -> Result<ix_factory_contracts::identity::SubjectRevision, Hold> {
    let witness: Witness = ingress::attestation(journal, "Clock", command)?;
    witness
        .overdue
        .map(|readback| readback.due_original)
        .ok_or(Hold::Unverified("independent E248 due original"))
}

pub(in crate::plan::authority) fn publication(owner: &str, command: &Command) -> bool {
    ports(command).contains(&owner)
        || owner == "Methods"
            && matches!(&command.data,
        Data::Obligation(event) if matches!(event.as_ref(),
            obligation::Event::OneShot(event) if event.request.method.is_some()
                && matches!(event.command, one_shot::Command::Admit { .. } | one_shot::Command::RetireUnadmitted)))
        || owner == "Declaration"
            && matches!(&command.data, Data::Obligation(event)
                if matches!(event.as_ref(), obligation::Event::Close { .. } | obligation::Event::Waive(_)))
}
