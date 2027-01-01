// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M52/M53 shared background accounting. The enrolled owner supplies the
//! provider's original window and subject. Redis never issues a send permit.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use redis::{Commands, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::quota::{QuotaDimension, RequestClass};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Window {
    dimension: QuotaDimension,
    reset_ms: i64,
    observed_ms: i64,
    remaining: u64,
    estimate: u64,
    common_floor: u64,
    operator_floor: u64,
}

/// Original owner and admission pins, read from protected policy and provider
/// evidence. An ordinary command label cannot create this type.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Admission {
    pool: String,
    issuer: String,
    policy: String,
    run: String,
    attempt: String,
    subject: String,
    deadline_ms: i64,
    backoff_until_ms: Option<i64>,
    windows: Vec<Window>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum Disposition {
    Reserved,
    Released,
    Settled { complexity: u64 },
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    original: Admission,
    disposition: Disposition,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Hold {
    MissingAuthority,
    MissingPolicy,
    InvalidEvidence,
    Backoff,
    Insufficient(QuotaDimension),
    OriginalConflict,
    Store,
}

type Ledger = BTreeMap<String, Entry>;

impl Window {
    fn charge(&self, disposition: Disposition) -> u64 {
        match disposition {
            Disposition::Released => 0,
            Disposition::Settled { complexity } if self.dimension == QuotaDimension::Complexity => {
                complexity
            }
            _ => self.estimate,
        }
    }

    #[implements("FR-032-AC-12")]
    fn admit(&self, ledger: &Ledger, class: RequestClass, now: i64) -> Result<(), Hold> {
        if self.observed_ms > now
            || self.reset_ms <= now
            || self.estimate == 0
            || now.saturating_sub(self.observed_ms) >= 60_000
        {
            return Err(Hold::InvalidEvidence);
        }
        let mut floor = self.common_floor;
        let mut extra = self.operator_floor;
        if self.dimension == QuotaDimension::Requests {
            floor = floor.max(250);
            extra = extra.max(500);
        }
        if class == RequestClass::Background {
            floor = floor.checked_add(extra).ok_or(Hold::InvalidEvidence)?;
        }
        let mut available = self.remaining;
        for entry in ledger.values() {
            for prior in &entry.original.windows {
                if prior.dimension == self.dimension && prior.reset_ms == self.reset_ms {
                    available = available.saturating_sub(prior.charge(entry.disposition));
                }
            }
        }
        if available
            .checked_sub(self.estimate)
            .is_none_or(|left| left < floor)
        {
            return Err(Hold::Insufficient(self.dimension));
        }
        Ok(())
    }
}

impl Admission {
    #[implements("FR-032-AC-12")]
    fn check(&self, ledger: &Ledger, class: RequestClass, now: i64) -> Result<(), Hold> {
        if [
            &self.pool,
            &self.issuer,
            &self.run,
            &self.attempt,
            &self.subject,
        ]
        .iter()
        .any(|s| s.trim().is_empty())
        {
            return Err(Hold::MissingAuthority);
        }
        if self.policy.trim().is_empty() {
            return Err(Hold::MissingPolicy);
        }
        if now >= self.deadline_ms || self.backoff_until_ms.is_some_and(|until| until > now) {
            return Err(Hold::Backoff);
        }
        for required in [QuotaDimension::Requests, QuotaDimension::Complexity] {
            if !self.windows.iter().any(|w| w.dimension == required) {
                return Err(Hold::InvalidEvidence);
            }
        }
        for (i, window) in self.windows.iter().enumerate() {
            if self.windows[..i]
                .iter()
                .any(|w| w.dimension == window.dimension)
            {
                return Err(Hold::InvalidEvidence);
            }
            window.admit(ledger, class, now)?;
        }
        Ok(())
    }

    fn update(
        &self,
        ledger: &mut Ledger,
        next: Disposition,
        now: i64,
    ) -> Result<Disposition, Hold> {
        if let Some(prior) = ledger.get_mut(&self.attempt) {
            if prior.original != *self {
                return Err(Hold::OriginalConflict);
            }
            if next == Disposition::Reserved || next == prior.disposition {
                return Ok(prior.disposition);
            }
            if prior.disposition != Disposition::Reserved {
                return Err(Hold::OriginalConflict);
            }
            prior.disposition = next;
        } else {
            match next {
                Disposition::Reserved => self.check(ledger, RequestClass::Background, now)?,
                Disposition::Settled { .. } => return Err(Hold::OriginalConflict),
                // A late reserve must observe the original owner release even
                // when Redis never acknowledged an earlier reservation.
                Disposition::Released => {}
            }
            ledger.insert(
                self.attempt.clone(),
                Entry {
                    original: self.clone(),
                    disposition: next,
                },
            );
        }
        Ok(next)
    }

    /// All applicable dimensions and the terminal marker share one WATCH domain.
    /// The key outlives every applicable reset. Retrying a lost reply returns
    /// the recorded disposition, including a release that beat a delayed reserve.
    #[implements("FR-032-AC-12")]
    fn compare(&self, db: &mut Connection, next: Disposition) -> Result<Disposition, Hold> {
        let key = format!(
            "ix-board:quota:v1:{:x}",
            Sha256::digest(self.pool.as_bytes())
        );
        redis::transaction(db, &[&key], |db, pipe| {
            let (seconds, micros): (i64, i64) = redis::cmd("TIME").query(db)?;
            let now = seconds.saturating_mul(1000).saturating_add(micros / 1000);
            let raw: Option<Vec<u8>> = db.get(&key)?;
            let mut ledger: Ledger = match raw.as_deref().map(serde_json::from_slice).transpose() {
                Ok(Some(value)) => value,
                Ok(None) => Ledger::new(),
                Err(_) => return Ok(Some(Err(Hold::Store))),
            };
            if ledger
                .values()
                .any(|entry| entry.original.pool != self.pool)
            {
                return Ok(Some(Err(Hold::OriginalConflict)));
            }
            ledger.retain(|_, entry| entry.original.windows.iter().any(|w| w.reset_ms > now));
            let result = match self.update(&mut ledger, next, now) {
                Ok(result) => result,
                Err(hold) => return Ok(Some(Err(hold))),
            };
            let until = ledger
                .values()
                .flat_map(|entry| entry.original.windows.iter().map(|window| window.reset_ms))
                .max()
                .unwrap_or(0);
            if until <= now {
                return Ok(Some(Err(Hold::InvalidEvidence)));
            }
            let Ok(body) = serde_json::to_vec(&ledger) else {
                return Ok(Some(Err(Hold::Store)));
            };
            pipe.cmd("SET")
                .arg(&key)
                .arg(body)
                .arg("PXAT")
                .arg(until)
                .ignore();
            Ok(pipe.query::<Option<()>>(db)?.map(|()| Ok(result)))
        })
        .map_err(|_| Hold::Store)?
    }
}

#[cfg(test)]
mod tests;

use crate::{Error, quota::QuotaGate, request_runs::run_id};
use rusqlite::{Transaction, params};

impl Hold {
    fn refusal(self) -> Error {
        Error::InvalidQuotaReservation {
            reason: match self {
                Self::MissingAuthority | Self::Store => {
                    "E229: shared reservation authority unavailable"
                }
                Self::MissingPolicy => "E233: quota dimension policy owner unavailable",
                Self::InvalidEvidence => "E233: quota dimension evidence is incomplete or stale",
                Self::Insufficient(QuotaDimension::Requests) => "E233: request reserve held",
                Self::Insufficient(QuotaDimension::Complexity) => "E233: complexity reserve held",
                Self::Insufficient(QuotaDimension::EndpointRequests) => {
                    "E233: endpoint reserve held"
                }
                Self::Backoff => "E233: provider backoff",
                Self::OriginalConflict => "M53 shared reservation identity conflict",
            },
        }
    }
}

impl Admission {
    fn bytes(&self) -> Result<Vec<u8>, Error> {
        serde_json::to_vec(self).map_err(Error::CacheEncode)
    }

    /// Provisional and local debit share the transaction. The server estimate
    /// and original operation are bound before leaving the local owner.
    pub(super) fn propose(
        &self,
        tx: &Transaction<'_>,
        key: &str,
        subject: &str,
        now: i64,
    ) -> Result<(), Error> {
        if self.run != run_id() || self.attempt != key || self.subject != subject {
            return Err(Hold::OriginalConflict.refusal());
        }
        self.check(&Ledger::new(), RequestClass::Background, now)
            .map_err(Hold::refusal)?;
        let estimate = self
            .windows
            .iter()
            .find(|w| w.dimension == QuotaDimension::Complexity)
            .ok_or_else(|| Hold::InvalidEvidence.refusal())?
            .estimate;
        let deadline = self.windows.iter().fold(self.deadline_ms, |until, w| {
            until
                .min(w.reset_ms)
                .min(w.observed_ms.saturating_add(60_000))
        });
        let inserted = tx
            .execute(
                "INSERT INTO source_shared_attempts(attempt,original,deadline)
            SELECT a.attempt,?1,?2 FROM source_attempts a JOIN linear_runs r ON r.run_id=a.run_id
            WHERE a.attempt=?3 AND a.run_id=?4 AND a.estimate=?5 AND r.finished_at IS NULL",
                params![self.bytes()?, deadline, key, self.run, estimate],
            )
            .map_err(Error::Cache)?;
        if inserted != 1 {
            return Err(Hold::OriginalConflict.refusal());
        }
        Ok(())
    }

    /// Read the SQLite original first, including after a lost Redis reply.
    /// Redis I/O never holds a local writer. A known fence cannot be reissued.
    #[implements("FR-032-AC-12", "FR-031-AC-8")]
    fn reconcile(&self, gate: &QuotaGate, db: &mut Connection) -> Result<Disposition, Error> {
        let original = self.bytes()?;
        let (expired,actual,fenced,confirmed)=gate.transaction(None,|tx|{
            tx.query_row("SELECT a.expired IS NOT NULL,a.actual,a.dispatched IS NOT NULL,s.confirmed IS NOT NULL
                FROM source_attempts a JOIN source_shared_attempts s ON s.attempt=a.attempt
                WHERE s.attempt=?1 AND s.original=?2 AND a.run_id=?3 AND a.request_hash=?4",
                params![self.attempt,original,self.run,self.subject],|row|Ok((row.get::<_,bool>(0)?,row.get::<_,Option<u64>>(1)?,row.get::<_,bool>(2)?,row.get::<_,bool>(3)?))).map_err(Error::Cache)
        })?;
        if expired {
            return self
                .compare(db, Disposition::Released)
                .map_err(Hold::refusal);
        }
        if let Some(complexity) = actual {
            return self
                .compare(db, Disposition::Settled { complexity })
                .map_err(Hold::refusal);
        }
        if fenced || confirmed {
            return Ok(Disposition::Reserved);
        }
        if self
            .compare(db, Disposition::Reserved)
            .map_err(Hold::refusal)?
            != Disposition::Reserved
        {
            return Err(Hold::OriginalConflict.refusal());
        }
        gate.transaction(None,|tx|{
            let now=gate.effective_now(tx)?;
            let changed=tx.execute("UPDATE source_shared_attempts SET confirmed=?1 WHERE attempt=?2 AND original=?3 AND confirmed IS NULL AND deadline>?1
                AND EXISTS(SELECT 1 FROM source_attempts a JOIN linear_runs r ON a.run_id=r.run_id
                JOIN linear_shared_quota q ON q.singleton=1 AND q.local_generation=a.generation
                JOIN linear_quota_reservations t ON t.id=a.reservation AND t.generation=a.generation AND t.estimate=a.estimate AND t.paired_owner=1
                WHERE a.attempt=?2 AND a.deadline>?1 AND a.expired IS NULL AND a.dispatched IS NULL AND r.run_id=?4 AND r.finished_at IS NULL)",
                params![now,self.attempt,original,run_id()]).map_err(Error::Cache)?;
            if changed!=1{return Err(Hold::OriginalConflict.refusal());}
            tx.execute("INSERT INTO source_attempt_events VALUES (?1,'E232',?2)",params![self.attempt,now]).map_err(Error::Cache)?;
            Ok(Disposition::Reserved)
        })
    }
}
