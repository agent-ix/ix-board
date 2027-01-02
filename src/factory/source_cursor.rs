// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! M54-T15 protected cursor commit and immutable E239 readback.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use super::{
    event::EventId,
    model::{CommitId, ProgramId, Repository, Timestamp},
};

/// Original Repo request. Selectors do not establish provider identity.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RepoRequest {
    pub(crate) program: ProgramId,
    pub(crate) scope_revision: u64,
    pub(crate) repositories: Vec<Repository>,
    pub(crate) since: Option<Timestamp>,
    pub(crate) through: Timestamp,
}

/// One immutable gap and its exact stream/cut within the original request.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RepairKey {
    pub(crate) program_instance: String,
    pub(crate) request: RepoRequest,
    pub(crate) gap: EventId,
    pub(crate) repository: Repository,
    pub(crate) stream: String,
    pub(crate) generation: u64,
    pub(crate) model_revision: String,
    pub(crate) cut: String,
}

/// Each independently qualified GitHub history facet.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(crate) enum Facet {
    Membership,
    Timeline,
    Push,
    Status,
    Mergeability,
}

const FACETS: [Facet; 5] = [
    Facet::Membership,
    Facet::Timeline,
    Facet::Push,
    Facet::Status,
    Facet::Mergeability,
];

/// Stable result codes for source progress and owner readback.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum Hold {
    #[error("M54 issuer or current native handler is not enrolled")]
    AuthorityUnavailable,
    #[error("original interval coverage is unavailable")]
    CoverageUnavailable,
    #[error("qualified E239 codec is unavailable")]
    CodecUnavailable,
    #[error("original E239 record is unavailable")]
    ReceiptUnavailable,
    #[error("cursor commit/readback is unavailable or uncertain")]
    StoreUnavailable,
    #[error("cursor or enrollment changed")]
    Stale,
    #[error("original key names different evidence")]
    Conflict,
    #[error("bounded repair work is unavailable")]
    WorkUnavailable,
}

/// Protected controller identity, constructed only by the owner adapter.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Issuer {
    pub(crate) principal: String,
    pub(crate) account: String,
    pub(crate) credential_namespace: String,
    pub(crate) repository_id: String,
    pub(crate) grant_revision: String,
}

impl Issuer {
    pub(crate) fn principal(&self) -> &str {
        &self.principal
    }

    pub(crate) fn account(&self) -> &str {
        &self.account
    }

    pub(crate) fn credential_namespace(&self) -> &str {
        &self.credential_namespace
    }

    pub(crate) fn repository_id(&self) -> &str {
        &self.repository_id
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Cursor {
    pub(crate) repair: RepairKey,
    pub(crate) revision: u64,
    pub(crate) watermark: Option<Timestamp>,
    pub(crate) repairing: bool,
    pub(crate) enrolled: Issuer,
}

/// Qualified, immutable original E239. The payload bytes are owned by the wire codec.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ResumeReceipt(StoredReceipt);

/// Immutable pull population and optional head/base pin from the provider seal.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PullCut {
    pub(crate) provider_id: String,
    pub(crate) revisions: Option<(CommitId, CommitId)>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StoredReceipt {
    pub(crate) operation: String,
    pub(crate) repair: RepairKey,
    pub(crate) issuer: Issuer,
    pub(crate) event_ref: String,
    pub(crate) watermark: Timestamp,
    pub(crate) completed_observation: Timestamp,
    pub(crate) page_record: String,
    pub(crate) coverage_seal: String,
    pub(crate) pulls: Vec<PullCut>,
    pub(crate) facets: BTreeMap<Facet, String>,
    pub(crate) canonical: Vec<u8>,
}

impl ResumeReceipt {
    pub(crate) fn repair(&self) -> &RepairKey {
        &self.0.repair
    }

    pub(crate) fn issuer(&self) -> &Issuer {
        &self.0.issuer
    }

    pub(crate) fn event_ref(&self) -> &str {
        &self.0.event_ref
    }

    pub(crate) fn watermark(&self) -> Timestamp {
        self.0.watermark
    }

    pub(crate) fn facets(&self) -> &BTreeMap<Facet, String> {
        &self.0.facets
    }

    pub(crate) fn canonical_bytes(&self) -> &[u8] {
        &self.0.canonical
    }
}

/// Inputs independently read from the current grant and the original provider seal.
/// The trusted adapter supplies it after decoding independently owned records.
#[derive(Clone)]
pub(crate) struct QualifiedRepair {
    pub(crate) expected: Cursor,
    pub(crate) receipt: StoredReceipt,
}

/// An exact original-operation key plus the caller's durable gap coordinates.
pub(crate) struct OriginalResume<'a> {
    pub(crate) operation: &'a str,
    pub(crate) repair: &'a RepairKey,
}

/// Current native read scope, distinct from the issuer's original workflow grant.
#[derive(Clone)]
pub(crate) struct NativeRead {
    pub(crate) repair: RepairKey,
    pub(crate) issuer: Issuer,
}

/// Protected M54 composition port. Implementations resolve grants, coverage and
/// canonical E239 from the independent owner sources. The caller supplies lookup
/// coordinates only. No provider fetch or issuance is part of either read.
// Only this module can enroll an implementation. Production currently has no
// authenticated adapter, so the sole production implementation holds.
mod owner {
    pub trait Sealed {}
}
pub(crate) trait ControllerEvidence: owner::Sealed {
    fn current_repair(&self, request: &OriginalResume<'_>) -> Result<QualifiedRepair, Hold>;
    fn native_read(&self, request: &OriginalResume<'_>) -> Result<NativeRead, Hold>;
}

/// The unenrolled route cannot resolve an M54 writer or native reader.
#[derive(Default)]
pub(crate) struct Unenrolled;
impl owner::Sealed for Unenrolled {}

impl ControllerEvidence for Unenrolled {
    fn current_repair(&self, _: &OriginalResume<'_>) -> Result<QualifiedRepair, Hold> {
        Err(Hold::AuthorityUnavailable)
    }

    fn native_read(&self, _: &OriginalResume<'_>) -> Result<NativeRead, Hold> {
        Err(Hold::AuthorityUnavailable)
    }
}

/// Protected owner adapter. The default configuration performs no reads or writes.
pub(crate) struct SourceCursor<E = Unenrolled> {
    ledger: Option<Connection>,
    evidence: E,
}

/// Public, ordinary-read continuation stored beside the existing Board cache. It is deliberately
/// separate from the protected M54 repair cursor below: an ordinary read has a bounded provider
/// continuation and a version cut, but does not issue or impersonate E239.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ObservationCursor {
    pub(crate) scope: String,
    /// Unique owner-issued identity for one observation attempt, stable only across its pages.
    pub(crate) generation: String,
    pub(crate) repository: Repository,
    pub(crate) scope_revision: u64,
    pub(crate) since: Option<Timestamp>,
    pub(crate) observation_bound: Timestamp,
    pub(crate) continuation: Option<String>,
    pub(crate) version_cut: String,
    pub(crate) pages: u32,
    pub(crate) complete: bool,
    /// Retained provider pull identities that a restarted update-ordered scan must
    /// encounter before its continuation can be considered reconciled.
    pub(crate) restart_keys: BTreeSet<String>,
    /// True while a stale-detail restart is reconciling retained pages with a fresh provider
    /// traversal. It must survive page checkpoints and process wakes.
    pub(crate) restart_mode: bool,
    /// Last update timestamp from the fresh provider traversal, used to validate ordering across
    /// opaque continuation pages after a wake.
    pub(crate) last_updated: Option<i64>,
    /// Per-facet positive receipt identities observed by the existing provider owners.
    pub(crate) facet_evidence: BTreeMap<Facet, BTreeSet<String>>,
    /// The last watermark accepted by complete facet coverage and downstream append. Ordinary
    /// page checkpoints never change it.
    pub(crate) committed_watermark: Option<Timestamp>,
    /// Canonical facts decoded from this page, co-written with the continuation so a crash cannot
    /// advance the provider cursor while losing the evidence that was read from it.
    pub(crate) verified_page: Vec<u8>,
}

/// SQLite owner for an ordinary M54 provider scan. A page checkpoint is only persisted after its
/// facts have been decoded and accepted by the caller; callers must discard an unfinished cursor
/// on interruption and advance the watermark only in the complete-page transaction.
pub(crate) struct ObservationCursorStore {
    connection: Connection,
}

impl ObservationCursorStore {
    pub(crate) fn open(path: &std::path::Path) -> rusqlite::Result<Self> {
        let connection = Connection::open(path)?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS m54_observation_cursor (
                scope TEXT PRIMARY KEY,
                generation TEXT NOT NULL DEFAULT '',
                repository TEXT NOT NULL,
                scope_revision INTEGER NOT NULL,
                since INTEGER,
                observation_bound INTEGER NOT NULL,
                continuation TEXT,
                version_cut TEXT NOT NULL,
                pages INTEGER NOT NULL,
                complete INTEGER NOT NULL CHECK (complete IN (0, 1)),
                restart_keys TEXT NOT NULL DEFAULT '[]',
                restart_mode INTEGER NOT NULL DEFAULT 0,
                last_updated INTEGER,
                verified_page BLOB NOT NULL DEFAULT X'',
                committed_watermark INTEGER,
                facet_evidence TEXT NOT NULL DEFAULT '{}'
            );
            CREATE TABLE IF NOT EXISTS m54_observation_page (
                scope TEXT NOT NULL,
                page INTEGER NOT NULL,
                body BLOB NOT NULL,
                PRIMARY KEY (scope, page),
                FOREIGN KEY (scope) REFERENCES m54_observation_cursor(scope) ON DELETE CASCADE
            );",
        )?;
        for (column, definition) in [
            ("generation", "TEXT NOT NULL DEFAULT ''"),
            ("restart_keys", "TEXT NOT NULL DEFAULT '[]'"),
            ("restart_mode", "INTEGER NOT NULL DEFAULT 0"),
            ("last_updated", "INTEGER"),
            ("verified_page", "BLOB NOT NULL DEFAULT X''"),
            ("committed_watermark", "INTEGER"),
            ("facet_evidence", "TEXT NOT NULL DEFAULT '{}'"),
        ] {
            let present = connection.query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('m54_observation_cursor') WHERE name = ?1)",
                [column],
                |row| row.get::<_, bool>(0),
            )?;
            if !present {
                connection.execute(
                    &format!("ALTER TABLE m54_observation_cursor ADD COLUMN {column} {definition}"),
                    [],
                )?;
            }
        }
        let legacy: Vec<String> = {
            let mut statement = connection
                .prepare("SELECT scope FROM m54_observation_cursor WHERE generation = ''")?;
            statement
                .query_map([], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?
        };
        for scope in legacy {
            connection.execute(
                "UPDATE m54_observation_cursor SET generation = ?2 WHERE scope = ?1 AND generation = ''",
                params![scope, uuid::Uuid::new_v4().to_string()],
            )?;
        }
        Ok(Self { connection })
    }

    pub(crate) fn load(&self, scope: &str) -> rusqlite::Result<Option<ObservationCursor>> {
        self.connection
            .query_row(
                "SELECT repository, scope_revision, since, observation_bound, continuation,
                        version_cut, pages, complete, verified_page, committed_watermark,
                        facet_evidence, generation, restart_keys, restart_mode, last_updated
                   FROM m54_observation_cursor WHERE scope = ?1",
                [scope],
                |row| {
                    Ok(ObservationCursor {
                        scope: scope.to_owned(),
                        repository: Repository::new(row.get::<_, String>(0)?).map_err(|error| {
                            rusqlite::Error::FromSqlConversionFailure(
                                0,
                                rusqlite::types::Type::Text,
                                Box::new(error),
                            )
                        })?,
                        scope_revision: row.get(1)?,
                        since: row
                            .get::<_, Option<i64>>(2)?
                            .map(Timestamp::from_millis)
                            .transpose()
                            .map_err(|error| {
                                rusqlite::Error::FromSqlConversionFailure(
                                    2,
                                    rusqlite::types::Type::Integer,
                                    Box::new(error),
                                )
                            })?,
                        observation_bound: Timestamp::from_millis(row.get(3)?).map_err(
                            |error| {
                                rusqlite::Error::FromSqlConversionFailure(
                                    3,
                                    rusqlite::types::Type::Integer,
                                    Box::new(error),
                                )
                            },
                        )?,
                        continuation: row.get(4)?,
                        version_cut: row.get(5)?,
                        pages: row.get(6)?,
                        complete: row.get::<_, i64>(7)? == 1,
                        verified_page: row.get(8)?,
                        committed_watermark: row
                            .get::<_, Option<i64>>(9)?
                            .map(Timestamp::from_millis)
                            .transpose()
                            .map_err(|error| {
                                rusqlite::Error::FromSqlConversionFailure(
                                    9,
                                    rusqlite::types::Type::Integer,
                                    Box::new(error),
                                )
                            })?,
                        facet_evidence: serde_json::from_str(&row.get::<_, String>(10)?).map_err(
                            |error| {
                                rusqlite::Error::FromSqlConversionFailure(
                                    10,
                                    rusqlite::types::Type::Text,
                                    Box::new(error),
                                )
                            },
                        )?,
                        generation: row.get(11)?,
                        restart_keys: serde_json::from_str(&row.get::<_, String>(12)?).map_err(
                            |error| {
                                rusqlite::Error::FromSqlConversionFailure(
                                    12,
                                    rusqlite::types::Type::Text,
                                    Box::new(error),
                                )
                            },
                        )?,
                        restart_mode: row.get::<_, i64>(13)? == 1,
                        last_updated: row.get(14)?,
                    })
                },
            )
            .optional()
    }

    /// Finds the newest interrupted observation for one canonical source scope.
    pub(crate) fn latest_pending(
        &self,
        prefix: &str,
    ) -> rusqlite::Result<Option<ObservationCursor>> {
        let scope = self
            .connection
            .query_row(
                "SELECT scope FROM m54_observation_cursor
                  WHERE substr(scope, 1, length(?1)) = ?1 AND complete = 0
                  ORDER BY observation_bound DESC LIMIT 1",
                [prefix],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        scope.map_or(Ok(None), |scope| self.load(&scope))
    }

    pub(crate) fn committed_watermark(&self, prefix: &str) -> rusqlite::Result<Option<Timestamp>> {
        self.connection
            .query_row(
                "SELECT MAX(committed_watermark) FROM m54_observation_cursor
                  WHERE substr(scope, 1, length(?1)) = ?1",
                [prefix],
                |row| row.get::<_, Option<i64>>(0),
            )?
            .map(Timestamp::from_millis)
            .transpose()
            .map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    rusqlite::types::Type::Integer,
                    Box::new(error),
                )
            })
    }

    /// Atomically stores one verified page. A changed version cut cannot reuse old continuation.
    pub(crate) fn checkpoint(
        &mut self,
        cursor: &ObservationCursor,
        expected: Option<&ObservationCursor>,
    ) -> rusqlite::Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = tx
            .query_row(
                "SELECT generation, observation_bound, version_cut, pages, complete
                   FROM m54_observation_cursor WHERE scope = ?1",
                [&cursor.scope],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, u32>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()?;
        let matches = match (expected, current) {
            (None, None) => true,
            (Some(expected), Some((generation, bound, cut, pages, complete))) => {
                generation == expected.generation
                    && bound == expected.observation_bound.millis()
                    && cut == expected.version_cut
                    && pages == expected.pages
                    && complete == i64::from(expected.complete)
            }
            _ => false,
        };
        if !matches {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.execute(
            "INSERT INTO m54_observation_cursor
                (scope, generation, repository, scope_revision, since, observation_bound, continuation,
                 version_cut, pages, complete, restart_keys, restart_mode, last_updated,
                 verified_page, committed_watermark, facet_evidence)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
            ON CONFLICT(scope) DO UPDATE SET
                generation=excluded.generation,
                repository=excluded.repository, scope_revision=excluded.scope_revision,
                since=excluded.since, observation_bound=excluded.observation_bound,
                continuation=excluded.continuation, version_cut=excluded.version_cut,
                pages=excluded.pages, complete=excluded.complete,
                restart_keys=excluded.restart_keys,
                restart_mode=excluded.restart_mode,
                last_updated=excluded.last_updated,
                verified_page=excluded.verified_page,
                committed_watermark=COALESCE(m54_observation_cursor.committed_watermark, excluded.committed_watermark),
                facet_evidence=excluded.facet_evidence",
            params![
                cursor.scope,
                cursor.generation,
                cursor.repository.as_str(),
                cursor.scope_revision,
                cursor.since.map(Timestamp::millis),
                cursor.observation_bound.millis(),
                cursor.continuation,
                cursor.version_cut,
                cursor.pages,
                i64::from(cursor.complete),
                serde_json::to_string(&cursor.restart_keys)
                    .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?,
                i64::from(cursor.restart_mode),
                cursor.last_updated,
                cursor.verified_page,
                cursor.committed_watermark.map(Timestamp::millis),
                serde_json::to_string(&cursor.facet_evidence)
                    .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?,
            ],
        )?;
        tx.execute(
            "INSERT INTO m54_observation_page(scope, page, body) VALUES (?1, ?2, ?3)
             ON CONFLICT(scope, page) DO UPDATE SET body=excluded.body",
            params![cursor.scope, cursor.pages, cursor.verified_page],
        )?;
        tx.commit()
    }

    /// Returns all verified page payloads in page order for crash-safe replay.
    pub(crate) fn verified_pages(&self, scope: &str) -> rusqlite::Result<Vec<Vec<u8>>> {
        let mut statement = self
            .connection
            .prepare("SELECT body FROM m54_observation_page WHERE scope = ?1 ORDER BY page")?;
        statement.query_map([scope], |row| row.get(0))?.collect()
    }

    /// Returns durable page sequence numbers so a stale detail can drop only its
    /// affected page and later continuation, while retaining earlier verified pages.
    pub(crate) fn verified_page_records(
        &self,
        scope: &str,
    ) -> rusqlite::Result<Vec<(u32, Vec<u8>)>> {
        let mut statement = self.connection.prepare(
            "SELECT page, body FROM m54_observation_page WHERE scope = ?1 ORDER BY page",
        )?;
        statement
            .query_map([scope], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    }

    /// Invalidates one stale page and its opaque continuation, retaining verified
    /// pages before it and the verified prefix of the affected page.
    pub(crate) fn restart_after_stale_detail(
        &mut self,
        expected: &ObservationCursor,
        stale_page: u32,
        verified_prefix: Vec<u8>,
        restart_keys: BTreeSet<String>,
    ) -> rusqlite::Result<ObservationCursor> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = tx
            .query_row(
                "SELECT generation, observation_bound, version_cut, pages, complete
                   FROM m54_observation_cursor WHERE scope = ?1",
                [&expected.scope],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, u32>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()?;
        let matches = current.is_some_and(|(generation, bound, cut, pages, complete)| {
            generation == expected.generation
                && bound == expected.observation_bound.millis()
                && cut == expected.version_cut
                && pages == expected.pages
                && complete == i64::from(expected.complete)
        });
        if !matches {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.execute(
            "DELETE FROM m54_observation_page WHERE scope = ?1 AND page >= ?2",
            params![expected.scope, stale_page],
        )?;
        let retained_page = if verified_prefix.is_empty() {
            stale_page.saturating_sub(1)
        } else {
            tx.execute(
                "INSERT INTO m54_observation_page(scope,page,body) VALUES (?1,?2,?3)",
                params![expected.scope, stale_page, &verified_prefix],
            )?;
            stale_page
        };
        let generation = uuid::Uuid::new_v4().to_string();
        tx.execute(
            "UPDATE m54_observation_cursor
                SET generation=?2, continuation=NULL, pages=?3, complete=0,
                    restart_keys=?4, restart_mode=1, last_updated=NULL,
                    verified_page=X'', facet_evidence='{}'
              WHERE scope=?1",
            params![
                expected.scope,
                generation,
                retained_page,
                serde_json::to_string(&restart_keys)
                    .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?,
            ],
        )?;
        tx.commit()?;
        Ok(ObservationCursor {
            generation,
            continuation: None,
            pages: retained_page,
            complete: false,
            restart_keys,
            restart_mode: true,
            last_updated: None,
            verified_page: Vec::new(),
            facet_evidence: BTreeMap::new(),
            ..expected.clone()
        })
    }

    /// Drops an interrupted, unverified continuation without advancing the committed cut.
    pub(crate) fn discard(&mut self, scope: &str) -> rusqlite::Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let incomplete = tx
            .query_row(
                "SELECT complete FROM m54_observation_cursor WHERE scope = ?1",
                [scope],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
            == Some(0);
        if incomplete {
            tx.execute("DELETE FROM m54_observation_page WHERE scope = ?1", [scope])?;
            tx.execute(
                "DELETE FROM m54_observation_cursor WHERE scope = ?1",
                [scope],
            )?;
        }
        tx.commit()
    }

    /// Invalidates a cached observation when its provider detail no longer matches the listed
    /// version. The caller will start a fresh bounded cut on the next read.
    pub(crate) fn invalidate(
        &mut self,
        scope: &str,
        expected: Option<&ObservationCursor>,
    ) -> rusqlite::Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current = tx
            .query_row(
                "SELECT generation, observation_bound, version_cut, pages, complete
                   FROM m54_observation_cursor WHERE scope = ?1",
                [scope],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, u32>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                },
            )
            .optional()?;
        let matches = match (expected, current) {
            (None, None) => true,
            (Some(expected), Some((generation, bound, cut, pages, complete))) => {
                generation == expected.generation
                    && bound == expected.observation_bound.millis()
                    && cut == expected.version_cut
                    && pages == expected.pages
                    && complete == i64::from(expected.complete)
            }
            _ => false,
        };
        if !matches {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        tx.execute("DELETE FROM m54_observation_page WHERE scope = ?1", [scope])?;
        tx.execute(
            "DELETE FROM m54_observation_cursor WHERE scope = ?1",
            [scope],
        )?;
        tx.commit()
    }

    /// Called only after FactoryLog has appended the facts returned by this observation. An
    /// incomplete cursor keeps its continuation but releases replay payloads; a completed cursor
    /// is removed because the positive rows have crossed the downstream owner boundary.
    pub(crate) fn settle(
        &mut self,
        scope: &str,
        expected: (String, i64, String, u32, bool),
    ) -> rusqlite::Result<()> {
        let tx = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let state = tx
            .query_row(
                "SELECT generation, observation_bound, version_cut, pages, complete, committed_watermark
                   FROM m54_observation_cursor WHERE scope = ?1",
                [scope],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, u32>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, Option<i64>>(5)?,
                    ))
                },
            )
            .optional()?;
        if let Some((generation, bound, cut, pages, complete, committed_watermark)) = state {
            if (generation, bound, cut, pages, complete == 1) != expected {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            tx.execute("DELETE FROM m54_observation_page WHERE scope = ?1", [scope])?;
            if complete == 1 && committed_watermark.is_none() {
                tx.execute(
                    "DELETE FROM m54_observation_cursor WHERE scope = ?1",
                    [scope],
                )?;
            } else if complete == 1 {
                tx.execute(
                    "UPDATE m54_observation_cursor SET verified_page = X'', pages = 0 WHERE scope = ?1",
                    [scope],
                )?;
            } else {
                tx.execute(
                    "UPDATE m54_observation_cursor SET verified_page = X'' WHERE scope = ?1",
                    [scope],
                )?;
            }
        }
        tx.commit()
    }
}

impl Default for SourceCursor {
    fn default() -> Self {
        Self {
            ledger: None,
            evidence: Unenrolled,
        }
    }
}

impl<E: ControllerEvidence> SourceCursor<E> {
    /// Compose an authenticated evidence adapter with the private owner ledger.
    /// The owner provisions `m54_cursor(stream, body)` and
    /// `m54_outbox(operation, event_ref, receipt)` with unique stream, operation
    /// and event keys, and serializes enrollment changes through the cursor CAS.
    #[cfg(test)]
    fn bind(ledger: Connection, evidence: E) -> Self {
        Self {
            ledger: Some(ledger),
            evidence,
        }
    }
    /// Issue through M54-T15. Tools calls this with the original repair, never with proofs of its own.
    pub(crate) fn finish_repair(
        &mut self,
        request: &OriginalResume<'_>,
    ) -> Result<ResumeReceipt, Hold> {
        let qualified = self.evidence.current_repair(request)?;
        if &qualified.expected.repair != request.repair
            || qualified.receipt.operation != request.operation
        {
            return Err(Hold::Stale);
        }
        commit(
            self.ledger.as_mut().ok_or(Hold::StoreUnavailable)?,
            request.operation,
            &qualified,
        )
    }

    /// Read after loss or redelivery. This needs current native permission and the original pins.
    pub(crate) fn original_resume(
        &self,
        request: &OriginalResume<'_>,
    ) -> Result<ResumeReceipt, Hold> {
        let reader = self.evidence.native_read(request)?;
        if &reader.repair != request.repair {
            return Err(Hold::Stale);
        }
        let ledger = self.ledger.as_ref().ok_or(Hold::StoreUnavailable)?;
        let receipt = read_receipt(ledger, request.operation)?.ok_or(Hold::ReceiptUnavailable)?;
        if &receipt.repair != request.repair
            || receipt.operation != request.operation
            || receipt.issuer != reader.issuer
        {
            return Err(Hold::Conflict);
        }
        validate_receipt(&receipt)?;
        Ok(ResumeReceipt(receipt))
    }
}

fn validate_receipt(receipt: &StoredReceipt) -> Result<(), Hold> {
    let repair = &receipt.repair;
    let request = &repair.request;
    if request.scope_revision == 0
        || repair.generation == 0
        || repair.program_instance.trim().is_empty()
        || !request.repositories.contains(&repair.repository)
        || request
            .repositories
            .windows(2)
            .any(|pair| pair[0] >= pair[1])
        || request.since.is_some_and(|since| since > request.through)
        || receipt.completed_observation < request.through
        || receipt.watermark < receipt.completed_observation
        || receipt.page_record.trim().is_empty()
        || receipt.coverage_seal.trim().is_empty()
        || receipt
            .pulls
            .iter()
            .any(|pull| pull.provider_id.trim().is_empty())
        || receipt
            .pulls
            .windows(2)
            .any(|pair| pair[0].provider_id >= pair[1].provider_id)
        || FACETS.iter().any(|facet| {
            receipt
                .facets
                .get(facet)
                .is_none_or(|r| r.trim().is_empty())
        })
    {
        return Err(Hold::CoverageUnavailable);
    }
    let issuer = &receipt.issuer;
    if [
        &repair.stream,
        &repair.model_revision,
        &repair.cut,
        &issuer.principal,
        &issuer.account,
        &issuer.credential_namespace,
        &issuer.repository_id,
        &issuer.grant_revision,
    ]
    .into_iter()
    .any(|value| value.trim().is_empty())
    {
        return Err(Hold::AuthorityUnavailable);
    }
    if receipt.event_ref.trim().is_empty() || receipt.canonical.is_empty() {
        return Err(Hold::CodecUnavailable);
    }
    Ok(())
}

fn read_receipt(ledger: &Connection, operation: &str) -> Result<Option<StoredReceipt>, Hold> {
    let body: Option<Vec<u8>> = ledger
        .query_row(
            "SELECT receipt FROM m54_outbox WHERE operation = ?1",
            [operation],
            |row| row.get(0),
        )
        .optional()
        .map_err(|_| Hold::StoreUnavailable)?;
    body.map(|bytes| serde_json::from_slice(&bytes).map_err(|_| Hold::StoreUnavailable))
        .transpose()
}

// M54-T15 owns both writes. SQLite's immediate transaction fences the current
// cursor/grant snapshot and the single outbox identity, including exact retries.
fn commit(
    ledger: &mut Connection,
    operation: &str,
    repair: &QualifiedRepair,
) -> Result<ResumeReceipt, Hold> {
    let QualifiedRepair { expected, receipt } = repair;
    validate_receipt(receipt)?;
    if operation.trim().is_empty()
        || receipt.operation != operation
        || receipt.watermark
            != expected
                .watermark
                .map_or(receipt.completed_observation, |old| {
                    old.max(receipt.completed_observation)
                })
        || !expected.repairing
        || expected.repair != receipt.repair
        || expected.enrolled != receipt.issuer
    {
        return Err(Hold::Stale);
    }

    let tx = ledger
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|_| Hold::StoreUnavailable)?;
    if let Some(original) = read_receipt(&tx, operation)? {
        return if original == *receipt {
            Ok(ResumeReceipt(original))
        } else {
            Err(Hold::Conflict)
        };
    }

    let stream = &expected.repair.stream;
    let existing_event: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM m54_outbox WHERE event_ref = ?1)",
            [&receipt.event_ref],
            |row| row.get(0),
        )
        .map_err(|_| Hold::StoreUnavailable)?;
    if existing_event {
        return Err(Hold::Conflict);
    }

    let prior = serde_json::to_vec(expected).map_err(|_| Hold::StoreUnavailable)?;
    let next = Cursor {
        revision: expected.revision.checked_add(1).ok_or(Hold::Stale)?,
        watermark: Some(receipt.watermark),
        repairing: false,
        ..expected.clone()
    };
    let next = serde_json::to_vec(&next).map_err(|_| Hold::StoreUnavailable)?;
    let changed = tx
        .execute(
            "UPDATE m54_cursor SET body = ?1 WHERE stream = ?2 AND body = ?3",
            params![next, stream, prior],
        )
        .map_err(|_| Hold::StoreUnavailable)?;
    if changed != 1 {
        return Err(Hold::Stale);
    }
    let bytes = serde_json::to_vec(receipt).map_err(|_| Hold::StoreUnavailable)?;
    tx.execute(
        "INSERT INTO m54_outbox(operation, event_ref, receipt) VALUES (?1, ?2, ?3)",
        params![operation, receipt.event_ref, bytes],
    )
    .map_err(|_| Hold::StoreUnavailable)?;
    tx.commit().map_err(|_| Hold::StoreUnavailable)?;
    Ok(ResumeReceipt(receipt.clone()))
}

/// One bounded provider-specific partition within the original Repo cut.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WorkItem {
    pub(crate) repository: Repository,
    pub(crate) immutable_repository: String,
    pub(crate) facet: Facet,
    pub(crate) partition: String,
    pub(crate) pull: Option<PullCut>,
}

/// Exact controller work scope. The original upper bound is in `request.through`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WorkCut {
    pub(crate) request: RepoRequest,
    pub(crate) program_instance: String,
    pub(crate) stream: String,
    pub(crate) generation: u64,
    pub(crate) account: String,
    pub(crate) credential_namespace: String,
    pub(crate) model_revision: String,
    pub(crate) original_cut: String,
}

/// Original durable claim. Its identity is the non-reused owner revision within the cut.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Claim {
    pub(crate) operation: String,
    pub(crate) cut: WorkCut,
    pub(crate) item: WorkItem,
    pub(crate) revision: u64,
    pub(crate) details: BTreeSet<String>,
    pub(crate) continuation: Option<String>,
}

/// Current work item state under the controller's revision fence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WorkEntry {
    pub(crate) item: WorkItem,
    pub(crate) active: Option<u64>,
    pub(crate) details: BTreeSet<String>,
    pub(crate) continuation: Option<String>,
    pub(crate) seal: Option<String>,
}

/// Protected snapshot containing the frozen plan and next selection position.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct WorkPlan {
    pub(crate) cut: WorkCut,
    pub(crate) revision: u64,
    pub(crate) next: usize,
    pub(crate) entries: Vec<WorkEntry>,
}

/// Progress independently qualified for exactly the original claim. Unqualified
/// mutable pagination has no continuation here. A missing seal keeps work pending.
pub(crate) struct WorkProgress {
    pub(crate) claim: Claim,
    pub(crate) details: BTreeSet<String>,
    pub(crate) continuation: Option<String>,
    pub(crate) seal: Option<String>,
}

/// Trusted controller store. Its compare commits the exact plan and optional original
/// claim together, preserving immutable claim records. All reads use protected custody.
pub(crate) trait WorkStore: owner::Sealed {
    fn plan(&self, cut: &WorkCut) -> Result<WorkPlan, Hold>;
    fn compare(
        &mut self,
        prior: &WorkPlan,
        next: &WorkPlan,
        claim: Option<&Claim>,
    ) -> Result<(), Hold>;
    fn original_claim(&self, cut: &WorkCut, revision: u64) -> Result<Claim, Hold>;
    fn claim_for_operation(&self, cut: &WorkCut, operation: &str) -> Result<Option<Claim>, Hold>;
    fn checked_progress(&self, claim: &Claim, original_result: &str) -> Result<WorkProgress, Hold>;
    fn authorize_release(&self, claim: &Claim) -> Result<(), Hold>;
}

impl WorkStore for Unenrolled {
    fn plan(&self, _: &WorkCut) -> Result<WorkPlan, Hold> {
        Err(Hold::AuthorityUnavailable)
    }
    fn compare(&mut self, _: &WorkPlan, _: &WorkPlan, _: Option<&Claim>) -> Result<(), Hold> {
        Err(Hold::AuthorityUnavailable)
    }
    fn original_claim(&self, _: &WorkCut, _: u64) -> Result<Claim, Hold> {
        Err(Hold::AuthorityUnavailable)
    }
    fn claim_for_operation(&self, _: &WorkCut, _: &str) -> Result<Option<Claim>, Hold> {
        Err(Hold::AuthorityUnavailable)
    }
    fn checked_progress(&self, _: &Claim, _: &str) -> Result<WorkProgress, Hold> {
        Err(Hold::AuthorityUnavailable)
    }
    fn authorize_release(&self, _: &Claim) -> Result<(), Hold> {
        Err(Hold::AuthorityUnavailable)
    }
}

/// Single-use permission to run the bounded read for a freshly admitted claim.
#[derive(Debug)]
pub(crate) struct RunnableClaim(Claim);

impl RunnableClaim {
    pub(crate) fn run<R>(self, read: impl FnOnce(&Claim) -> R) -> R {
        read(&self.0)
    }
}

/// Original replay reports history. Only Admitted can launch a provider read.
#[derive(Debug)]
pub(crate) enum ClaimOutcome {
    Admitted(RunnableClaim),
    Recorded(Claim),
    NoWork,
}

/// Bound to the protected owner store by the controller, never by a Repo caller.
pub(crate) struct WorkRotation<S = Unenrolled>(S);
impl Default for WorkRotation {
    fn default() -> Self {
        Self(Unenrolled)
    }
}

impl<S: WorkStore> WorkRotation<S> {
    #[cfg(test)]
    fn bind(owner: S) -> Self {
        Self(owner)
    }

    /// Claim at most one item if an existing shared-deadline budget can spend
    /// a permit. Advance the rotation before doing provider work.
    pub(crate) fn claim(
        &mut self,
        cut: &WorkCut,
        operation: &str,
        budget: &mut usize,
    ) -> Result<ClaimOutcome, Hold> {
        if operation.trim().is_empty() {
            return Err(Hold::WorkUnavailable);
        }
        if let Some(original) = self.0.claim_for_operation(cut, operation)? {
            return if &original.cut == cut && original.operation == operation {
                Ok(ClaimOutcome::Recorded(original))
            } else {
                Err(Hold::Conflict)
            };
        }
        if *budget == 0 {
            return Ok(ClaimOutcome::NoWork);
        }
        let prior = self.plan(cut)?;
        let repositories = &prior.cut.request.repositories;
        let mut indices = (prior.next..repositories.len()).chain(0..prior.next);
        let Some((repository, index)) = indices.find_map(|index| {
            let repository = &repositories[index];
            prior
                .entries
                .iter()
                .position(|entry| {
                    &entry.item.repository == repository
                        && entry.active.is_none()
                        && entry.seal.is_none()
                })
                .map(|entry| (index, entry))
        }) else {
            return Ok(ClaimOutcome::NoWork);
        };

        let mut next = prior.clone();
        next.revision = prior.revision.checked_add(1).ok_or(Hold::Stale)?;
        next.next = (repository + 1) % repositories.len();
        let mut entry = next.entries.remove(index);
        entry.active = Some(next.revision);
        let claim = Claim {
            operation: operation.to_owned(),
            cut: cut.clone(),
            item: entry.item.clone(),
            revision: next.revision,
            details: entry.details.clone(),
            continuation: entry.continuation.clone(),
        };
        next.entries.push(entry);
        *budget -= 1;
        self.0.compare(&prior, &next, Some(&claim))?;
        Ok(ClaimOutcome::Admitted(RunnableClaim(claim)))
    }

    /// Recover the exact original claim without claiming a new item or rereading a page.
    pub(crate) fn original(&self, cut: &WorkCut, revision: u64) -> Result<Claim, Hold> {
        let claim = self.0.original_claim(cut, revision)?;
        if &claim.cut != cut || claim.revision != revision {
            return Err(Hold::Conflict);
        }
        Ok(claim)
    }

    /// Accept only owner-qualified original progress; merge immutable details and keep unfinished work.
    pub(crate) fn record(&mut self, claim: &Claim, original_result: &str) -> Result<(), Hold> {
        let progress = self.0.checked_progress(claim, original_result)?;
        if progress.claim != *claim
            || progress
                .details
                .iter()
                .any(|detail| detail.trim().is_empty())
            || progress
                .continuation
                .as_ref()
                .is_some_and(|value| value.trim().is_empty())
            || progress
                .seal
                .as_ref()
                .is_some_and(|value| value.trim().is_empty())
            || (progress.seal.is_some() && progress.continuation.is_some())
        {
            return Err(Hold::Conflict);
        }
        self.settle(claim, |entry| {
            entry.details.extend(progress.details);
            entry.continuation = progress.continuation;
            entry.seal = progress.seal;
        })
    }

    /// Release a stalled original claim only after the controller resolves its custody.
    pub(crate) fn release(&mut self, claim: &Claim) -> Result<(), Hold> {
        self.0.authorize_release(claim)?;
        self.settle(claim, |_| {})
    }

    fn plan(&self, cut: &WorkCut) -> Result<WorkPlan, Hold> {
        let prior = self.0.plan(cut)?;
        if &prior.cut != cut
            || prior.entries.is_empty()
            || prior.next >= prior.cut.request.repositories.len()
        {
            return Err(Hold::Stale);
        }
        Ok(prior)
    }

    fn settle(&mut self, claim: &Claim, update: impl FnOnce(&mut WorkEntry)) -> Result<(), Hold> {
        let next_claim = self.original(&claim.cut, claim.revision)?;
        if next_claim != *claim {
            return Err(Hold::Conflict);
        }
        let prior = self.plan(&claim.cut)?;
        let mut next = prior.clone();
        let item = next
            .entries
            .iter_mut()
            .find(|entry| {
                entry.item == next_claim.item && entry.active == Some(next_claim.revision)
            })
            .ok_or(Hold::Stale)?;
        update(item);
        item.active = None;
        next.revision = prior.revision.checked_add(1).ok_or(Hold::Stale)?;
        self.0.compare(&prior, &next, None)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "source_cursor/tests.rs"]
pub(super) mod tests;

/// A shared protected work plan for restart tests in the factory consumer.
/// This fixture has no production constructor or authority.
#[cfg(test)]
pub(super) mod rotation_fixture {
    use super::*;
    use std::{cell::RefCell, rc::Rc};

    #[derive(Clone)]
    pub(in crate::factory) struct Fixture(Rc<RefCell<State>>);
    struct State {
        plan: WorkPlan,
        claims: BTreeMap<u64, Claim>,
        results: BTreeMap<String, WorkProgress>,
    }

    impl Fixture {
        pub(in crate::factory) fn new(cut: WorkCut, item: WorkItem) -> Self {
            Self(Rc::new(RefCell::new(State {
                plan: WorkPlan {
                    cut,
                    revision: 0,
                    next: 0,
                    entries: vec![WorkEntry {
                        item,
                        active: None,
                        details: BTreeSet::new(),
                        continuation: None,
                        seal: None,
                    }],
                },
                claims: BTreeMap::new(),
                results: BTreeMap::new(),
            })))
        }
        pub(in crate::factory) fn restart(&self) -> WorkRotation<Self> {
            WorkRotation::bind(self.clone())
        }
        pub(in crate::factory) fn admit(&self, reference: String, progress: WorkProgress) {
            assert!(
                self.0
                    .borrow_mut()
                    .results
                    .insert(reference, progress)
                    .is_none()
            );
        }
    }
    impl owner::Sealed for Fixture {}
    impl WorkStore for Fixture {
        fn plan(&self, cut: &WorkCut) -> Result<WorkPlan, Hold> {
            let state = self.0.borrow();
            if &state.plan.cut != cut {
                return Err(Hold::Stale);
            }
            Ok(state.plan.clone())
        }
        fn compare(
            &mut self,
            prior: &WorkPlan,
            next: &WorkPlan,
            claim: Option<&Claim>,
        ) -> Result<(), Hold> {
            let mut state = self.0.borrow_mut();
            if &state.plan != prior {
                return Err(Hold::Stale);
            }
            if let Some(claim) = claim {
                assert!(state.claims.insert(claim.revision, claim.clone()).is_none());
            }
            state.plan = next.clone();
            Ok(())
        }
        fn original_claim(&self, cut: &WorkCut, revision: u64) -> Result<Claim, Hold> {
            self.0
                .borrow()
                .claims
                .get(&revision)
                .filter(|c| &c.cut == cut)
                .cloned()
                .ok_or(Hold::WorkUnavailable)
        }
        fn claim_for_operation(
            &self,
            cut: &WorkCut,
            operation: &str,
        ) -> Result<Option<Claim>, Hold> {
            Ok(self
                .0
                .borrow()
                .claims
                .values()
                .find(|c| &c.cut == cut && c.operation == operation)
                .cloned())
        }
        fn checked_progress(&self, claim: &Claim, reference: &str) -> Result<WorkProgress, Hold> {
            let state = self.0.borrow();
            let p = state
                .results
                .get(reference)
                .filter(|p| p.claim == *claim)
                .ok_or(Hold::Conflict)?;
            Ok(WorkProgress {
                claim: p.claim.clone(),
                details: p.details.clone(),
                continuation: p.continuation.clone(),
                seal: None,
            })
        }
        fn authorize_release(&self, _: &Claim) -> Result<(), Hold> {
            Err(Hold::AuthorityUnavailable)
        }
    }
}
