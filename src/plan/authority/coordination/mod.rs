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
    store
        .install_readers(name, p.revision(), |prior, raw| {
            verify_enrollment(name, &active, operation, prior, raw)
        })
        .map_err(|_| Hold::Unverified("operator enrollment"))
}

#[implements("FR-055-AC-28")]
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

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Index {
    revision: u64,
    heads: BTreeMap<String, String>,
    claims: BTreeMap<String, Original>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Record {
    activation: String,
    movement: Movement,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
enum Movement {
    Pass(Box<pass::Move>),
    Protection(protection::Protection),
    Control(control::Move),
    Campaign(capacity::Campaign),
    Intervention(Box<intervention::Ledger>),
    Assignment(Box<assignment::Move>),
    Change(Box<super::change::assignment::Outcome>),
}

pub(super) fn activation(p: &ProgramDefinition) -> Result<String, Hold> {
    digest(&(
        p.name(),
        p.scope()
            .lifecycle
            .as_ref()
            .ok_or(Hold::Unverified("M03 activation"))?,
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

pub(super) fn change_fact(
    p: &ProgramDefinition,
    outcome: super::change::assignment::Outcome,
) -> Result<Fact, Hold> {
    Ok(Fact::Coordination(Box::new(Record {
        activation: activation(p)?,
        movement: Movement::Change(Box::new(outcome)),
    })))
}

fn records(rows: &[journal::Record]) -> impl DoubleEndedIterator<Item = (&Original, &Record)> {
    rows.iter().filter_map(|r| match &r.fact {
        Fact::Coordination(record) => Some((&r.operation, record.as_ref())),
        _ => None,
    })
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

impl Record {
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
        if deployment.program != p.name()
            || deployment.activation != activation(p)?
            || deployment.activation != self.activation
            || deployment.revision == 0
            || deployment.revoked
            || !deployment.operator.valid()
            || deployment.operator.issuer != "Operator"
            || deployment.installed.is_empty()
            || deployment.installed.len() != deployment.confirmed.len()
            || deployment.installed.iter().any(|(id, release)| {
                id.trim().is_empty()
                    || release.trim().is_empty()
                    || deployment.confirmed.get(id).is_none_or(|reader| {
                        reader.release != *release
                            || required.iter().any(|codec| !reader.codecs.contains(*codec))
                    })
            })
        {
            return Err(Hold::Unverified("installed coordination readers"));
        }
        verify_head(p, rows, raw)?;
        if let Movement::Assignment(move_record) = &self.movement {
            move_record.fence(&mut index, rows)?;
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
        movement,
    };
    j.append(
        operation,
        "coordination.v1",
        Fact::Coordination(Box::new(record)),
    )
}

#[cfg(test)]
fn enrolled() -> (crate::program_store::MemoryStore, ProgramDefinition) {
    let (mut db, p) = journal::active();
    enroll(&mut db, &p);
    (db, p)
}

#[cfg(test)]
fn enroll(db: &mut crate::program_store::MemoryStore, p: &ProgramDefinition) {
    let reader = Reader {
        release: "r1".into(),
        codecs: [
            "program.owner-tip",
            "plan.owner-recorded.board",
            "board.coordination.v1",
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
        })
        .unwrap(),
    );
}
