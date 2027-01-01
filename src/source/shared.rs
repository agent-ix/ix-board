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
struct Admission {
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
            &self.policy,
            &self.run,
            &self.attempt,
            &self.subject,
        ]
        .iter()
        .any(|s| s.trim().is_empty())
        {
            return Err(Hold::MissingAuthority);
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
