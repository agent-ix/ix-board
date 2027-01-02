// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX
//! One SQLite owner compare for records, original dispositions, indexes and outbox.
use super::{
    ports::{Owners, qualify},
    *,
};
use ix_factory_contracts::{
    codec, identity::SubjectRevision, permission::*, scope::OriginalEvidence,
};
use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Serialize, de::DeserializeOwned};
use std::path::Path;

/// Protected owner store; each worker/reviewer uses its ticket's sole retained cache.
pub struct Store {
    pub(super) connection: Connection,
}
fn bytes<T: Serialize>(v: &T) -> Result<Vec<u8>, ContractError> {
    serde_json::to_vec(v).map_err(|_| failure(ErrorCode::InvalidInput, "owner encoding failed"))
}
fn decode<T: DeserializeOwned>(v: &[u8]) -> Result<T, ContractError> {
    serde_json::from_slice(v).map_err(|_| failure(ErrorCode::Unreadable, "owner record unreadable"))
}
fn db(_: rusqlite::Error) -> ContractError {
    failure(ErrorCode::Unavailable, "operating owner store unavailable")
}
fn version(revision: u64) -> Result<i64, ContractError> {
    i64::try_from(revision).map_err(|_| {
        failure(
            ErrorCode::InvalidInput,
            "owner revision exceeds storage bound",
        )
    })
}
pub(super) fn original_key(c: &Command) -> Result<Vec<u8>, ContractError> {
    bytes(&(&c.subject, &c.original.source))
}
pub(super) fn logical_input(c: &Command) -> Result<Vec<u8>, ContractError> {
    bytes(&(&c.subject, &c.actor, &c.model, &c.original, &c.action))
}

impl Store {
    /// Open an explicitly selected owner path. A symlink cannot select a different authority.
    pub fn open(path: &Path) -> Result<Self, ContractError> {
        if path.is_symlink() {
            return Err(failure(ErrorCode::Unauthorized, "owner path is a symlink"));
        }
        Self::from_connection(Connection::open(path).map_err(db)?)
    }
    /// Use an already admitted SQLite connection, including an isolated test database.
    #[implements("FR-1693-AC-2", "FR-1695-AC-4", "FR-1628-AC-6")]
    pub fn from_connection(connection: Connection) -> Result<Self, ContractError> {
        let tables: Vec<String> = {
            let mut q=connection.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'").map_err(db)?;
            q.query_map([], |r| r.get(0))
                .map_err(db)?
                .collect::<Result<_, _>>()
                .map_err(db)?
        };
        if !tables.is_empty() && !tables.iter().any(|s| s == "operating_meta") {
            return Err(failure(
                ErrorCode::UnsupportedVersion,
                "database is not an operating owner store",
            ));
        }
        if tables.iter().any(|name| name == "operating_meta") {
            let (count, minimum, maximum): (i64, Option<i64>, Option<i64>) = connection
                .query_row(
                    "SELECT count(*),min(version),max(version) FROM operating_meta",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .map_err(db)?;
            if count != 1 || minimum != Some(1) || maximum != Some(1) {
                return Err(failure(
                    ErrorCode::UnsupportedVersion,
                    "operating owner schema differs",
                ));
            }
        }
        connection.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;
        CREATE TABLE IF NOT EXISTS operating_meta(version INTEGER PRIMARY KEY CHECK(version=1));
        INSERT OR IGNORE INTO operating_meta VALUES(1);
        CREATE TABLE IF NOT EXISTS operating_current(subject BLOB PRIMARY KEY,revision INTEGER NOT NULL,record BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_commands(id BLOB PRIMARY KEY,request BLOB NOT NULL,result BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_inputs(original BLOB PRIMARY KEY,request BLOB NOT NULL,result BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_outbox(id BLOB PRIMARY KEY,payload BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_fence(subject BLOB PRIMARY KEY,operation BLOB NOT NULL,request BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_pending(id BLOB PRIMARY KEY,request BLOB NOT NULL,receipt BLOB);
        CREATE TABLE IF NOT EXISTS operating_measurement_pending(subject BLOB PRIMARY KEY,attempt BLOB NOT NULL,target BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_prepared(id BLOB PRIMARY KEY,request BLOB NOT NULL,cut BLOB NOT NULL,result BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_recovery(id BLOB PRIMARY KEY,request BLOB NOT NULL,result BLOB NOT NULL,authorization BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_enrollment(id BLOB PRIMARY KEY,request BLOB NOT NULL,receipt BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_release_index(repository BLOB PRIMARY KEY,subject BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_open_project(project BLOB PRIMARY KEY,subject BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS operating_finished_project(project BLOB PRIMARY KEY,subject BLOB NOT NULL);").map_err(db)?;
        let actual: i64 = connection
            .query_row("SELECT version FROM operating_meta", [], |r| r.get(0))
            .map_err(db)?;
        if actual != 1 {
            return Err(failure(
                ErrorCode::UnsupportedVersion,
                "operating owner schema differs",
            ));
        }
        Ok(Self { connection })
    }
    /// Current exact owner projection and compare revision.
    pub fn read(&self, subject: &QualifiedRef) -> Result<Option<(u64, Record)>, ContractError> {
        let row = self
            .connection
            .query_row(
                "SELECT revision,record FROM operating_current WHERE subject=?1",
                [bytes(subject)?],
                |r| Ok((r.get::<_, u64>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .optional()
            .map_err(db)?;
        row.map(|(revision, value)| Ok((revision, decode(&value)?)))
            .transpose()
    }
    /// Immutable original fact outbox; publication retry returns these same bytes.
    pub fn outbox(&self) -> Result<Vec<Publication>, ContractError> {
        let mut q = self
            .connection
            .prepare("SELECT payload FROM operating_outbox ORDER BY id")
            .map_err(db)?;
        q.query_map([], |r| r.get::<_, Vec<u8>>(0))
            .map_err(db)?
            .map(|r| decode(&r.map_err(db)?))
            .collect()
    }
    /// All original downstream requests, deduplicated by complete immutable request identity.
    pub fn effects(&self) -> Result<Vec<Effect>, ContractError> {
        let mut q = self
            .connection
            .prepare("SELECT result FROM operating_commands ORDER BY id")
            .map_err(db)?;
        let mut effects = Vec::new();
        for row in q.query_map([], |r| r.get::<_, Vec<u8>>(0)).map_err(db)? {
            let d: Decision = decode(&row.map_err(db)?)?;
            for effect in d.effects {
                if !effects.contains(&effect) {
                    effects.push(effect)
                }
            }
        }
        Ok(effects)
    }
    #[implements("FR-1693-AC-2", "FR-1695-AC-4", "FR-1628-AC-6")]
    fn replay(&self, c: &Command) -> Result<Option<Decision>, ContractError> {
        let row = self
            .connection
            .query_row(
                "SELECT request,result FROM operating_commands WHERE id=?1",
                [bytes(&c.id)?],
                |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((original, result)) = row {
            if original != bytes(c)? {
                return Err(refused(Refusal::Conflict));
            }
            return decode(&result).map(Some);
        }
        let original: Option<(Vec<u8>, Vec<u8>)> = self
            .connection
            .query_row(
                "SELECT request,result FROM operating_inputs WHERE original=?1",
                [original_key(c)?],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(db)?;
        original
            .map(|(request, result)| {
                if request != logical_input(c)? {
                    return Err(refused(Refusal::Conflict));
                }
                decode(&result)
            })
            .transpose()
    }
    #[implements("FR-1693-AC-4", "FR-1695-AC-4", "FR-1628-AC-3")]
    fn fence(
        &mut self,
        subject: &QualifiedRef,
        id: &QualifiedRef,
        request: &[u8],
    ) -> Result<(), ContractError> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db)?;
        tx.execute(
            "INSERT OR IGNORE INTO operating_fence VALUES(?1,?2,?3)",
            params![bytes(subject)?, bytes(id)?, request],
        )
        .map_err(db)?;
        let original: (Vec<u8>, Vec<u8>) = tx
            .query_row(
                "SELECT operation,request FROM operating_fence WHERE subject=?1",
                [bytes(subject)?],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(db)?;
        if original != (bytes(id)?, request.to_vec()) {
            return Err(refused(Refusal::UnsettledCustody));
        }
        tx.commit().map_err(db)
    }
    fn release_fence(
        &self,
        subject: &QualifiedRef,
        id: &QualifiedRef,
    ) -> Result<(), ContractError> {
        self.connection
            .execute(
                "DELETE FROM operating_fence WHERE subject=?1 AND operation=?2",
                params![bytes(subject)?, bytes(id)?],
            )
            .map_err(db)?;
        Ok(())
    }
    /// Enroll the actual source member while serializing against local first invalidity.
    #[implements("FR-1693-AC-4", "FR-1695-AC-4", "FR-1628-AC-3")]
    pub fn enroll(
        &mut self,
        request: &SourcePermissionRegistration,
        owners: &mut impl Owners,
    ) -> Result<OriginalPermissionDisposition, ContractError> {
        request.validate()?;
        let encoded = codec::encode(request)?;
        let prior: Option<(Vec<u8>, Vec<u8>)> = self
            .connection
            .query_row(
                "SELECT request,receipt FROM operating_enrollment WHERE id=?1",
                [bytes(&request.operation)?],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((original, receipt)) = prior {
            if original != encoded {
                return Err(refused(Refusal::Conflict));
            }
            return codec::decode(&receipt);
        }
        self.fence(&request.key.source.subject, &request.operation, &encoded)?;
        let Some(current) = self.read(&request.key.source.subject)? else {
            self.release_fence(&request.key.source.subject, &request.operation)?;
            return Err(refused(Refusal::UnknownEvidence));
        };
        if current.0.to_string() != request.key.source.revision {
            self.release_fence(&request.key.source.subject, &request.operation)?;
            return Err(refused(Refusal::StaleRevision));
        }
        let query = ReadOriginalPermissionDisposition {
            operation: request.operation.clone(),
            key: request.key.clone(),
        };
        let original = match owners.registration(&query) {
            Ok(v) => v,
            Err(e) if e.code == ErrorCode::NoRecord => {
                owners.register(request)?;
                owners.registration(&query)?
            }
            Err(e) => return Err(e),
        };
        original.validate()?;
        if original.operation != request.operation
            || original.key != request.key
            || original.request_bytes != encoded
            || original.status != PermissionStatus::Valid
        {
            return Err(refused(Refusal::WrongScope));
        }
        self.connection
            .execute(
                "INSERT INTO operating_enrollment VALUES(?1,?2,?3)",
                params![
                    bytes(&request.operation)?,
                    encoded,
                    codec::encode(&original)?
                ],
            )
            .map_err(db)?;
        self.release_fence(&request.key.source.subject, &request.operation)?;
        Ok(original)
    }
    #[implements("FR-1693-AC-4", "FR-1695-AC-4", "FR-1628-AC-3")]
    fn pend(&mut self, c: &Command, owners: &mut impl Owners) -> Result<(), ContractError> {
        let source = SubjectRevision {
            subject: c.subject.clone(),
            revision: c.revision.to_string(),
        };
        let Some(domain) = owners.domain(&source)? else {
            return Ok(());
        };
        if domain.source != source {
            return Err(refused(Refusal::WrongScope));
        }
        let request = PendSourcePermissionDomain {
            operation: c.id.clone(),
            domain,
            invalidation: OriginalEvidence {
                source: c.original.source.clone(),
                bytes: bytes(c)?,
            },
            causal_input: c.original.clone(),
            previous_owner_revision: c.revision.to_string(),
            reason: "operating_source_revision_changed".into(),
        };
        request.validate()?;
        let encoded = codec::encode(&request)?;
        let old: Option<(Vec<u8>, Option<Vec<u8>>)> = self
            .connection
            .query_row(
                "SELECT request,receipt FROM operating_pending WHERE id=?1",
                [bytes(&c.id)?],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((original, receipt)) = &old {
            if original != &encoded {
                return Err(refused(Refusal::Conflict));
            }
            if receipt.is_some() {
                return Ok(());
            }
        } else {
            self.connection
                .execute(
                    "INSERT INTO operating_pending VALUES(?1,?2,NULL)",
                    params![bytes(&c.id)?, &encoded],
                )
                .map_err(db)?;
        }
        let query = ReadOriginalGroupPermissionDisposition {
            operation: c.id.clone(),
            domain: request.domain.clone(),
        };
        let original = match owners.original_pend(&query) {
            Ok(v) => v,
            Err(e) if e.code == ErrorCode::NoRecord => {
                owners.pend(&request)?;
                owners.original_pend(&query)?
            }
            Err(e) => return Err(e),
        };
        original.validate()?;
        if original.operation != request.operation
            || original.domain != request.domain
            || original.request_bytes != encoded
        {
            return Err(refused(Refusal::WrongScope));
        }
        self.connection
            .execute(
                "UPDATE operating_pending SET receipt=?2 WHERE id=?1",
                params![bytes(&c.id)?, codec::encode(&original)?],
            )
            .map_err(db)?;
        Ok(())
    }
    /// Authenticate, select and atomically commit one owner move. Foreign uncertainty retains its fence.
    #[implements(
        "FR-1693-AC-1",
        "FR-1693-AC-2",
        "FR-1693-AC-4",
        "FR-1695-AC-3",
        "FR-1695-AC-4",
        "FR-1628-AC-3",
        "FR-1628-AC-6"
    )]
    pub fn execute(
        &mut self,
        c: &Command,
        owners: &mut impl Owners,
    ) -> Result<Decision, ContractError> {
        let result = self.execute_inner(c, owners);
        if result.is_err() {
            let uncertain: bool = self
                .connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM operating_pending WHERE id=?1)",
                    [bytes(&c.id)?],
                    |row| row.get(0),
                )
                .map_err(db)?;
            if !uncertain {
                self.connection.execute("DELETE FROM operating_fence WHERE subject=?1 AND operation=?2 AND request=?3",params![bytes(&c.subject)?,bytes(&c.id)?,bytes(c)?]).map_err(db)?;
            }
        }
        result
    }
    #[implements(
        "FR-1693-AC-2",
        "FR-1693-AC-4",
        "FR-1695-AC-3",
        "FR-1695-AC-4",
        "FR-1628-AC-1",
        "FR-1628-AC-3"
    )]
    fn execute_inner(
        &mut self,
        c: &Command,
        owners: &mut impl Owners,
    ) -> Result<Decision, ContractError> {
        if let Some(d) = self.replay(c)? {
            return Ok(d);
        }
        let q = qualify(c, owners)?;
        self.fence(&c.subject, &c.id, &bytes(c)?)?;
        let old = self.read(&c.subject)?;
        if old.as_ref().map_or(0, |(r, _)| *r) != c.revision {
            return Err(refused(Refusal::StaleRevision));
        }
        let pending_measurement: Option<(Vec<u8>, Vec<u8>)> = self
            .connection
            .query_row(
                "SELECT attempt,target FROM operating_measurement_pending WHERE subject=?1",
                [bytes(&c.subject)?],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((attempt, target)) = &pending_measurement {
            if !matches!(
                c.action,
                Action::Measurement(ref action)
                    if matches!(action.as_ref(), measurement::Action::ObservePublication)
            ) {
                return Err(refused(Refusal::UnsettledCustody));
            }
            let observed = q.fact(|fact| {
                if let Fact::MeasurementTarget(target) = fact {
                    Some(target.as_ref())
                } else {
                    None
                }
            })
            .map_err(refused)?;
            if bytes(&observed.attempt.id)? != *attempt || bytes(observed)? != *target {
                return Err(refused(Refusal::UnsettledCustody));
            }
        }
        let selected = match (&c.action, old.as_ref().map(|(_, r)| r)) {
            (Action::Cadence(_), None) => transition::select(c, None, &q),
            (Action::Cadence(_), Some(Record::Cadence(r))) => transition::select(c, Some(r), &q),
            (Action::Measurement(_), None) => crate::measurement::select(c, None, &q),
            (Action::Measurement(_), Some(Record::Measurement(r))) => {
                crate::measurement::select(c, Some(r), &q)
            }
            (Action::Release(_), None) => crate::release::select(c, None, &q),
            (Action::Release(_), Some(Record::Release(r))) => {
                crate::release::select(c, Some(r), &q)
            }
            _ => Err(Refusal::WrongScope),
        };
        let mut d = match selected {
            Ok(d) => d,
            Err(e) => return Err(refused(e)),
        };
        if d.refusal == Some(Refusal::UnknownEvidence)
            && matches!(
                c.action,
                Action::Measurement(ref action)
                    if matches!(action.as_ref(), measurement::Action::ObservePublication)
            )
        {
            let target = q.fact(|fact| {
                if let Fact::MeasurementTarget(target) = fact {
                    Some(target.as_ref())
                } else {
                    None
                }
            })
            .map_err(refused)?;
            let attempt = bytes(&target.attempt.id)?;
            let target = bytes(target)?;
            if let Some((old_attempt, old_target)) = &pending_measurement {
                if old_attempt != &attempt || old_target != &target {
                    return Err(refused(Refusal::UnsettledCustody));
                }
            } else {
                self.connection
                    .execute(
                        "INSERT INTO operating_measurement_pending(subject,attempt,target) VALUES(?1,?2,?3)",
                        params![bytes(&c.subject)?, attempt, target],
                    )
                    .map_err(db)?;
            }
        }
        if d.next.as_ref() == old.as_ref().map(|(_, record)| record) {
            d.revision = c.revision;
        }
        owners.revalidate(c, &q.cut)?;
        let prepared: Option<(Vec<u8>, Vec<u8>)> = self
            .connection
            .query_row(
                "SELECT request,result FROM operating_prepared WHERE id=?1",
                [bytes(&c.id)?],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((request, result)) = prepared {
            let original: Decision = decode(&result)?;
            if request != bytes(c)? {
                return Err(refused(Refusal::Conflict));
            }
            if original.row != d.row
                || original.revision != d.revision
                || original.next != d.next
                || original.refusal != d.refusal
                || original.publications != d.publications
                || original.effects != d.effects
            {
                return Err(refused(Refusal::UnsettledCustody));
            }
            d = original;
        } else {
            self.connection
                .execute(
                    "INSERT INTO operating_prepared VALUES(?1,?2,?3,?4)",
                    params![bytes(&c.id)?, bytes(c)?, bytes(&q.cut)?, bytes(&d)?],
                )
                .map_err(db)?;
        }
        if old.is_some() && d.revision != c.revision {
            self.pend(c, owners)?
        }
        self.commit(c, d, None)
    }
    #[implements("FR-1693-AC-2", "FR-1695-AC-3", "FR-1628-AC-1")]
    fn commit(
        &mut self,
        c: &Command,
        mut d: Decision,
        recovery: Option<(&Recovery, &OriginalEvidence)>,
    ) -> Result<Decision, ContractError> {
        let old = self.read(&c.subject)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db)?;
        let actual: Option<u64> = tx
            .query_row(
                "SELECT revision FROM operating_current WHERE subject=?1",
                [bytes(&c.subject)?],
                |r| r.get(0),
            )
            .optional()
            .map_err(db)?;
        if actual.unwrap_or(0) != c.revision {
            return Err(refused(Refusal::StaleRevision));
        }
        let fence: Option<Vec<u8>> = tx
            .query_row(
                "SELECT request FROM operating_fence WHERE subject=?1 AND operation=?2",
                params![bytes(&c.subject)?, bytes(&c.id)?],
                |row| row.get(0),
            )
            .optional()
            .map_err(db)?;
        if fence.as_deref() != Some(bytes(c)?.as_slice()) {
            return Err(refused(Refusal::UnsettledCustody));
        }
        if let Some(Record::Release(r)) = &d.next {
            {
                let subject = bytes(&c.subject)?;
                let project = bytes(&r.candidate.project)?;
                if matches!(r.state, release::State::Confirmed | release::State::Withdrawn) {
                    tx.execute(
                        "DELETE FROM operating_open_project WHERE project=?1 AND subject=?2",
                        params![project, subject],
                    )
                    .map_err(db)?;
                } else {
                    let existing: Option<Vec<u8>> = tx
                        .query_row(
                            "SELECT subject FROM operating_open_project WHERE project=?1",
                            [&project],
                            |row| row.get(0),
                        )
                        .optional()
                        .map_err(db)?;
                    if existing.is_some_and(|existing| existing != subject) {
                        return Err(refused(Refusal::Conflict));
                    }
                    tx.execute(
                        "INSERT OR IGNORE INTO operating_open_project VALUES(?1,?2)",
                        params![project, subject],
                    )
                    .map_err(db)?;
                }
                for entry in &r.candidate.entries {
                    let existing: Option<Vec<u8>> = tx
                        .query_row(
                            "SELECT subject FROM operating_release_index WHERE repository=?1",
                            [bytes(&entry.repository)?],
                            |r| r.get(0),
                        )
                        .optional()
                        .map_err(db)?;
                    if existing.is_some_and(|existing| existing != subject) {
                        return Err(refused(Refusal::Conflict));
                    }
                    tx.execute(
                        "INSERT OR IGNORE INTO operating_release_index VALUES(?1,?2)",
                        params![bytes(&entry.repository)?, bytes(&c.subject)?],
                    )
                    .map_err(db)?;
                }
                if r.candidate.reason == release::Reason::ProjectFinished {
                    let prior: Option<Vec<u8>> = tx
                        .query_row(
                            "SELECT subject FROM operating_finished_project WHERE project=?1",
                            [bytes(&r.candidate.project)?],
                            |row| row.get(0),
                        )
                        .optional()
                        .map_err(db)?;
                    if prior.is_some_and(|existing| existing != subject) {
                        return Err(refused(Refusal::Conflict));
                    }
                    tx.execute(
                        "INSERT OR IGNORE INTO operating_finished_project VALUES(?1,?2)",
                        params![bytes(&r.candidate.project)?, bytes(&c.subject)?],
                    )
                    .map_err(db)?;
                }
                if let Some((_, Record::Release(previous))) = &old {
                    for entry in &previous.candidate.entries {
                        if !r
                            .candidate
                            .entries
                            .iter()
                            .any(|current| current.repository == entry.repository)
                        {
                            tx.execute("DELETE FROM operating_release_index WHERE repository=?1 AND subject=?2",params![bytes(&entry.repository)?,&subject]).map_err(db)?;
                        }
                    }
                }
            }
            if matches!(
                r.state,
                release::State::Confirmed | release::State::Withdrawn
            ) {
                tx.execute(
                    "DELETE FROM operating_open_project WHERE subject=?1",
                    [bytes(&c.subject)?],
                )
                .map_err(db)?;
                tx.execute(
                    "DELETE FROM operating_release_index WHERE subject=?1",
                    [bytes(&c.subject)?],
                )
                .map_err(db)?;
            }
        }
        for publication in &mut d.publications {
            let old: Option<Vec<u8>> = tx
                .query_row(
                    "SELECT payload FROM operating_outbox WHERE id=?1",
                    [bytes(&publication.id)?],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)?;
            if let Some(original) = old {
                let original: Publication = decode(&original)?;
                if publication.kind != "E244"
                    || original.kind != "E244"
                    || original.subject != publication.subject
                {
                    return Err(refused(Refusal::Conflict));
                }
                *publication = original;
            } else {
                tx.execute(
                    "INSERT INTO operating_outbox VALUES(?1,?2)",
                    params![bytes(&publication.id)?, bytes(publication)?],
                )
                .map_err(db)?;
            }
        }
        if let Some(record) = &d.next {
            tx.execute("INSERT INTO operating_current VALUES(?1,?2,?3) ON CONFLICT(subject) DO UPDATE SET revision=excluded.revision,record=excluded.record",params![bytes(&c.subject)?,version(d.revision)?,bytes(record)?]).map_err(db)?;
        }
        if matches!(c.action, Action::Measurement(_))
            && matches!(
                d.next.as_ref(),
                Some(Record::Measurement(record)) if record.journal.is_some()
            )
        {
            tx.execute(
                "DELETE FROM operating_measurement_pending WHERE subject=?1",
                [bytes(&c.subject)?],
            )
            .map_err(db)?;
        }
        tx.execute(
            "INSERT INTO operating_commands VALUES(?1,?2,?3)",
            params![bytes(&c.id)?, bytes(c)?, bytes(&d)?],
        )
        .map_err(db)?;
        tx.execute(
            "INSERT INTO operating_inputs VALUES(?1,?2,?3)",
            params![original_key(c)?, logical_input(c)?, bytes(&d)?],
        )
        .map_err(db)?;
        tx.execute(
            "DELETE FROM operating_fence WHERE subject=?1 AND operation=?2",
            params![bytes(&c.subject)?, bytes(&c.id)?],
        )
        .map_err(db)?;
        if let Some((request, authorization)) = recovery {
            tx.execute(
                "INSERT INTO operating_recovery VALUES(?1,?2,?3,?4)",
                params![
                    bytes(&request.id)?,
                    bytes(request)?,
                    bytes(&d)?,
                    bytes(authorization)?
                ],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)?;
        Ok(d)
    }
    /// Finish only a captured original source write under qualified current handling authority.
    /// Native readback and all resulting facts retain the original operation and issuance proof.
    #[implements("FR-1693-AC-4", "FR-1695-AC-4", "FR-1628-AC-3", "FR-1628-AC-6")]
    pub fn recover_original(
        &mut self,
        r: &Recovery,
        owners: &mut impl Owners,
    ) -> Result<Decision, ContractError> {
        r.id.validate()?;
        r.operation.validate()?;
        r.subject.validate()?;
        r.handler.validate()?;
        r.original.validate()?;
        let recorded: Option<(Vec<u8>, Vec<u8>)> = self
            .connection
            .query_row(
                "SELECT request,result FROM operating_recovery WHERE id=?1",
                [bytes(&r.id)?],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((request, result)) = recorded {
            if request != bytes(r)? {
                return Err(refused(Refusal::Conflict));
            }
            return decode(&result);
        }
        let prepared: Option<(Vec<u8>, Vec<u8>, Vec<u8>)> = self
            .connection
            .query_row(
                "SELECT request,cut,result FROM operating_prepared WHERE id=?1",
                [bytes(&r.operation)?],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(db)?;
        let (request, cut, result) = prepared.ok_or_else(|| {
            failure(
                ErrorCode::NoRecord,
                "original prepared source operation is unavailable",
            )
        })?;
        let c: Command = decode(&request)?;
        let cut: Readback = decode(&cut)?;
        let d: Decision = decode(&result)?;
        if c.id != r.operation
            || c.subject != r.subject
            || cut.command != c.id
            || cut.subject != c.subject
            || cut.revision != c.revision
        {
            return Err(refused(Refusal::WrongScope));
        }
        let authorization = owners.recover(r, &c, &cut)?;
        authorization.validate()?;
        if let Some(original) = self.replay(&c)? {
            self.connection
                .execute(
                    "INSERT INTO operating_recovery VALUES(?1,?2,?3,?4)",
                    params![
                        bytes(&r.id)?,
                        bytes(r)?,
                        bytes(&original)?,
                        bytes(&authorization)?
                    ],
                )
                .map_err(db)?;
            return Ok(original);
        }
        self.fence(&c.subject, &c.id, &request)?;
        let pending: Option<Vec<u8>> = self
            .connection
            .query_row(
                "SELECT request FROM operating_pending WHERE id=?1",
                [bytes(&c.id)?],
                |row| row.get(0),
            )
            .optional()
            .map_err(db)?;
        let Some(pending) = pending else {
            let source = SubjectRevision {
                subject: c.subject.clone(),
                revision: c.revision.to_string(),
            };
            if owners.domain(&source)?.is_some() {
                return Err(failure(
                    ErrorCode::NoRecord,
                    "original native pend capture is unavailable",
                ));
            }
            return self.commit(&c, d, Some((r, &authorization)));
        };
        let pending: PendSourcePermissionDomain = codec::decode(&pending)?;
        if pending.operation != c.id
            || pending.domain.source
                != (SubjectRevision {
                    subject: c.subject.clone(),
                    revision: c.revision.to_string(),
                })
            || pending.causal_input != c.original
            || pending.invalidation.bytes != request
        {
            return Err(refused(Refusal::WrongScope));
        }
        let query = ReadOriginalGroupPermissionDisposition {
            operation: pending.operation.clone(),
            domain: pending.domain.clone(),
        };
        let original = owners.original_pend(&query)?;
        original.validate()?;
        if original.operation != pending.operation
            || original.domain != pending.domain
            || original.request_bytes != codec::encode(&pending)?
        {
            return Err(refused(Refusal::WrongScope));
        }
        self.connection
            .execute(
                "UPDATE operating_pending SET receipt=?2 WHERE id=?1",
                params![bytes(&c.id)?, codec::encode(&original)?],
            )
            .map_err(db)?;
        self.commit(&c, d, Some((r, &authorization)))
    }
}
