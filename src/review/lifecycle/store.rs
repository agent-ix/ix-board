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

/// Protected owner database with durable source fences across connections and native calls.
pub struct Store {
    pub(super) connection: Connection,
}
struct SourceFence {
    source: Vec<u8>,
    operation: Vec<u8>,
    request: Vec<u8>,
}
impl SourceFence {
    #[implements("FR-1685-AC-5", "FR-1686-AC-4")]
    fn release(&self, connection: &Connection) -> Result<(), ContractError> {
        let removed = connection
            .execute(
                "DELETE FROM review_source_fence WHERE source=?1 AND operation=?2 AND request=?3",
                params![&self.source, &self.operation, &self.request],
            )
            .map_err(db)?;
        if removed != 1 {
            return Err(failure(
                ErrorCode::Unavailable,
                "original source fence is unavailable",
            ));
        }
        Ok(())
    }
}
fn failure(code: ErrorCode, message: &'static str) -> ContractError {
    ContractError::new(code, message)
}
pub(super) fn canonical_event_ref(reference: &QualifiedRef) -> bool {
    reference.issuer == "ix://agent-ix/ix-board" && valid_event_ref(reference)
}
pub(super) fn valid_event_ref(reference: &QualifiedRef) -> bool {
    reference.kind == "event"
        && !reference.issuer.trim().is_empty()
        && !reference.issuer.chars().any(char::is_whitespace)
        && uuid::Uuid::parse_str(&reference.issued_id)
            .is_ok_and(|id| !id.is_nil() && id.hyphenated().to_string() == reference.issued_id)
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
fn persist_original_event(
    tx: &rusqlite::Transaction<'_>,
    event: &QualifiedRef,
    envelope: &[u8],
) -> Result<(), ContractError> {
    let id = bytes(event)?;
    tx.execute(
        "INSERT OR IGNORE INTO review_original_events VALUES (?1,?2)",
        params![&id, envelope],
    )
    .map_err(db)?;
    let original = tx
        .query_row(
            "SELECT envelope FROM review_original_events WHERE event=?1",
            [&id],
            |row| row.get::<_, Vec<u8>>(0),
        )
        .map_err(db)?;
    if original != envelope {
        return Err(refusal(Refusal::Conflict));
    }
    Ok(())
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
    #[implements("FR-1685-AC-4", "FR-1686-AC-4")]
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
    #[implements("FR-1685-AC-4", "FR-1686-AC-4")]
    pub fn from_connection(connection: Connection) -> Result<Self, ContractError> {
        let tables: Vec<String> = {
            let mut q=connection.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%'").map_err(db)?;
            q.query_map([], |r| r.get(0))
                .map_err(db)?
                .collect::<Result<_, _>>()
                .map_err(db)?
        };
        if !tables.is_empty() && !tables.iter().any(|name| name == "review_owner_meta") {
            return Err(failure(
                ErrorCode::UnsupportedVersion,
                "database is not a review owner store",
            ));
        }
        if tables.iter().any(|name| name == "review_owner_meta") {
            let version = connection
                .query_row("SELECT version FROM review_owner_meta", [], |r| {
                    r.get::<_, u64>(0)
                })
                .map_err(db)?;
            if version != 1 {
                return Err(failure(
                    ErrorCode::UnsupportedVersion,
                    "review owner schema version differs",
                ));
            }
        }
        connection.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;
        CREATE TABLE IF NOT EXISTS review_owner_meta (version INTEGER PRIMARY KEY CHECK(version=1));
        INSERT OR IGNORE INTO review_owner_meta VALUES (1);
        CREATE TABLE IF NOT EXISTS review_input_keys (id BLOB PRIMARY KEY, request BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_current (id BLOB PRIMARY KEY, revision INTEGER NOT NULL, payload BLOB NOT NULL, live BLOB UNIQUE);
        CREATE TABLE IF NOT EXISTS review_commands (id BLOB PRIMARY KEY, request BLOB NOT NULL, result BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_outbox (id BLOB PRIMARY KEY, payload BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_pending (id BLOB PRIMARY KEY, request BLOB NOT NULL, receipt BLOB);
        CREATE TABLE IF NOT EXISTS review_enrollment (id BLOB PRIMARY KEY, request BLOB NOT NULL, receipt BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_source_fence (source BLOB PRIMARY KEY, operation BLOB NOT NULL, request BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_intake (id BLOB PRIMARY KEY, review_id BLOB NOT NULL, payload BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_intake_original (id BLOB PRIMARY KEY, request BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_history (command BLOB PRIMARY KEY, payload BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_original_events (event BLOB PRIMARY KEY, envelope BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_clock (id BLOB PRIMARY KEY, request BLOB NOT NULL, receipt BLOB NOT NULL);
        CREATE TABLE IF NOT EXISTS review_rejections (id BLOB PRIMARY KEY, request BLOB NOT NULL, result BLOB NOT NULL);").map_err(db)?;
        Ok(Self { connection })
    }
    #[implements("FR-1685-AC-5", "FR-1686-AC-4")]
    fn fence(
        &mut self,
        current: &Record,
        operation: &QualifiedRef,
        request: Vec<u8>,
    ) -> Result<SourceFence, ContractError> {
        let fence = SourceFence {
            source: bytes(&current.source())?,
            operation: bytes(operation)?,
            request,
        };
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db)?;
        let actual = tx
            .query_row(
                "SELECT revision FROM review_current WHERE id=?1",
                [bytes(&(&current.scope.review, current.scope.round))?],
                |r| r.get::<_, u64>(0),
            )
            .optional()
            .map_err(db)?;
        if actual != Some(current.revision) {
            return Err(refusal(Refusal::StaleRevision));
        }
        tx.execute(
            "INSERT OR IGNORE INTO review_source_fence VALUES (?1,?2,?3)",
            params![&fence.source, &fence.operation, &fence.request],
        )
        .map_err(db)?;
        let original = tx
            .query_row(
                "SELECT operation,request FROM review_source_fence WHERE source=?1",
                [&fence.source],
                |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .map_err(db)?;
        if original.0 == fence.operation && original.1 != fence.request {
            return Err(refusal(Refusal::Conflict));
        }
        if original.0 != fence.operation {
            return Err(failure(
                ErrorCode::Unavailable,
                "source has an unsettled original operation",
            ));
        }
        // Commit before calling native: cancellation or a lost reply cannot let another
        // connection enroll or invalidate this source until the original operation recovers.
        tx.commit().map_err(db)?;
        Ok(fence)
    }
    #[implements("FR-1685-AC-4", "FR-1686-AC-4")]
    fn claim_input(&self, c: &Command) -> Result<(), ContractError> {
        self.connection
            .execute(
                "INSERT OR IGNORE INTO review_input_keys VALUES (?1,?2)",
                params![bytes(&c.id)?, bytes(c)?],
            )
            .map_err(db)?;
        let original = self
            .connection
            .query_row(
                "SELECT request FROM review_input_keys WHERE id=?1",
                [bytes(&c.id)?],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .map_err(db)?;
        if original != bytes(c)? {
            return Err(refusal(Refusal::Conflict));
        }
        Ok(())
    }
    /// Read only the durable original owner record, never provider applicability inferred from comments.
    #[implements("FR-1685-AC-4", "FR-1686-AC-4")]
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
    #[implements("FR-1685-AC-4", "FR-1686-AC-4")]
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
            Some((original, result)) => {
                // Older owner rows were serialized before program_revision became an
                // explicit optional field. Compare decoded originals as well as bytes so
                // an absent legacy null field does not turn a lost-response retry into a
                // conflicting command after upgrade.
                let same = original == bytes(c)?
                    || decode::<Command>(&original).is_ok_and(|prior| prior == *c);
                if same {
                    let decision = decode(&result).map_err(|_| {
                        failure(
                            ErrorCode::Unavailable,
                            "legacy accepted decision has no safe replay codec",
                        )
                    })?;
                    Ok(Some(decision))
                } else {
                    Err(refusal(Refusal::Conflict))
                }
            }
            None => Ok(None),
        }
    }
    /// Read exact original outbox bytes. A transport can retry delivery without reissuing an event.
    #[implements("FR-1685-AC-4", "FR-1686-AC-4")]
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
    /// Read exact original FR-020 envelope bytes for the protected Quoin owner callback.
    #[implements("FR-1685-AC-4", "FR-1686-AC-4")]
    pub(super) fn original_event(
        &self,
        event: &QualifiedRef,
    ) -> Result<Option<Vec<u8>>, ContractError> {
        self.connection
            .query_row(
                "SELECT envelope FROM review_original_events WHERE event=?1",
                [bytes(event)?],
                |row| row.get(0),
            )
            .optional()
            .map_err(db)
    }
    /// Find the durable current owner record whose exact original issued this event.
    /// Legacy rows without an original event identity remain unmatchable.
    pub(super) fn record_for_event(
        &self,
        event: &QualifiedRef,
    ) -> Result<Option<Record>, ContractError> {
        let Some(envelope) = self.original_event(event)? else {
            return Ok(None);
        };
        let envelope: serde_json::Value = decode(&envelope)?;
        let subject_kind = envelope
            .get("subject_kind")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| failure(ErrorCode::Unreadable, "event subject kind is absent"))?;
        let subject_id = envelope
            .get("subject_id")
            .and_then(|value| value.get("id"))
            .or_else(|| {
                envelope
                    .get("subject_id")
                    .and_then(|value| value.get("issued_id"))
            })
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| failure(ErrorCode::Unreadable, "event subject identity is absent"))?;
        let mut query = self
            .connection
            .prepare("SELECT payload FROM review_current ORDER BY id")
            .map_err(db)?;
        let records = query
            .query_map([], |row| row.get::<_, Vec<u8>>(0))
            .map_err(db)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db)?;
        let mut subject_match = None;
        for payload in records {
            let record: Record = decode(&payload)?;
            let exact = record.recorded_event.as_ref() == Some(event)
                || record
                    .supersession
                    .as_ref()
                    .is_some_and(|original| original.source.subject == *event)
                || record.findings.iter().any(|finding| {
                    finding.original_event.as_ref() == Some(event)
                        || finding
                            .proposal_events
                            .iter()
                            .flatten()
                            .any(|original| original == event)
                        || finding.verification_event.as_ref() == Some(event)
                        || finding.disposition_event.as_ref() == Some(event)
                });
            if exact {
                return Ok(Some(record));
            }
            let matches = match subject_kind {
                "review" => record.scope.review.issued_id == subject_id,
                "finding" => record
                    .findings
                    .iter()
                    .any(|finding| finding.original.id.issued_id == subject_id),
                _ => false,
            } || record
                .supersession
                .as_ref()
                .is_some_and(|original| original.source.subject == *event);
            if matches {
                if subject_match.is_some() {
                    return Err(failure(
                        ErrorCode::Unavailable,
                        "event subject maps to more than one review round",
                    ));
                }
                subject_match = Some(record);
            }
        }
        Ok(subject_match)
    }
    /// Locate a staged E192 original that has not yet joined M45 current state.
    pub(super) fn staged_command_for_event(
        &self,
        event: &QualifiedRef,
    ) -> Result<Option<Command>, ContractError> {
        let mut query = self
            .connection
            .prepare("SELECT request FROM review_intake_original ORDER BY id")
            .map_err(db)?;
        let requests = query
            .query_map([], |row| row.get::<_, Vec<u8>>(0))
            .map_err(db)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(db)?;
        for request in requests {
            let command: Command = decode(&request)?;
            if command.id == *event {
                return Ok(Some(command));
            }
        }
        Ok(None)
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
        let (round, _) = r
            .key
            .source
            .revision
            .split_once('/')
            .ok_or_else(|| refusal(Refusal::WrongScope))?;
        let round = round
            .parse::<u64>()
            .map_err(|_| refusal(Refusal::WrongScope))?;
        let payload = self
            .connection
            .query_row(
                "SELECT payload FROM review_current WHERE id=?1",
                [bytes(&(&r.key.source.subject, round))?],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(db)?
            .ok_or_else(|| refusal(Refusal::WrongScope))?;
        let current: Record = decode(&payload)?;
        if current.source() != r.key.source
            || current.scope.case != r.key.scope.case
            || current.scope.assignment != r.key.scope.assignment
            || current.scope.epoch != r.key.scope.assignment_epoch
        {
            return Err(refusal(Refusal::WrongScope));
        }
        let fence = self.fence(&current, &r.operation, request.clone())?;
        let query = ReadOriginalPermissionDisposition {
            operation: r.operation.clone(),
            key: r.key.clone(),
        };
        let original = match p.registration(&query) {
            Ok(original) => original,
            Err(e) if e.code == ErrorCode::NoRecord => {
                p.register(r)?;
                p.registration(&query)?
            }
            Err(e) => return Err(e),
        };
        original.validate()?;
        if original.request_bytes != request
            || original.key != r.key
            || original.operation != r.operation
            || original.status != PermissionStatus::Valid
        {
            return Err(refusal(Refusal::WrongScope));
        }
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db)?;
        let actual = tx
            .query_row(
                "SELECT revision FROM review_current WHERE id=?1",
                [bytes(&(&current.scope.review, current.scope.round))?],
                |row| row.get::<_, u64>(0),
            )
            .map_err(db)?;
        if actual != current.revision {
            return Err(refusal(Refusal::StaleRevision));
        }
        tx.execute(
            "INSERT INTO review_enrollment VALUES (?1,?2,?3)",
            params![id, request, codec::encode(&original)?],
        )
        .map_err(db)?;
        fence.release(&tx)?;
        tx.commit().map_err(db)
    }
    /// Canonical E192 intake may precede E191. Only a matching complete inventory exposes Open.
    #[implements("FR-1686-AC-1", "FR-1686-AC-4")]
    pub fn stage_finding(
        &mut self,
        c: &Command,
        f: &Finding,
        p: &mut impl Owners,
    ) -> Result<(), ContractError> {
        c.validate()?;
        if !canonical_event_ref(&c.id) {
            return Err(failure(
                ErrorCode::InvalidInput,
                "E192 source identity must be its canonical issuer-qualified event UUID",
            ));
        }
        if !matches!(&c.action,Action::OpenFinding{assertion} if assertion==f) {
            return Err(refusal(Refusal::WrongScope));
        }
        let original = self
            .connection
            .query_row(
                "SELECT request FROM review_intake_original WHERE id=?1",
                [bytes(&f.id)?],
                |row| row.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(db)?;
        if let Some(original) = original {
            return if original == bytes(c)? {
                Ok(())
            } else {
                Err(refusal(Refusal::Conflict))
            };
        }
        if self.replay(c)?.is_some() {
            return Ok(());
        }
        let q = qualify(c, p)?;
        self.claim_input(c)?;
        let a = transition::actor(&c.scope, &q, "review").map_err(refusal)?;
        transition::independent(&c.scope, a).map_err(refusal)?;
        if f.author != a.principal
            || !c.scope.subject.members.contains(&f.member)
            || f.evidence.is_empty()
        {
            return Err(refusal(Refusal::WrongScope));
        }
        let current = self.read(c)?;
        let mut admission = None;
        let mut fence = None;
        if let Some(r) = &current {
            if r.revision != c.revision {
                return Err(refusal(Refusal::StaleRevision));
            }
            if r.recorded && !r.findings.iter().any(|old| old.original == *f) {
                return Err(refusal(Refusal::IncompleteInventory));
            }
            if r.recorded {
                let mut next = r.clone();
                let target = next
                    .findings
                    .iter_mut()
                    .find(|old| old.original == *f)
                    .ok_or_else(|| refusal(Refusal::WrongScope))?;
                if !target.exposed {
                    target.exposed = true;
                    target.original_event = Some(c.id.clone());
                    next.revision = next
                        .revision
                        .checked_add(1)
                        .ok_or_else(|| refusal(Refusal::Conflict))?;
                    fence = Some(self.fence(r, &c.id, bytes(c)?)?);
                    self.pend(c, r, p)?;
                    admission = Some(Decision {
                        row: "M46-Admission".into(),
                        next,
                        refusal: None,
                        events: vec![],
                        effects: vec![],
                        evidence: q.evidence.clone(),
                    });
                }
            }
        }
        let id = bytes(&f.id)?;
        let payload = bytes(f)?;
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(db)?;
        if let Some(r) = &current {
            let actual = tx
                .query_row(
                    "SELECT revision FROM review_current WHERE id=?1",
                    [key(c)?],
                    |row| row.get::<_, u64>(0),
                )
                .map_err(db)?;
            if actual != r.revision {
                return Err(refusal(Refusal::StaleRevision));
            }
        }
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
            let prior = tx
                .query_row(
                    "SELECT request FROM review_intake_original WHERE id=?1",
                    [&id],
                    |row| row.get::<_, Vec<u8>>(0),
                )
                .map_err(db)?;
            if prior != bytes(c)? {
                return Err(refusal(Refusal::Conflict));
            }
        } else {
            tx.execute(
                "INSERT INTO review_intake_original VALUES (?1,?2)",
                params![&id, bytes(c)?],
            )
            .map_err(db)?;
            tx.execute(
                "INSERT INTO review_intake VALUES (?1,?2,?3)",
                params![id, key(c)?, payload],
            )
            .map_err(db)?;
            let publication = Publication::E192 {
                body: FindingOpened {
                    occurred_at: c.occurred_at.clone(),
                    review: ReviewIdentity {
                        id: c.scope.review.issued_id.clone(),
                    },
                    finding: f.clone(),
                    evidence: f.evidence.clone(),
                    severity: FindingSeverity {
                        level: f.severity.clone(),
                    },
                },
            };
            let (event_ref, envelope) = owner_source::envelope(c, &q, &publication)?;
            tx.execute(
                "INSERT INTO review_outbox VALUES (?1,?2)",
                params![bytes(&("E192", &f.id))?, bytes(&publication)?],
            )
            .map_err(db)?;
            persist_original_event(&tx, &event_ref, &envelope)?;
        }
        if let Some(d) = admission {
            tx.execute(
                "UPDATE review_current SET revision=?2,payload=?3 WHERE id=?1",
                params![key(c)?, d.next.revision, bytes(&d.next)?],
            )
            .map_err(db)?;
            tx.execute(
                "INSERT INTO review_commands VALUES (?1,?2,?3)",
                params![bytes(&c.id)?, bytes(c)?, bytes(&d)?],
            )
            .map_err(db)?;
            tx.execute(
                "INSERT INTO review_history VALUES (?1,?2)",
                params![bytes(&c.id)?, bytes(&d.next)?],
            )
            .map_err(db)?;
        }
        if let Some(fence) = fence {
            fence.release(&tx)?;
        }
        tx.commit().map_err(db)
    }
    #[implements("FR-1685-AC-5", "FR-1686-AC-4")]
    fn pend(&mut self, c: &Command, r: &Record, p: &mut impl Owners) -> Result<(), ContractError> {
        // The native domain resolver authenticates positive non-enrollment. Unknown is an error.
        let Some(domain) = p.domain(r)? else {
            return Ok(());
        };
        if domain.source != r.source() {
            return Err(refusal(Refusal::WrongScope));
        }
        let request = PendSourcePermissionDomain {
            operation: c.id.clone(),
            domain,
            invalidation: OriginalEvidence {
                source: c.original.source.clone(),
                bytes: bytes(c)?,
            },
            causal_input: c.original.clone(),
            previous_owner_revision: r.source().revision,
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
                p.original_pend(&query)?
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
        // Check the exact original before applying current ingress guards. Historical
        // accepted commands can predate fields or UUID policy tightened in this schema.
        if let Some(d) = self.replay(c)? {
            return Ok(d);
        }
        if matches!(
            c.action,
            Action::Propose { .. } | Action::RequestVerification {} | Action::Dispose { .. }
        ) && !canonical_event_ref(&c.id)
        {
            return Err(failure(
                ErrorCode::InvalidInput,
                "E193/E194/E195 source identity must be its canonical issuer-qualified event UUID",
            ));
        }
        if matches!(c.action, Action::Admit { .. }) && !valid_event_ref(&c.original.source.subject)
        {
            return Err(failure(
                ErrorCode::InvalidInput,
                "M45 admission source identity must be a canonical event UUID",
            ));
        }
        if matches!(
            c.action,
            Action::ObservePosting {}
                | Action::OpenFinding { .. }
                | Action::Propose { .. }
                | Action::RequestVerification {}
                | Action::Dispose { .. }
                | Action::ApplySupersession {}
                | Action::Withdraw {}
        ) && !valid_event_ref(&c.original.source.subject)
        {
            return Err(failure(
                ErrorCode::InvalidInput,
                "original event cause must be an issuer-qualified UUID",
            ));
        }
        codec::encode(c)?;
        let pending = self
            .connection
            .query_row(
                "SELECT request FROM review_pending WHERE id=?1",
                [bytes(&c.id)?],
                |r| r.get::<_, Vec<u8>>(0),
            )
            .optional()
            .map_err(db)?;
        if let Some(pending) = pending {
            let original: PendSourcePermissionDomain = codec::decode(&pending)?;
            if original.invalidation.bytes != bytes(c)? {
                return Err(refusal(Refusal::Conflict));
            }
        }
        let rejected = self
            .connection
            .query_row(
                "SELECT request,result FROM review_rejections WHERE id=?1",
                [bytes(&c.id)?],
                |r| Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, Vec<u8>>(1)?)),
            )
            .optional()
            .map_err(db)?;
        if let Some((original, result)) = rejected {
            return if original == bytes(c)? {
                Err(decode(&result)?)
            } else {
                Err(refusal(Refusal::Conflict))
            };
        }
        let result = self.execute_new(c, p);
        if let Err(e) = &result {
            // Owner-qualified refusal observations are durable; transport/pend uncertainty is
            // recoverable under the original pending operation and is never sealed as a refusal.
            if e.context.contains_key("reason") {
                self.connection
                    .execute(
                        "INSERT OR IGNORE INTO review_rejections VALUES (?1,?2,?3)",
                        params![bytes(&c.id)?, bytes(c)?, bytes(e)?],
                    )
                    .map_err(db)?;
            }
        }
        result
    }
    #[implements("FR-1685-AC-3", "FR-1685-AC-4", "FR-1686-AC-4")]
    fn execute_new(&mut self, c: &Command, p: &mut impl Owners) -> Result<Decision, ContractError> {
        let current = self.read(c)?;
        let q = qualify(c, p)?;
        if matches!(c.action, Action::ApplySupersession {})
            && q.facts.retirement_kind == Some(RetirementKind::Supersession)
            && q.facts
                .retirement
                .as_ref()
                .is_none_or(|e| !canonical_event_ref(&e.source.subject))
        {
            return Err(failure(
                ErrorCode::InvalidInput,
                "E196 source identity must be its canonical issuer-qualified event UUID",
            ));
        }
        self.claim_input(c)?;
        let mut decision = match &current {
            None => transition::admit(c, &q),
            Some(r) => transition::transition(r, c, &q),
        }
        .map_err(refusal)?;
        if decision.next.recorded && current.as_ref().is_none_or(|r| !r.recorded) {
            let posting = q
                .sources
                .iter()
                .find(|source| source.owner == Source::Posting)
                .ok_or_else(|| refusal(Refusal::UnknownEvidence))?;
            decision.next.recording_cause = Some(c.original.source.subject.clone());
            decision.next.recording_authority = Some(posting.original.source.clone());
        }
        let mut fence = None;
        if let Some(r) = &current
            && decision.next != *r
            && decision.refusal.is_none()
        {
            fence = Some(self.fence(r, &c.id, bytes(c)?)?);
            if !matches!(c.action, Action::ReadReceipt {}) {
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
                if let Some((review, payload)) = prior
                    && (review != id || payload != bytes(&f.original)?)
                {
                    return Err(refusal(Refusal::Conflict));
                }
            }
            for f in &mut decision.next.findings {
                let staged = tx
                    .query_row(
                        "SELECT payload FROM review_intake WHERE id=?1 AND review_id=?2",
                        params![bytes(&f.original.id)?, &id],
                        |row| row.get::<_, Vec<u8>>(0),
                    )
                    .optional()
                    .map_err(db)?;
                f.exposed = staged == Some(bytes(&f.original)?);
                // FR-1686 permits a complete E191 finding inventory before the
                // original E192 arrives. Keep that member unexposed with unknown
                // event identity; stage_finding attaches the original atomically.
                if let Some(request) = tx
                    .query_row(
                        "SELECT request FROM review_intake_original WHERE id=?1",
                        [bytes(&f.original.id)?],
                        |row| row.get::<_, Vec<u8>>(0),
                    )
                    .optional()
                    .map_err(db)?
                {
                    let original: Command = decode(&request)?;
                    if !canonical_event_ref(&original.id) {
                        return Err(failure(
                            ErrorCode::InvalidInput,
                            "staged E192 original identity is not a canonical event UUID",
                        ));
                    }
                    f.original_event = Some(original.id);
                } else {
                    f.original_event = None;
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
            let (event_ref, envelope) = owner_source::envelope(c, &q, event)?;
            tx.execute(
                "INSERT INTO review_outbox VALUES (?1,?2)",
                params![
                    bytes(&(&c.scope.review, c.scope.round, &decision.row, index))?,
                    bytes(event)?
                ],
            )
            .map_err(db)?;
            persist_original_event(&tx, &event_ref, &envelope)?;
        }
        // E193/E194/E195 canonical intake is retained once; projection never issues a second event.
        if let Some(event) = canonical(c, &decision, &q)? {
            let (event_ref, envelope) = owner_source::envelope(c, &q, &event)?;
            tx.execute(
                "INSERT INTO review_outbox VALUES (?1,?2)",
                params![&command_id, bytes(&event)?],
            )
            .map_err(db)?;
            persist_original_event(&tx, &event_ref, &envelope)?;
        }
        if let Some(fence) = fence {
            fence.release(&tx)?;
        }
        tx.commit().map_err(db)?;
        Ok(decision)
    }
}

#[implements("FR-1685-AC-4", "FR-1686-AC-2")]
fn canonical(
    c: &Command,
    d: &Decision,
    q: &Qualified,
) -> Result<Option<Publication>, ContractError> {
    if d.refusal.is_some() {
        return Ok(None);
    }
    let finding = || {
        d.next
            .findings
            .iter()
            .find(|f| Some(&f.original.id) == c.finding.as_ref())
            .map(|f| f.original.clone())
            .ok_or_else(|| refusal(Refusal::WrongScope))
    };
    let event = match &c.action {
        Action::Propose { proposal } => Publication::E193 {
            body: DispositionProposed {
                occurred_at: c.occurred_at.clone(),
                finding: finding()?,
                proposed_result: proposal.clone(),
                supporting_evidence: proposal.evidence.clone(),
            },
        },
        Action::RequestVerification {} => Publication::E194 {
            body: VerificationRequested {
                occurred_at: c.occurred_at.clone(),
                finding: finding()?,
                correction_head: GitCommit {
                    hash: q
                        .facts
                        .head
                        .clone()
                        .ok_or_else(|| refusal(Refusal::UnknownEvidence))?,
                },
                targeted_tests: q
                    .facts
                    .tests
                    .clone()
                    .ok_or_else(|| refusal(Refusal::UnknownEvidence))?,
            },
        },
        Action::Dispose { outcome } => Publication::E195 {
            body: FindingDisposed {
                occurred_at: c.occurred_at.clone(),
                finding: finding()?,
                outcome: FindingDisposition { result: *outcome },
                evidence: q.evidence.clone(),
                applicable_head: GitCommit {
                    hash: q
                        .facts
                        .head
                        .clone()
                        .ok_or_else(|| refusal(Refusal::UnknownEvidence))?,
                },
            },
        },
        Action::Withdraw {} => Publication::E420 {
            body: ReviewWithdrawn {
                occurred_at: c.occurred_at.clone(),
                review: c.scope.review.clone(),
                cause: q
                    .facts
                    .retirement
                    .clone()
                    .ok_or_else(|| refusal(Refusal::UnknownEvidence))?,
                open_findings: d
                    .next
                    .findings
                    .iter()
                    .filter(|f| !f.state.terminal())
                    .map(|f| f.original.clone())
                    .collect(),
                carry_forward: q
                    .facts
                    .inventory
                    .as_ref()
                    .ok_or_else(|| refusal(Refusal::UnknownEvidence))?
                    .carried
                    .clone(),
            },
        },
        _ => return Ok(None),
    };
    Ok(Some(event))
}
