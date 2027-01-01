// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M51 local refresh custody. A claim is a row, never an open transaction during I/O.
//! Expiry ends publication authority even if the old worker is still running.

use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS source_refresh (
    namespace TEXT NOT NULL, projection TEXT NOT NULL, generation INTEGER NOT NULL,
    pid INTEGER, incarnation TEXT, PRIMARY KEY(namespace, projection));
    CREATE TABLE IF NOT EXISTS source_refresh_lease(
    namespace TEXT NOT NULL, projection TEXT NOT NULL, generation INTEGER NOT NULL,
    expires_at INTEGER NOT NULL, PRIMARY KEY(namespace,projection))";

#[derive(Debug)]
pub(crate) struct Claim {
    namespace: String,
    projection: &'static str,
    generation: i64,
    pid: u32,
    incarnation: Option<String>,
}

#[cfg(target_os = "linux")]
fn incarnation(pid: u32) -> Option<String> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let start = relay_core::socket_status::start_time_from_stat(&stat)?;
    let boot = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    let ns = std::fs::read_link("/proc/self/ns/pid").ok()?;
    Some(format!("{}:{}:{start}", boot.trim(), ns.to_str()?))
}

#[cfg(not(target_os = "linux"))]
fn incarnation(_: u32) -> Option<String> {
    None
}

#[cfg(target_os = "linux")]
fn retired(pid: u32, old: Option<&str>) -> bool {
    let Some((domain, start)) = old.and_then(|owner| owner.rsplit_once(':')) else {
        return false;
    };
    let Some(local) = incarnation(std::process::id()) else {
        return false;
    };
    if local.rsplit_once(':').map(|(scope, _)| scope) != Some(domain) {
        return false;
    }
    if let Some(current) = incarnation(pid) {
        return current
            .rsplit_once(':')
            .is_some_and(|(_, current)| current != start);
    }
    i32::try_from(pid)
        .ok()
        .and_then(rustix::process::Pid::from_raw)
        .is_some_and(|pid| rustix::process::test_kill_process(pid) == Err(rustix::io::Errno::SRCH))
}

#[cfg(not(target_os = "linux"))]
fn retired(_: u32, _: Option<&str>) -> bool {
    false
}

fn error(error: rusqlite::Error) -> String {
    format!("refresh claim: {error}")
}

impl Claim {
    #[implements("FR-071-AC-15")]
    pub(crate) fn acquire(
        database: &mut Connection,
        namespace: &str,
        projection: &'static str,
    ) -> Result<Self, String> {
        Self::try_acquire(database, namespace, projection)?
            .ok_or_else(|| format!("{projection} refresh is already claimed"))
    }

    pub(crate) fn try_acquire(
        database: &mut Connection,
        namespace: &str,
        projection: &'static str,
    ) -> Result<Option<Self>, String> {
        if namespace.trim().is_empty() || projection.trim().is_empty() {
            return Err("refresh has no namespace or projection".into());
        }
        let pid = std::process::id();
        let incarnation = incarnation(pid);
        let tx = database
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        tx.execute_batch(SCHEMA).map_err(error)?;
        let now = crate::work_scope::now_ms();
        let expires =
            now.saturating_add(crate::cache::ORDINARY_REFRESH_LOCK_WAIT.as_millis() as i64);
        let existing = tx.query_row(
            "SELECT generation, pid, incarnation FROM source_refresh WHERE namespace=?1 AND projection=?2",
            params![namespace, projection],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, Option<u32>>(1)?, row.get::<_, Option<String>>(2)?)),
        ).optional().map_err(error)?;
        let generation = match existing {
            Some((generation, Some(owner), ref birth)) if !retired(owner, birth.as_deref()) => {
                // Start one bounded grace period for claims written by an old
                // binary. Repeated waiters must never extend that period.
                tx.execute("INSERT INTO source_refresh_lease VALUES(?1,?2,?3,?4)
                    ON CONFLICT(namespace,projection) DO UPDATE SET generation=excluded.generation,expires_at=excluded.expires_at
                    WHERE generation<>excluded.generation",params![namespace,projection,generation,expires]).map_err(error)?;
                let until:i64=tx.query_row("SELECT expires_at FROM source_refresh_lease WHERE namespace=?1 AND projection=?2",
                    params![namespace,projection],|r|r.get(0)).map_err(error)?;
                if until > now && until <= expires {
                    tx.commit().map_err(error)?;
                    return Ok(None);
                }
                generation
                    .checked_add(1)
                    .ok_or("refresh generation exhausted")?
            }
            Some((generation, _, _)) => generation
                .checked_add(1)
                .ok_or("refresh generation exhausted")?,
            None => 1,
        };
        tx.execute(
            "INSERT OR REPLACE INTO source_refresh VALUES (?1,?2,?3,?4,?5)",
            params![namespace, projection, generation, pid, incarnation],
        )
        .map_err(error)?;
        tx.execute(
            "INSERT OR REPLACE INTO source_refresh_lease VALUES (?1,?2,?3,?4)",
            params![namespace, projection, generation, expires],
        )
        .map_err(error)?;
        tx.commit().map_err(error)?;
        Ok(Some(Self {
            namespace: namespace.to_owned(),
            projection,
            generation,
            pid,
            incarnation,
        }))
    }

    pub(crate) fn matches(&self, namespace: &str, projection: &str) -> bool {
        self.namespace == namespace && self.projection == projection
    }

    pub(crate) fn verify(&self, database: &Connection) -> Result<(), String> {
        let current = database
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM source_refresh WHERE namespace=?1 AND projection=?2
             AND generation=?3 AND pid=?4 AND incarnation IS ?5
             AND EXISTS(SELECT 1 FROM source_refresh_lease WHERE namespace=?1 AND projection=?2 AND generation=?3 AND expires_at>?6))",
                params![
                    self.namespace,
                    self.projection,
                    self.generation,
                    self.pid,
                    self.incarnation,
                    crate::work_scope::now_ms()
                ],
                |row| row.get::<_, bool>(0),
            )
            .map_err(error)?;
        if current && self.pid == std::process::id() {
            Ok(())
        } else {
            Err(format!("{} refresh was superseded", self.projection))
        }
    }

    #[implements("FR-071-AC-15")]
    pub(crate) fn write<'db>(
        &self,
        database: &'db mut Connection,
    ) -> Result<Transaction<'db>, String> {
        let tx = database
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(error)?;
        self.verify(&tx)?;
        Ok(tx)
    }

    /// A positive write invalidates any read that began against the old projection.
    #[implements("FR-066-AC-18", "FR-071-AC-15")]
    pub(crate) fn invalidate(
        tx: &Transaction<'_>,
        namespace: &str,
        projection: &str,
    ) -> Result<(), String> {
        tx.execute_batch(SCHEMA).map_err(error)?;
        tx.execute("UPDATE source_refresh SET pid=NULL, incarnation=NULL WHERE namespace=?1 AND projection=?2", params![namespace,projection]).map_err(error)?;
        Ok(())
    }

    pub(crate) fn release(&self, database: &Connection) -> Result<(), String> {
        database.execute(
            "UPDATE source_refresh SET pid=NULL, incarnation=NULL
             WHERE namespace=?1 AND projection=?2 AND generation=?3 AND pid=?4 AND incarnation IS ?5",
            params![self.namespace, self.projection, self.generation, self.pid, self.incarnation],
        ).map_err(error)?;
        Ok(())
    }
}

#[test]
#[ix_trace_rs::trace("FR-071-AC-15")]
fn a_stale_or_unidentifiable_claim_expires_without_reviving_its_writer() {
    let mut db = Connection::open_in_memory().unwrap();
    for scope in ["missing-incarnation", "previous-boot"] {
        let first = Claim::acquire(&mut db, scope, "workspace").unwrap();
        let previous = if scope == "previous-boot" {
            Some("prior:boot:0")
        } else {
            None
        };
        db.execute(
            "UPDATE source_refresh SET incarnation=?1 WHERE namespace=?2",
            params![previous, scope],
        )
        .unwrap();
        db.execute(
            "DELETE FROM source_refresh_lease WHERE namespace=?1",
            [scope],
        )
        .unwrap();
        assert!(
            Claim::try_acquire(&mut db, scope, "workspace")
                .unwrap()
                .is_none()
        );
        db.execute(
            "UPDATE source_refresh_lease SET expires_at=0 WHERE namespace=?1",
            [scope],
        )
        .unwrap();
        let second = Claim::acquire(&mut db, scope, "workspace").unwrap();
        assert!(second.generation > first.generation);
        assert!(first.write(&mut db).is_err());
        first.release(&db).unwrap();
        second.verify(&db).unwrap();
        db.execute(
            "UPDATE source_refresh_lease SET expires_at=0 WHERE namespace=?1",
            [scope],
        )
        .unwrap();
        assert!(second.write(&mut db).is_err());
        let third = Claim::acquire(&mut db, scope, "workspace").unwrap();
        second.release(&db).unwrap();
        third.verify(&db).unwrap();
    }
}
