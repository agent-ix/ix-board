// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Where program records live: one versioned JSON document per program in the relay, shared by
//! every host (FR-055). The relay checks only the name, the size and the revision; ix-board owns
//! the body's schema ([`crate::program_review::ProgramScope`]). This module is the one place
//! ix-board talks to the relay's program documents. Names are compared exactly, case included,
//! as the relay compares them.

use std::time::Duration;

use crate::factory::stream::{Answer, Candidate, EventBatch, Put, RelayStream};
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
    /// A repair delete named a record that decodes; it is deleted with its revision.
    #[error("the record is a valid program document")]
    Decodable,
    /// The record changed while a repair delete checked it; nothing was removed.
    #[error("the record changed while it was checked")]
    Changed,
    /// The stored record does not decode.
    #[error("the relay record does not decode: {0}")]
    Broken(String),
    /// The stream used to derive the step has changed.
    #[error("the program's factory stream changed while preparing the step")]
    StreamChanged,
    /// The immutable flow-round key already contains different bytes.
    #[error(
        "flow round {number} of program {program} at {at} is already stored with different contents"
    )]
    FlowRoundConflict {
        /// Program name.
        program: String,
        /// Round number.
        number: u64,
        /// Saved round time.
        at: String,
    },
    /// An event of the step has an id the stream already holds, so nothing was written.
    #[error("event {id} is already in the stream{}", if *conflict { " with another payload" } else { "" })]
    EventTaken {
        /// The event id.
        id: String,
        /// Whether the stream holds another payload under it.
        conflict: bool,
    },
    /// The relay cannot be reached or refused for another reason.
    #[error("relay: {0}")]
    Relay(String),
}

/// Protected controller input. No CLI or document decoder can supply these coordinates.
pub struct RepoEnrollment {
    pub(crate) cut: crate::factory::source_cursor::WorkCut,
    pub(crate) operation: String,
    pub(crate) permits: usize,
    pub(crate) relay_domain: String,
}

/// Pre-authorized original operation. No CLI, string or wire decoder can create one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoAction {
    pub(crate) program: String,
    pub(crate) revision: u64,
    pub(crate) action: crate::factory::event::RepoDisposition,
    pub(crate) grant: crate::factory::journal_readback::StoredValue,
    pub(crate) original_line: String,
    pub(crate) observed: crate::factory::model::Timestamp,
}

/// Opaque publication input. The Relay sink requires the original sealed
/// owner witness alongside the consumer's projection of the admitted cut.
pub struct RepoPublication<'a> {
    pub(crate) expected: &'a RepoFence,
    pub(crate) owner: Option<&'a crate::factory::journal_readback::PublicationFence>,
}

/// Exact current authority and independent stage-A and stage-B records required for publication.
/// A backend unable to compare them in its append transaction must refuse.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepoFence {
    pub(crate) relay_domain: String,
    pub(crate) instance: String,
    pub(crate) owner_values: Vec<crate::factory::journal_readback::StoredValue>,
    pub(crate) program: String,
    pub(crate) revision: u64,
    pub(crate) batch: String,
    pub(crate) cut: String,
    pub(crate) streams: std::collections::BTreeMap<crate::factory::model::Repository, RepoStream>,
    pub(crate) admissions: Vec<(u64, usize, String)>,
    pub(crate) checkpoints: Vec<String>,
    pub(crate) receipts: Vec<String>,
    pub(crate) prospective: Option<crate::factory::event::RepoBaseline>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RepoStream {
    pub(crate) issuer: String,
    pub(crate) account: String,
    pub(crate) namespace: String,
    pub(crate) repository_id: String,
    pub(crate) generation: u64,
}

/// Each of these original interfaces has its own writer. A program writer
/// cannot choose an issuer by including a field in an operation.
pub(crate) const COORDINATION_OWNERS: &[&str] = &[
    "Operator",
    "Relay",
    "Runtime",
    "Seat",
    "Dispatch",
    "Opening",
    "Resource",
    "Custody",
    "Controller",
    "Reconciliation",
    "Declaration",
    "Case",
    "Planner",
    "Batch",
    "Build",
    "Capacity",
    "Clock",
    "Delivery",
    "Finding",
    "Landing",
    "Lane",
    "Merge",
    "Methods",
    "Obligation",
    "Repository",
    "Review",
    "Tracker",
    "Wake",
];

/// Raw operator-owned enrollment and the shared Board custody index, both
/// retained byte-for-byte so a retry cannot silently use a newer admission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoordinationSnapshot {
    pub(crate) sources: std::collections::BTreeMap<String, String>,
    pub(crate) enrollment: String,
    pub(crate) index: String,
}

/// Prepared by the Board owner after resolving the pinned stream and readers.
pub struct CoordinationWrite<'a> {
    pub(crate) name: &'a str,
    pub(crate) revision: u64,
    pub(crate) body: &'a serde_json::Value,
    pub(crate) batch: &'a EventBatch,
    pub(crate) prefix: &'a [String],
    pub(crate) snapshot: &'a CoordinationSnapshot,
    pub(crate) valid_until: Option<i64>,
    pub(crate) next_index: &'a str,
    pub(crate) port: crate::source::operation::Port,
}

/// Program-document storage: the relay in production, an in-memory store in tests.
pub trait ProgramStore {
    /// Read the operator's deployment confirmation and current custody index.
    /// # Errors
    /// The backend cannot fence these values or either record is missing.
    #[implements("FR-055-AC-28")]
    fn coordination_snapshot(&mut self, _name: &str) -> Result<CoordinationSnapshot, StoreError> {
        Err(StoreError::Changed)
    }

    /// Commit the whole owner operation against the original admission cut.
    /// # Errors
    /// Any changed input or unavailable protection refuses the commit.
    #[implements("FR-055-AC-29")]
    fn put_coordination(
        &mut self,
        _write: &CoordinationWrite<'_>,
    ) -> Result<ProgramRecord, StoreError> {
        Err(StoreError::Changed)
    }

    /// Capabilities confirmed across the installed readers for this program.
    /// An older store or unknown deployment cannot authorize a first emission.
    fn confirmed_readers(&self, _program: &str) -> &[&str] {
        &[]
    }
    /// Atomically compare current operator grant, incarnation and original log.
    /// A backend without the protected operation must refuse.
    /// # Errors
    /// The authorization or original input is unavailable or changed.
    fn append_repo_disposition(
        &mut self,
        _action: &RepoAction,
        _prefix: &[String],
        _record: &Candidate,
    ) -> Result<(), StoreError> {
        Err(StoreError::Changed)
    }

    /// Resolve the authenticated owner cut and actual sink domain, when enrolled.
    /// A missing binding permits bounded observations only.
    fn repo_enrollment(&mut self, _program: &str) -> Option<RepoEnrollment> {
        None
    }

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

    /// [`ProgramStore::put`] and, in the same atomic step, an append to the program's factory
    /// stream of the events of `batch`, each with an id the stream does not hold. Either both are written or
    /// neither.
    ///
    /// # Errors
    ///
    /// As [`ProgramStore::put`], and [`StoreError::EventTaken`] with nothing written.
    fn put_with_events(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
        batch: &EventBatch,
    ) -> Result<ProgramRecord, StoreError>;

    /// Every line of the program's factory stream, in the order appended.
    ///
    /// # Errors
    ///
    /// The relay cannot be read.
    fn event_lines(&mut self, program: &str) -> Result<Vec<String>, StoreError>;

    /// Read back the exact contiguous records from an acknowledged append.
    ///
    /// # Errors
    /// The original positions are missing or differ from their admitted bytes.
    #[implements("FR-088-AC-30")]
    fn verify_event_positions(
        &mut self,
        program: &str,
        start: usize,
        lines: &[String],
    ) -> Result<(), StoreError> {
        if self
            .event_lines(program)?
            .get(start..)
            .is_some_and(|tail| tail.starts_with(lines))
        {
            Ok(())
        } else {
            Err(StoreError::Relay("factory append readback mismatch".into()))
        }
    }

    /// Append a derived batch only if the entire original log still matches.
    ///
    /// # Errors
    /// A competing writer changed the prefix or the store cannot fence it.
    fn append_at_prefix(
        &mut self,
        _program: &str,
        _events: &[Candidate],
        _prefix: &[String],
    ) -> Result<Vec<Answer>, StoreError> {
        Err(StoreError::Changed)
    }

    /// Append a Repo recovery only under its exact program revision and stream cut.
    ///
    /// # Errors
    /// The store cannot enforce the cut or it changed during settlement.
    fn append_repo_recovery(
        &mut self,
        _program: &str,
        _publication: &RepoPublication<'_>,
        _prefix: &[String],
        _marker: &Candidate,
    ) -> Result<(), StoreError> {
        Err(StoreError::Changed)
    }

    /// Stores one immutable `flow-round/2` record under its program, number and saved time.
    /// Repeating identical bytes succeeds; another record for the same key is refused.
    ///
    /// # Errors
    ///
    /// The relay cannot be read or written, or the key already has different contents.
    fn put_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
        body: &str,
    ) -> Result<(), StoreError>;

    /// Reads the immutable round at the exact program, number and saved time.
    ///
    /// # Errors
    ///
    /// The relay cannot be read.
    fn get_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
    ) -> Result<Option<String>, StoreError>;

    /// Appends events to the program's factory stream, answering for each id whether it was new,
    /// a duplicate or a conflict. When supplied, the number of lines the caller read must
    /// still match so an ingest never commits a stale gap or resume marker.
    ///
    /// # Errors
    ///
    /// The relay cannot be written.
    fn append_events(
        &mut self,
        program: &str,
        events: &[Candidate],
        read_len: Option<usize>,
    ) -> Result<Vec<Answer>, StoreError>;

    /// Removes the document at revision `expected`; `false` when the program has none.
    ///
    /// # Errors
    ///
    /// [`StoreError::RevisionMismatch`] with nothing removed, or the relay refuses.
    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError>;

    /// Removes a record that does not decode, which has no revision to check; `false` when the
    /// program has no record.
    ///
    /// # Errors
    ///
    /// [`StoreError::Decodable`] for a valid record, [`StoreError::Changed`] when it changed
    /// while it was checked, or the relay refuses; nothing is then removed.
    fn delete_undecodable(&mut self, name: &str) -> Result<bool, StoreError>;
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
        relay_core::Error::ProgramDoc(ProgramDocError::Decodable) => StoreError::Decodable,
        relay_core::Error::ProgramDoc(ProgramDocError::Changed) => StoreError::Changed,
        relay_core::Error::ProgramDocRead { source, .. } => StoreError::Broken(source.to_string()),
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

/// The relay's program documents, read and written through relay-core.
pub struct RelayStore {
    #[cfg(test)]
    pub(crate) lose_coordination_reply: bool,
    relay: relay_core::Relay,
    stream: RelayStream,
    board_program: Option<String>,
    board_readback: bool,
    board_deadline: Option<i64>,
}

impl RelayStore {
    #[implements("FR-055-AC-29")]
    pub(crate) fn publish_coordination_source(
        &self,
        name: &str,
        revision: u64,
        owner: &str,
        caller: &str,
        raw: &str,
        previous: Option<&str>,
    ) -> Result<(), StoreError> {
        self.stream
            .publish_coordination_source(name, revision, owner, caller, raw, previous)
            .map_err(StoreError::Relay)
    }
    #[implements("FR-057-AC-8", "FR-058-AC-1")]
    pub(crate) fn recovery_spent(&mut self, lane: &str) -> Option<Vec<String>> {
        self.relay.recovery_spent(lane).ok()
    }

    #[implements("FR-055-AC-28")]
    pub(crate) fn install_readers(
        &self,
        name: &str,
        revision: u64,
        verify: impl Fn(Option<&str>, &str) -> bool,
    ) -> Result<(), StoreError> {
        self.stream
            .install_readers(name, revision, verify)
            .map_err(StoreError::Relay)
    }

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
        let relay = relay_core::Relay::connect(url, timeout)
            .map_err(|error| StoreError::Relay(format!("relay connect: {error}")))?
            .with_prefix(prefix.to_owned());
        let stream = RelayStream::open(url, prefix, timeout)
            .map_err(|error| StoreError::Relay(format!("relay stream: {error}")))?;
        Ok(Self {
            relay,
            stream,
            board_program: None,
            board_readback: false,
            board_deadline: None,
            #[cfg(test)]
            lose_coordination_reply: false,
        })
    }

    pub(crate) fn for_board(mut self, program: &str) -> Self {
        self.board_program = Some(program.to_owned());
        self
    }

    fn board_port(
        &mut self,
        program: &str,
        port: crate::source::operation::Port,
    ) -> Result<(), StoreError> {
        if let Some(bound) = &self.board_program {
            if program != bound {
                return Err(StoreError::Changed);
            }
            let mut timeout =
                crate::source::operation::board_timeout(port).map_err(StoreError::Relay)?;
            if let Some(until) = self.board_deadline {
                let remaining = u64::try_from(until.saturating_sub(crate::work_scope::now_ms()))
                    .map_err(|_| StoreError::Changed)?;
                timeout = timeout.min(Duration::from_millis(remaining));
                if timeout.is_zero() {
                    return Err(StoreError::Changed);
                }
            }
            self.stream.set_timeout(timeout);
            self.relay.set_timeout(timeout).map_err(store_error)?;
        }
        Ok(())
    }
}

impl RelayStore {
    #[implements("FR-055-AC-29", "FR-088-AC-20")]
    fn write_batch(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
        batch: &EventBatch,
        fence: Option<&CoordinationWrite<'_>>,
    ) -> Result<ProgramRecord, StoreError> {
        let events = &batch.events;
        if events.is_empty() {
            return self.put(name, expected, body, updated_by);
        }
        let text = relay_core::program::validate_program_write(name, body, updated_by)
            .map_err(|error| store_error(error.into()))?;
        let keep: std::collections::BTreeSet<_> = body
            .pointer("/automation/queues")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|queue| queue["approval_id"].as_str())
            .map(|id| format!("spent:{id}"))
            .collect();
        let put = self
            .stream
            .put_fenced(name, expected, &text, updated_by, &keep, batch, fence)
            .map_err(StoreError::Relay)?;
        match put {
            Put::Written { revision, at_ms } => Ok(ProgramRecord {
                name: name.to_owned(),
                revision,
                body: body.clone(),
                updated_by: updated_by.to_owned(),
                updated_at_ms: at_ms,
            }),
            Put::Exists => Err(StoreError::Exists),
            Put::NotFound => Err(StoreError::NotFound),
            Put::StreamChanged => Err(StoreError::StreamChanged),
            Put::Revision(current) => Err(StoreError::RevisionMismatch { current }),
            Put::Taken { at, conflict } => Err(StoreError::EventTaken {
                id: events
                    .get(at)
                    .map(|event| event.id.clone())
                    .unwrap_or_default(),
                conflict,
            }),
        }
    }
}

impl ProgramStore for RelayStore {
    #[implements("FR-055-AC-19")]
    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError> {
        use crate::source::operation::Port;
        let port = if self.board_readback {
            Port::BoardCommitReadback
        } else {
            Port::BoardProgramRead
        };
        self.board_port(name, port)?;
        self.relay
            .program_doc(name)
            .map(|doc| doc.map(record))
            .map_err(store_error)
    }

    #[implements("FR-055-AC-20")]
    fn list(&mut self) -> Result<Listing, StoreError> {
        use relay_core::program::ProgramDocReadError;
        let mut listing = Listing::default();
        for (name, result) in self.relay.program_doc_results().map_err(store_error)? {
            match result {
                Ok(doc) => listing.records.push(record(doc)),
                // An index entry that is not a program name can never be read or repaired by
                // name; it names no program.
                Err(ProgramDocReadError::InvalidName) => {}
                Err(error) => listing.broken.push(BrokenRecord {
                    name,
                    error: error.to_string(),
                }),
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
        if self.board_program.is_some() {
            return Err(StoreError::Changed);
        }
        self.relay
            .put_program_doc(name, expected, body, updated_by)
            .map(record)
            .map_err(store_error)
    }

    #[implements("FR-088-AC-20")]
    fn put_with_events(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
        batch: &EventBatch,
    ) -> Result<ProgramRecord, StoreError> {
        self.board_port(name, crate::source::operation::Port::BoardCompareCommit)?;
        self.board_readback = self.board_program.is_some();
        self.write_batch(name, expected, body, updated_by, batch, None)
    }

    #[implements("FR-055-AC-28")]
    fn coordination_snapshot(&mut self, name: &str) -> Result<CoordinationSnapshot, StoreError> {
        use crate::source::operation::Port;
        let port = if self.board_readback {
            Port::BoardCommitReadback
        } else {
            Port::BoardOriginalRead
        };
        self.board_port(name, port)?;
        self.stream
            .coordination_snapshot(name)
            .map_err(StoreError::Relay)
    }

    #[implements("FR-055-AC-29")]
    fn put_coordination(
        &mut self,
        write: &CoordinationWrite<'_>,
    ) -> Result<ProgramRecord, StoreError> {
        self.board_deadline = write.valid_until;
        self.board_port(write.name, write.port)?;
        self.board_readback = self.board_program.is_some();
        let result = self.write_batch(
            write.name,
            Some(write.revision),
            write.body,
            "Board",
            write.batch,
            Some(write),
        );
        #[cfg(test)]
        if result.is_ok() && std::mem::take(&mut self.lose_coordination_reply) {
            return Err(StoreError::Relay("lost owner reply".into()));
        }
        result
    }

    fn event_lines(&mut self, program: &str) -> Result<Vec<String>, StoreError> {
        use crate::source::operation::Port;
        let port = if self.board_readback {
            Port::BoardCommitReadback
        } else {
            Port::BoardOriginalRead
        };
        self.board_port(program, port)?;
        if self.board_program.is_some() {
            return self.stream.board_lines(program).map_err(StoreError::Relay);
        }
        self.stream.lines(program).map_err(StoreError::Relay)
    }

    #[implements("FR-088-AC-30")]
    fn verify_event_positions(
        &mut self,
        program: &str,
        start: usize,
        lines: &[String],
    ) -> Result<(), StoreError> {
        self.stream.verify_positions(program, start, lines)
    }

    #[implements("FR-088-AC-31")]
    fn append_repo_recovery(
        &mut self,
        program: &str,
        publication: &RepoPublication<'_>,
        prefix: &[String],
        marker: &Candidate,
    ) -> Result<(), StoreError> {
        self.stream
            .append_repo_recovery(program, publication, prefix, marker)
    }

    #[implements("FR-088-AC-30")]
    fn append_at_prefix(
        &mut self,
        program: &str,
        events: &[Candidate],
        prefix: &[String],
    ) -> Result<Vec<Answer>, StoreError> {
        self.stream
            .append_at(program, events, Some(prefix.len()), Some(prefix))
    }

    fn put_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
        body: &str,
    ) -> Result<(), StoreError> {
        self.stream.put_flow_round(program, number, at, body)
    }

    fn get_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
    ) -> Result<Option<String>, StoreError> {
        self.stream.get_flow_round(program, number, at)
    }

    fn append_events(
        &mut self,
        program: &str,
        events: &[Candidate],
        read_len: Option<usize>,
    ) -> Result<Vec<Answer>, StoreError> {
        self.stream.append(program, events, read_len)
    }

    #[implements("FR-055-AC-21")]
    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError> {
        self.stream.delete(name, Some(expected))
    }

    #[implements("FR-055-AC-21")]
    fn delete_undecodable(&mut self, name: &str) -> Result<bool, StoreError> {
        self.stream.delete(name, None)
    }
}

/// Program documents held in memory, with the relay's create, revision and delete rules.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, Default)]
pub struct MemoryStore {
    pub(crate) owner_sources: std::collections::BTreeMap<String, String>,
    pub(crate) enrollments: std::collections::BTreeMap<String, String>,
    pub(crate) custody_index: Option<String>,
    #[cfg(test)]
    pub(crate) readers: Vec<&'static str>,
    #[cfg(test)]
    pub(crate) fail_next_get: bool,
    #[cfg(test)]
    pub(crate) lose_owner_reply: bool,
    #[cfg(test)]
    pub(crate) delete_calls: usize,
    pub(crate) repo_fence: Option<RepoFence>,
    pub(crate) repo_action: Option<RepoAction>,
    records: std::collections::BTreeMap<String, ProgramRecord>,
    broken: std::collections::BTreeMap<String, String>,
    flow_rounds: std::collections::BTreeMap<(String, u64), (String, String)>,
    stream: crate::factory::stream::MemoryStream,
    /// Writes that fail with a revision mismatch before reaching the store, to test retries.
    pub conflicts: u32,
    #[cfg(test)]
    fail_next_append_events: bool,
    #[cfg(test)]
    lose_next_append_reply: bool,
}

#[cfg(any(test, feature = "test-support"))]
impl MemoryStore {
    /// Stores a record that does not decode, as a corrupted relay record.
    pub fn insert_broken(&mut self, name: &str, error: &str) {
        self.broken.insert(name.to_owned(), error.to_owned());
    }

    #[cfg(test)]
    pub(crate) fn lose_next_append_reply(&mut self) {
        self.lose_next_append_reply = true;
    }

    #[cfg(test)]
    pub fn fail_next_append_events(&mut self) {
        self.fail_next_append_events = true;
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ProgramStore for MemoryStore {
    #[implements("FR-055-AC-28")]
    fn coordination_snapshot(&mut self, name: &str) -> Result<CoordinationSnapshot, StoreError> {
        Ok(CoordinationSnapshot {
            sources: self
                .owner_sources
                .iter()
                .filter(|(key, _)| {
                    COORDINATION_OWNERS.contains(&key.strip_prefix("principal:").unwrap_or(key))
                })
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
            enrollment: self
                .enrollments
                .get(name)
                .ok_or(StoreError::Changed)?
                .clone(),
            index: self.custody_index.clone().ok_or(StoreError::Changed)?,
        })
    }

    #[implements("FR-055-AC-29")]
    fn put_coordination(
        &mut self,
        write: &CoordinationWrite<'_>,
    ) -> Result<ProgramRecord, StoreError> {
        if write
            .valid_until
            .is_some_and(|until| until <= crate::work_scope::now_ms())
            || &self.coordination_snapshot(write.name)? != write.snapshot
            || self.stream.lines(write.name) != write.prefix
        {
            return Err(StoreError::Changed);
        }
        let mut candidate = self.clone();
        let result = candidate.put_with_events(
            write.name,
            Some(write.revision),
            write.body,
            "Board",
            write.batch,
        );
        if candidate.stream.len_of(write.name) > write.prefix.len() {
            candidate.custody_index = Some(write.next_index.to_owned());
        }
        *self = candidate;
        result
    }

    #[cfg(test)]
    fn confirmed_readers(&self, _: &str) -> &[&str] {
        &self.readers
    }
    #[implements("FR-088-AC-32")]
    fn append_repo_disposition(
        &mut self,
        action: &RepoAction,
        prefix: &[String],
        record: &Candidate,
    ) -> Result<(), StoreError> {
        let program = &action.program;
        if self.repo_action.as_ref() != Some(action)
            || self.records.get(program).map(|r| r.revision) != Some(action.revision)
            || self.stream.lines(program) != prefix
            || self.stream.has(program, &record.id)
        {
            return Err(StoreError::Changed);
        }
        self.append_events(program, std::slice::from_ref(record), Some(prefix.len()))?;
        Ok(())
    }

    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError> {
        #[cfg(test)]
        if std::mem::take(&mut self.fail_next_get) {
            return Err(StoreError::Relay("lookup unavailable".into()));
        }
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

    fn put_with_events(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
        batch: &EventBatch,
    ) -> Result<ProgramRecord, StoreError> {
        if batch
            .read_len
            .is_some_and(|len| self.stream.len_of(name) != len)
        {
            return Err(StoreError::StreamChanged);
        }
        let events = &batch.events;
        if let Some((at, conflict)) = self.stream.first_taken(name, events) {
            // The relay answers a revision mismatch before a taken id.
            let current = self.records.get(name).map(|record| record.revision);
            if expected == current {
                return Err(StoreError::EventTaken {
                    id: events[at].id.clone(),
                    conflict,
                });
            }
        }
        let record = self.put(name, expected, body, updated_by)?;
        self.stream.append(name, events);
        #[cfg(test)]
        if std::mem::take(&mut self.lose_owner_reply) {
            return Err(StoreError::Relay("reply lost after commit".into()));
        }
        Ok(record)
    }

    fn event_lines(&mut self, program: &str) -> Result<Vec<String>, StoreError> {
        Ok(self.stream.lines(program))
    }

    #[implements("FR-088-AC-30")]
    fn append_at_prefix(
        &mut self,
        program: &str,
        events: &[Candidate],
        prefix: &[String],
    ) -> Result<Vec<Answer>, StoreError> {
        if self.stream.lines(program) != prefix {
            return Err(StoreError::StreamChanged);
        }
        self.append_events(program, events, Some(prefix.len()))
    }

    #[implements("FR-088-AC-31")]
    fn append_repo_recovery(
        &mut self,
        program: &str,
        publication: &RepoPublication<'_>,
        prefix: &[String],
        marker: &Candidate,
    ) -> Result<(), StoreError> {
        let fence = publication.expected;
        if self.repo_fence.as_ref() != Some(fence)
            || fence.program != program
            || self.records.get(program).map(|r| r.revision) != Some(fence.revision)
            || self.stream.lines(program) != prefix
            || self.stream.has(program, &marker.id)
        {
            return Err(StoreError::Changed);
        }
        self.append_events(program, std::slice::from_ref(marker), Some(prefix.len()))?;
        Ok(())
    }

    fn put_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
        body: &str,
    ) -> Result<(), StoreError> {
        if !self.records.contains_key(program) {
            return Err(StoreError::NotFound);
        }
        let canonical_at = canonical_flow_round_time(at)?;
        let key = (program.to_owned(), number);
        match self.flow_rounds.get(&key) {
            Some(existing) if existing != &(canonical_at.clone(), body.to_owned()) => {
                Err(StoreError::FlowRoundConflict {
                    program: program.to_owned(),
                    number,
                    at: at.to_owned(),
                })
            }
            Some(_) => Ok(()),
            None => {
                self.flow_rounds
                    .insert(key, (canonical_at, body.to_owned()));
                Ok(())
            }
        }
    }

    fn get_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
    ) -> Result<Option<String>, StoreError> {
        let canonical_at = canonical_flow_round_time(at)?;
        Ok(self
            .flow_rounds
            .get(&(program.to_owned(), number))
            .and_then(|(stored_at, body)| (stored_at == &canonical_at).then(|| body.clone())))
    }

    fn append_events(
        &mut self,
        program: &str,
        events: &[Candidate],
        read_len: Option<usize>,
    ) -> Result<Vec<Answer>, StoreError> {
        #[cfg(test)]
        if std::mem::take(&mut self.fail_next_append_events) {
            return Err(StoreError::Relay(
                "simulated disconnected publish".to_owned(),
            ));
        }
        if read_len.is_some_and(|len| self.stream.len_of(program) != len) {
            return Err(StoreError::StreamChanged);
        }
        let mut staged = self.stream.clone();
        let answers = staged.append(program, events);
        let conflicts = crate::factory::log::conflicts_for(events, &answers)
            .map_err(|error| StoreError::Relay(error.to_string()))?;
        if staged.first_taken(program, &conflicts).is_some() {
            return Err(StoreError::Relay(
                "source conflict id already in use".to_owned(),
            ));
        }
        staged.append(program, &conflicts);
        self.stream = staged;
        #[cfg(test)]
        if std::mem::take(&mut self.lose_next_append_reply) {
            return Err(StoreError::Relay("reply lost after commit".to_owned()));
        }
        Ok(answers)
    }

    fn delete_undecodable(&mut self, name: &str) -> Result<bool, StoreError> {
        #[cfg(test)]
        {
            self.delete_calls += 1;
        }
        if self.records.contains_key(name) {
            return Err(StoreError::Decodable);
        }
        let removed = self.broken.remove(name).is_some();
        if removed {
            self.stream.drop_program(name);
            self.flow_rounds.retain(|(program, _), _| program != name);
        }
        Ok(removed)
    }

    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError> {
        #[cfg(test)]
        {
            self.delete_calls += 1;
        }
        match self.records.get(name).map(|record| record.revision) {
            None => Ok(false),
            Some(current) if current != expected => Err(StoreError::RevisionMismatch { current }),
            Some(_) => {
                self.stream.drop_program(name);
                self.flow_rounds.retain(|(program, _), _| program != name);
                Ok(self.records.remove(name).is_some())
            }
        }
    }
}

fn canonical_flow_round_time(at: &str) -> Result<String, StoreError> {
    crate::factory::model::Timestamp::parse(at)
        .map(|time| time.text())
        .map_err(|error| StoreError::Relay(error.to_string()))
}

/// One [`MemoryStore`] that several threads share, each standing in for a host of the relay.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, Default)]
pub struct SharedMemoryStore(std::sync::Arc<std::sync::Mutex<MemoryStore>>);

#[cfg(any(test, feature = "test-support"))]
impl SharedMemoryStore {
    #[cfg(test)]
    pub(crate) fn lose_next_append_reply(&self) {
        self.with(MemoryStore::lose_next_append_reply);
    }

    fn with<T>(&self, run: impl FnOnce(&mut MemoryStore) -> T) -> T {
        run(&mut self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner))
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ProgramStore for SharedMemoryStore {
    fn get(&mut self, name: &str) -> Result<Option<ProgramRecord>, StoreError> {
        self.with(|store| store.get(name))
    }

    fn list(&mut self) -> Result<Listing, StoreError> {
        self.with(|store| store.list())
    }

    fn put(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
    ) -> Result<ProgramRecord, StoreError> {
        self.with(|store| store.put(name, expected, body, updated_by))
    }

    fn put_with_events(
        &mut self,
        name: &str,
        expected: Option<u64>,
        body: &serde_json::Value,
        updated_by: &str,
        batch: &EventBatch,
    ) -> Result<ProgramRecord, StoreError> {
        self.with(|store| store.put_with_events(name, expected, body, updated_by, batch))
    }

    fn event_lines(&mut self, program: &str) -> Result<Vec<String>, StoreError> {
        self.with(|store| store.event_lines(program))
    }

    #[implements("FR-088-AC-30")]
    fn append_at_prefix(
        &mut self,
        program: &str,
        events: &[Candidate],
        prefix: &[String],
    ) -> Result<Vec<Answer>, StoreError> {
        self.with(|store| store.append_at_prefix(program, events, prefix))
    }

    #[implements("FR-088-AC-31")]
    fn append_repo_recovery(
        &mut self,
        program: &str,
        publication: &RepoPublication<'_>,
        prefix: &[String],
        marker: &Candidate,
    ) -> Result<(), StoreError> {
        self.with(|store| store.append_repo_recovery(program, publication, prefix, marker))
    }

    fn put_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
        body: &str,
    ) -> Result<(), StoreError> {
        self.with(|store| store.put_flow_round(program, number, at, body))
    }

    fn get_flow_round(
        &mut self,
        program: &str,
        number: u64,
        at: &str,
    ) -> Result<Option<String>, StoreError> {
        self.with(|store| store.get_flow_round(program, number, at))
    }

    fn append_events(
        &mut self,
        program: &str,
        events: &[Candidate],
        read_len: Option<usize>,
    ) -> Result<Vec<Answer>, StoreError> {
        self.with(|store| store.append_events(program, events, read_len))
    }

    fn delete(&mut self, name: &str, expected: u64) -> Result<bool, StoreError> {
        self.with(|store| store.delete(name, expected))
    }

    fn delete_undecodable(&mut self, name: &str) -> Result<bool, StoreError> {
        self.with(|store| store.delete_undecodable(name))
    }
}
