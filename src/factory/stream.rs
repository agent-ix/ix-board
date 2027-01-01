// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The factory log in the relay (FR-088): one append-only stream for each program that every
//! host reads and appends to. An append answers, for each event id, `new`, `duplicate` (the same
//! payload) or `conflict` (another payload). A plan command writes the program document and its
//! events in one atomic step: the relay checks the document's revision and that every event id
//! is new, then writes both, or writes nothing.
//!
//! Redis WATCH guards the reads that decide a write. MULTI/EXEC commits the document and stream
//! together. Redis does not roll back runtime errors in EXEC, so we read each destination with
//! its expected type before queuing writes. The document keys mirror relay-core's store/program.rs.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use ix_trace_rs::implements;
use redis::{Commands, Connection, Pipeline, RedisResult};

use super::journal_readback::StoredValue;
use crate::program_store::{CoordinationSnapshot, CoordinationWrite, RepoPublication, StoreError};

/// An event ready to append: its id, its payload as canonical JSON text, and its whole line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Candidate {
    /// The event id.
    pub id: String,
    /// The payload, as the text the first writer of the id is compared with.
    pub payload: String,
    /// The line to append, with its `observed_time`.
    pub line: String,
}

/// A document edit's events and the position of the stream used to derive them.
/// Only edits that consult the stream need to guard its length.
#[derive(Default, Debug)]
pub struct EventBatch {
    /// The new events, in order.
    pub events: Vec<Candidate>,
    /// Length observed when computing open forecasts, if consulted.
    pub read_len: Option<usize>,
}

impl From<Vec<Candidate>> for EventBatch {
    fn from(events: Vec<Candidate>) -> Self {
        Self {
            events,
            read_len: None,
        }
    }
}

/// What an append did with one event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Answer {
    /// The id was not in the stream; the event was appended.
    New,
    /// The id was in the stream with the same payload (or a conflict already answered).
    Duplicate,
    /// The id was in the stream with another payload, which stayed. `nth` counts the conflicts
    /// answered for the id.
    Conflict {
        /// The payload the stream holds under the id.
        first: String,
        /// Which conflict of the id this is, from 1.
        nth: u64,
    },
}

/// The stream of a program held in memory, with the relay's rules.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug, Default)]
pub struct MemoryStream {
    lines: BTreeMap<String, Vec<String>>,
    ids: BTreeMap<String, BTreeMap<String, String>>,
    conflicts: BTreeMap<String, BTreeMap<String, u64>>,
    counts: BTreeMap<String, BTreeMap<String, u64>>,
}

#[cfg(any(test, feature = "test-support"))]
impl MemoryStream {
    /// Every line of the program's stream.
    #[must_use]
    pub fn lines(&self, program: &str) -> Vec<String> {
        self.lines.get(program).cloned().unwrap_or_default()
    }

    /// Number of lines, for a write derived from an earlier read.
    #[must_use]
    pub fn len_of(&self, program: &str) -> usize {
        self.lines.get(program).map_or(0, Vec::len)
    }

    /// Whether `id` is in the program's stream.
    #[must_use]
    pub fn has(&self, program: &str, id: &str) -> bool {
        self.ids
            .get(program)
            .is_some_and(|ids| ids.contains_key(id))
    }

    /// Answers and appends `batch`.
    pub fn append(&mut self, program: &str, batch: &[Candidate]) -> Vec<Answer> {
        batch
            .iter()
            .map(|event| self.append_one(program, event))
            .collect()
    }

    fn append_one(&mut self, program: &str, event: &Candidate) -> Answer {
        let ids = self.ids.entry(program.to_owned()).or_default();
        match ids.get(&event.id) {
            None => {
                ids.insert(event.id.clone(), event.payload.clone());
                self.lines
                    .entry(program.to_owned())
                    .or_default()
                    .push(event.line.clone());
                Answer::New
            }
            Some(first) if *first == event.payload => Answer::Duplicate,
            Some(first) => {
                let first = first.clone();
                let key = format!("{}\n{}", event.id, event.payload);
                let conflicts = self.conflicts.entry(program.to_owned()).or_default();
                if conflicts.contains_key(&key) {
                    return Answer::Duplicate;
                }
                let count = self
                    .counts
                    .entry(program.to_owned())
                    .or_default()
                    .entry(event.id.clone())
                    .or_default();
                *count += 1;
                conflicts.insert(key, *count);
                Answer::Conflict { first, nth: *count }
            }
        }
    }

    /// Whether every id of `batch` is new, and the first that is not.
    #[must_use]
    pub fn first_taken(&self, program: &str, batch: &[Candidate]) -> Option<(usize, bool)> {
        let mut seen = BTreeMap::new();
        batch.iter().enumerate().find_map(|(at, event)| {
            let prior = seen.insert(&event.id, &event.payload);
            self.ids
                .get(program)
                .and_then(|ids| ids.get(&event.id))
                .or(prior)
                .map(|first| (at, *first != event.payload))
        })
    }

    /// Takes the stream of `program` out.
    pub fn drop_program(&mut self, program: &str) {
        self.lines.remove(program);
        self.ids.remove(program);
        self.conflicts.remove(program);
        self.counts.remove(program);
    }
}

/// Redis connection settings for a program document and its event stream.
pub struct RelayStream {
    client: redis::Client,
    prefix: String,
    timeout: Duration,
    // Only an owner enrolled on this exact connection domain may install one.
    // Never resolve an opaque evidence identity as a Redis key.
    repo: Option<RepoSelector>,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Location {
    key: String,
    field: Option<String>,
}

/// A protected adapter selects the authoritative current record for this
/// program (including its non-reused incarnation) and every immutable value.
/// No constructor is available from settings, program documents or the CLI.
struct RepoSelector {
    domain: String,
    program: String,
    instance: String,
    current: StoredValue,
    locations: BTreeMap<String, Location>,
}

impl RepoSelector {
    fn resolve<'a>(
        &'a self,
        values: &'a [StoredValue],
        reserved: &[String],
    ) -> Result<Vec<(&'a Location, &'a StoredValue)>, StoreError> {
        if self.current.identity.trim().is_empty()
            || self.current.bytes.is_empty()
            || values.first() != Some(&self.current)
            || values.len() != self.locations.len()
        {
            return Err(StoreError::Changed);
        }
        let mut used = BTreeSet::new();
        let mut types = BTreeMap::new();
        values
            .iter()
            .map(|value| {
                let loc = self
                    .locations
                    .get(&value.identity)
                    .ok_or(StoreError::Changed)?;
                if value.identity.trim().is_empty()
                    || value.bytes.is_empty()
                    || loc.key.trim().is_empty()
                    || loc.field.as_ref().is_some_and(|f| f.trim().is_empty())
                    || reserved.contains(&loc.key)
                    || !used.insert(loc)
                    || types
                        .insert(&loc.key, loc.field.is_some())
                        .is_some_and(|hash| hash != loc.field.is_some())
                {
                    return Err(StoreError::Changed);
                }
                Ok((loc, value))
            })
            .collect()
    }
}

/// What the atomic step answered.
#[derive(Debug)]
pub enum Put {
    /// Written at this revision and time.
    Written {
        /// The new revision.
        revision: u64,
        /// The relay's time, Unix milliseconds.
        at_ms: i64,
    },
    /// A create of a program that exists.
    Exists,
    /// A replace of a program that has no document.
    NotFound,
    /// An ingest changed the forecast snapshot.
    StreamChanged,
    /// The revision is not the one expected.
    Revision(u64),
    /// An event id is already in the stream; nothing was written.
    Taken {
        /// Which event of the batch.
        at: usize,
        /// Whether the stream holds another payload under it.
        conflict: bool,
    },
}

/// Load only the fields touched by this batch. Stage the updates locally so a repeated id
/// within the batch sees the first occurrence, just as a second host would.
fn stage(
    conn: &mut Connection,
    pipe: &mut Pipeline,
    keys: &[String; 4],
    batch: &[Candidate],
) -> RedisResult<Vec<Answer>> {
    let [log, ids, conflicts, counts] = keys;
    let _: usize = conn.llen(log)?;
    let ids_in_batch: Vec<_> = batch.iter().map(|event| &event.id).collect();
    let fields: Vec<_> = batch
        .iter()
        .map(|event| format!("{}\n{}", event.id, event.payload))
        .collect();
    type Payloads = Vec<Option<String>>;
    type Numbers = Vec<Option<u64>>;
    let (originals, known, counts_at_read): (Payloads, Numbers, Numbers) = redis::pipe()
        .hmget(ids, &ids_in_batch)
        .hmget(conflicts, &fields)
        .hmget(counts, &ids_in_batch)
        .query(conn)?;
    let mut first = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut counters = BTreeMap::new();
    let mut answers = Vec::with_capacity(batch.len());
    for (((event, original), known), count) in
        batch.iter().zip(originals).zip(known).zip(counts_at_read)
    {
        let stored = first.entry(&event.id).or_insert(original);
        let answer = match stored {
            None => {
                *stored = Some(event.payload.clone());
                pipe.hset(ids, &event.id, &event.payload).ignore();
                pipe.rpush(log, &event.line).ignore();
                Answer::New
            }
            Some(payload) if *payload == event.payload => Answer::Duplicate,
            Some(payload) => {
                let field = format!("{}\n{}", event.id, event.payload);
                if known.is_some() || !seen.insert(field.clone()) {
                    Answer::Duplicate
                } else {
                    let nth = counters.entry(&event.id).or_insert(count.unwrap_or(0));
                    *nth += 1;
                    pipe.hset(counts, &event.id, *nth).ignore();
                    pipe.hset(conflicts, field, *nth).ignore();
                    Answer::Conflict {
                        first: payload.clone(),
                        nth: *nth,
                    }
                }
            }
        };
        answers.push(answer);
    }
    Ok(answers)
}

impl RelayStream {
    /// The stream on the Redis at `url`, in the key space `prefix`.
    ///
    /// # Errors
    ///
    /// The URL is not one Redis accepts.
    pub fn open(url: &str, prefix: &str, timeout: Duration) -> Result<Self, String> {
        let client = redis::Client::open(url).map_err(|error| error.to_string())?;
        Ok(Self {
            client,
            prefix: prefix.to_owned(),
            timeout,
            repo: None,
        })
    }

    // Each transaction owns its socket so a refused write or a read error cannot leave
    // a WATCH active on a connection used by a later command.
    fn connection(&self) -> RedisResult<Connection> {
        let conn = self.client.get_connection_with_timeout(self.timeout)?;
        conn.set_read_timeout(Some(self.timeout))?;
        conn.set_write_timeout(Some(self.timeout))?;
        Ok(conn)
    }

    pub(crate) fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }

    fn keys(&self, program: &str) -> [String; 4] {
        let base = format!("{}factory:{program}", self.prefix);
        [
            format!("{base}:log"),
            format!("{base}:ids"),
            format!("{base}:conflicts"),
            format!("{base}:counts"),
        ]
    }

    // The deployment principal alone may write the enrollment proposal.
    // The owner copies its exact bytes to the installed revision under WATCH.
    #[implements("FR-055-AC-28")]
    fn coordination_keys(&self, program: &str) -> Vec<String> {
        Self::coordination_keys_at(&self.prefix, program)
    }

    fn coordination_keys_at(prefix: &str, program: &str) -> Vec<String> {
        let mut keys = vec![
            format!("{prefix}board:readers:{program}"),
            format!("{prefix}board:custody:v1"),
            format!("{prefix}board:deployment:{program}"),
            format!("{prefix}board:installed:{program}"),
            format!("{prefix}board:initialized:v1"),
        ];
        keys.extend(
            crate::program_store::COORDINATION_OWNERS
                .iter()
                .map(|owner| format!("{prefix}board:original:{owner}:{program}")),
        );
        keys.extend(
            crate::program_store::COORDINATION_OWNERS
                .iter()
                .map(|owner| format!("{prefix}board:principal:{owner}:{program}")),
        );
        keys
    }

    #[implements("FR-1593-AC-3")]
    pub(crate) fn watch_coordination(
        conn: &mut Connection,
        prefix: &str,
        program: &str,
    ) -> Result<CoordinationSnapshot, &'static str> {
        let keys = Self::coordination_keys_at(prefix, program);
        redis::cmd("WATCH")
            .arg(&keys)
            .exec(conn)
            .map_err(|_| "M32 source fence unavailable")?;
        let values: Vec<Option<String>> = conn
            .mget(&keys)
            .map_err(|_| "M32 source read unavailable")?;
        Self::owner_snapshot(values).ok_or("M32 source cut unavailable")
    }

    #[implements("FR-055-AC-28")]
    pub(crate) fn install_readers(
        &self,
        name: &str,
        revision: u64,
        verify: impl Fn(Option<&str>, &str) -> bool,
    ) -> Result<(), String> {
        let proposed = format!("{}board:deployment:{name}", self.prefix);
        let readers = format!("{}board:readers:{name}", self.prefix);
        let doc = format!("{}program:{name}", self.prefix);
        let mut conn = self.connection().map_err(|e| e.to_string())?;
        let keys = self.coordination_keys(name);
        let grant = format!("{}board:bootstrap:v1", self.prefix);
        let result = redis::transaction(
            &mut conn,
            &[
                &proposed, &readers, &doc, &keys[1], &keys[3], &keys[4], &grant,
            ],
            |conn, pipe| {
                let candidate: Option<String> = conn.get(&proposed)?;
                let prior: Option<String> = conn.get(&readers)?;
                let current: Option<u64> = conn.hget(&doc, "revision")?;
                let Some(raw) = candidate else {
                    return Ok(Some(false));
                };
                if current != Some(revision) || !verify(prior.as_deref(), &raw) {
                    return Ok(Some(false));
                }
                let Some(roster) = conn.get::<_, Option<String>>(&keys[3])? else {
                    return Ok(Some(false));
                };
                let Some(operator) = crate::plan::authority::coordination::installed(&raw, &roster)
                else {
                    return Ok(Some(false));
                };
                match (
                    conn.exists::<_, bool>(&keys[1])?,
                    conn.exists::<_, bool>(&keys[4])?,
                ) {
                    (false, false)
                        if prior.is_none()
                            && conn.get::<_, Option<String>>(&grant)?.as_ref()
                                == Some(&operator) =>
                    {
                        pipe.del(&grant)
                            .ignore()
                            .set(&keys[4], &operator)
                            .ignore()
                            .set(
                                &keys[1],
                                crate::plan::authority::coordination::first_index(),
                            )
                            .ignore();
                    }
                    (true, true) => {}
                    _ => return Ok(Some(false)),
                }
                pipe.set(&readers, raw).ignore();
                Ok(pipe.query::<Option<()>>(conn)?.map(|()| true))
            },
        )
        .map_err(|error| error.to_string())?;
        if !result {
            return Err("operator enrollment conflicted".to_owned());
        }
        Ok(())
    }

    #[implements("FR-055-AC-29")]
    pub(crate) fn publish_coordination_source(
        &self,
        name: &str,
        revision: u64,
        owner: &str,
        caller: &str,
        raw: &str,
        previous: Option<&str>,
    ) -> Result<(), String> {
        let key = format!("{}board:original:{owner}:{name}", self.prefix);
        let principal = format!("{}board:principal:{owner}:{name}", self.prefix);
        let doc = format!("{}program:{name}", self.prefix);
        let mut conn = self.connection().map_err(|e| e.to_string())?;
        let accepted = redis::transaction(&mut conn, &[&key, &principal, &doc], |conn, pipe| {
            let prior = conn.get::<_, Option<String>>(&key)?;
            if conn.get::<_, Option<String>>(&principal)?.as_deref() != Some(caller)
                || conn.hget::<_, _, Option<u64>>(&doc, "revision")? != Some(revision)
                || (prior.as_deref() != previous && prior.as_deref() != Some(raw))
            {
                return Ok(Some(false));
            }
            pipe.set(&key, raw).ignore();
            Ok(pipe.query::<Option<()>>(conn)?.map(|()| true))
        })
        .map_err(|e| e.to_string())?;
        accepted
            .then_some(())
            .ok_or_else(|| "owner publication changed".into())
    }
    #[implements("FR-055-AC-28")]
    pub(crate) fn coordination_snapshot(&self, name: &str) -> Result<CoordinationSnapshot, String> {
        let keys = self.coordination_keys(name);
        let values: Vec<Option<String>> = self
            .connection()
            .and_then(|mut conn| conn.mget(&keys[..]))
            .map_err(|error| error.to_string())?;
        Self::owner_snapshot(values).ok_or_else(|| "missing enrollment or custody index".to_owned())
    }

    #[implements("FR-055-AC-28")]
    fn owner_snapshot(values: Vec<Option<String>>) -> Option<CoordinationSnapshot> {
        let mut values = values.into_iter();
        let enrollment = values.next()??;
        let index = values.next()??;
        if values.next()?? != enrollment {
            return None;
        }
        crate::plan::authority::coordination::installed(&enrollment, &values.next()??)?;
        values.next()??;
        let owners = crate::program_store::COORDINATION_OWNERS;
        if values.len() != 2 * owners.len() {
            return None;
        }
        let mut sources: std::collections::BTreeMap<_, _> = owners
            .iter()
            .zip(values.by_ref())
            .filter_map(|(owner, value)| value.map(|raw| (owner.to_string(), raw)))
            .collect();
        sources.extend(owners.iter().zip(values).filter_map(|(owner, value)| {
            value.map(|principal| (format!("principal:{owner}"), principal))
        }));
        Some(CoordinationSnapshot {
            enrollment,
            index,
            sources,
        })
    }

    /// Every line of the program's stream.
    ///
    /// # Errors
    ///
    /// The relay cannot be read.
    pub fn lines(&mut self, program: &str) -> Result<Vec<String>, String> {
        let key = self.keys(program)[0].clone();
        self.connection()
            .and_then(|mut conn| conn.lrange(key, 0, -1))
            .map_err(|error| error.to_string())
    }

    /// Reads a complete bounded prefix from one server-side snapshot.
    pub(crate) fn board_lines(&self, program: &str) -> Result<Vec<String>, String> {
        let script = redis::Script::new(
            "local n = redis.call('LLEN', KEYS[1]); if n > 16384 then return redis.error_reply('Board owner prefix exceeds record bound') end; local rows = redis.call('LRANGE', KEYS[1], 0, -1); local size = 0; for _, row in ipairs(rows) do size = size + string.len(row); if size > 33554432 then return redis.error_reply('Board owner prefix exceeds byte bound') end end; return rows",
        );
        self.connection()
            .and_then(|mut conn| script.key(&self.keys(program)[0]).invoke(&mut conn))
            .map_err(|error| error.to_string())
    }

    #[implements("FR-088-AC-30")]
    pub(crate) fn verify_positions(
        &self,
        program: &str,
        start: usize,
        lines: &[String],
    ) -> Result<(), StoreError> {
        if lines.is_empty() {
            return Ok(());
        }
        let end = start
            .checked_add(lines.len() - 1)
            .ok_or(StoreError::Changed)?;
        let actual: Vec<String> = self
            .connection()
            .and_then(|mut conn| {
                redis::cmd("LRANGE")
                    .arg(&self.keys(program)[0])
                    .arg(start)
                    .arg(end)
                    .query(&mut conn)
            })
            .map_err(|e| StoreError::Relay(e.to_string()))?;
        if actual != lines {
            return Err(StoreError::Relay("factory append readback mismatch".into()));
        }
        Ok(())
    }

    /// Writes a flow-round/2 record under its exact program, number and round-time key. The
    /// hash is immutable: a retry with identical bytes succeeds, and a changed record is refused.
    pub fn put_flow_round(
        &self,
        program: &str,
        number: u64,
        at: &str,
        body: &str,
    ) -> Result<(), StoreError> {
        let key = format!("{}factory:{program}:rounds", self.prefix);
        let doc = format!("{}program:{program}", self.prefix);
        let canonical_at = canonical_round_time(at)?;
        let value = format!("{canonical_at}\n{body}");
        let mut connection = self
            .connection()
            .map_err(|error| StoreError::Relay(error.to_string()))?;
        let relay = |error: redis::RedisError| StoreError::Relay(error.to_string());
        redis::transaction(&mut connection, &[&doc, &key], |connection, pipe| {
            if !connection.hexists::<_, _, bool>(&doc, "revision")? {
                return Ok(Some(Err(StoreError::NotFound)));
            }
            let existing: Option<String> = connection.hget(&key, number)?;
            match existing {
                Some(existing) if existing == value => Ok(Some(Ok(()))),
                Some(_) => Ok(Some(Err(StoreError::FlowRoundConflict {
                    program: program.to_owned(),
                    number,
                    at: at.to_owned(),
                }))),
                None => {
                    pipe.hset(&key, number, &value).ignore();
                    Ok(pipe.query::<Option<()>>(connection)?.map(|()| Ok(())))
                }
            }
        })
        .map_err(relay)?
    }

    /// Reads the exact flow-round/2 record named by the program, number and saved round time.
    pub fn get_flow_round(
        &self,
        program: &str,
        number: u64,
        at: &str,
    ) -> Result<Option<String>, StoreError> {
        let key = format!("{}factory:{program}:rounds", self.prefix);
        let canonical_at = canonical_round_time(at)?;
        let prefix = format!("{canonical_at}\n");
        let value: Option<String> = self
            .connection()
            .and_then(|mut conn| conn.hget(key, number))
            .map_err(|error| StoreError::Relay(error.to_string()))?;
        Ok(value.and_then(|value| value.strip_prefix(&prefix).map(str::to_owned)))
    }

    /// Appends the new ids and records each conflicting payload once.
    ///
    /// # Errors
    /// The program disappeared or the relay cannot be read or written.
    #[implements("FR-088-AC-2", "FR-088-AC-13", "FR-088-AC-22")]
    pub fn append(
        &self,
        program: &str,
        batch: &[Candidate],
        read_len: Option<usize>,
    ) -> Result<Vec<Answer>, StoreError> {
        self.append_at(program, batch, read_len, None)
    }

    #[implements("FR-088-AC-30")]
    pub(crate) fn append_at(
        &self,
        program: &str,
        batch: &[Candidate],
        read_len: Option<usize>,
        prefix: Option<&[String]>,
    ) -> Result<Vec<Answer>, StoreError> {
        if batch.is_empty() && read_len.is_none() && prefix.is_none() {
            return Ok(Vec::new());
        }
        let keys = self.keys(program);
        let doc = format!("{}program:{program}", self.prefix);
        let mut watched = keys.to_vec();
        watched.push(doc.clone());
        let relay = |error: redis::RedisError| StoreError::Relay(error.to_string());
        let mut conn = self.connection().map_err(relay)?;
        redis::transaction(&mut conn, &watched, |conn, pipe| {
            if !conn.hexists::<_, _, bool>(&doc, "revision")? {
                return Ok(Some(Err(StoreError::NotFound)));
            }
            if let Some(expected) = read_len
                && conn.llen::<_, usize>(&keys[0])? != expected
            {
                return Ok(Some(Err(StoreError::StreamChanged)));
            }
            // A deleted and recreated program can have the same list length.
            if let Some(original) = prefix
                && conn.lrange::<_, Vec<String>>(&keys[0], 0, -1)? != original
            {
                return Ok(Some(Err(StoreError::StreamChanged)));
            }
            let answers = if batch.is_empty() {
                Vec::new()
            } else {
                stage(conn, pipe, &keys, batch)?
            };
            let conflicts = super::log::conflicts_for(batch, &answers).map_err(|error| {
                redis::RedisError::from(std::io::Error::other(error.to_string()))
            })?;
            if !conflicts.is_empty() {
                let markers = stage(conn, pipe, &keys, &conflicts)?;
                if markers.iter().any(|answer| *answer != Answer::New) {
                    return Err(std::io::Error::other("source conflict id already in use").into());
                }
            }
            // Even a batch of duplicates needs EXEC to validate its snapshot.
            pipe.llen(&keys[0]).ignore();
            Ok(pipe.query::<Option<()>>(conn)?.map(|()| Ok(answers)))
        })
        .map_err(relay)?
    }

    #[implements("FR-088-AC-31")]
    pub(crate) fn append_repo_recovery(
        &self,
        program: &str,
        publication: &RepoPublication<'_>,
        prefix: &[String],
        marker: &Candidate,
    ) -> Result<(), StoreError> {
        let selector = self.repo.as_ref().ok_or(StoreError::Changed)?;
        let owner = publication.owner.ok_or(StoreError::Changed)?;
        let fence = publication.expected;
        let stream = owner.stream();
        // The current owner API seals scoped repair only. It cannot attest a
        // prospective cut or operator grant.
        if fence.prospective.is_some()
            || program != fence.program
            || stream.program.as_str() != program
            || stream.scope_revision != fence.revision
            || stream.program_instance != fence.instance
            || owner.relay_domain() != fence.relay_domain
            || owner.admitted_tail().original_cut != fence.cut
            || owner.admitted_tail().end.batch.as_ref() != Some(&fence.batch)
            || owner.owner_values().ne(&fence.owner_values)
            || selector.domain != fence.relay_domain
            || selector.instance != fence.instance
            || selector.program != program
            || owner
                .check_current(&selector.domain, &selector.current)
                .is_err()
        {
            return Err(StoreError::Changed);
        }
        self.publish_selected(
            selector,
            fence.revision,
            &fence.owner_values,
            prefix,
            marker,
        )
    }

    #[implements("FR-088-AC-31")]
    fn publish_selected(
        &self,
        selector: &RepoSelector,
        revision: u64,
        values: &[StoredValue],
        prefix: &[String],
        marker: &Candidate,
    ) -> Result<(), StoreError> {
        let program = &selector.program;
        let keys = self.keys(program);
        let doc = format!("{}program:{program}", self.prefix);
        let mut watched = keys.to_vec();
        watched.push(doc.clone());
        let locations = selector.resolve(values, &watched)?;
        watched.extend(
            locations
                .iter()
                .map(|(loc, _)| loc.key.clone())
                .collect::<BTreeSet<_>>(),
        );
        let relay = |e: redis::RedisError| StoreError::Relay(e.to_string());
        let mut conn = self.connection().map_err(relay)?;
        redis::transaction(&mut conn, &watched, |conn, pipe| {
            if conn.hget::<_, _, Option<u64>>(&doc, "revision")? != Some(revision)
                || conn.hexists::<_, _, bool>(&keys[1], &marker.id)?
            {
                return Ok(Some(Err(StoreError::Changed)));
            }
            if conn.lrange::<_, Vec<String>>(&keys[0], 0, -1)? != prefix {
                return Ok(Some(Err(StoreError::StreamChanged)));
            }
            let mut reads = redis::pipe();
            for (loc, _) in &locations {
                match &loc.field {
                    Some(field) => reads.hget(&loc.key, field),
                    None => reads.get(&loc.key),
                };
            }
            let actual: Vec<Option<Vec<u8>>> = reads.query(conn)?;
            if actual
                .iter()
                .map(Option::as_deref)
                .ne(values.iter().map(|v| Some(v.bytes.as_slice())))
            {
                return Ok(Some(Err(StoreError::Changed)));
            }
            if stage(conn, pipe, &keys, std::slice::from_ref(marker))? != [Answer::New] {
                return Ok(Some(Err(StoreError::Changed)));
            }
            Ok(pipe.query::<Option<()>>(conn)?.map(|()| Ok(())))
        })
        .map_err(relay)?
    }

    /// Writes the document and appends all its events at the expected revision.
    ///
    /// # Errors
    /// A relay failure can lose the reply. A subsequent read sees both writes or neither.
    #[implements("FR-088-AC-20", "FR-088-AC-22")]
    pub fn put(
        &self,
        program: &str,
        expected: Option<u64>,
        text: &str,
        updated_by: &str,
        keep: &BTreeSet<String>,
        batch: &EventBatch,
    ) -> Result<Put, String> {
        self.put_fenced(program, expected, text, updated_by, keep, batch, None)
    }

    #[implements("FR-055-AC-29")]
    pub(crate) fn put_fenced(
        &self,
        program: &str,
        expected: Option<u64>,
        text: &str,
        updated_by: &str,
        keep: &BTreeSet<String>,
        batch: &EventBatch,
        fence: Option<&CoordinationWrite<'_>>,
    ) -> Result<Put, String> {
        let keys = self.keys(program);
        let doc = format!("{}program:{program}", self.prefix);
        let index = format!("{}programs", self.prefix);
        let mut watched = keys.to_vec();
        watched.extend([doc.clone(), index.clone()]);
        let protected = self.coordination_keys(program);
        if fence.is_some() {
            watched.extend(protected.iter().cloned());
        }
        let mut conn = self.connection().map_err(|error| error.to_string())?;
        // Redis aborts a watched transaction if this key expires before EXEC.
        let lease = fence
            .and_then(|write| write.valid_until)
            .map(|until| (format!("{}board:until:{until}", self.prefix), until));
        if let Some((key, until)) = &lease {
            let _: Option<String> = redis::cmd("SET")
                .arg(key)
                .arg(*until)
                .arg("PXAT")
                .arg(*until)
                .arg("NX")
                .query(&mut conn)
                .map_err(|error| error.to_string())?;
            watched.push(key.clone());
        }
        let result = redis::transaction(&mut conn, &watched, |conn, pipe| {
            if let Some((key, until)) = &lease
                && (relay_time(conn)? >= *until || conn.get::<_, Option<i64>>(key)? != Some(*until))
            {
                return Ok(Some(Put::StreamChanged));
            }
            if let Some(write) = fence {
                let snapshot = Self::owner_snapshot(conn.mget(&protected[..])?);
                if snapshot.as_ref() != Some(write.snapshot)
                    || conn.lrange::<_, Vec<String>>(&keys[0], 0, -1)? != write.prefix
                {
                    return Ok(Some(Put::StreamChanged));
                }
                pipe.set(&protected[1], write.next_index).ignore();
            }
            let current: Option<u64> = conn.hget(&doc, "revision")?;
            let revision = match (expected, current) {
                (None, Some(_)) => return Ok(Some(Put::Exists)),
                (Some(_), None) => return Ok(Some(Put::NotFound)),
                (Some(want), Some(have)) if want != have => return Ok(Some(Put::Revision(have))),
                (_, current) => current.unwrap_or(0) + 1,
            };
            if let Some(expected_len) = batch.read_len
                && conn.llen::<_, usize>(&keys[0])? != expected_len
            {
                // A new forecast can change which voids this command must append.
                return Ok(Some(Put::StreamChanged));
            }
            let answers = stage(conn, pipe, &keys, &batch.events)?;
            for (at, answer) in answers.iter().enumerate() {
                if *answer != Answer::New {
                    return Ok(Some(Put::Taken {
                        at,
                        conflict: matches!(answer, Answer::Conflict { .. }),
                    }));
                }
            }
            let _: bool = conn.sismember(&index, program)?;
            let fields: Vec<String> = conn.hkeys(&doc)?;
            let at_ms = relay_time(conn)?;
            pipe.cmd("HSET")
                .arg(&doc)
                .arg("body")
                .arg(text)
                .arg("revision")
                .arg(revision)
                .arg("updated_by")
                .arg(updated_by)
                .arg("updated_at_ms")
                .arg(at_ms)
                .ignore();
            pipe.sadd(&index, program).ignore();
            for field in fields {
                if field.starts_with("spent:") && !keep.contains(&field) {
                    pipe.hdel(&doc, field).ignore();
                }
            }
            Ok(pipe
                .query::<Option<()>>(conn)?
                .map(|()| Put::Written { revision, at_ms }))
        })
        .map_err(|error| error.to_string())?;
        if let Put::Written { revision, at_ms } = result {
            self.invalidate(&mut conn, program, "set", revision, at_ms);
        }
        Ok(result)
    }

    // relay-core's coordination hints are best effort. A broken optional stream must never
    // turn a committed plan change into a failed command.
    fn invalidate(
        &self,
        conn: &mut Connection,
        program: &str,
        action: &str,
        revision: u64,
        at_ms: i64,
    ) {
        let key = format!("{}coord-events", self.prefix);
        let mut hints = redis::pipe();
        hints
            .cmd("XADD")
            .arg(&key)
            .arg(&[
                "MAXLEN", "=", "4096", "*", "v", "1", "source", "ix-relay", "kind", "program",
                "lane", "", "program", program, "subject", action, "revision",
            ])
            .arg(revision)
            .arg("at_ms")
            .arg(at_ms)
            .arg("observed_ms")
            .arg(at_ms)
            .ignore();
        hints
            .cmd("XTRIM")
            .arg(&key)
            .arg("MINID")
            .arg((at_ms - 86_400_000).max(0))
            .ignore();
        hints.expire(&key, 86400).ignore();
        let _ = hints.exec(conn);
    }

    /// Deletes the record and stream in one revision-checked transaction. With no revision
    /// only an undecodable document can be deleted.
    ///
    /// # Errors
    /// The record changed, the deletion mode does not match it, or the relay failed.
    #[implements("FR-055-AC-21")]
    pub fn delete(&self, program: &str, expected: Option<u64>) -> Result<bool, StoreError> {
        if !relay_core::program::is_program_name(program) {
            return Err(StoreError::InvalidName);
        }
        let doc = format!("{}program:{program}", self.prefix);
        let index = format!("{}programs", self.prefix);
        let keys = self.keys(program);
        let relay = |error: redis::RedisError| StoreError::Relay(error.to_string());
        let mut conn = self.connection().map_err(relay)?;
        redis::transaction(&mut conn, &[&doc, &index], |conn, pipe| {
            let fields: BTreeMap<Vec<u8>, Vec<u8>> = conn.hgetall(&doc)?;
            let _: bool = conn.sismember(&index, program)?;
            if fields.is_empty() {
                pipe.srem(&index, program).ignore();
                return Ok(pipe.query::<Option<()>>(conn)?.map(|()| Ok(false)));
            }
            match (
                expected,
                relay_core::program::decode_program_record(program, &fields),
            ) {
                (None, Ok(_)) => return Ok(Some(Err(StoreError::Decodable))),
                (Some(revision), Ok(record)) if record.revision != revision => {
                    return Ok(Some(Err(StoreError::RevisionMismatch {
                        current: record.revision,
                    })));
                }
                (Some(_), Err(_)) => {
                    return Ok(Some(Err(StoreError::RevisionMismatch { current: 0 })));
                }
                (Some(_), Ok(_)) | (None, Err(_)) => {}
            }
            let at_ms = relay_time(conn)?;
            pipe.del(&doc)
                .ignore()
                .srem(&index, program)
                .ignore()
                .del(&keys[..])
                .ignore()
                .del(format!("{}factory:{program}:rounds", self.prefix))
                .ignore();
            let committed = pipe.query::<Option<()>>(conn)?;
            if committed.is_some()
                && let Some(revision) = expected
            {
                self.invalidate(conn, program, "delete", revision, at_ms);
            }
            Ok(committed.map(|()| Ok(true)))
        })
        .map_err(relay)?
    }
}

fn canonical_round_time(at: &str) -> Result<String, StoreError> {
    crate::factory::model::Timestamp::parse(at)
        .map(|time| time.text())
        .map_err(|error| StoreError::Relay(error.to_string()))
}

fn relay_time(conn: &mut Connection) -> RedisResult<i64> {
    let (seconds, micros): (i64, i64) = redis::cmd("TIME").query(conn)?;
    Ok(seconds * 1000 + micros / 1000)
}

#[cfg(all(test, unix))]
mod repo_publication_tests {
    use super::*;
    use ix_trace_rs::trace;
    use std::process::{Child, Command, Stdio};
    use std::time::Instant;

    struct Redis(Child);
    impl Drop for Redis {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    #[test]
    #[trace("FR-088-AC-31")]
    fn private_relay_compares_owner_fields_incarnation_revision_and_exact_prefix() {
        let directory = tempfile::tempdir().unwrap();
        let socket = directory.path().join("private.sock");
        let mut server = Redis(
            Command::new("redis-server")
                .args(["--port", "0", "--unixsocket"])
                .arg(&socket)
                .args([
                    "--unixsocketperm",
                    "700",
                    "--save",
                    "",
                    "--appendonly",
                    "no",
                ])
                .stdout(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let mut stream = RelayStream::open(
            &format!("redis+unix://{}", socket.display()),
            "test:",
            Duration::from_secs(2),
        )
        .unwrap();
        assert!(stream.repo.is_none());
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut conn = loop {
            if let Ok(conn) = stream.connection() {
                break conn;
            }
            assert!(server.0.try_wait().unwrap().is_none() && Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        };
        let current = StoredValue {
            identity: "current".into(),
            bytes: b"incarnation-1:authority".to_vec(),
        };
        let checkpoint = StoredValue {
            identity: "checkpoint".into(),
            bytes: vec![0, 255, 7],
        };
        let values = [current.clone(), checkpoint.clone()];
        let mut selector = RepoSelector {
            program: "p".into(),
            instance: "incarnation-1".into(),
            domain: "private".into(),
            current,
            locations: BTreeMap::from([
                (
                    "current".into(),
                    Location {
                        key: "owner".into(),
                        field: Some("active".into()),
                    },
                ),
                (
                    "checkpoint".into(),
                    Location {
                        key: "owner".into(),
                        field: Some("active".into()),
                    },
                ),
            ]),
        };
        let keys = stream.keys("p");
        let prefix = vec!["legacy".to_owned()];
        let candidate = Candidate {
            id: "id".into(),
            payload: "payload".into(),
            line: "marker".into(),
        };
        let publish = |selector: &RepoSelector| {
            stream.publish_selected(selector, 1, &values, &prefix, &candidate)
        };
        assert!(selector.resolve(&values, &keys).is_err());
        selector.locations.insert(
            "checkpoint".into(),
            Location {
                key: keys[0].clone(),
                field: None,
            },
        );
        assert!(selector.resolve(&values, &keys).is_err());
        selector.locations.insert(
            "checkpoint".into(),
            Location {
                key: "proof".into(),
                field: None,
            },
        );
        let _: () = conn.hset("test:program:p", "revision", 1).unwrap();
        let _: () = conn.rpush(&keys[0], "legacy").unwrap();
        let _: () = conn.hset("owner", "active", &values[0].bytes).unwrap();
        assert_eq!(publish(&selector), Err(StoreError::Changed));
        let _: () = conn.set("proof", vec![0u8, 255, 8]).unwrap();
        assert_eq!(publish(&selector), Err(StoreError::Changed));
        let _: () = conn.set("proof", &checkpoint.bytes).unwrap();
        let _: () = conn
            .hset("owner", "active", "incarnation-2:authority")
            .unwrap();
        assert_eq!(publish(&selector), Err(StoreError::Changed));
        let _: () = conn.hset("owner", "active", &values[0].bytes).unwrap();
        let _: () = conn.hset("test:program:p", "revision", 2).unwrap();
        assert_eq!(publish(&selector), Err(StoreError::Changed));
        let _: () = conn.hset("test:program:p", "revision", 1).unwrap();
        let _: () = conn.lset(&keys[0], 0, "mutated").unwrap();
        assert_eq!(publish(&selector), Err(StoreError::StreamChanged));
        let _: () = conn.lset(&keys[0], 0, "legacy").unwrap();
        publish(&selector).unwrap();
        assert_eq!(publish(&selector), Err(StoreError::Changed));
        assert_eq!(stream.lines("p").unwrap(), ["legacy", "marker"]);
    }
}
