// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M56. A short writer elects one collector. Joined supervisors never launch
//! a worker or take reminder custody. Each immutable result has its own key.
use ix_trace_rs::implements;
use super::*;
use crate::coordinator::now_ms;
use std::{collections::BTreeSet, time::Instant};

pub(super) const SCHEMA:&str="CREATE TABLE IF NOT EXISTS guard_collections(
    generation TEXT PRIMARY KEY, coordinator TEXT NOT NULL, program TEXT NOT NULL,
    revision TEXT NOT NULL, kind TEXT NOT NULL, started INTEGER NOT NULL, deadline INTEGER NOT NULL,
    collecting INTEGER NOT NULL DEFAULT 0, sealed TEXT, result TEXT, decision TEXT,
    CHECK (decision IS NULL OR decision IN ('published','older','failed')),
    CHECK (result IS NULL OR sealed IS NOT NULL));
    CREATE INDEX IF NOT EXISTS guard_open ON guard_collections(coordinator,program,revision,kind,deadline)
    WHERE decision IS NULL;";

#[derive(Debug, PartialEq, Eq)]
pub(in crate::coordinator) enum Collection {
    Start(String),
    Join(String),
}

impl Store {
    #[implements("FR-054-AC-29")]
    pub(in crate::coordinator) fn is_published(&self, report: &Report) -> Result<bool, GuardError> {
        let body = serde_json::to_string(report).map_err(error)?;
        self.0.query_row("SELECT EXISTS(SELECT 1 FROM guard_collections WHERE generation=?1 AND program=?2 AND coordinator=?3 AND revision=?4 AND sealed IS NOT NULL AND result=?5 AND decision='published')",params![report.generation,report.program,report.coordinator,report.scope_revision,body],|row|row.get(0)).map_err(error)
    }
    #[implements("FR-054-AC-8")]
    pub(in crate::coordinator) fn collection(
        &mut self,
        entry: &Program,
        program: &str,
        kind: &str,
        timeout: Duration,
    ) -> Result<Collection, GuardError> {
        let started = now_ms();
        let deadline = started
            .checked_add(i64::try_from(timeout.as_millis()).map_err(error)?)
            .ok_or_else(|| error("observation deadline overflow"))?;
        let revision = entry.scope.report_revision();
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        let now = now_ms();
        if now < started || now >= deadline {
            return Err(error("collection deadline elapsed"));
        }
        tx.execute("UPDATE guard_collections SET decision='failed' WHERE decision IS NULL AND deadline<=?1",[now]).map_err(error)?;
        let compatible:Option<String>=tx.query_row("SELECT generation FROM guard_collections WHERE coordinator=?1 AND program=?2 AND revision=?3 AND kind=?4 AND started<=?5 AND deadline>?5 AND deadline<=?6 AND sealed IS NULL AND decision IS NULL ORDER BY deadline,generation LIMIT 1",
            params![entry.coordinator,program,revision,kind,now,deadline],|row|row.get(0)).optional().map_err(error)?;
        if let Some(generation) = compatible {
            tx.commit().map_err(error)?;
            return Ok(Collection::Join(generation));
        }
        let generation = Self::begin_refresh(&self.1, &entry.coordinator, program)?;
        tx.execute("INSERT INTO guard_collections(generation,coordinator,program,revision,kind,started,deadline) VALUES(?1,?2,?3,?4,?5,?6,?7)",params![generation,entry.coordinator,program,revision,kind,started,deadline]).map_err(error)?;
        tx.commit().map_err(error)?;
        Ok(Collection::Start(generation))
    }

    #[implements("FR-054-AC-8")]
    pub(in crate::coordinator) fn joined(
        &self,
        generation: &str,
        timeout: Duration,
    ) -> Result<Report, GuardError> {
        let started = Instant::now();
        while started.elapsed() < timeout {
            let (result, decision, deadline): (Option<String>, Option<String>, i64) = self
                .0
                .query_row(
                    "SELECT result,decision,deadline FROM guard_collections WHERE generation=?1",
                    [generation],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .map_err(error)?;
            if decision.as_deref() == Some("failed") {
                return Err(error("collector or publication failed"));
            }
            if let Some(body) = result {
                let report: Report = serde_json::from_str(&body).map_err(error)?;
                if report.generation.as_deref() != Some(generation)
                    || report.schema_version != SCHEMA_VERSION
                    || started.elapsed() >= timeout
                {
                    return Err(error("joined observation scope or deadline changed"));
                }
                return Ok(report);
            }
            if decision.is_some() || now_ms() >= deadline {
                break;
            }
            std::thread::sleep(
                timeout
                    .saturating_sub(started.elapsed())
                    .min(Duration::from_millis(25)),
            );
        }
        Err(error("joined observation failed or expired"))
    }

    /// Verify the worker's resolved scope before spending any source permits.
    pub(in crate::coordinator) fn collecting(
        &self,
        generation: &str,
        entry: &Program,
        program: &str,
    ) -> Result<(), GuardError> {
        let current=self.0.execute("UPDATE guard_collections SET collecting=1 WHERE generation=?1 AND coordinator=?2 AND program=?3 AND revision=?4 AND started<=?5 AND deadline>?5 AND sealed IS NULL AND decision IS NULL AND collecting=0",params![generation,entry.coordinator,program,entry.scope.report_revision(),now_ms()]).map_err(error)?==1;
        if current {
            Ok(())
        } else {
            Err(error("observation owner, scope or deadline changed"))
        }
    }

    /// E058 is immutable even if the evaluator or publisher subsequently fails.
    #[implements("FR-054-AC-29", "FR-054-AC-8")]
    pub(in crate::coordinator) fn seal(
        &self,
        generation: &str,
        entry: &Program,
        program: &str,
        cut: &Observation,
    ) -> Result<(), GuardError> {
        let expected: BTreeSet<_> = entry
            .scope
            .lanes
            .iter()
            .map(|lane| lane.address.to_lowercase())
            .collect();
        let observed: BTreeSet<_> = cut
            .lanes
            .iter()
            .map(|lane| lane.lane.to_lowercase())
            .collect();
        if expected.is_empty()
            || expected != observed
            || cut.lanes.len() != expected.len()
            || entry.scope.lanes.len() != expected.len()
            || cut.scope_revision != entry.scope.report_revision()
            || cut.assignment != entry.scope.assignment
        {
            return Err(error("incomplete roster or scope changed before sealing"));
        }
        let body = serde_json::to_string(cut).map_err(error)?;
        let count=self.0.execute("UPDATE guard_collections SET sealed=?1 WHERE generation=?2 AND coordinator=?3 AND program=?4 AND revision=?5 AND started<=?7 AND ?7<=?6 AND deadline>?6 AND collecting=1 AND sealed IS NULL AND decision IS NULL",params![body,generation,entry.coordinator,program,cut.scope_revision,now_ms(),cut.observed_ms]).map_err(error)?;
        if count == 1 {
            Ok(())
        } else {
            Err(error("collection already sealed or unavailable"))
        }
    }

    pub(in crate::coordinator) fn failed(&self, generation: &str) -> Result<(), GuardError> {
        self.0.execute("UPDATE guard_collections SET decision='failed' WHERE generation=?1 AND sealed IS NULL AND decision IS NULL",[generation]).map_err(error)?;
        Ok(())
    }
}

#[implements("FR-054-AC-29")]
pub(super) fn qualified(
    db: &Connection,
    generation: &str,
    entry: &Program,
    program: &str,
    cut: &Observation,
) -> Result<bool, GuardError> {
    let body = serde_json::to_string(cut).map_err(error)?;
    let current:Option<bool>=db.query_row("SELECT coordinator=?2 AND program=?3 AND revision=?4 AND sealed IS ?5 AND decision IS NULL AND started<=?6 AND deadline>?6 FROM guard_collections WHERE generation=?1",params![generation,entry.coordinator,program,cut.scope_revision,body,now_ms()],|row|row.get(0)).optional().map_err(error)?;
    match current {
        Some(true) => Ok(true),
        None => Ok(false),
        Some(false) => Err(error("sealed observation or deadline mismatch")),
    }
}

#[implements("FR-054-AC-29")]
pub(super) fn publish(tx: Transaction<'_>, report: &Report, older: bool) -> Result<(), GuardError> {
    let body = serde_json::to_string(report).map_err(error)?;
    let disposition = if older {
        tx.execute_batch("ROLLBACK TO evaluation").map_err(error)?;
        "older"
    } else if let Err(failure) = save(&tx, report) {
        tx.execute_batch("ROLLBACK TO evaluation").map_err(error)?;
        return Err(error(format!(
            "E447 observation publication failed: {failure}"
        )));
    } else {
        "published"
    };
    let count=tx.execute("UPDATE guard_collections SET result=?1, decision=?2 WHERE generation=?3 AND sealed IS NOT NULL AND result IS NULL AND decision IS NULL AND deadline>?4",params![body,disposition,report.generation,now_ms()]).map_err(error)?;
    if count != 1 {
        return Err(error("observation expired or already returned"));
    }
    tx.commit().map_err(error)
}
