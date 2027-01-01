// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::{CaseStore, FleetConfig, case_path, first_writer};

impl CaseStore {
    /// A governed reader repairs an interrupted local projection from an exact
    /// protected first-writer record before it reads cases. Legacy readers stay read-only.
    #[ix_trace_rs::implements("FR-057-AC-31")]
    pub(crate) fn recovering_reader_for_fleet(
        config: &FleetConfig,
        program: &str,
        assignment: &crate::lead::epochs::AssignmentRevision,
    ) -> Result<Option<Self>, String> {
        let tickets = assignment.tickets.keys().cloned().collect::<Vec<_>>();
        let originals = first_writer::originals(program, &tickets)?;
        if originals.is_empty() {
            return Self::reader_for_fleet(config);
        }
        let mut store = Self::open_with_write_access(&case_path(config)?, true, true)?;
        let tx = store
            .connection
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(|_| "protected case projection repair transaction unavailable")?;
        for original in &originals {
            first_writer::project(&tx, original)?;
        }
        tx.commit()
            .map_err(|_| "protected case projection repair commit failed")?;
        Ok(Some(store))
    }
}
