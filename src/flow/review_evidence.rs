// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The tracker evidence of changes, kept between runs in the workspace cache database.
//!
//! Every check and controller run needs the review records of every pull request of its program.
//! Those records change rarely and one at a time, while something in a program (a pull request
//! opened, pushed or merged, a ticket edited, a review posted) changes every few minutes. So the
//! records are kept one by one and brought up to date from the tracker's own order of updates,
//! never held or dropped as a whole.
//!
//! What makes the kept records complete:
//!
//! - Every record updated since `covered_from` is here, whatever its ticket: each run reads those
//!   updated since the newest one it has seen, less [`OVERLAP_SECONDS`].
//! - A pull request created since `covered_from` can only be named by such a record. An older one
//!   is searched for once; the tickets found are kept as wanted in the same write.
//! - A ticket is `complete` once all its records were read; later ones arrive as updates.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::Deserialize;
use serde_json::json;

use super::pack::{time_seconds, time_text};
use super::sources::{self, Comments, TICKETS_PER_QUERY, TicketRef};
use crate::MarkerComment;
use crate::cache::RefreshLock;
use crate::fleet::github::ChangePullRequest;
use crate::review::record;
use crate::tracker::GraphQl;

/// How far before the newest update seen each read starts. It covers clock differences, updates
/// made while pages were read, and records the tracker lists late.
const OVERLAP_SECONDS: i64 = 600;
/// Age at which kept evidence is dropped and read afresh, which also bounds its size.
const LIFETIME_SECONDS: i64 = 7 * 24 * 3_600;
/// Age at which a kept record in use is confirmed to exist still.
const CONFIRM_SECONDS: i64 = 3_600;
/// Records confirmed by one query, the tracker's largest page.
const CONFIRMED_PER_QUERY: usize = 250;
/// Queries one run may spend on confirming records.
const CONFIRM_QUERIES: usize = 4;

const UPDATED_RECORDS_QUERY: &str = r#"
query FlowReviewUpdates($after: String, $filter: CommentFilter!) {
  comments(first: 100, after: $after, filter: $filter) {
    nodes { id createdAt updatedAt body issue { id } }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const CONFIRM_RECORDS_QUERY: &str = r#"
query FlowReviewConfirm($after: String, $filter: CommentFilter!) {
  comments(first: 250, after: $after, filter: $filter) {
    nodes { id }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS review_evidence (
    namespace TEXT PRIMARY KEY, opened_at INTEGER NOT NULL,
    covered_from INTEGER NOT NULL, newest INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS review_evidence_pulls (
    namespace TEXT NOT NULL, pull TEXT NOT NULL, PRIMARY KEY(namespace, pull));
CREATE TABLE IF NOT EXISTS review_evidence_tickets (
    namespace TEXT NOT NULL, ticket TEXT NOT NULL, complete INTEGER NOT NULL,
    PRIMARY KEY(namespace, ticket));
CREATE TABLE IF NOT EXISTS review_evidence_records (
    namespace TEXT NOT NULL, id TEXT NOT NULL, ticket TEXT NOT NULL, created_at TEXT NOT NULL,
    body TEXT NOT NULL, pulls TEXT NOT NULL, confirmed_at INTEGER NOT NULL,
    PRIMARY KEY(namespace, id));
CREATE INDEX IF NOT EXISTS review_evidence_records_ticket
    ON review_evidence_records(namespace, ticket);
CREATE TABLE IF NOT EXISTS ticket_cancel_times (
    namespace TEXT NOT NULL, ticket TEXT NOT NULL, updated_at TEXT NOT NULL,
    canceled_at INTEGER NOT NULL, read_at INTEGER NOT NULL,
    PRIMARY KEY(namespace, ticket));
DROP TABLE IF EXISTS workspace_review_records;";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UpdatedRecord {
    id: String,
    created_at: String,
    updated_at: String,
    body: String,
    issue: Option<TicketRef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordId {
    id: String,
}

#[cfg(test)]
pub(crate) mod tests;

fn text(error: impl std::fmt::Display) -> String {
    format!("kept tracker evidence: {error}")
}

/// Every `name#number` in `body`, as [`record::pr_key`] writes them.
fn named_pulls(body: &str) -> BTreeSet<&str> {
    body.match_indices('#')
        .filter_map(|(at, _)| {
            let start = body[..at]
                .rfind(|c: char| !(c.is_ascii_alphanumeric() || "._-".contains(c)))
                .map_or(0, |before| {
                    before + body[before..].chars().next().map_or(1, char::len_utf8)
                });
            let digits = body[at + 1..]
                .bytes()
                .take_while(u8::is_ascii_digit)
                .count();
            (start < at && digits > 0).then(|| &body[start..at + 1 + digits])
        })
        .collect()
}

/// The kept evidence of one tracker workspace, held by this process until dropped.
pub(super) struct Kept<'a> {
    linear: &'a dyn GraphQl,
    namespace: &'a str,
    now: i64,
    connection: Connection,
    _lock: RefreshLock,
}

impl<'a> Kept<'a> {
    /// Opens the evidence kept in the database at `path`. A second process waits, then finds what
    /// the first one read. The lock is not the workspace refresh's, which a long first read would
    /// hold up.
    pub(super) fn open(
        linear: &'a dyn GraphQl,
        namespace: &'a str,
        path: &Path,
        now: i64,
    ) -> Result<Self, String> {
        let mut lock_path = path.as_os_str().to_owned();
        lock_path.push(".evidence");
        let lock = RefreshLock::acquire(Path::new(&lock_path), None).map_err(text)?;
        let connection = Connection::open(path).map_err(text)?;
        connection
            .busy_timeout(std::time::Duration::from_secs(5))
            .map_err(text)?;
        connection.execute_batch(SCHEMA).map_err(text)?;
        Ok(Self {
            linear,
            namespace,
            now,
            connection,
            _lock: lock,
        })
    }

    /// The review and lead comments of every ticket with a record that names one of `prs`, by
    /// native ticket id: what [`sources::review_comments`] reads from the tracker each time.
    #[implements("FR-071-AC-15")]
    pub(super) fn review_comments(
        &mut self,
        prs: &[ChangePullRequest],
    ) -> Result<Comments, String> {
        let covered_from = self.read_updates()?;
        let wanted = prs
            .iter()
            .filter_map(|pr| record::pr_key(&format!("{}#{}", pr.repository, pr.number)))
            .collect::<BTreeSet<_>>();
        self.search_older(prs, covered_from)?;
        self.complete(&self.tickets_naming(&wanted)?)?;
        // The tickets a search found are known by their records only once those were read.
        let mut tickets = self.tickets_naming(&wanted)?;
        if self.confirm(&tickets)? {
            tickets = self.tickets_naming(&wanted)?;
        }
        tickets
            .into_iter()
            .map(|ticket| Ok((ticket.clone(), self.records_of(&ticket)?)))
            .collect()
    }

    /// Reads what changed at the tracker since the last run and returns the time from which every
    /// update is known.
    fn read_updates(&mut self) -> Result<i64, String> {
        let kept = self
            .connection
            .query_row(
                "SELECT opened_at, covered_from, newest FROM review_evidence WHERE namespace = ?1",
                [self.namespace],
                |row| Ok((row.get::<_, i64>(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(text)?
            .filter(|(opened_at, _, _)| (0..LIFETIME_SECONDS).contains(&(self.now - opened_at)));
        let (covered_from, newest): (i64, i64) = match kept {
            Some((_, covered_from, newest)) => (covered_from, newest),
            None => self.start_afresh()?,
        };
        let filter = json!({
            "updatedAt": { "gte": time_text(newest - OVERLAP_SECONDS) },
            "or": sources::is_record(),
        });
        let found: Vec<UpdatedRecord> =
            sources::comments(self.linear, UPDATED_RECORDS_QUERY, &filter)?;
        let newest = found
            .iter()
            .filter_map(|record| time_seconds(&record.updated_at))
            .fold(newest, i64::max);
        let transaction = self.connection.transaction().map_err(text)?;
        for record in found {
            match record.issue {
                Some(ticket) => keep(
                    &transaction,
                    self.namespace,
                    self.now,
                    &ticket.id,
                    &record.id,
                    &record.created_at,
                    &record.body,
                )?,
                None => drop_record(&transaction, self.namespace, &record.id)?,
            }
        }
        transaction
            .execute(
                "UPDATE review_evidence SET newest = ?2 WHERE namespace = ?1",
                params![self.namespace, newest],
            )
            .map_err(text)?;
        transaction.commit().map_err(text)?;
        Ok(covered_from)
    }

    /// Drops the evidence of this workspace, and of any other that outlived its use.
    fn start_afresh(&mut self) -> Result<(i64, i64), String> {
        let covered_from = self.now - OVERLAP_SECONDS;
        let transaction = self.connection.transaction().map_err(text)?;
        transaction
            .execute(
                "DELETE FROM review_evidence WHERE namespace = ?1 OR opened_at < ?2",
                params![self.namespace, self.now - LIFETIME_SECONDS],
            )
            .map_err(text)?;
        for table in ["pulls", "tickets", "records"] {
            transaction
                .execute(
                    &format!(
                        "DELETE FROM review_evidence_{table} \
                         WHERE namespace NOT IN (SELECT namespace FROM review_evidence)"
                    ),
                    [],
                )
                .map_err(text)?;
        }
        transaction
            .execute(
                "INSERT INTO review_evidence(namespace, opened_at, covered_from, newest) \
                 VALUES (?1, ?2, ?3, ?2)",
                params![self.namespace, self.now, covered_from],
            )
            .map_err(text)?;
        transaction.commit().map_err(text)?;
        Ok((covered_from, self.now))
    }

    /// Finds the tickets of the pull requests that are older than the kept evidence and were
    /// never looked up. Each query's answer is kept at once, so a run that is cut short is not
    /// repeated.
    fn search_older(&mut self, prs: &[ChangePullRequest], covered_from: i64) -> Result<(), String> {
        let mut unknown = Vec::new();
        for pr in prs.iter().filter(|pr| pr.created_at < covered_from) {
            let Some(key) = record::pr_key(&format!("{}#{}", pr.repository, pr.number)) else {
                continue;
            };
            let known: bool = self
                .connection
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM review_evidence_pulls \
                     WHERE namespace = ?1 AND pull = ?2)",
                    params![self.namespace, key],
                    |row| row.get(0),
                )
                .map_err(text)?;
            if !known {
                unknown.push((pr.created_at, key));
            }
        }
        unknown.sort();
        for chunk in unknown.chunks(sources::PULL_REQUESTS_PER_QUERY) {
            let tickets = sources::tickets_naming(self.linear, chunk)?;
            let transaction = self.connection.transaction().map_err(text)?;
            for ticket in tickets {
                transaction
                    .execute(
                        "INSERT OR IGNORE INTO review_evidence_tickets VALUES (?1, ?2, 0)",
                        params![self.namespace, ticket],
                    )
                    .map_err(text)?;
            }
            for (_, pull) in chunk {
                transaction
                    .execute(
                        "INSERT OR IGNORE INTO review_evidence_pulls VALUES (?1, ?2)",
                        params![self.namespace, pull],
                    )
                    .map_err(text)?;
            }
            transaction.commit().map_err(text)?;
        }
        Ok(())
    }

    /// The tickets with a kept record that names one of `pulls`.
    fn tickets_naming(&self, pulls: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
        let mut statement = self
            .connection
            .prepare("SELECT ticket, pulls FROM review_evidence_records WHERE namespace = ?1")
            .map_err(text)?;
        let rows = statement
            .query_map([self.namespace], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(text)?;
        let mut tickets = BTreeSet::new();
        for row in rows {
            let (ticket, named) = row.map_err(text)?;
            if named.split('\n').any(|pull| pulls.contains(pull)) {
                tickets.insert(ticket);
            }
        }
        Ok(tickets)
    }

    /// Reads every record of each of `tickets`, and of each ticket a search found, whose records
    /// were not all read yet.
    fn complete(&mut self, tickets: &BTreeSet<String>) -> Result<(), String> {
        let known = {
            let mut statement = self
                .connection
                .prepare(
                    "SELECT ticket, complete FROM review_evidence_tickets WHERE namespace = ?1",
                )
                .map_err(text)?;
            statement
                .query_map([self.namespace], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
                })
                .and_then(Iterator::collect::<Result<BTreeMap<_, _>, _>>)
                .map_err(text)?
        };
        let found = known
            .iter()
            .filter(|(_, complete)| !**complete)
            .map(|(ticket, _)| ticket);
        let partial = tickets
            .iter()
            .filter(|ticket| !known.contains_key(*ticket))
            .chain(found)
            .collect::<Vec<_>>();
        for chunk in partial.chunks(TICKETS_PER_QUERY) {
            let records = sources::records_on(self.linear, chunk)?;
            let transaction = self.connection.transaction().map_err(text)?;
            for (ticket, comments) in &records {
                for comment in comments {
                    let (Some(id), Some(created_at)) = (&comment.id, &comment.created_at) else {
                        continue;
                    };
                    keep(
                        &transaction,
                        self.namespace,
                        self.now,
                        ticket,
                        id,
                        created_at,
                        &comment.body,
                    )?;
                }
            }
            for ticket in chunk {
                transaction
                    .execute(
                        "INSERT OR REPLACE INTO review_evidence_tickets VALUES (?1, ?2, 1)",
                        params![self.namespace, ticket],
                    )
                    .map_err(text)?;
            }
            transaction.commit().map_err(text)?;
        }
        Ok(())
    }

    /// Confirms the longest unconfirmed records of `tickets` and drops those that are gone.
    /// Updates do not tell of a deleted comment. Returns whether one was dropped.
    fn confirm(&mut self, tickets: &BTreeSet<String>) -> Result<bool, String> {
        let mut due = {
            let mut statement = self
                .connection
                .prepare(
                    "SELECT confirmed_at, id, ticket FROM review_evidence_records \
                     WHERE namespace = ?1 AND confirmed_at <= ?2 ORDER BY confirmed_at, id",
                )
                .map_err(text)?;
            statement
                .query_map(params![self.namespace, self.now - CONFIRM_SECONDS], |row| {
                    Ok((row.get::<_, String>(1)?, row.get::<_, String>(2)?))
                })
                .and_then(Iterator::collect::<Result<Vec<_>, _>>)
                .map_err(text)?
        };
        due.retain(|(_, ticket)| tickets.contains(ticket));
        let mut dropped = false;
        for chunk in due.chunks(CONFIRMED_PER_QUERY).take(CONFIRM_QUERIES) {
            let ids = chunk.iter().map(|(id, _)| id).collect::<Vec<_>>();
            let filter = json!({ "id": { "in": ids }, "or": sources::is_record() });
            let present = sources::comments(self.linear, CONFIRM_RECORDS_QUERY, &filter)?
                .into_iter()
                .map(|record: RecordId| record.id)
                .collect::<BTreeSet<_>>();
            let transaction = self.connection.transaction().map_err(text)?;
            for id in ids {
                if present.contains(id) {
                    transaction
                        .execute(
                            "UPDATE review_evidence_records SET confirmed_at = ?3 \
                             WHERE namespace = ?1 AND id = ?2",
                            params![self.namespace, id, self.now],
                        )
                        .map_err(text)?;
                } else {
                    drop_record(&transaction, self.namespace, id)?;
                    dropped = true;
                }
            }
            transaction.commit().map_err(text)?;
        }
        Ok(dropped)
    }

    fn records_of(&self, ticket: &str) -> Result<Vec<MarkerComment>, String> {
        let mut statement = self
            .connection
            .prepare_cached(
                "SELECT id, created_at, body FROM review_evidence_records \
                 WHERE namespace = ?1 AND ticket = ?2 ORDER BY created_at DESC, id",
            )
            .map_err(text)?;
        statement
            .query_map(params![self.namespace, ticket], |row| {
                Ok(MarkerComment {
                    id: Some(row.get(0)?),
                    created_at: Some(row.get(1)?),
                    body: row.get(2)?,
                })
            })
            .and_then(Iterator::collect)
            .map_err(text)
    }

    /// When each of `tickets` was canceled, in Unix seconds. `tickets` gives the update time of
    /// each: canceling or reopening a ticket changes it, so a time read under it stays right.
    #[implements("FR-071-AC-16")]
    pub(super) fn cancel_times(
        &mut self,
        tickets: &BTreeMap<String, Option<String>>,
    ) -> Result<BTreeMap<String, i64>, String> {
        let mut times = BTreeMap::new();
        let mut unknown = BTreeSet::new();
        for (ticket, updated_at) in tickets {
            let kept = self
                .connection
                .query_row(
                    "SELECT canceled_at FROM ticket_cancel_times \
                     WHERE namespace = ?1 AND ticket = ?2 AND updated_at = ?3",
                    params![self.namespace, ticket, updated_at],
                    |row| row.get::<_, i64>(0),
                )
                .optional()
                .map_err(text)?;
            match kept {
                Some(at) => {
                    times.insert(ticket.clone(), at);
                }
                None => {
                    unknown.insert(ticket.clone());
                }
            }
        }
        if unknown.is_empty() {
            return Ok(times);
        }
        let read = sources::cancel_times(self.linear, &unknown)?;
        let transaction = self.connection.transaction().map_err(text)?;
        transaction
            .execute(
                "DELETE FROM ticket_cancel_times WHERE read_at < ?1",
                [self.now - LIFETIME_SECONDS],
            )
            .map_err(text)?;
        for (ticket, at) in &read {
            if let Some(Some(updated_at)) = tickets.get(ticket) {
                transaction
                    .execute(
                        "INSERT OR REPLACE INTO ticket_cancel_times VALUES (?1, ?2, ?3, ?4, ?5)",
                        params![self.namespace, ticket, updated_at, at, self.now],
                    )
                    .map_err(text)?;
            }
        }
        transaction.commit().map_err(text)?;
        times.extend(read);
        Ok(times)
    }
}

fn keep(
    transaction: &Transaction<'_>,
    namespace: &str,
    now: i64,
    ticket: &str,
    id: &str,
    created_at: &str,
    body: &str,
) -> Result<(), String> {
    let pulls = named_pulls(body).into_iter().collect::<Vec<_>>().join("\n");
    transaction
        .execute(
            "INSERT OR REPLACE INTO review_evidence_records\
             (namespace, id, ticket, created_at, body, pulls, confirmed_at) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![namespace, id, ticket, created_at, body, pulls, now],
        )
        .map(|_| ())
        .map_err(text)
}

fn drop_record(transaction: &Transaction<'_>, namespace: &str, id: &str) -> Result<(), String> {
    transaction
        .execute(
            "DELETE FROM review_evidence_records WHERE namespace = ?1 AND id = ?2",
            params![namespace, id],
        )
        .map(|_| ())
        .map_err(text)
}
