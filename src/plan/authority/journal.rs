// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! A single ProgramStore compare seals the original, its program head and any
//! companion facts. Only the owner codecs can construct these operations.
use super::*;
use crate::{
    factory::{
        event::{Event, NewEvent, OwnerOriginal, OwnerRecorded, Payload},
        log::candidate,
        model::{ProgramId, Subject, Timestamp},
        stream::{Candidate, EventBatch},
    },
    program_registry::{ProgramDefinition, fetch, lifecycle},
    program_review::ProgramScope,
    program_store::ProgramStore,
};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) enum Fact {
    Intake(intake::Record),
    Plan(governing::Record),
    Grant(grant::Record),
    Change(change::Record),
    Coordination(Box<coordination::Record>),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Record {
    previous: Option<String>,
    pub(super) operation: Original,
    pub(super) stage: String,
    pub(super) fact: Fact,
}

pub(super) fn digest(value: &impl Serialize) -> Result<String, Hold> {
    let bytes = serde_json::to_vec(value).map_err(|_| Hold::Conflict)?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}
pub(super) fn key(issuer: &str, value: &impl Serialize) -> Result<Original, Hold> {
    Ok(Original {
        issuer: issuer.into(),
        id: digest(value)?,
    })
}
impl Record {
    fn id(&self, program: &str) -> Result<String, Hold> {
        Ok(format!(
            "Board:{}:{}",
            self.stage,
            digest(&(program, &self.operation))?
        ))
    }
    fn tip(&self, program: &str, revision: u64) -> Result<String, Hold> {
        digest(&(program, revision, self))
    }
}

pub(super) struct Journal<'a> {
    store: &'a mut dyn ProgramStore,
    pub(super) program: ProgramDefinition,
    pub(super) rows: Vec<Record>,
    pub(super) length: usize,
    prefix: Vec<String>,
    pub(super) phase: &'static str,
    pub(super) command: Option<(Original, String)>,
    pub(super) valid_until: Option<i64>,
    pinned: Option<crate::program_store::CoordinationSnapshot>,
}

pub(super) fn owner_event(
    program: &str,
    revision: u64,
    issuer: &str,
    id: &str,
    original: OwnerOriginal,
) -> Result<Candidate, Hold> {
    let now = Timestamp::from_millis(crate::work_scope::now_ms()).map_err(|_| Hold::Stale)?;
    let subject = Subject::Program(ProgramId::new(program).map_err(|_| Hold::Stale)?);
    let fact = NewEvent::exact(
        id,
        now,
        subject,
        Payload::PlanOwnerRecorded(Box::new(OwnerRecorded {
            revision,
            issuer: issuer.into(),
            original,
        })),
    )
    .map_err(|_| Hold::Conflict)?;
    candidate(&fact, now).map_err(|_| Hold::Conflict)
}

/// Recover the authenticated owner prefix without consulting the installed
/// reader roster. Enrollment needs this while the proposed roster differs
/// from the installed grant.
pub(super) fn retained_prefix(
    store: &mut dyn ProgramStore,
    program: &ProgramDefinition,
) -> Result<(Vec<Record>, Vec<String>), Hold> {
    let name = program.name();
    let lines = store
        .event_lines(name)
        .map_err(|_| Hold::Unverified("program stream"))?;
    let mut tip = None;
    let mut last = 0;
    let mut ids = std::collections::BTreeSet::new();
    let mut rows = Vec::new();
    for line in &lines {
        let event = Event::parse(line).map_err(|_| Hold::Conflict)?;
        let Payload::PlanOwnerRecorded(owner) = &event.payload else {
            continue;
        };
        let OwnerOriginal::Board(record) = &owner.original else {
            continue;
        };
        if owner.issuer != "Board"
            || event.subject != Subject::Program(ProgramId::new(name).map_err(|_| Hold::Stale)?)
            || !record.operation.valid()
            || owner.revision <= last
            || owner.revision > program.revision()
            || record.previous != tip
            || event.id.as_str() != format!("plan:{}", record.id(name)?)
            || !ids.insert(event.id.as_str().to_owned())
        {
            return Err(Hold::Conflict);
        }
        if let Fact::Coordination(record) = &record.fact {
            record.verify_revision(owner.revision)?;
        }
        tip = Some(record.tip(name, owner.revision)?);
        last = owner.revision;
        rows.push((**record).clone());
    }
    if tip != program.scope().owner_tip {
        return Err(Hold::Unverified("original operation chain"));
    }
    Ok((rows, lines))
}

impl<'a> Journal<'a> {
    pub(super) fn verify_terminal(
        &mut self,
        read: &satisfaction::store::TerminalRead,
    ) -> Result<(), Hold> {
        satisfaction::store::verify_terminal(self.store, &self.program, read)
    }
    pub(super) fn open(
        store: &'a mut dyn ProgramStore,
        p: &ProgramDefinition,
    ) -> Result<Self, Hold> {
        let journal = Self::recover(store, p)?;
        if journal.phase != "Active" {
            return Err(Hold::Refused("active program required"));
        }
        Ok(journal)
    }
    pub(super) fn recover(
        store: &'a mut dyn ProgramStore,
        p: &ProgramDefinition,
    ) -> Result<Self, Hold> {
        let base = lifecycle::base_phase(store, p)
            .map_err(|_| Hold::Unverified("M03 original activation"))?;
        Self::from_base(store, p, base)
    }
    pub(super) fn from_base(
        store: &'a mut dyn ProgramStore,
        p: &ProgramDefinition,
        base: &'static str,
    ) -> Result<Self, Hold> {
        let mut journal = Self {
            phase: base,
            store,
            program: p.clone(),
            rows: Vec::new(),
            length: 0,
            prefix: Vec::new(),
            pinned: None,
            command: None,
            valid_until: None,
        };
        journal.read()?;
        journal.phase = coordination::program_phase(&journal.rows, base)?;
        Ok(journal)
    }
    #[implements("FR-055-AC-29")]
    fn read(&mut self) -> Result<(), Hold> {
        let name = self.program.name();
        let (rows, lines) = retained_prefix(self.store, &self.program)?;
        if rows.iter().any(|r| matches!(r.fact, Fact::Coordination(_))) {
            let snapshot = self
                .store
                .coordination_snapshot(name)
                .map_err(|_| Hold::Unverified("custody readback"))?;
            coordination::verify_head(&self.program, &rows, &snapshot)?;
        }
        self.length = lines.len();
        self.prefix = lines;
        self.rows = rows;
        Ok(())
    }
    #[implements("FR-055-AC-28")]
    pub(super) fn pin(&mut self) -> Result<&crate::program_store::CoordinationSnapshot, Hold> {
        if self.pinned.is_none() {
            self.pinned = Some(
                self.store
                    .coordination_snapshot(self.program.name())
                    .map_err(|_| Hold::Unverified("operator deployment and custody"))?,
            );
        }
        self.pinned.as_ref().ok_or(Hold::Stale)
    }

    /// Require new source reservations for a subsequent compare at the advanced revision.
    pub(super) fn refresh_sources(&mut self) {
        self.pinned = None;
        self.valid_until = None;
    }
    pub(super) fn get(&self, op: &Original, stage: &str) -> Option<&Fact> {
        self.rows
            .iter()
            .find(|r| r.operation == *op && r.stage == stage)
            .map(|r| &r.fact)
    }

    pub(super) fn position(&self, operation: &Original) -> Result<u64, Hold> {
        let record = self
            .rows
            .iter()
            .find(|row| &row.operation == operation)
            .ok_or(Hold::Unverified("retained owner operation"))?;
        let id = format!("plan:{}", record.id(self.program.name())?);
        for (position, line) in self.prefix.iter().enumerate() {
            if Event::parse(line).map_err(|_| Hold::Conflict)?.id.as_str() == id {
                return u64::try_from(position).map_err(|_| Hold::Stale);
            }
        }
        Err(Hold::Unverified("original owner stream position"))
    }
    pub(super) fn append(&mut self, op: &Original, stage: &str, fact: Fact) -> Result<(), Hold> {
        self.commit(op, stage, fact, |_, _| Ok(vec![]))
    }
    #[implements("FR-055-AC-29", "FR-1584-AC-9")]
    pub(super) fn commit(
        &mut self,
        op: &Original,
        stage: &str,
        fact: Fact,
        companions: impl FnOnce(&mut ProgramScope, u64) -> Result<Vec<Candidate>, Hold>,
    ) -> Result<(), Hold> {
        if !op.valid() {
            return Err(Hold::Unverified("original operation"));
        }
        if let Some(prior) = self.get(op, stage) {
            return if prior == &fact {
                Ok(())
            } else {
                Err(Hold::Conflict)
            };
        }
        let fence = if let Fact::Coordination(record) = &fact {
            let snapshot = self.pin()?.clone();
            let index = record.admit(&self.program, &self.rows, &snapshot)?;
            Some((snapshot, index))
        } else if self.valid_until.is_some() {
            let snapshot = self.pin()?.clone();
            coordination::verify_head(&self.program, &self.rows, &snapshot)?;
            Some((snapshot.clone(), snapshot.index))
        } else {
            None
        };
        let port = match &fact {
            Fact::Coordination(record) => record.write_port(),
            _ => crate::source::operation::Port::BoardCompareCommit,
        };
        let p = &self.program;
        if fence.is_none() && p.scope().owner_tip.is_none() {
            let readers = self.store.confirmed_readers(p.name());
            if !["program.owner-tip", "plan.owner-recorded.board"]
                .iter()
                .all(|name| readers.contains(name))
            {
                return Err(Hold::Unverified(
                    "program.owner-tip and plan.owner-recorded.board readers",
                ));
            }
        }
        let next = p.revision().checked_add(1).ok_or(Hold::Stale)?;
        let mut scope = p.scope().clone();
        let record = Record {
            previous: scope.owner_tip.clone(),
            operation: op.clone(),
            stage: stage.into(),
            fact: fact.clone(),
        };
        let mut events = companions(&mut scope, next)?;
        scope.owner_tip = Some(record.tip(p.name(), next)?);
        events.push(owner_event(
            p.name(),
            next,
            "Board",
            &record.id(p.name())?,
            OwnerOriginal::Board(Box::new(record)),
        )?);
        let batch = EventBatch {
            events,
            read_len: Some(self.length),
        };
        let body = scope.to_body().map_err(|_| Hold::Conflict)?;
        let write = if let Some((snapshot, index)) = &fence {
            self.store
                .put_coordination(&crate::program_store::CoordinationWrite {
                    name: p.name(),
                    revision: p.revision(),
                    body: &body,
                    batch: &batch,
                    prefix: &self.prefix,
                    snapshot,
                    next_index: index,
                    valid_until: self.valid_until,
                    port,
                })
        } else {
            self.store
                .put_with_events(p.name(), Some(p.revision()), &body, "Board", &batch)
        };
        let read =
            fetch(self.store, p.name()).map_err(|_| Hold::Unverified("owner commit readback"))?;
        // A competing writer may already have advanced the tip after a
        // lost reply. The exact batch and every subsequent link must agree.
        let advanced = fence.is_some()
            && read.revision() > next
            && coordination::activation(&read)? == coordination::activation(p)?;
        if !advanced && !program::same(&read, &ProgramDefinition::new(next, scope)) {
            return Err(if write.is_err() {
                Hold::Stale
            } else {
                Hold::Conflict
            });
        }
        let lines = self
            .store
            .event_lines(p.name())
            .map_err(|_| Hold::Unverified("retained originals"))?;
        for (i, row) in batch.events.iter().enumerate() {
            if lines.get(self.length + i) != Some(&row.line) {
                return Err(if write.is_err() {
                    Hold::Stale
                } else {
                    Hold::Conflict
                });
            }
        }
        if let Some((mut snapshot, index)) = fence {
            snapshot.index = index;
            self.pinned = Some(snapshot);
        }
        self.program = read;
        self.read()?;
        if self.get(op, stage) != Some(&fact) {
            return Err(Hold::Conflict);
        }
        Ok(())
    }
}

/// The live adapter has no authority until a later machine supplies its port.
pub(crate) struct Unavailable;

#[cfg(test)]
pub(super) fn active() -> (crate::program_store::MemoryStore, ProgramDefinition) {
    let (mut db, p) = crate::program_registry::lifecycle::test_active();
    db.readers = vec!["program.owner-tip", "plan.owner-recorded.board"];
    (db, p)
}
