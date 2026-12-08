// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Where program records live: one versioned JSON document per program in the relay, shared by
//! every host (FR-055). The relay checks only the name, the size and the revision; ix-board owns
//! the body's schema ([`crate::program_review::ProgramScope`]). This module is the one place
//! ix-board talks to the relay's program documents. Names are compared exactly, case included,
//! as the relay compares them.

use std::time::Duration;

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

/// A stored program record that does not decode at all: its revision or body is not what the
/// relay writes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BrokenRecord {
    /// Program name.
    pub name: String,
    /// Why it does not decode.
    pub error: String,
}

/// Every program record, in name order: the ones that decode and the ones that do not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listing {
    /// Records that decode.
    pub records: Vec<ProgramRecord>,
    /// Records that do not decode; listed, never dropped.
    pub broken: Vec<BrokenRecord>,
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
    /// The stored record does not decode.
    #[error("the relay record does not decode: {0}")]
    Broken(String),
    /// The relay cannot be reached or refused for another reason.
    #[error("relay: {0}")]
    Relay(String),
}

/// Program-document storage: the relay in production, an in-memory store in tests.
pub trait ProgramStore {
    /// One program's document, if it exists; the name is compared exactly.
    ///
    /// # Errors
    ///
    /// The relay cannot be read, or the record does not decode.
    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError>;

    /// Every program record, in name order. A record that does not decode is listed under
    /// [`Listing::broken`] and the others are still read.
    ///
    /// # Errors
    ///
    /// The relay cannot be read.
    fn list(&mut self) -> Result<Listing, StoreError>;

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

    /// Removes the document at revision `expected`; `false` when the program has none.
    ///
    /// # Errors
    ///
    /// [`StoreError::RevisionMismatch`] with nothing removed, or the relay refuses.
    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError>;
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
        error @ relay_core::Error::Decode { .. } => StoreError::Broken(error.to_string()),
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

/// The relay's program documents: relay-core for every document read and write, and one plain
/// Redis connection that reads the relay's set of program names (`{prefix}programs`, ix-relay
/// FR-077), so one record that does not decode cannot hide the others.
pub struct RelayStore {
    relay: relay_core::Relay,
    index: redis::Connection,
    index_key: String,
}

impl RelayStore {
    /// Connects to the relay named by the standard ix-relay settings; `timeout` bounds the
    /// connection and each read.
    ///
    /// # Errors
    ///
    /// The settings cannot be read or the relay cannot be reached.
    pub fn connect(timeout: Duration) -> Result<Self, StoreError> {
        let settings = relay_core::config::load_core(relay_core::config::CoreFlags::default())
            .map_err(|error| StoreError::Relay(error.to_string()))?;
        Self::open(&settings.url.value, &settings.prefix.value, timeout)
    }

    /// Connects to the relay at `url` with key `prefix`.
    ///
    /// # Errors
    ///
    /// The relay cannot be reached.
    pub fn open(url: &str, prefix: &str, timeout: Duration) -> Result<Self, StoreError> {
        let relay_failure = |error: String| StoreError::Relay(format!("relay connect: {error}"));
        let relay = relay_core::Relay::connect(url, timeout)
            .map_err(|error| relay_failure(error.to_string()))?
            .with_prefix(prefix.to_owned());
        let index = redis::Client::open(url)
            .and_then(|client| client.get_connection_with_timeout(timeout))
            .map_err(|error| relay_failure(error.to_string()))?;
        index
            .set_read_timeout(Some(timeout))
            .and_then(|()| index.set_write_timeout(Some(timeout)))
            .map_err(|error| relay_failure(error.to_string()))?;
        Ok(Self {
            relay,
            index,
            index_key: format!("{prefix}programs"),
        })
    }
}

impl ProgramStore for RelayStore {
    #[implements("FR-055-AC-19")]
    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError> {
        self.relay
            .program_doc(name)
            .map(|doc| doc.map(record))
            .map_err(store_error)
    }

    #[implements("FR-055-AC-20")]
    fn list(&mut self) -> Result<Listing, StoreError> {
        let mut names: Vec<String> = redis::cmd("SMEMBERS")
            .arg(&self.index_key)
            .query(&mut self.index)
            .map_err(|error| StoreError::Relay(format!("program names: {error}")))?;
        names.sort();
        let mut listing = Listing::default();
        for name in names
            .into_iter()
            .filter(|name| relay_core::program::is_program_name(name))
        {
            match self.relay.program_doc(&name) {
                Ok(Some(doc)) => listing.records.push(record(doc)),
                Ok(None) => {}
                Err(error) => match store_error(error) {
                    StoreError::Broken(error) => listing.broken.push(BrokenRecord { name, error }),
                    error => return Err(error),
                },
            }
        }
        Ok(listing)
    }

    #[implements("FR-055-AC-19")]
    fn put(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
    ) -> Result<ProgramRecord, StoreError> {
        self.relay
            .put_program_doc(name, expected, body, updated_by)
            .map(record)
            .map_err(store_error)
    }

    #[implements("FR-055-AC-21")]
    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError> {
        self.relay
            .delete_program_doc(name, expected)
            .map_err(store_error)
    }
}

/// Program documents held in memory, with the relay's create, revision and delete rules.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, Default)]
pub struct MemoryStore {
    records: std::collections::BTreeMap<String, ProgramRecord>,
    broken: std::collections::BTreeMap<String, String>,
    /// Writes that fail with a revision mismatch before reaching the store, to test retries.
    pub conflicts: u32,
}

#[cfg(any(test, feature = "test-support"))]
impl MemoryStore {
    /// Stores a record that does not decode, as a corrupted relay record.
    pub fn insert_broken(&mut self, name: &str, error: &str) {
        self.broken.insert(name.to_owned(), error.to_owned());
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ProgramStore for MemoryStore {
    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError> {
        if let Some(error) = self.broken.get(name) {
            return Err(StoreError::Broken(error.clone()));
        }
        Ok(self.records.get(name).cloned())
    }

    fn list(&mut self) -> Result<Listing, StoreError> {
        Ok(Listing {
            records: self.records.values().cloned().collect(),
            broken: self
                .broken
                .iter()
                .map(|(name, error)| BrokenRecord {
                    name: name.clone(),
                    error: error.clone(),
                })
                .collect(),
        })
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

    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError> {
        match self.records.get(name).map(|record| record.revision) {
            None => Ok(false),
            Some(current) if current != expected => Err(StoreError::RevisionMismatch { current }),
            Some(_) => Ok(self.records.remove(name).is_some()),
        }
    }
}
