// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Where program records live: one versioned JSON document per program in the relay, shared by
//! every host (FR-055). The relay checks only the name, the size and the revision; ix-board owns
//! the body's schema ([`crate::program_review::ProgramScope`]). This module is the one place
//! ix-board talks to the relay's program documents.

use std::collections::BTreeMap;

use ix_trace_rs::implements;
use serde::Serialize;
use thiserror::Error as ThisError;

/// One program document as the relay stores it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProgramRecord {
    /// Program name.
    pub name: String,
    /// Starts at 1 and grows by one on every write.
    pub revision: u64,
    /// The document body; its schema is [`crate::program_review::ProgramScope`].
    pub body: serde_json::Value,
    /// Who wrote this revision.
    pub updated_by: String,
    /// When the relay stored this revision, in Unix milliseconds.
    pub updated_at_ms: i64,
}

/// A refused or failed program-document read or write. Nothing was written.
#[derive(Clone, Debug, Eq, PartialEq, ThisError)]
pub enum StoreError {
    /// The name is not a relay program name.
    #[error("invalid program name: a program name matches ^[A-Za-z][A-Za-z0-9_-]{{0,63}}$")]
    InvalidName,
    /// The document is too large for the relay.
    #[error("the program document is too large for the relay")]
    TooLarge,
    /// A create named a program that already exists.
    #[error("the program already exists")]
    Exists,
    /// The program has no document.
    #[error("the program does not exist")]
    NotFound,
    /// Another writer changed the program since it was read.
    #[error("the program changed since it was read (now revision {current})")]
    RevisionMismatch {
        /// The current revision.
        current: u64,
    },
    /// The relay cannot be reached or refused for another reason.
    #[error("relay: {0}")]
    Relay(String),
}

/// Program-document storage: the relay in production, [`MemoryStore`] in tests.
pub trait ProgramStore {
    /// One program's document, if it exists.
    ///
    /// # Errors
    ///
    /// The relay cannot be read.
    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError>;

    /// Every program document, sorted by name.
    ///
    /// # Errors
    ///
    /// The relay cannot be read.
    fn list(&mut self) -> Result<Vec<ProgramRecord>, StoreError>;

    /// Creates the document (`expected` `None`) or replaces the one at revision `expected`.
    ///
    /// # Errors
    ///
    /// [`StoreError::Exists`] on a create of an existing program,
    /// [`StoreError::RevisionMismatch`] or [`StoreError::NotFound`] on a replace, or the relay
    /// refuses.
    fn put(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
    ) -> Result<ProgramRecord, StoreError>;
}

/// Connects to the relay named by the standard ix-relay settings.
///
/// # Errors
///
/// The settings cannot be read or the relay cannot be reached.
pub fn connect() -> Result<relay_core::Relay, StoreError> {
    crate::fleet::lane_scope::connect(std::time::Duration::from_secs(10)).map_err(StoreError::Relay)
}

fn store_error(error: relay_core::Error) -> StoreError {
    use relay_core::program::ProgramDocError;
    match error {
        relay_core::Error::ProgramDoc(ProgramDocError::InvalidName) => StoreError::InvalidName,
        relay_core::Error::ProgramDoc(ProgramDocError::TooLarge) => StoreError::TooLarge,
        relay_core::Error::ProgramDoc(ProgramDocError::Exists) => StoreError::Exists,
        relay_core::Error::ProgramDoc(ProgramDocError::NotFound) => StoreError::NotFound,
        relay_core::Error::ProgramDoc(ProgramDocError::RevisionMismatch { current }) => {
            StoreError::RevisionMismatch { current }
        }
        other => StoreError::Relay(other.to_string()),
    }
}

fn record(doc: relay_core::program::ProgramDoc) -> ProgramRecord {
    ProgramRecord {
        name: doc.name,
        revision: doc.revision,
        body: doc.body,
        updated_by: doc.updated_by,
        updated_at_ms: doc.updated_at_ms,
    }
}

impl ProgramStore for relay_core::Relay {
    #[implements("FR-055-AC-19")]
    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError> {
        self.program_doc(name)
            .map(|doc| doc.map(record))
            .map_err(store_error)
    }

    #[implements("FR-055-AC-19")]
    fn list(&mut self) -> Result<Vec<ProgramRecord>, StoreError> {
        self.program_docs()
            .map(|docs| docs.into_iter().map(record).collect())
            .map_err(store_error)
    }

    #[implements("FR-055-AC-19")]
    fn put(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
    ) -> Result<ProgramRecord, StoreError> {
        self.put_program_doc(name, expected, body, updated_by)
            .map(record)
            .map_err(store_error)
    }
}

/// Program documents held in memory, with the relay's create and revision rules.
#[derive(Clone, Debug, Default)]
pub struct MemoryStore {
    records: BTreeMap<String, ProgramRecord>,
    /// Writes that fail with a revision mismatch before reaching the store, to test retries.
    pub conflicts: u32,
}

impl ProgramStore for MemoryStore {
    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError> {
        Ok(self.records.get(name).cloned())
    }

    fn list(&mut self) -> Result<Vec<ProgramRecord>, StoreError> {
        Ok(self.records.values().cloned().collect())
    }

    fn put(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
    ) -> Result<ProgramRecord, StoreError> {
        let current = self.records.get(name).map(|record| record.revision);
        if self.conflicts > 0 && current.is_some() {
            self.conflicts -= 1;
            let record = self.records.get_mut(name).expect("present");
            record.revision += 1;
            return Err(StoreError::RevisionMismatch {
                current: record.revision,
            });
        }
        let revision = match (expected, current) {
            (None, Some(_)) => return Err(StoreError::Exists),
            (None, None) => 1,
            (Some(_), None) => return Err(StoreError::NotFound),
            (Some(expected), Some(current)) if expected != current => {
                return Err(StoreError::RevisionMismatch { current });
            }
            (Some(_), Some(current)) => current + 1,
        };
        let record = ProgramRecord {
            name: name.to_owned(),
            revision,
            body: body.clone(),
            updated_by: updated_by.to_owned(),
            updated_at_ms: i64::try_from(revision).unwrap_or(i64::MAX),
        };
        self.records.insert(name.to_owned(), record.clone());
        Ok(record)
    }
}
