// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! Original command journal, owner CAS and outbox in one SQLite transaction.
use super::{
    ports::{Owners, qualify},
    transition, *,
};
use ix_factory_contracts::{
    Validate, codec,
    error::{ContractError, ErrorCode},
    permission::*,
    scope::OriginalEvidence,
};
use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Serialize, de::DeserializeOwned};
use std::path::Path;

/// Protected local M45/M46 owner database. Connection ownership serializes each service writer.
pub struct Store {
    pub(super) connection: Connection,
}
fn failure(code: ErrorCode, message: &'static str) -> ContractError {
    ContractError::new(code, message)
}
fn db(_: rusqlite::Error) -> ContractError {
    failure(ErrorCode::Unavailable, "review owner database unavailable")
}
fn bytes<T: Serialize>(v: &T) -> Result<Vec<u8>, ContractError> {
    serde_json::to_vec(v)
        .map_err(|_| failure(ErrorCode::InvalidInput, "owner record encoding failed"))
}
fn decode<T: DeserializeOwned>(v: &[u8]) -> Result<T, ContractError> {
    serde_json::from_slice(v)
        .map_err(|_| failure(ErrorCode::Unreadable, "owner record cannot be read"))
}
fn refusal(r: Refusal) -> ContractError {
    failure(
        match r {
            Refusal::StaleRevision => ErrorCode::MismatchedPins,
            Refusal::Conflict => ErrorCode::ConflictingOriginals,
            Refusal::UnknownEvidence => ErrorCode::Unavailable,
            _ => ErrorCode::Unauthorized,
        },
        "review transition refused",
    )
    .with_context("reason", r.as_str())
}
fn key(c: &Command) -> Result<Vec<u8>, ContractError> {
    bytes(&(&c.scope.review, c.scope.round))
}
impl Store {
    /// Open an explicitly configured protected owner file. No discovery or source authority is inferred.
    pub fn open(path: &Path) -> Result<Self, ContractError> {
        if path.is_symlink() {
            return Err(failure(
                ErrorCode::Unauthorized,
                "review owner path is a symlink",
            ));
        }
        Self::from_connection(Connection::open(path).map_err(db)?)
    }
    /// Use an already admitted owner connection, including a per-test temporary database.
    pub fn from_connection(connection: Connection) -> Result<Self, ContractError> {
        connection.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;
        CREATE TABLE IF NOT EXISTS review_current (id BLOB PRIMARY KEY, revision INTEGER NOT NULL, payload BLOB NOT NULL, live BLOB UNIQUE);
        CREATE TABLE IF NOT EXISTS review_commands (id BLOB PRIMARY KEY, request BLOB NOT NULL, result BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_outbox (id BLOB PRIMARY KEY, payload BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_pending (id BLOB PRIMARY KEY, request BLOB NOT NULL, receipt BLOB);
        CREATE TABLE IF NOT EXISTS review_enrollment (id BLOB PRIMARY KEY, request BLOB NOT NULL, receipt BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_intake (id BLOB PRIMARY KEY, review_id BLOB NOT NULL, payload BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_history (command BLOB PRIMARY KEY, payload BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_clock (id BLOB PRIMARY KEY, request BLOB NOT NULL, receipt BLOB NOT NULL);").map_err(db)?;
        Ok(Self { connection })
    }
    /// Read only the durable original owner record, never provider applicability inferred from comments.
    pub fn read(&self, c: &Command) -> Result<Option<Record>, ContractError> {
        self.connection
            .query_row(
                "SELECT payload FROM review_current WHERE id=?1",
                [key(c)?],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(db)?
            .map(|v| decode(&v))
            .transpose()
    }
    fn replay(&self, c: &Command) -> Result<Option<Decision>, ContractError> {
        let stored = self
            .connection
            .query_row(
                "SELECT request,result FROM review_commands WHERE id=?1",
                [bytes(&c.id)?],
                |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .optional()
            .map_err(db)?;
        match stored {
            Some((original, result)) if original == bytes(c)? => Ok(Some(decode(&result)?)),
            Some(_) => Err(refusal(Refusal::Conflict)),
            None => Ok(None),
        }
    }
    /// Read exact original outbox bytes. A transport can retry delivery without reissuing an event.
    pub fn outbox(&self) -> Result<Vec<Vec<u8>>, ContractError> {
        let mut s = self
            .connection
            .prepare("SELECT payload FROM review_outbox ORDER BY id")
            .map_err(db)?;
        s.query_map([], |r| r.get(0))
            .map_err(db)?
            .collect::<Result<_, _>>()
            .map_err(db)
    }
    /// Enroll the actual original source and retain its independent native CAS before use.
    #[implements("FR-1685-AC-5", "FR-1686-AC-4")]
    pub fn enroll(
        &mut self,
        r: &SourcePermissionRegistration,
        p: &mut impl Owners,
    ) -> Result<(), ContractError> {
        r.validate()?;
        let request = codec::encode(r)?;
        let id = bytes(&r.operation)?;
        let old = self
            .connection
            .query_row(
                "SELECT request FROM review_enrollment WHERE id=?1",
                [&id],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(db)?;
        if let Some(old) = old {
            return if old == request {
                Ok(())
            } else {
                Err(refusal(Refusal::Conflict))
            };
        }
        p.register(r)?;
        let original = p.registration(&ReadOriginalPermissionDisposition {
            operation: r.operation.clone(),
            key: r.key.clone(),
        })?;
        original.validate()?;
        if original.request_bytes != request
            || original.key != r.key
            || original.operation != r.operation
            || original.status != PermissionStatus::Valid
        {
            return Err(refusal(Refusal::WrongScope));
        }
        self.connection
            .execute(
                "INSERT INTO review_enrollment VALUES (?1,?2,?3)",
                params![id, request, codec::encode(&original)?],
            )
            .map_err(db)?;
        Ok(())
    }
    /// Canonical E192 intake may precede E191. Only a matching complete inventory exposes Open.
    #[implements("FR-1686-AC-1")]
    pub fn stage_finding(
        &mut self,
        c: &Command,
        f: &Finding,
        p: &mut impl Owners,
    ) -> Result<(), ContractError> {
        let q = qualify(c, p)?;
        let a = transition::actor(&c.scope, &q, "review").map_err(refusal)?;
        transition::independent(&c.scope, a).map_err(refusal)?;
        if f.author != a.principal
            || !c.scope.subject.members.contains(&f.member)
            || f.evidence.is_empty()
        {
            return Err(refusal(Refusal::WrongScope));
        }
        if let Some(r) = self.read(c)? {
            if r.recorded && !r.findings.iter().any(|old| old.original == *f) {
                return Err(refusal(Refusal::IncompleteInventory));
            }
        }
        let id = bytes(&f.id)?;
        let payload = bytes(f)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db)?;
        let old = tx
            .query_row(
                "SELECT review_id,payload FROM review_intake WHERE id=?1",
                [&id],
                |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some(old) = old {
            if old != (key(c)?, payload) {
                return Err(refusal(Refusal::Conflict));
            }
        } else {
            tx.execute(
                "INSERT INTO review_intake VALUES (?1,?2,?3)",
                params![id, key(c)?, payload],
            )
            .map_err(db)?;
            tx.execute(
                "INSERT INTO review_outbox VALUES (?1,?2)",
                params![bytes(&("E192", &f.id))?, bytes(&c.original)?],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)
    }
    fn pend(&mut self, c: &Command, r: &Record, p: &mut impl Owners) -> Result<(), ContractError> {
        // The native domain resolver authenticates positive non-enrollment. Unknown is an error.
        let Some(domain) = p.domain(r)? else {
            return Ok(());
        };
        let request = PendSourcePermissionDomain {
            operation: c.id.clone(),
            domain,
            invalidation: OriginalEvidence {
                source: c.original.source.clone(),
                bytes: bytes(c)?,
            },
            causal_input: c.original.clone(),
            previous_owner_revision: r.revision.to_string(),
            reason: "review_source_revision_changed".into(),
        };
        request.validate()?;
        let encoded = codec::encode(&request)?;
        let id = bytes(&c.id)?;
        let old = self
            .connection
            .query_row(
                "SELECT request,receipt FROM review_pending WHERE id=?1",
                [&id],
                |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, Option<Vec<u8>>>(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((prior, receipt)) = &old {
            if prior != &encoded {
                return Err(refusal(Refusal::Conflict));
            }
            if receipt.is_some() {
                return Ok(());
            }
        }
        if old.is_none() {
            self.connection
                .execute(
                    "INSERT INTO review_pending VALUES (?1,?2,NULL)",
                    params![&id, &encoded],
                )
                .map_err(db)?;
        }
        // Read first on retries: a lost acknowledgement must never allocate a second operation.
        let query = ReadOriginalGroupPermissionDisposition {
            operation: c.id.clone(),
            domain: request.domain.clone(),
        };
        let original = match p.original_pend(&query) {
            Ok(r) => r,
            Err(e) if e.code == ErrorCode::NoRecord => {
                p.pend(&request)?;
                p.original_pend(&query)?;
            }
            Err(e) => return Err(e),
        };
        original.validate()?;
        if original.operation != request.operation
            || original.domain != request.domain
            || original.request_bytes != encoded
        {
            return Err(refusal(Refusal::WrongScope));
        }
        self.connection
            .execute(
                "UPDATE review_pending SET receipt=?2 WHERE id=?1",
                params![id, codec::encode(&original)?],
            )
            .map_err(db)?;
        Ok(())
    }
    /// Select and commit one qualified command. Exact duplicates return before fresh authority checks.
    #[implements(
        "FR-1685-AC-1",
        "FR-1685-AC-3",
        "FR-1685-AC-4",
        "FR-1685-AC-5",
        "FR-1686-AC-4"
    )]
    pub fn execute(&mut self, c: &Command, p: &mut impl Owners) -> Result<Decision, ContractError> {
        c.validate()?;
        if let Some(d) = self.replay(c)? {
            return Ok(d);
        }
        let current = self.read(c)?;
        let q = qualify(c, p)?;
        let decision = match &current {
            None => transition::admit(c, &q),
            Some(r) => transition::transition(r, c, &q),
        }
        .map_err(refusal)?;
        if let Some(r) = &current {
            if decision.next != *r
                && decision.refusal.is_none()
                && !matches!(c.action, Action::ReadReceipt)
            {
                self.pend(c, r, p)?;
            }
        }
        let id = key(c)?;
        let command_id = bytes(&c.id)?;
        let request = bytes(c)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db)?;
        let actual = tx
            .query_row(
                "SELECT revision FROM review_current WHERE id=?1",
                [&id],
                |r| r.get::<_, u64>(0),
            )
            .optional()
            .map_err(db)?;
        if actual != current.as_ref().map(|r| r.revision) {
            return Err(refusal(Refusal::StaleRevision));
        }
        if decision.row == "M45-T037" || decision.row == "M45-T090" {
            let mut staged = tx
                .prepare("SELECT payload FROM review_intake WHERE review_id=?1")
                .map_err(db)?;
            let originals = staged
                .query_map([&id], |r| r.get::<_, Vec<u8>>(0))
                .map_err(db)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(db)?;
            for original in originals {
                let f: Finding = decode(&original)?;
                if !decision
                    .next
                    .findings
                    .iter()
                    .any(|candidate| candidate.original == f)
                {
                    return Err(refusal(Refusal::IncompleteInventory));
                }
            }
            for f in &decision.next.findings {
                let prior = tx
                    .query_row(
                        "SELECT review_id,payload FROM review_intake WHERE id=?1",
                        [bytes(&f.original.id)?],
                        |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?)),
                    )
                    .optional()
                    .map_err(db)?;
                if let Some((review, payload)) = prior {
                    if review != id || payload != bytes(&f.original)? {
                        return Err(refusal(Refusal::Conflict));
                    }
                }
            }
        }
        if decision.row == "M45-T007" {
            for f in &decision.next.findings {
                let original = tx
                    .query_row(
                        "SELECT payload FROM review_intake WHERE id=?1 AND review_id=?2",
                        params![bytes(&f.original.id)?, &id],
                        |r| r.get::<_, Vec<u8>>(0),
                    )
                    .optional()
                    .map_err(db)?;
                if original != Some(bytes(&f.original)?) {
                    return Err(refusal(Refusal::IncompleteInventory));
                }
            }
        }
        let live = if decision.next.review_state.terminal() {
            None
        } else {
            Some(bytes(&decision.next.scope.subject)?)
        };
        if actual.is_none() {
            let busy = tx
                .query_row(
                    "SELECT id FROM review_current WHERE live=?1",
                    [&live],
                    |r| r.get::<_, Vec<u8>>(0),
                )
                .optional()
                .map_err(db)?;
            if busy.is_some() {
                return Err(refusal(Refusal::ReviewAlreadyOpen));
            }
        }
        tx.execute("INSERT INTO review_current VALUES (?1,?2,?3,?4) ON CONFLICT(id) DO UPDATE SET revision=excluded.revision,payload=excluded.payload,live=excluded.live",params![id,decision.next.revision,bytes(&decision.next)?,live]).map_err(db)?;
        tx.execute(
            "INSERT INTO review_commands VALUES (?1,?2,?3)",
            params![&command_id, request, bytes(&decision)?],
        )
        .map_err(db)?;
        tx.execute(
            "INSERT INTO review_history VALUES (?1,?2)",
            params![&command_id, bytes(&decision.next)?],
        )
        .map_err(db)?;
        for (index, event) in decision.events.iter().enumerate() {
            tx.execute(
                "INSERT INTO review_outbox VALUES (?1,?2)",
                params![
                    bytes(&(&c.scope.review, c.scope.round, &decision.row, index))?,
                    bytes(event)?
                ],
            )
            .map_err(db)?;
        }
        // E193/E194/E195 canonical intake is retained once; projection never issues a second event.
        if matches!(
            c.action,
            Action::Propose { .. } | Action::RequestVerification | Action::Dispose { .. }
        ) && decision.refusal.is_none()
        {
            tx.execute(
                "INSERT INTO review_outbox VALUES (?1,?2)",
                params![&command_id, bytes(&c.original)?],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)?;
        Ok(decision)
    }
}
