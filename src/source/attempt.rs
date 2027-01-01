// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M53 local request accounting. Only a successful, fresh compare-and-set
//! yields invocation authority. Neither recovery nor an original read can send.

use std::sync::atomic::{AtomicU64, Ordering};

use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use sha2::{Digest, Sha256};

use crate::{Deadline, Error, quota::RequestClass, request_runs::run_id};

pub(crate) fn migrate(connection: &Connection) -> Result<(), Error> {
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS source_attempts (
          attempt TEXT PRIMARY KEY, run_id TEXT NOT NULL, namespace TEXT NOT NULL, observation INTEGER NOT NULL,
          request_hash TEXT NOT NULL, reservation INTEGER UNIQUE NOT NULL,
          generation INTEGER NOT NULL, estimate INTEGER NOT NULL,
          deadline INTEGER NOT NULL, admitted INTEGER NOT NULL,
          dispatched INTEGER, expired INTEGER, actual INTEGER, settled INTEGER,
          CHECK (expired IS NULL OR dispatched IS NULL),
          CHECK (settled IS NULL OR dispatched IS NOT NULL)
        );
        CREATE INDEX IF NOT EXISTS source_attempt_run ON source_attempts(run_id);
        CREATE TABLE IF NOT EXISTS source_settlements(
          reservation INTEGER PRIMARY KEY REFERENCES source_attempts(reservation),
          result_hash TEXT NOT NULL, decision BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS source_attempt_events (
          attempt TEXT NOT NULL, kind TEXT NOT NULL, recorded INTEGER NOT NULL,
          PRIMARY KEY (attempt,kind)
        );",
        )
        .map_err(Error::Cache)
}

pub(crate) struct Proposal<'a> {
    pub(crate) class: RequestClass,
    key: String,
    namespace: &'a str,
    request_hash: String,
}

fn refused(reason: &'static str) -> Error {
    Error::InvalidQuotaReservation { reason }
}

/// An older draft could record a second liability before local admission.
/// Never send or refund it from the ordinary ledger, even if the local row
/// looks confirmed. New ledgers have no such table.
pub(crate) fn external_liability(db: &Connection, key: &str) -> Result<bool, Error> {
    let exists:bool=db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE type='table' AND name='source_shared_attempts')", [], |row|row.get(0)).map_err(Error::Cache)?;
    if !exists {
        return Ok(false);
    }
    db.query_row(
        "SELECT EXISTS(SELECT 1 FROM source_shared_attempts WHERE attempt=?1)",
        [key],
        |row| row.get(0),
    )
    .map_err(Error::Cache)
}

impl<'a> Proposal<'a> {
    /// A new physical attempt has its own invocation identity, even on retry.
    #[implements("FR-031-AC-8")]
    pub(crate) fn linear(
        namespace: &'a str,
        body: &[u8],
        class: RequestClass,
    ) -> Result<Self, Error> {
        if namespace.is_empty() || body.is_empty() {
            return Err(refused("M53 missing request identity"));
        }
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let sequence = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| refused("M53 attempt identity exhausted"))?;
        Ok(Self {
            class,
            key: format!("{}:{sequence}", run_id()),
            namespace,
            request_hash: format!("{:x}", Sha256::digest(body)),
        })
    }

    /// Debit while the quota gate holds the same SQLite writer. Count consumed
    /// attempts even after settlement. An uncertain dispatch remains charged.
    #[implements("FR-076-AC-30")]
    pub(crate) fn reserve(
        &self,
        tx: &Transaction<'_>,
        reservation: i64,
        now: i64,
        bound: Option<&Deadline<'_>>,
        observation: bool,
    ) -> Result<(), Error> {
        let left = match bound {
            Some(deadline) => deadline.request_timeout(crate::linear::REQUEST_TIMEOUT)?,
            None => crate::linear::REQUEST_TIMEOUT,
        };
        let deadline = i64::try_from(left.as_millis())
            .ok()
            .and_then(|ms| now.checked_add(ms))
            .filter(|until| *until > now)
            .ok_or_else(|| refused("M53 deadline unavailable"))?;
        let run = tx
            .query_row(
                "SELECT observation_limit,finished_at FROM linear_runs WHERE run_id=?1",
                [run_id()],
                |row| {
                    Ok((
                        row.get::<_, Option<usize>>(0)?,
                        row.get::<_, Option<i64>>(1)?,
                    ))
                },
            )
            .optional()
            .map_err(Error::Cache)?;
        if let Some((limit, finished)) = run {
            if finished.is_some() {
                return Err(refused("M53 run already ended"));
            }
            if let Some(limit) = limit.filter(|_| observation) {
                let used: usize = tx
                    .query_row(
                        "SELECT COUNT(*) FROM source_attempts WHERE run_id=?1 AND expired IS NULL AND observation=1",
                        [run_id()],
                        |row| row.get(0),
                    )
                    .map_err(Error::Cache)?;
                if used >= limit {
                    return Err(Error::LinearObservationLimitReached { limit });
                }
            }
        }
        let changed = tx.execute("INSERT INTO source_attempts
            (attempt,run_id,namespace,request_hash,reservation,generation,estimate,deadline,admitted,observation)
            SELECT ?1,?2,?3,?4,id,generation,estimate,?5,?6,?8 FROM linear_quota_reservations
            WHERE id=?7 AND paired_owner=1",
            params![self.key,run_id(),self.namespace,self.request_hash,deadline,now,reservation,observation]).map_err(Error::Cache)?;
        if changed != 1 {
            return Err(refused("M53 local reservation is unavailable"));
        }
        self.event(tx, "E232", now)
    }

    fn event(&self, tx: &Transaction<'_>, kind: &str, now: i64) -> Result<(), Error> {
        tx.execute(
            "INSERT INTO source_attempt_events VALUES (?1,?2,?3)",
            params![self.key, kind, now],
        )
        .map_err(Error::Cache)?;
        Ok(())
    }

    #[implements("FR-031-AC-8")]
    pub(crate) fn dispatch(
        &self,
        tx: &Transaction<'_>,
        reservation: i64,
        now: i64,
    ) -> Result<(), Error> {
        if external_liability(tx, &self.key)? {
            return Err(refused(
                "attempt carries an unresolved external reservation",
            ));
        }
        let changed = tx.execute(
            "UPDATE source_attempts SET dispatched=?6
             WHERE attempt=?1 AND run_id=?2 AND namespace=?3 AND request_hash=?4 AND reservation=?5
             AND admitted<=?6 AND deadline>?6 AND dispatched IS NULL AND expired IS NULL
             AND EXISTS(SELECT 1 FROM source_attempt_events e WHERE e.attempt=?1 AND e.kind='E232')
             AND NOT EXISTS(SELECT 1 FROM linear_runs WHERE run_id=?2 AND finished_at IS NOT NULL)
             AND EXISTS(SELECT 1 FROM linear_quota_reservations q
             JOIN linear_shared_quota s ON s.singleton=1 AND s.local_generation=q.generation
             WHERE q.id=?5 AND q.generation=source_attempts.generation AND q.estimate=source_attempts.estimate AND q.paired_owner=1)",
            params![self.key,run_id(),self.namespace,self.request_hash,reservation,now]).map_err(Error::Cache)?;
        if changed != 1 {
            return Err(refused(
                "M53 invocation is already fenced, stale or expired",
            ));
        }
        self.event(tx, "E224", now)
    }
}

/// A direct SDK reservation has no transport attempt. For transport charges the
/// terminal original is recorded in the same transaction that adjusts the quota.
#[implements("FR-032-AC-16")]
pub(crate) fn settle(
    tx: &Transaction<'_>,
    reservation: i64,
    actual: u64,
    now: i64,
) -> Result<(), Error> {
    let key: Option<String> = tx
        .query_row(
            "SELECT attempt FROM source_attempts WHERE reservation=?1",
            [reservation],
            |row| row.get(0),
        )
        .optional()
        .map_err(Error::Cache)?;
    let Some(key) = key else { return Ok(()) };
    let changed = tx
        .execute(
            "UPDATE source_attempts SET actual=?2,settled=?3 WHERE attempt=?1
        AND dispatched IS NOT NULL AND settled IS NULL AND expired IS NULL",
            params![key, actual, now],
        )
        .map_err(Error::Cache)?;
    if changed != 1 {
        return Err(refused("M53 attempt is not pending settlement"));
    }
    tx.execute(
        "INSERT INTO source_attempt_events VALUES (?1,'E234',?2)",
        params![key, now],
    )
    .map_err(Error::Cache)?;
    Ok(())
}

/// T07/T15. Only the ledger that owns the original reservation can both
/// exclude dispatch and refund it. The enclosing quota transaction is IMMEDIATE.
#[implements("FR-076-AC-30")]
pub(crate) fn recover_ended(tx: &Connection, now: i64) -> Result<(), Error> {
    let mut query = tx
        .prepare(
            "SELECT a.attempt,a.reservation,a.generation,a.estimate
         FROM source_attempts a JOIN linear_runs r ON r.run_id=a.run_id
         JOIN linear_quota_reservations q ON q.id=a.reservation AND q.generation=a.generation
             AND q.estimate=a.estimate AND q.paired_owner=1
         WHERE r.finished_at IS NOT NULL AND a.dispatched IS NULL AND a.expired IS NULL
             AND EXISTS(SELECT 1 FROM source_attempt_events e WHERE e.attempt=a.attempt AND e.kind='E232')
             AND a.settled IS NULL AND NOT EXISTS(SELECT 1 FROM source_attempt_events e
                 WHERE e.attempt=a.attempt AND e.kind='E224')",
        )
        .map_err(Error::Cache)?;
    let pending = query
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .and_then(Iterator::collect::<Result<Vec<_>, _>>)
        .map_err(Error::Cache)?;
    drop(query);
    for (key, id, generation, cost) in pending {
        if external_liability(tx, &key)? {
            continue;
        }
        let changed = tx.execute("UPDATE source_attempts SET expired=?2 WHERE attempt=?1 AND dispatched IS NULL AND expired IS NULL",params![key,now]).map_err(Error::Cache)?;
        if changed != 1 {
            return Err(refused("M53 reservation changed during recovery"));
        }
        tx.execute(
            "INSERT INTO source_attempt_events SELECT ?1,'E442',?2 WHERE EXISTS (SELECT 1 FROM source_attempt_events WHERE attempt=?1 AND kind='E232')",
            params![key, now],
        )
        .map_err(Error::Cache)?;
        tx.execute(
            "UPDATE linear_shared_quota SET requests=requests-1,complexity=complexity-?1,
                    endpoint_used=endpoint_used-1 WHERE singleton=1 AND local_generation=?2",
            params![cost, generation],
        )
        .map_err(Error::Cache)?;
        tx.execute("UPDATE linear_quota_observations SET charge=charge-CASE WHEN dimension='complexity' THEN ?1 ELSE 1 END", [cost]).map_err(Error::Cache)?;
        let invalid:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM linear_quota_observations WHERE charge<0)
                 OR EXISTS(SELECT 1 FROM linear_shared_quota WHERE requests<0 OR endpoint_used<0 OR complexity<0)", [],|row|row.get(0)).map_err(Error::Cache)?;
        if invalid {
            return Err(refused("M53 original local debit is missing"));
        }
        tx.execute("DELETE FROM linear_quota_reservations WHERE id=?1", [id])
            .map_err(Error::Cache)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        quota::{QuotaConfig, QuotaGate, RequestCaller},
        request_runs::{self, RequestLabel},
    };
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-031-AC-8", "FR-076-AC-30")]
    fn prior_external_and_unadmitted_attempts_neither_send_nor_refund() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("quota.db");
        let caller = RequestCaller {
            command: "plan.controller".into(),
            program: None,
            lane: None,
        };
        request_runs::begin(&path, &caller, 2).unwrap();
        let gate = QuotaGate::open(&path, &QuotaConfig::default()).unwrap();
        let db = Connection::open(&path).unwrap();
        db.execute(
            "CREATE TABLE source_shared_attempts(attempt TEXT PRIMARY KEY)",
            [],
        )
        .unwrap();
        for external in [true, false] {
            let attempt = Proposal::linear("fixture", b"body", RequestClass::Background).unwrap();
            let reserved = gate
                .reserve_attempt(
                    50,
                    &caller,
                    RequestLabel::of("query Fixture { a }", false),
                    None,
                    Some(&attempt),
                )
                .unwrap();
            if external {
                db.execute(
                    "INSERT INTO source_shared_attempts VALUES(?1)",
                    [&attempt.key],
                )
                .unwrap();
            } else {
                db.execute(
                    "DELETE FROM source_attempt_events WHERE attempt=?1 AND kind='E232'",
                    [&attempt.key],
                )
                .unwrap();
            }
            assert!(gate.dispatch(&attempt, &reserved, None).is_err());
        }
        request_runs::finish(&path, None).unwrap();
        assert_eq!(gate.status().unwrap().requests_used, 2);
        assert_eq!(gate.status().unwrap().complexity_used, 100);
    }

    #[test]
    #[trace("FR-031-AC-8", "FR-076-AC-30")]
    fn dispatch_and_run_end_have_one_winner_and_one_original() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("quota.db");
        let caller = RequestCaller {
            command: "plan.controller".into(),
            program: None,
            lane: None,
        };
        request_runs::begin(&path, &caller, 2).unwrap();
        let gate = QuotaGate::open(&path, &QuotaConfig::default()).unwrap();
        let proposal = || Proposal::linear("fixture", b"body", RequestClass::Background).unwrap();
        let reserve = |attempt: &Proposal<'_>| {
            gate.reserve_attempt(
                50,
                &caller,
                RequestLabel::of("query Fixture { a }", false),
                None,
                Some(attempt),
            )
        };
        let first = proposal();
        let second = proposal();
        let sent = reserve(&first).unwrap();
        let paused = reserve(&second).unwrap();
        assert!(matches!(
            reserve(&proposal()),
            Err(Error::LinearObservationLimitReached { .. })
        ));
        gate.dispatch(&first, &sent, None).unwrap();
        assert!(gate.dispatch(&first, &sent, None).is_err());
        request_runs::finish(&path, None).unwrap();
        assert!(request_runs::begin(&path, &caller, 2).is_err());
        assert!(gate.dispatch(&second, &paused, None).is_err());
        assert_eq!(gate.status().unwrap().requests_used, 1);
        assert_eq!(gate.status().unwrap().complexity_used, 50);
        let database = Connection::open(path).unwrap();
        let count = |kind: &str| {
            database
                .query_row(
                    "SELECT COUNT(*) FROM source_attempt_events WHERE kind=?1",
                    [kind],
                    |row| row.get::<_, usize>(0),
                )
                .unwrap()
        };
        assert_eq!((count("E232"), count("E224"), count("E442")), (2, 1, 1));
        let headers = [("x-complexity".parse().unwrap(), "4".parse().unwrap())]
            .into_iter()
            .collect();
        gate.observe(sent, 200, &headers, None).unwrap();
        assert_eq!(gate.status().unwrap().complexity_used, 4);
        assert_eq!(count("E234"), 1);
        assert_eq!(count("E442"), 1);
    }
}
