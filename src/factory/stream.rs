// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The factory log in the relay (FR-088): one append-only stream for each program that every
//! host reads and appends to. An append answers, for each event id, `new`, `duplicate` (the same
//! payload) or `conflict` (another payload). A plan command writes the program document and its
//! events in one atomic step: the relay checks the document's revision and that every event id
//! is new, then writes both, or writes nothing.
//!
//! The stream is three Redis keys of the program (a list of event lines, a hash of the payload
//! first seen under each id, a hash of the conflicts answered) written by the two scripts
//! below. The document is written as the relay's own `put_program_doc` writes it.

use std::collections::BTreeMap;
use std::time::Duration;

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
        let ids = self.ids.get(program)?;
        batch.iter().enumerate().find_map(|(at, event)| {
            ids.get(&event.id)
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

/// The connection to the relay's Redis that the scripts run on, with the keys of the relay it
/// shares the program documents with.
pub struct RelayStream {
    client: redis::Client,
    prefix: String,
    timeout: Duration,
    connection: Option<redis::Connection>,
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

const COMMON: &str = r"
local function append_one(k, id, payload, line)
  local first = redis.call('HGET', k[2], id)
  if not first then
    redis.call('HSET', k[2], id, payload)
    redis.call('RPUSH', k[1], line)
    return {0}
  end
  if first == payload then return {1} end
  local ck = id .. '\n' .. payload
  if redis.call('HGET', k[3], ck) then return {1} end
  local n = redis.call('HINCRBY', k[4], id, 1)
  redis.call('HSET', k[3], ck, n)
  return {2, first, n}
end
";

/// Appends events. KEYS: 1 list, 2 ids, 3 conflicts, 4 conflict counts. ARGV: id, payload, line
/// for each event. Replies one `{0}`, `{1}` or `{2, first, nth}` for each.
const APPEND: &str = r"
local out = {}
for i = 1, #ARGV, 3 do
  out[#out + 1] = append_one(KEYS, ARGV[i], ARGV[i + 1], ARGV[i + 2])
end
return out
";

/// Writes a program document and appends events, or neither. KEYS: 1 to 4 as above, 5 document,
/// 6 name index, 7 coordination stream. ARGV: 1 name, 2 expected revision (empty to create),
/// 3 body JSON, 4 updated_by, 5 live approval fields, then id, payload, line for each event.
/// Replies `{0, revision, at_ms}` written; `{-1, current}` exists; `{-2}` not found;
/// `{-3, current}` revision mismatch; `{-4, index, conflict}` an event id is taken.
const PUT: &str = r"
local current = redis.call('HGET', KEYS[5], 'revision')
local rev
if ARGV[2] == '' then
  if current then return {-1, tonumber(current) or -1} end
  rev = 1
else
  if not current then return {-2} end
  if current ~= ARGV[2] then return {-3, tonumber(current) or -1} end
  rev = tonumber(current) + 1
end
local at = 0
for i = 6, #ARGV, 3 do
  local first = redis.call('HGET', KEYS[2], ARGV[i])
  if first then
    local conflict = 0
    if first ~= ARGV[i + 1] then conflict = 1 end
    return {-4, at, conflict}
  end
  at = at + 1
end
local t = redis.call('TIME')
local ms = tonumber(t[1]) * 1000 + math.floor(tonumber(t[2]) / 1000)
redis.call('HSET', KEYS[5], 'body', ARGV[3], 'revision', string.format('%d', rev),
  'updated_by', ARGV[4], 'updated_at_ms', string.format('%d', ms))
redis.call('SADD', KEYS[6], ARGV[1])
local keep = cjson.decode(ARGV[5])
for _, field in ipairs(redis.call('HKEYS', KEYS[5])) do
  if string.sub(field, 1, 6) == 'spent:' and not keep[field] then
    redis.call('HDEL', KEYS[5], field)
  end
end
for i = 6, #ARGV, 3 do
  append_one(KEYS, ARGV[i], ARGV[i + 1], ARGV[i + 2])
end
redis.pcall('XADD', KEYS[7], 'MAXLEN', '=', 4096, '*',
  'v', '1', 'source', 'ix-relay', 'kind', 'program', 'lane', '', 'program', ARGV[1],
  'subject', 'set', 'revision', string.format('%d', rev), 'at_ms', string.format('%d', ms),
  'observed_ms', string.format('%d', ms))
return {0, rev, ms}
";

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
            connection: None,
        })
    }

    fn connection(&mut self) -> Result<&mut redis::Connection, String> {
        if self.connection.is_none() {
            let connection = self
                .client
                .get_connection_with_timeout(self.timeout)
                .map_err(|error| error.to_string())?;
            connection
                .set_read_timeout(Some(self.timeout))
                .and_then(|()| connection.set_write_timeout(Some(self.timeout)))
                .map_err(|error| error.to_string())?;
            self.connection = Some(connection);
        }
        self.connection
            .as_mut()
            .ok_or_else(|| "no connection".to_owned())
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

    /// Every line of the program's stream.
    ///
    /// # Errors
    ///
    /// The relay cannot be read.
    pub fn lines(&mut self, program: &str) -> Result<Vec<String>, String> {
        let key = self.keys(program)[0].clone();
        redis::cmd("LRANGE")
            .arg(key)
            .arg(0)
            .arg(-1)
            .query(self.connection()?)
            .map_err(|error| error.to_string())
    }

    /// Answers and appends `batch`.
    ///
    /// # Errors
    ///
    /// The relay cannot be written; nothing of the batch is then known to be appended.
    pub fn append(&mut self, program: &str, batch: &[Candidate]) -> Result<Vec<Answer>, String> {
        if batch.is_empty() {
            return Ok(Vec::new());
        }
        let keys = self.keys(program);
        let script = redis::Script::new(&format!("{COMMON}{APPEND}"));
        let mut call = script.prepare_invoke();
        for key in &keys {
            call.key(key);
        }
        for event in batch {
            call.arg(&event.id).arg(&event.payload).arg(&event.line);
        }
        let replies: Vec<Vec<redis::Value>> = call
            .invoke(self.connection()?)
            .map_err(|error| error.to_string())?;
        replies.iter().map(answer).collect()
    }

    /// Writes the document and appends `batch`, or does neither.
    ///
    /// # Errors
    ///
    /// The relay cannot be written; whether the step happened is then unknown, and a retry
    /// finds it by its event ids.
    pub fn put(
        &mut self,
        program: &str,
        expected: Option<u64>,
        text: &str,
        updated_by: &str,
        keep: &str,
        batch: &[Candidate],
    ) -> Result<Put, String> {
        let mut keys = self.keys(program).to_vec();
        keys.push(format!("{}program:{program}", self.prefix));
        keys.push(format!("{}programs", self.prefix));
        keys.push(format!("{}coord-events", self.prefix));
        let script = redis::Script::new(&format!("{COMMON}{PUT}"));
        let mut call = script.prepare_invoke();
        for key in &keys {
            call.key(key);
        }
        call.arg(program)
            .arg(expected.map_or_else(String::new, |revision| revision.to_string()))
            .arg(text)
            .arg(updated_by)
            .arg(keep);
        for event in batch {
            call.arg(&event.id).arg(&event.payload).arg(&event.line);
        }
        let reply: Vec<i64> = call
            .invoke(self.connection()?)
            .map_err(|error| error.to_string())?;
        let at = |index: usize| reply.get(index).copied().unwrap_or(0);
        Ok(match reply.first().copied() {
            Some(0) => Put::Written {
                revision: u64::try_from(at(1)).unwrap_or(0),
                at_ms: at(2),
            },
            Some(-1) => Put::Exists,
            Some(-2) => Put::NotFound,
            Some(-4) => Put::Taken {
                at: usize::try_from(at(1)).unwrap_or(0),
                conflict: at(2) == 1,
            },
            _ => Put::Revision(u64::try_from(at(1)).unwrap_or(0)),
        })
    }

    /// Takes the program's stream out of the relay.
    ///
    /// # Errors
    ///
    /// The relay cannot be written.
    pub fn drop_program(&mut self, program: &str) -> Result<(), String> {
        let keys = self.keys(program);
        redis::cmd("DEL")
            .arg(&keys[..])
            .query::<i64>(self.connection()?)
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}

fn answer(reply: &Vec<redis::Value>) -> Result<Answer, String> {
    let code = match reply.first() {
        Some(redis::Value::Int(code)) => *code,
        _ => return Err("the relay's answer is not one the stream knows".to_owned()),
    };
    match code {
        0 => Ok(Answer::New),
        1 => Ok(Answer::Duplicate),
        _ => {
            let first = match reply.get(1) {
                Some(redis::Value::BulkString(bytes)) => {
                    String::from_utf8_lossy(bytes).into_owned()
                }
                _ => return Err("a conflict answer without its first payload".to_owned()),
            };
            let nth = match reply.get(2) {
                Some(redis::Value::Int(nth)) => u64::try_from(*nth).unwrap_or(0),
                _ => return Err("a conflict answer without its count".to_owned()),
            };
            Ok(Answer::Conflict { first, nth })
        }
    }
}
