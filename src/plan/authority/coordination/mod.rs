// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Coordination originals share the plan owner chain. A deployment grant
//! names the whole installed set separately from the confirmed releases.
use ix_trace_rs::implements;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{
    Hold, Original,
    journal::{self, Fact, Journal, digest},
};
use crate::{program_registry::ProgramDefinition, program_store::CoordinationSnapshot};

#[implements("FR-055-AC-28")]
pub(crate) fn install_readers(name: &str, operation: &str) -> Result<(), Hold> {
    let mut store =
        crate::program_registry::connect().map_err(|_| Hold::Unverified("operator enrollment"))?;
    let p = crate::program_registry::fetch(&mut store, name).map_err(|_| Hold::Stale)?;
    let active = activation(&p)?;
    let (rows, _) = journal::retained_prefix(&mut store, &p)?;
    let handoff = requires_handoff_codec(&rows);
    let delivery = records(&rows).any(|(_, record)| record.movement.delivery_codec());
    let outcomes = records(&rows).any(|(_, record)| record.movement.outcomes_codec());
    let divergence = records(&rows).any(|(_, r)| {
        matches!(
            r.movement,
            Movement::Divergence(_)
                | Movement::Investigation(_)
                | Movement::InvestigationDeadline { .. }
                | Movement::DivergentChange { .. }
                | Movement::DivergenceDelivery { .. }
        )
    });
    store
        .install_readers(name, p.revision(), |prior, raw| {
            verify_enrollment(name, &active, operation, prior, raw)
                && (!handoff
                    || serde_json::from_str::<Deployment>(raw).is_ok_and(|deployment| {
                        deployment.revoked || deployment.supports(&[HANDOFF_CODEC])
                    }))
                && (!divergence
                    || serde_json::from_str::<Deployment>(raw)
                        .is_ok_and(|d| d.revoked || d.supports(&[divergence::CODEC])))
                && (!delivery
                    || serde_json::from_str::<Deployment>(raw)
                        .is_ok_and(|d| d.revoked || d.supports(&[super::delivery::CODEC])))
                && (!outcomes
                    || serde_json::from_str::<Deployment>(raw)
                        .is_ok_and(|d| d.revoked || d.supports(&[super::outcomes::CODEC])))
        })
        .map_err(|_| Hold::Unverified("operator enrollment"))
}

#[implements("FR-055-AC-28")]
pub(crate) fn installed(raw: &str, roster: &str) -> Option<String> {
    let deployment: Deployment = serde_json::from_str(raw).ok()?;
    let installed: BTreeMap<String, String> = serde_json::from_str(roster).ok()?;
    if !deployment.revoked && (installed.is_empty() || installed != deployment.installed) {
        return None;
    }
    Some(deployment.operator.id)
}
pub(crate) fn first_index() -> String {
    serde_json::to_string(&Index {
        revision: 1,
        heads: BTreeMap::new(),
        claims: BTreeMap::new(),
        epochs: BTreeMap::new(),
    })
    .expect("empty index")
}
fn verify_enrollment(
    name: &str,
    active: &str,
    operation: &str,
    prior: Option<&str>,
    raw: &str,
) -> bool {
    let Ok(candidate) = serde_json::from_str::<Deployment>(raw) else {
        return false;
    };
    if candidate.program != name
        || candidate.activation != active
        || candidate.revision == 0
        || candidate.operator.issuer != "Operator"
        || candidate.operator.id != operation
        || !candidate.operator.valid()
    {
        return false;
    }
    match prior {
        None => candidate.revision == 1,
        Some(old) if old == raw => true,
        Some(old) => serde_json::from_str::<Deployment>(old).is_ok_and(|p| {
            p.program == name
                && p.operator != candidate.operator
                && p.revision.checked_add(1) == Some(candidate.revision)
        }),
    }
}

pub(crate) mod assignment;
pub(crate) mod capacity;
pub(crate) mod control;
pub(super) mod delivery_route;
pub(crate) mod divergence;
pub(crate) mod handoff;
pub(crate) mod ingress;
pub(crate) mod intervention;
pub(crate) mod obligation;
pub(crate) mod observation;
pub(crate) mod pass;
pub(crate) mod protection;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Reader {
    release: String,
    codecs: BTreeSet<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Deployment {
    program: String,
    activation: String,
    revision: u64,
    operator: Original,
    revoked: bool,
    installed: BTreeMap<String, String>,
    confirmed: BTreeMap<String, Reader>,
}

impl Deployment {
    fn supports(&self, codecs: &[&str]) -> bool {
        !self.installed.is_empty()
            && self.installed.len() == self.confirmed.len()
            && self.installed.iter().all(|(id, release)| {
                !id.trim().is_empty()
                    && !release.trim().is_empty()
                    && self.confirmed.get(id).is_some_and(|reader| {
                        reader.release == *release
                            && codecs.iter().all(|codec| reader.codecs.contains(*codec))
                    })
            })
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    revision: u64,
    heads: BTreeMap<String, String>,
    claims: BTreeMap<String, Original>,
    epochs: BTreeMap<String, u64>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Record {
    activation: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    command: Option<(Original, String)>,
    movement: Movement,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Movement {
    Program(Box<ProgramControl>),
    Pass(Box<pass::Move>),
    Protection(protection::Protection),
    Control(control::Move),
    Approval(Vec<super::grant::Grant>),
    Campaign(capacity::Campaign),
    Assessment(Box<capacity::Assessment>),
    Intervention(Box<intervention::Ledger>),
    Assignment(Box<assignment::Move>),
    Transfer {
        source: Box<assignment::Move>,
        successor: Box<assignment::Move>,
        offer: Option<Original>,
        settlement: Original,
    },
    Change(Box<super::change::assignment::Outcome>),
    ChangeRevision(Box<super::change::assignment::Revision>),
    Handoff(Box<handoff::Transition>),
    AdoptionRefused(Box<handoff::AdoptionRefusal>),
    Divergence(Box<divergence::Transition>),
    Delivery {
        record: Box<super::delivery::Record>,
        assignment: Option<Box<assignment::Move>>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        landing: Option<Box<super::delivery::Record>>,
    },
    DeliveryPend(Box<super::delivery::effect::PendingFence>),
    DeliveryHandoff(Box<super::delivery::effect::Handoff>),
    DeliveryOwnerReceipt(Box<super::delivery::OwnerReceipt>),
    Outcome(Box<super::outcomes::Record>),
    Investigation(Box<intervention::Investigation>),
    InvestigationDeadline {
        investigation: Original,
        original: ix_factory_contracts::scope::OriginalEvidence,
    },
    DivergenceDelivery {
        route: Original,
        receipt: ix_factory_contracts::scope::OriginalEvidence,
    },
    DivergentChange {
        change: Box<super::change::assignment::Revision>,
        divergence: Box<divergence::Transition>,
    },
}

const HANDOFF_CODEC: &str = "board.coordination.handoff.v1";

fn requires_handoff_codec(rows: &[journal::Record]) -> bool {
    records(rows).any(|(_, record)| record.movement.handoff_codec())
}

impl Movement {
    fn outcomes_codec(&self) -> bool {
        matches!(self, Self::Outcome(_))
    }

    fn delivery_codec(&self) -> bool {
        matches!(
            self,
            Self::Delivery { .. }
                | Self::DeliveryPend(_)
                | Self::DeliveryHandoff(_)
                | Self::DeliveryOwnerReceipt(_)
        )
    }

    fn handoff_codec(&self) -> bool {
        match self {
            Self::Handoff(_) | Self::AdoptionRefused(_) => true,
            Self::Assignment(m) => m.uses_handoff_codec(),
            Self::Transfer {
                source, successor, ..
            } => source.uses_handoff_codec() || successor.uses_handoff_codec(),
            Self::Change(outcome) => outcome.uses_handoff_codec(),
            Self::ChangeRevision(_) | Self::DivergentChange { .. } => true,
            _ => false,
        }
    }
}

pub(super) fn activation(p: &ProgramDefinition) -> Result<String, Hold> {
    if let Some(lifecycle) = &p.scope().lifecycle {
        return digest(&(p.name(), lifecycle));
    }
    let mut draft = p.scope().clone();
    draft.owner_tip = None;
    digest(&(
        p.name(),
        "Draft",
        draft.to_body().map_err(|_| Hold::Conflict)?,
    ))
}

pub(super) fn change_outcomes(
    rows: &[journal::Record],
) -> impl DoubleEndedIterator<Item = &super::change::assignment::Outcome> {
    records(rows).filter_map(|(_, r)| match &r.movement {
        Movement::Change(m) => Some(m.as_ref()),
        _ => None,
    })
}

pub(super) fn change_revisions(
    rows: &[journal::Record],
) -> impl DoubleEndedIterator<Item = &super::change::assignment::Revision> {
    records(rows).filter_map(|(_, record)| match &record.movement {
        Movement::ChangeRevision(revision) => Some(revision.as_ref()),
        Movement::DivergentChange { change, .. } => Some(change.as_ref()),
        _ => None,
    })
}

#[implements("FR-1593-AC-1", "FR-1593-AC-3")]
pub(super) fn change_with_divergence(
    j: &mut Journal<'_>,
    event: &Original,
    change: super::change::assignment::Revision,
    divergence: divergence::Transition,
) -> Result<(), Hold> {
    commit(
        j,
        event,
        Movement::DivergentChange {
            change: Box::new(change),
            divergence: Box::new(divergence),
        },
    )
}

pub(super) fn change_fact(
    p: &ProgramDefinition,
    outcome: super::change::assignment::Outcome,
) -> Result<Fact, Hold> {
    Ok(Fact::Coordination(Box::new(Record {
        activation: activation(p)?,
        command: None,
        movement: Movement::Change(Box::new(outcome)),
    })))
}

fn records(rows: &[journal::Record]) -> impl DoubleEndedIterator<Item = (&Original, &Record)> {
    rows.iter().filter_map(|r| match &r.fact {
        Fact::Coordination(record) => Some((&r.operation, record.as_ref())),
        _ => None,
    })
}

pub(super) fn outcome_records(
    rows: &[journal::Record],
) -> impl DoubleEndedIterator<Item = &super::outcomes::Record> {
    records(rows).filter_map(|(_, record)| match &record.movement {
        Movement::Outcome(outcome) => Some(outcome.as_ref()),
        _ => None,
    })
}

pub(super) fn require_codec(journal: &mut Journal<'_>, codec: &str) -> Result<(), Hold> {
    let deployment: Deployment = serde_json::from_str(&journal.pin()?.enrollment)
        .map_err(|_| Hold::Unverified("deployment enrollment"))?;
    if deployment.revoked || !deployment.supports(&[codec]) {
        return Err(Hold::Unverified("installed protected peer comparison"));
    }
    Ok(())
}

impl Record {
    pub(super) fn write_port(&self) -> crate::source::operation::Port {
        match &self.movement {
            Movement::Outcome(record) => record.write_port(),
            _ => crate::source::operation::Port::BoardCompareCommit,
        }
    }
}

pub(super) fn append_outcome(
    journal: &mut Journal<'_>,
    operation: &Original,
    outcome: super::outcomes::Record,
) -> Result<(), Hold> {
    commit(journal, operation, Movement::Outcome(Box::new(outcome)))
}

#[implements("FR-055-AC-29")]
pub(super) fn verify_head(
    p: &ProgramDefinition,
    rows: &[journal::Record],
    raw: &CoordinationSnapshot,
) -> Result<(), Hold> {
    let index: Index =
        serde_json::from_str(&raw.index).map_err(|_| Hold::Unverified("custody index"))?;
    let active = activation(p)?;
    let mut head = None;
    for (_, record) in records(rows) {
        if record.activation != active {
            return Err(Hold::Stale);
        }
        head = Some(digest(record)?);
    }
    if index.revision == 0 || index.heads.get(&active) != head.as_ref() {
        return Err(Hold::Conflict);
    }
    assignment::verify_claims(&index, rows)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ProgramControl {
    revision: u64,
    owner: String,
    reason: String,
    source: String,
    action: String,
    dispositions: BTreeMap<String, Original>,
    custody: Option<Original>,
}

impl ProgramControl {
    fn target(&self, phase: &str) -> Result<&'static str, Hold> {
        if self.source != phase
            || self.revision == 0
            || self.owner.trim().is_empty()
            || self.reason.trim().is_empty()
        {
            return Err(Hold::Stale);
        }
        match (phase, self.action.as_str()) {
            ("Active", "pause") => Ok("Paused"),
            ("Paused" | "Completing", "resume") => Ok("Active"),
            ("Active", "complete") => Ok("Completing"),
            ("Draft" | "Validating" | "Active" | "Paused" | "Completing", "retire") => {
                Ok("Retired")
            }
            _ => Err(Hold::Refused("M03 control transition")),
        }
    }
    fn event(&self) -> Result<Original, Hold> {
        journal::key(
            if self.action == "retire" {
                "E025"
            } else {
                "E024"
            },
            self,
        )
    }
}
pub(super) fn program_phase(
    rows: &[journal::Record],
    mut phase: &'static str,
) -> Result<&'static str, Hold> {
    for (id, r) in records(rows) {
        if let Movement::Program(control) = &r.movement {
            if *id != control.event()? {
                return Err(Hold::Conflict);
            }
            phase = control.target(phase)?;
        }
    }
    Ok(phase)
}
pub(crate) fn project_program(
    store: &mut dyn crate::program_store::ProgramStore,
    p: &ProgramDefinition,
    base: &'static str,
) -> Result<&'static str, Hold> {
    Ok(Journal::from_base(store, p, base)?.phase)
}

#[implements("FR-055-AC-19", "FR-054-AC-28", "FR-041-AC-28")]
fn control_program(
    j: &mut Journal<'_>,
    op: &Original,
    request: ProgramControl,
) -> Result<(), Hold> {
    if request.event()? != *op || request.revision != j.program.revision() {
        return Err(Hold::Stale);
    }
    let target = request.target(j.phase)?;
    ingress::require(j, "Operator", &(op, &request))?;
    if target == "Retired" {
        let open = j
            .program
            .scope()
            .plan
            .changes
            .iter()
            .filter(|change| !change.status.ended)
            .map(|change| change.ticket.clone())
            .collect::<BTreeSet<_>>();
        if !request.dispositions.keys().eq(open.iter())
            || request
                .dispositions
                .values()
                .any(|o| !o.valid() || !matches!(o.issuer.as_str(), "E048" | "E076"))
        {
            return Err(Hold::Refused("missing M06 disposition"));
        }
        if !open.is_empty() {
            ingress::require(j, "Case", &(op, &request))?;
        }
        if matches!(j.phase, "Active" | "Paused" | "Completing") {
            if !request
                .custody
                .as_ref()
                .is_some_and(|o| o.valid() && o.issuer == "M49")
            {
                return Err(Hold::Unverified("M49 release"));
            }
            ingress::require(j, "Custody", &(op, &request))?;
            assignment::settled(&j.rows)?;
        }
    } else if request.custody.is_some() || !request.dispositions.is_empty() {
        return Err(Hold::Conflict);
    }
    commit(j, op, Movement::Program(Box::new(request)))?;
    j.phase = target;
    Ok(())
}
impl Record {
    pub(super) fn verify_revision(&self, revision: u64) -> Result<(), Hold> {
        if let Movement::Program(c) = &self.movement
            && c.revision.checked_add(1) != Some(revision)
        {
            return Err(Hold::Conflict);
        }
        Ok(())
    }
    #[implements("FR-055-AC-28")]
    pub(super) fn admit(
        &self,
        p: &ProgramDefinition,
        rows: &[journal::Record],
        raw: &CoordinationSnapshot,
    ) -> Result<String, Hold> {
        let deployment: Deployment = serde_json::from_str(&raw.enrollment)
            .map_err(|_| Hold::Unverified("deployment enrollment"))?;
        let mut index: Index = serde_json::from_str(&raw.index)
            .map_err(|_| Hold::Unverified("shared custody index"))?;
        let required = [
            "program.owner-tip",
            "plan.owner-recorded.board",
            "board.coordination.v1",
        ];
        let handoff_codec = self.movement.handoff_codec() || requires_handoff_codec(rows);
        let delivery_codec = self.movement.delivery_codec()
            || records(rows).any(|(_, record)| record.movement.delivery_codec());
        let outcomes_codec = self.movement.outcomes_codec()
            || records(rows).any(|(_, record)| record.movement.outcomes_codec());
        let divergence_codec = matches!(
            self.movement,
            Movement::Divergence(_)
                | Movement::Investigation(_)
                | Movement::InvestigationDeadline { .. }
                | Movement::DivergentChange { .. }
                | Movement::DivergenceDelivery { .. }
        ) || records(rows).any(|(_, r)| {
            matches!(
                r.movement,
                Movement::Divergence(_)
                    | Movement::Investigation(_)
                    | Movement::InvestigationDeadline { .. }
                    | Movement::DivergentChange { .. }
                    | Movement::DivergenceDelivery { .. }
            )
        });
        if deployment.program != p.name()
            || deployment.activation != activation(p)?
            || deployment.activation != self.activation
            || deployment.revision == 0
            || deployment.revoked
            || !deployment.operator.valid()
            || deployment.operator.issuer != "Operator"
            || !deployment.supports(&required)
            || handoff_codec && !deployment.supports(&[HANDOFF_CODEC])
            || divergence_codec && !deployment.supports(&[divergence::CODEC])
            || delivery_codec && !deployment.supports(&[super::delivery::CODEC])
            || outcomes_codec && !deployment.supports(&[super::outcomes::CODEC])
        {
            return Err(Hold::Unverified("installed coordination readers"));
        }
        verify_head(p, rows, raw)?;
        if let Movement::Assignment(move_record)
        | Movement::Delivery {
            assignment: Some(move_record),
            ..
        } = &self.movement
        {
            move_record.fence(&mut index, rows)?;
        }
        if let Movement::Transfer {
            source, successor, ..
        } = &self.movement
        {
            source.fence(&mut index, rows)?;
            successor.fence(&mut index, rows)?;
        }
        if let Movement::Protection(claim) = &self.movement {
            claim.fence(&mut index, rows)?;
        }
        if let Movement::Campaign(campaign) = &self.movement {
            campaign.fence(&mut index)?;
        }
        index.revision = index.revision.checked_add(1).ok_or(Hold::Stale)?;
        index.heads.insert(self.activation.clone(), digest(self)?);
        serde_json::to_string(&index).map_err(|_| Hold::Conflict)
    }
}

#[implements("FR-055-AC-29")]
fn commit(j: &mut Journal<'_>, operation: &Original, movement: Movement) -> Result<(), Hold> {
    let record = Record {
        activation: activation(&j.program)?,
        command: j.command.clone(),
        movement,
    };
    j.append(
        operation,
        "coordination.v1",
        Fact::Coordination(Box::new(record)),
    )
}

#[cfg(test)]
pub(in crate::plan::authority) fn enrolled()
-> (crate::program_store::MemoryStore, ProgramDefinition) {
    let (mut db, p) = journal::active();
    enroll(&mut db, &p);
    (db, p)
}

#[cfg(test)]
pub(in crate::plan::authority) fn enroll(
    db: &mut crate::program_store::MemoryStore,
    p: &ProgramDefinition,
) {
    let reader = Reader {
        release: "r1".into(),
        codecs: [
            "program.owner-tip",
            "plan.owner-recorded.board",
            "board.coordination.v1",
            divergence::CODEC,
            super::delivery::CODEC,
            super::outcomes::CODEC,
            super::outcomes::METHOD_SCOPE_CODEC,
        ]
        .map(String::from)
        .into(),
    };
    let deployment = Deployment {
        program: p.name().into(),
        activation: activation(&p).unwrap(),
        revision: 1,
        operator: journal::key("Operator", &"deployment").unwrap(),
        revoked: false,
        installed: [("board".into(), reader.release.clone())].into(),
        confirmed: [("board".into(), reader)].into(),
    };
    db.enrollments
        .insert(p.name().into(), serde_json::to_string(&deployment).unwrap());
    db.custody_index = Some(
        serde_json::to_string(&Index {
            revision: 1,
            heads: BTreeMap::new(),
            claims: BTreeMap::new(),
            epochs: BTreeMap::new(),
        })
        .unwrap(),
    );
}
