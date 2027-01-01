// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::implements;
use relay_work_wire::Binding;

use super::{CONFLICT, Cut, Journal, journal_key, read, watch_keys, write};

impl Cut {
    /// Retain an original callback under its native and journal fences. A
    /// separate reconciliation transaction compares the current assignment.
    #[implements("FR-057-AC-30", "FR-057-AC-31")]
    pub(in crate::lead::declared_child) fn retain_original(
        &self,
        conn: &mut redis::Connection,
        prefix: &str,
        program: &str,
        original: &Binding,
        next: &Journal,
        verify_original: impl FnOnce() -> Result<(), &'static str>,
    ) -> Result<(), String> {
        let key = journal_key(prefix, program, original);
        let agents = format!("{prefix}agents");
        let work = format!("{prefix}work:{}", original.key());
        watch_keys(conn, &[&key, &agents, &work])?;
        if read(conn, &key)?.as_deref() != Some(&self.raw) {
            return Err(CONFLICT.into());
        }
        verify_original()?;
        let next = next.encode().map_err(|error| error.to_string())?;
        write(conn, &key, &next)?;
        Ok(())
    }
}
