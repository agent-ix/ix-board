// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent IX

//! Redis transaction boundary for the protected native child journal.

use ix_trace_rs::implements;
use relay_work_wire::Binding;

use super::journal::{Coverage, Journal, Receipt, same_thread};
use super::{ObservationError, Parent, connect, watch_assignment};

mod capture;
#[cfg(test)]
mod tests;

const READ_LIMIT: usize = 2 * 1024 * 1024;
const UNAVAILABLE: &str = "protected child journal unavailable";
const CONFLICT: &str = "protected child journal or assignment changed before commit";

#[derive(Clone, Debug)]
pub(super) struct Cut {
    pub(super) journal: Journal,
    raw: String,
}

impl Cut {
    pub(super) fn raw(&self) -> &str {
        &self.raw
    }

    #[implements("FR-057-AC-30")]
    pub(super) fn occupancy(
        &self,
    ) -> Result<std::collections::BTreeMap<&str, &Receipt>, ObservationError> {
        Ok(self.journal.occupancy()?)
    }

    /// Use the same cut and assignment in the transaction that commits the dependent effect.
    #[implements("FR-057-AC-31")]
    pub(super) fn watch(
        &self,
        conn: &mut redis::Connection,
        prefix: &str,
        parent: &Parent,
    ) -> Result<(), &'static str> {
        let key = journal_key(prefix, &parent.program, &parent.binding);
        watch_keys(conn, &[&key])?;
        watch_assignment(conn, prefix, parent)?;
        if read(conn, &key)?.as_deref() != Some(&self.raw) {
            return Err(CONFLICT);
        }
        Ok(())
    }

    pub(super) fn replace(
        &self,
        conn: &mut redis::Connection,
        prefix: &str,
        parent: &Parent,
        next: &Journal,
        verify_native: impl FnOnce() -> Result<(), &'static str>,
    ) -> Result<(), String> {
        let key = journal_key(prefix, &parent.program, &parent.binding);
        let next = next.encode().map_err(|error| error.to_string())?;
        self.watch(conn, prefix, parent)?;
        verify_native()?;
        write(conn, &key, &next)?;
        Ok(())
    }

    /// Confirm an exact original pending operation without changing its protected journal.
    #[implements("FR-057-AC-33", "FR-057-AC-36")]
    pub(super) fn confirm(
        &self,
        conn: &mut redis::Connection,
        prefix: &str,
        parent: &Parent,
        verify_native: impl FnOnce() -> Result<(), &'static str>,
    ) -> Result<(), String> {
        self.watch(conn, prefix, parent)?;
        verify_native()?;
        redis::pipe()
            .atomic()
            .cmd("PING")
            .ignore()
            .query::<Option<()>>(conn)
            .map_err(|_| UNAVAILABLE)?
            .ok_or_else(|| CONFLICT.into())
    }
}

pub(crate) fn journal_key(prefix: &str, program: &str, binding: &Binding) -> String {
    format!(
        "{prefix}board:declared-child:v2:{}:{}:{}",
        program.to_ascii_lowercase(),
        binding.address.to_ascii_lowercase(),
        binding.session
    )
}

fn read(conn: &mut redis::Connection, key: &str) -> Result<Option<String>, &'static str> {
    let raw: String = redis::cmd("GETRANGE")
        .arg(key)
        .arg(0)
        .arg(READ_LIMIT)
        .query(conn)
        .map_err(|_| UNAVAILABLE)?;
    if !raw.is_empty() {
        return Ok(Some(raw));
    }
    let present: bool = redis::cmd("EXISTS")
        .arg(key)
        .query(conn)
        .map_err(|_| UNAVAILABLE)?;
    if present {
        Err("protected child journal contains an empty record")
    } else {
        Ok(None)
    }
}

fn watch_keys(conn: &mut redis::Connection, keys: &[&str]) -> Result<(), &'static str> {
    redis::cmd("WATCH")
        .arg(keys)
        .exec(conn)
        .map_err(|_| UNAVAILABLE)
}

fn write(conn: &mut redis::Connection, key: &str, raw: &str) -> Result<(), &'static str> {
    redis::pipe()
        .atomic()
        .set(key, raw)
        .ignore()
        .query::<Option<()>>(conn)
        .map_err(|_| UNAVAILABLE)?
        .ok_or(CONFLICT)
}

#[implements("FR-057-AC-30")]
pub(super) fn load(
    conn: &mut redis::Connection,
    prefix: &str,
    program: &str,
    binding: &Binding,
    hook_digest: &str,
) -> Result<Cut, ObservationError> {
    let key = journal_key(prefix, program, binding);
    let raw = read(conn, &key)?.ok_or(ObservationError::Missing)?;
    let journal = Journal::decode(&raw)?;
    verify_coverage(&journal.coverage, program, binding, hook_digest)
        .map_err(|_| ObservationError::Conflict)?;
    Ok(Cut { journal, raw })
}

fn verify_coverage(
    coverage: &Coverage,
    program: &str,
    binding: &Binding,
    hook_digest: &str,
) -> Result<(), &'static str> {
    if coverage.program != program
        || !same_thread(&coverage.binding, binding)
        || coverage.hook_digest != hook_digest
    {
        return Err("protected child journal coverage conflicts with the native role");
    }
    Ok(())
}

/// Publish first coverage only under the initially absent native assignment fence.
#[implements("FR-057-AC-30")]
pub(super) fn establish(
    coverage: Coverage,
    verify_native: impl FnOnce() -> Result<(), &'static str>,
) -> Result<(), String> {
    let (prefix, mut conn) = connect()?;
    let key = journal_key(&prefix, &coverage.program, &coverage.binding);
    let scopes = format!("{prefix}lane:scope");
    let versions = crate::lead::epochs::scope_versions_key(&prefix);
    let agents = format!("{prefix}agents");
    watch_keys(&mut conn, &[&key, &scopes, &versions, &agents])?;
    let (version, epoch) =
        crate::lead::epochs::read_scope_version(&mut conn, &versions, &coverage.binding.address)
            .map_err(|_| UNAVAILABLE)?;
    let scoped: bool = redis::cmd("HEXISTS")
        .arg(scopes)
        .arg(coverage.binding.address.to_ascii_lowercase())
        .query(&mut conn)
        .map_err(|_| UNAVAILABLE)?;
    if version.is_some() || epoch.is_some() || scoped {
        return Err("initial native assignment is no longer absent".into());
    }
    verify_native()?;
    match read(&mut conn, &key)? {
        Some(raw) => {
            let existing = Journal::decode(&raw).map_err(|error| error.to_string())?;
            verify_coverage(
                &existing.coverage,
                &coverage.program,
                &coverage.binding,
                &coverage.hook_digest,
            )?;
            if existing.coverage.binding != coverage.binding {
                return Err("fresh startup conflicts with the original protected coverage".into());
            }
            write(&mut conn, &key, &raw)?;
        }
        None => {
            let encoded = Journal::new(coverage)
                .encode()
                .map_err(|error| error.to_string())?;
            write(&mut conn, &key, &encoded)?;
        }
    }
    Ok(())
}

/// A same-thread resume proves existing coverage without altering the journal.
pub(super) fn resume(coverage: &Coverage) -> Result<(), String> {
    let (prefix, mut conn) = connect()?;
    load(
        &mut conn,
        &prefix,
        &coverage.program,
        &coverage.binding,
        &coverage.hook_digest,
    )
    .map(|_| ())
    .map_err(|error| error.to_string())
}

#[implements("FR-057-AC-30", "FR-057-AC-31")]
pub(super) fn reconcile(
    coverage: &Coverage,
    parent: &Parent,
    verify_native: impl FnOnce() -> Result<(), &'static str>,
) -> Result<(), String> {
    let (prefix, mut conn) = connect()?;
    reconcile_on(&mut conn, &prefix, coverage, parent, verify_native)
}

fn reconcile_on(
    conn: &mut redis::Connection,
    prefix: &str,
    coverage: &Coverage,
    parent: &Parent,
    verify_native: impl FnOnce() -> Result<(), &'static str>,
) -> Result<(), String> {
    let cut = load(
        conn,
        prefix,
        &coverage.program,
        &coverage.binding,
        &coverage.hook_digest,
    )?;
    let mut next = cut.journal.clone();
    let mut changed = false;
    for call in cut.journal.unsettled_provider_calls() {
        changed |= next
            .settle_provider_outcome(call, true)
            .map_err(|error| error.to_string())?;
    }
    if changed {
        cut.replace(conn, prefix, parent, &next, verify_native)?;
    }
    Ok(())
}
