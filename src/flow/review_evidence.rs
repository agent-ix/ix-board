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
//!   updated since the last finished read began, less [`OVERLAP_SECONDS`]. A read begins when the
//!   tracker gives its first answer, by the tracker's own clock. The clock of this host decides
//!   nothing here: one that runs ahead would ask for updates of a time still to come.
//! - A pull request created since `covered_from` can only be named by such a record. An older one
//!   is searched for once; the tickets found are kept as wanted in the same write.
//! - A ticket is `complete` once all its records were read; later ones arrive as updates.
//! - A pull request is `settled` once every ticket its search found is complete. Until then those
//!   tickets do not say which pull requests they name, so it has no answer.
//!
//! A run may have fewer requests to spend than it needs. Every page read is kept with the place
//! to go on from, so the next run of any program continues, and what a pull request still lacks
//! is reported as deferred, never as an answer.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::pack::{time_seconds, time_text};
use super::sources::{self, Comments, Connection as Nodes, TICKETS_PER_QUERY, TicketRef};
use crate::MarkerComment;
use crate::fleet::github::ChangePullRequest;
use crate::review::record;
use crate::source::refresh::Claim;
use crate::tracker::{CallFailure, GraphQl};

/// How far before the start of the last finished read the next one asks for updates. It covers the
/// time the tracker took for that first answer and records it lists late.
const OVERLAP_SECONDS: i64 = 600;
const PROJECTION: &str = "review-evidence/v1";
/// How long evidence that no run uses is kept.
const UNUSED_SECONDS: i64 = 7 * 24 * 3_600;
/// Age at which a kept record in use is confirmed to exist still.
const CONFIRM_SECONDS: i64 = 3_600;
/// Records confirmed by one query, the tracker's largest page.
const CONFIRMED_PER_QUERY: usize = 250;
/// Queries one run may spend on confirming records.
const CONFIRM_QUERIES: usize = 4;
/// Age at which a read that was cut short starts again: its place may no longer exist.
const RESUME_SECONDS: i64 = 6 * 3_600;
/// Requests reading older reviews leaves for the cancel times of the same run.
const LEFT_FOR_CANCEL_TIMES: usize = 2;

const UPDATED_RECORDS_QUERY: &str = r#"
query FlowReviewUpdates($after: String, $filter: CommentFilter!) {
  comments(first: 100, after: $after, filter: $filter) {
    nodes { id createdAt body issue { id } }
    pageInfo { hasNextPage endCursor }
  }
}"#;

const TICKET_RECORDS_QUERY: &str = r#"
query FlowReviewRecords($after: String, $filter: CommentFilter!) {
  comments(first: 100, after: $after, filter: $filter) {
    nodes { id createdAt body issue { id } }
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
    namespace TEXT PRIMARY KEY, covered_from INTEGER NOT NULL,
    read_until INTEGER NOT NULL);
CREATE TABLE IF NOT EXISTS review_evidence_pulls (
    namespace TEXT NOT NULL, pull TEXT NOT NULL, settled INTEGER NOT NULL,
    used_at INTEGER NOT NULL, PRIMARY KEY(namespace, pull));
CREATE TABLE IF NOT EXISTS review_evidence_tickets (
    namespace TEXT NOT NULL, ticket TEXT NOT NULL, complete INTEGER NOT NULL,
    used_at INTEGER NOT NULL, PRIMARY KEY(namespace, ticket));
CREATE TABLE IF NOT EXISTS review_evidence_records (
    namespace TEXT NOT NULL, id TEXT NOT NULL, ticket TEXT NOT NULL, created_at TEXT NOT NULL,
    body TEXT NOT NULL, pulls TEXT NOT NULL, confirmed_at INTEGER NOT NULL,
    PRIMARY KEY(namespace, id));
CREATE INDEX IF NOT EXISTS review_evidence_records_ticket
    ON review_evidence_records(namespace, ticket);
CREATE TABLE IF NOT EXISTS review_evidence_reads (
    namespace TEXT NOT NULL, kind TEXT NOT NULL, read TEXT NOT NULL, started_at INTEGER NOT NULL,
    PRIMARY KEY(namespace, kind));
CREATE TABLE IF NOT EXISTS ticket_cancel_times (
    namespace TEXT NOT NULL, ticket TEXT NOT NULL, updated_at TEXT NOT NULL,
    canceled_at INTEGER NOT NULL, read_at INTEGER NOT NULL,
    PRIMARY KEY(namespace, ticket));";

/// One comment of a page; which members are present depends on the query.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Node {
    id: Option<String>,
    created_at: Option<String>,
    body: Option<String>,
    issue: Option<TicketRef>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    comments: Nodes<Node>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecordId {
    id: String,
}

/// What a paged read is for.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Kind {
    /// Records updated since the last run, on any ticket.
    Updates,
    /// The tickets with a record that names one of some older pull requests.
    Search,
    /// Every record of some tickets.
    Records,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Updates => "updates",
            Self::Search => "search",
            Self::Records => "records",
        }
    }

    fn query(self) -> &'static str {
        match self {
            Self::Updates => UPDATED_RECORDS_QUERY,
            Self::Search => sources::COMMENT_TICKETS_QUERY,
            Self::Records => TICKET_RECORDS_QUERY,
        }
    }
}

/// A paged read, as it is kept until its last page.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct PagedRead {
    filter: Value,
    after: Option<String>,
    /// The pull requests or tickets it answers for.
    members: Vec<String>,
    /// When the tracker gave its first answer, by the tracker's clock, in Unix seconds.
    started_at: i64,
}

/// The records found for a set of pull requests.
#[derive(Debug, Default)]
pub(crate) struct Found {
    /// The comments of each ticket with a record that names one of them, by native ticket id.
    pub(crate) comments: Comments,
    /// The pull requests, as [`record::pr_key`] writes them, whose records are not all read.
    pub(crate) deferred: BTreeSet<String>,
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
            let named = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
            let start = body[..at].trim_end_matches(named).len();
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
    /// How many requests the run may still make.
    left: &'a dyn Fn() -> usize,
    namespace: &'a str,
    /// The time of the tracker's last answer. Before the first one, the time of this host.
    now: i64,
    connection: Connection,
    claim: Claim,
}

impl Drop for Kept<'_> {
    fn drop(&mut self) {
        let _ = self.claim.release(&self.connection);
    }
}

impl<'a> Kept<'a> {
    /// Acquire exclusive publication for this workspace without holding a storage lock.
    #[implements("FR-071-AC-15")]
    pub(super) fn open(
        linear: &'a dyn GraphQl,
        left: &'a dyn Fn() -> usize,
        namespace: &'a str,
        path: &Path,
        now: i64,
    ) -> Result<Self, String> {
        let mut connection = Connection::open(path).map_err(text)?;
        connection
            .busy_timeout(std::time::Duration::from_secs(5))
            .map_err(text)?;
        connection.execute_batch(SCHEMA).map_err(text)?;
        let claim = Claim::acquire(&mut connection, namespace, PROJECTION)?;
        let mut kept = Self {
            linear,
            left,
            namespace,
            now,
            connection,
            claim,
        };
        let tx = kept.claim.write(&mut kept.connection)?;
        tx.execute(
            "DELETE FROM review_evidence_reads WHERE namespace=?1 AND started_at <= ?2",
            params![namespace, now.saturating_sub(RESUME_SECONDS)],
        )
        .map_err(text)?;
        tx.commit().map_err(text)?;
        Ok(kept)
    }

    /// The review and lead comments of every ticket with a record that names one of `prs`: what
    /// [`sources::review_records`] reads from the tracker each time. A pull request whose records
    /// the run could not finish reading is deferred.
    #[implements("FR-071-AC-15", "FR-076-AC-30")]
    pub(super) fn review_comments(&mut self, prs: &[ChangePullRequest]) -> Result<Found, String> {
        let mut pulls = BTreeMap::new();
        for pr in prs {
            if let Some(key) = record::pr_key(&format!("{}#{}", pr.repository, pr.number)) {
                pulls.insert(key, (pr.merged_at.is_some(), -pr.created_at));
            }
        }
        // Without the updates nothing kept is known to be current.
        if !self.read_updates()? {
            return Ok(Found {
                comments: Comments::new(),
                deferred: pulls.into_keys().collect(),
            });
        }
        self.mark_covered(&pulls)?;
        let wanted = pulls.keys().cloned().collect::<BTreeSet<_>>();
        self.read_older(&pulls, &wanted)?;
        self.confirm(&wanted)?;
        self.forget_unused(&wanted)?;
        let result = self.found(wanted)?;
        self.claim.verify(&self.connection)?;
        Ok(result)
    }

    fn found(&self, wanted: BTreeSet<String>) -> Result<Found, String> {
        let known = self.known_pulls()?;
        let incomplete = self.incomplete(&wanted)?;
        let mut found = Found::default();
        for (ticket, named) in self.tickets_naming(&wanted)? {
            if incomplete.contains(&ticket) {
                found.deferred.extend(named);
            } else {
                let records = self.records_of(&ticket)?;
                found.comments.insert(ticket, records);
            }
        }
        found.deferred.extend(
            wanted
                .into_iter()
                .filter(|pull| known.get(pull).is_none_or(|settled| *settled == 0)),
        );
        Ok(found)
    }

    /// Reads one page after another of the kept read of `kind`, or of the one `start` gives,
    /// while more than `reserve` requests are left. Returns whether the last page was read.
    fn advance(
        &mut self,
        kind: Kind,
        reserve: usize,
        start: impl FnOnce() -> (Value, Vec<String>),
    ) -> Result<bool, String> {
        let kept: Option<String> = self
            .connection
            .query_row(
                "SELECT read FROM review_evidence_reads WHERE namespace = ?1 AND kind = ?2",
                params![self.namespace, kind.name()],
                |row| row.get(0),
            )
            .optional()
            .map_err(text)?;
        let mut read = match kept
            .map(|kept| serde_json::from_str::<PagedRead>(&kept).map_err(text))
            .transpose()?
        {
            Some(read) => {
                // Nothing was asked yet, so the host's clock would be the only other time.
                if kind == Kind::Updates {
                    self.now = read.started_at;
                }
                read
            }
            None => {
                let (filter, members) = start();
                PagedRead {
                    filter,
                    after: None,
                    members,
                    started_at: self.now,
                }
            }
        };
        loop {
            if (self.left)() <= reserve {
                return Ok(false);
            }
            let variables = json!({ "after": read.after, "filter": read.filter });
            self.claim.verify(&self.connection)?;
            let answer = match self.linear.try_call(kind.query(), variables) {
                Ok(answer) => answer,
                Err(failure) => {
                    // A place the tracker no longer accepts would fail every later run too.
                    if matches!(failure, CallFailure::Refused(_)) && read.after.is_some() {
                        self.drop_read(kind)?;
                    }
                    return Err(failure.into_message());
                }
            };
            match answer.answered_at {
                Some(at) => {
                    self.now = at;
                    if read.after.is_none() {
                        read.started_at = at;
                    }
                }
                // The next read could not tell where to begin.
                None if kind == Kind::Updates && read.after.is_none() => return Ok(false),
                None => {}
            }
            let page: Page = serde_json::from_value(answer.data)
                .map_err(|error| format!("unexpected tracker response: {error}"))?;
            let transaction = self.claim.write(&mut self.connection)?;
            for node in page.comments.nodes {
                keep_node(&transaction, self.namespace, self.now, node)?;
            }
            let last = !page.comments.page_info.has_next_page;
            if last {
                finish(&transaction, self.namespace, self.now, kind, &read)?;
            } else {
                read.after = Some(
                    page.comments
                        .page_info
                        .end_cursor
                        .ok_or("a tracker page names no next page")?,
                );
                transaction
                    .execute(
                        "INSERT OR REPLACE INTO review_evidence_reads VALUES (?1, ?2, ?3, ?4)",
                        params![
                            self.namespace,
                            kind.name(),
                            serde_json::to_string(&read).map_err(text)?,
                            read.started_at
                        ],
                    )
                    .map_err(text)?;
            }
            transaction.commit().map_err(text)?;
            if last {
                return Ok(true);
            }
        }
    }

    fn drop_read(&mut self, kind: Kind) -> Result<(), String> {
        let tx = self.claim.write(&mut self.connection)?;
        tx.execute(
            "DELETE FROM review_evidence_reads WHERE namespace = ?1 AND kind = ?2",
            params![self.namespace, kind.name()],
        )
        .map_err(text)?;
        tx.commit().map_err(text)
    }

    /// Reads what changed at the tracker since the last run. Returns whether it was all read.
    ///
    /// The rest of a read that an earlier run began tells nothing of what changed since it began,
    /// so another read follows it.
    #[implements("FR-071-AC-15", "FR-071-AC-17", "FR-076-AC-30")]
    fn read_updates(&mut self) -> Result<bool, String> {
        if self.read_until()?.is_none() && !self.begin()? {
            return Ok(false);
        }
        let resumed = self.reading(Kind::Updates)?;
        Ok(self.advance_updates()? && (!resumed || self.advance_updates()?))
    }

    /// Starts the kept evidence at the tracker's present time, which one request finds out.
    /// Returns whether the tracker told it.
    #[implements("FR-071-AC-17")]
    fn begin(&mut self) -> Result<bool, String> {
        if (self.left)() == 0 {
            return Ok(false);
        }
        self.claim.verify(&self.connection)?;
        let variables = json!({ "after": null, "filter": updates_since(self.now) });
        let answer = self
            .linear
            .try_call(Kind::Updates.query(), variables)
            .map_err(CallFailure::into_message)?;
        let Some(at) = answer.answered_at else {
            return Ok(false);
        };
        let tx = self.claim.write(&mut self.connection)?;
        tx.execute(
            "INSERT INTO review_evidence(namespace, covered_from, read_until) \
                 VALUES (?1, ?2, ?2)",
            params![self.namespace, at],
        )
        .map_err(text)?;
        tx.commit().map_err(text)?;
        Ok(true)
    }

    /// When the last finished read of updates began.
    fn read_until(&self) -> Result<Option<i64>, String> {
        self.connection
            .query_row(
                "SELECT read_until FROM review_evidence WHERE namespace = ?1",
                [self.namespace],
                |row| row.get(0),
            )
            .optional()
            .map_err(text)
    }

    fn advance_updates(&mut self) -> Result<bool, String> {
        let since = self.read_until()?.ok_or("the kept evidence has no start")? - OVERLAP_SECONDS;
        self.advance(Kind::Updates, 0, || (updates_since(since), Vec::new()))
    }

    /// Notes the pull requests that only an update can name: they need no search.
    fn mark_covered(&mut self, pulls: &BTreeMap<String, (bool, i64)>) -> Result<(), String> {
        let transaction = self.claim.write(&mut self.connection)?;
        for (pull, (_, created)) in pulls {
            transaction
                .execute(
                    "INSERT OR IGNORE INTO review_evidence_pulls \
                     SELECT ?1, ?2, 1, ?3 FROM review_evidence \
                     WHERE namespace = ?1 AND covered_from <= ?4",
                    params![self.namespace, pull, self.now, -created],
                )
                .map_err(text)?;
        }
        transaction.commit().map_err(text)
    }

    /// Finds and reads the records that are older than the kept evidence, a few pull requests at
    /// a time and each group to its end, so every run leaves some more pull requests answered.
    /// Open pull requests come first, then the newest. One that is answered is not asked for
    /// again, so every one has its turn.
    fn read_older(
        &mut self,
        pulls: &BTreeMap<String, (bool, i64)>,
        wanted: &BTreeSet<String>,
    ) -> Result<(), String> {
        loop {
            let tickets = self.incomplete(wanted)?;
            if !tickets.is_empty() || self.reading(Kind::Records)? {
                let chunk = tickets
                    .into_iter()
                    .take(TICKETS_PER_QUERY)
                    .collect::<Vec<_>>();
                let whole = self.advance(Kind::Records, LEFT_FOR_CANCEL_TIMES, || {
                    (sources::records_filter(&chunk), chunk)
                })?;
                if !whole {
                    return Ok(());
                }
                continue;
            }
            let known = self.known_pulls()?;
            let mut unknown = pulls
                .iter()
                .filter(|(pull, _)| !known.contains_key(*pull))
                .map(|(pull, (merged, created))| (*merged, *created, pull.clone()))
                .collect::<Vec<_>>();
            if unknown.is_empty() && !self.reading(Kind::Search)? {
                return Ok(());
            }
            unknown.sort();
            unknown.truncate(sources::PULL_REQUESTS_PER_QUERY);
            let whole = self.advance(Kind::Search, LEFT_FOR_CANCEL_TIMES, || {
                let since = unknown.iter().map(|(_, created, _)| -created).min();
                let chunk = unknown
                    .into_iter()
                    .map(|(_, _, pull)| pull)
                    .collect::<Vec<_>>();
                (sources::search_filter(&chunk, since), chunk)
            })?;
            if !whole {
                return Ok(());
            }
        }
    }

    fn reading(&self, kind: Kind) -> Result<bool, String> {
        self.connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM review_evidence_reads \
                 WHERE namespace = ?1 AND kind = ?2)",
                params![self.namespace, kind.name()],
                |row| row.get(0),
            )
            .map_err(text)
    }

    /// The pull requests that need no search, each with whether it is settled.
    fn known_pulls(&self) -> Result<BTreeMap<String, i64>, String> {
        self.pairs("SELECT pull, settled FROM review_evidence_pulls WHERE namespace = ?1")
    }

    /// The tickets whose records were not all read: those a search found, and those with a kept
    /// record that names one of `wanted`.
    fn incomplete(&self, wanted: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
        let known = self
            .pairs("SELECT ticket, complete FROM review_evidence_tickets WHERE namespace = ?1")?;
        let mut incomplete = self
            .tickets_naming(wanted)?
            .into_keys()
            .filter(|ticket| !known.contains_key(ticket))
            .collect::<BTreeSet<_>>();
        incomplete.extend(
            known
                .into_iter()
                .filter(|(_, complete)| *complete == 0)
                .map(|(ticket, _)| ticket),
        );
        Ok(incomplete)
    }

    fn pairs(&self, query: &str) -> Result<BTreeMap<String, i64>, String> {
        let mut statement = self.connection.prepare(query).map_err(text)?;
        statement
            .query_map([self.namespace], |row| Ok((row.get(0)?, row.get(1)?)))
            .and_then(Iterator::collect)
            .map_err(text)
    }

    /// The tickets with a kept record that names one of `pulls`, each with those it names.
    fn tickets_naming(
        &self,
        pulls: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
        let mut statement = self
            .connection
            .prepare("SELECT ticket, pulls FROM review_evidence_records WHERE namespace = ?1")
            .map_err(text)?;
        let rows = statement
            .query_map([self.namespace], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .map_err(text)?;
        let mut tickets = BTreeMap::<String, BTreeSet<String>>::new();
        for row in rows {
            let (ticket, named) = row.map_err(text)?;
            for pull in named.split('\n').filter(|pull| pulls.contains(*pull)) {
                tickets
                    .entry(ticket.clone())
                    .or_default()
                    .insert(pull.to_owned());
            }
        }
        Ok(tickets)
    }

    /// Confirms the longest unconfirmed records of the tickets of `wanted` and drops those that
    /// are gone. Updates do not tell of a deleted comment.
    fn confirm(&mut self, wanted: &BTreeSet<String>) -> Result<(), String> {
        let tickets = self.tickets_naming(wanted)?;
        let mut due = {
            let mut statement = self
                .connection
                .prepare(
                    "SELECT id, ticket FROM review_evidence_records \
                     WHERE namespace = ?1 AND confirmed_at <= ?2 ORDER BY confirmed_at, id",
                )
                .map_err(text)?;
            statement
                .query_map(params![self.namespace, self.now - CONFIRM_SECONDS], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
                })
                .and_then(Iterator::collect::<Result<Vec<_>, _>>)
                .map_err(text)?
        };
        due.retain(|(_, ticket)| tickets.contains_key(ticket));
        for chunk in due.chunks(CONFIRMED_PER_QUERY).take(CONFIRM_QUERIES) {
            if (self.left)() <= LEFT_FOR_CANCEL_TIMES {
                return Ok(());
            }
            let ids = chunk.iter().map(|(id, _)| id).collect::<Vec<_>>();
            let filter = json!({ "id": { "in": ids }, "or": sources::is_record() });
            self.claim.verify(&self.connection)?;
            let present = sources::comments(self.linear, CONFIRM_RECORDS_QUERY, &filter)?
                .into_iter()
                .map(|record: RecordId| record.id)
                .collect::<BTreeSet<_>>();
            let transaction = self.claim.write(&mut self.connection)?;
            for id in ids {
                let statement = if present.contains(id) {
                    "UPDATE review_evidence_records SET confirmed_at = ?3 \
                     WHERE namespace = ?1 AND id = ?2"
                } else {
                    "DELETE FROM review_evidence_records \
                     WHERE namespace = ?1 AND id = ?2 AND confirmed_at < ?3"
                };
                transaction
                    .execute(statement, params![self.namespace, id, self.now])
                    .map_err(text)?;
            }
            transaction.commit().map_err(text)?;
        }
        Ok(())
    }

    /// Notes what `wanted` uses, and drops what no run used for [`UNUSED_SECONDS`]. A pull request
    /// in use keeps its tickets in use. One that was dropped, or is older than the records kept
    /// for no ticket in use, is searched for when it is wanted again.
    fn forget_unused(&mut self, wanted: &BTreeSet<String>) -> Result<(), String> {
        let tickets = self.tickets_naming(wanted)?;
        let unused = self.now - UNUSED_SECONDS;
        let transaction = self.claim.write(&mut self.connection)?;
        // A ticket still to be read holds back the pull requests of its search, so it stays.
        for (table, column, done, used) in [
            (
                "pulls",
                "pull",
                "settled",
                wanted.iter().collect::<Vec<_>>(),
            ),
            ("tickets", "ticket", "complete", tickets.keys().collect()),
        ] {
            for entry in used {
                transaction
                    .execute(
                        &format!(
                            "UPDATE review_evidence_{table} SET used_at = ?3 \
                             WHERE namespace = ?1 AND {column} = ?2"
                        ),
                        params![self.namespace, entry, self.now],
                    )
                    .map_err(text)?;
            }
            transaction
                .execute(
                    &format!(
                        "DELETE FROM review_evidence_{table} WHERE used_at < ?1 AND {done} = 1 AND namespace=?2"
                    ),
                    params![unused,self.namespace],
                )
                .map_err(text)?;
        }
        transaction
            .execute(
                "DELETE FROM review_evidence_records WHERE namespace=?2 AND confirmed_at < ?1 AND NOT EXISTS (\
                 SELECT 1 FROM review_evidence_tickets AS kept \
                 WHERE kept.namespace = review_evidence_records.namespace \
                 AND kept.ticket = review_evidence_records.ticket)",
                params![unused,self.namespace],
            )
            .and_then(|_| {
                transaction.execute(
                    "UPDATE review_evidence SET covered_from = MAX(covered_from, ?1) WHERE namespace=?2",
                    params![unused,self.namespace],
                )
            })
            .map_err(text)?;
        transaction.commit().map_err(text)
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

    /// When each of `tickets` was canceled, in Unix seconds, and the tickets the run had no
    /// request left for. `tickets` gives the update time of each: canceling or reopening a ticket
    /// changes it, so a time read under it stays right.
    #[implements("FR-071-AC-16", "FR-076-AC-30")]
    pub(super) fn cancel_times(
        &mut self,
        tickets: &BTreeMap<String, Option<String>>,
    ) -> Result<(BTreeMap<String, i64>, BTreeSet<String>), String> {
        let mut times = BTreeMap::new();
        let mut unknown = Vec::new();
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
                None => unknown.push(ticket.clone()),
            }
        }
        let mut deferred = BTreeSet::new();
        for chunk in unknown.chunks(TICKETS_PER_QUERY) {
            if (self.left)() == 0 {
                deferred.extend(chunk.iter().cloned());
                continue;
            }
            self.claim.verify(&self.connection)?;
            let read = sources::cancel_times(self.linear, &chunk.iter().cloned().collect())?;
            let transaction = self.claim.write(&mut self.connection)?;
            transaction
                .execute(
                    "DELETE FROM ticket_cancel_times WHERE read_at < ?1 AND namespace=?2",
                    params![self.now - 4 * UNUSED_SECONDS, self.namespace],
                )
                .map_err(text)?;
            for (ticket, at) in &read {
                if let Some(Some(updated_at)) = tickets.get(ticket) {
                    transaction
                        .execute(
                            "INSERT OR REPLACE INTO ticket_cancel_times \
                             VALUES (?1, ?2, ?3, ?4, ?5)",
                            params![self.namespace, ticket, updated_at, at, self.now],
                        )
                        .map_err(text)?;
                }
            }
            transaction.commit().map_err(text)?;
            times.extend(read);
        }
        self.claim.verify(&self.connection)?;
        Ok((times, deferred))
    }
}

/// Adds records just posted on `ticket` to the evidence kept at `path`, as their next read from
/// the tracker would. It says nothing of the ticket's other records, so it completes no ticket and
/// settles no pull request, and evidence that no run has begun yet is left alone. A comment the
/// evidence already holds came from the tracker and stays as it is.
///
/// Independently supplied positive records can be retained during a refresh.
#[implements("FR-066-AC-18")]
pub(crate) fn keep_posted(
    path: &Path,
    namespace: &str,
    ticket: &str,
    comments: &[MarkerComment],
) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    let mut connection = Connection::open(path).map_err(text)?;
    connection
        .busy_timeout(std::time::Duration::from_secs(5))
        .map_err(text)?;
    connection.execute_batch(SCHEMA).map_err(text)?;
    let transaction = connection.transaction().map_err(text)?;
    let mut changed = false;
    for comment in comments {
        // Without the tracker's time for it, the next run reads the comment as an update.
        let (Some(id), Some(created_at)) = (&comment.id, &comment.created_at) else {
            continue;
        };
        let Some(at) = time_seconds(created_at) else {
            continue;
        };
        changed |= transaction
            .execute(
                "INSERT OR IGNORE INTO review_evidence_records\
                 (namespace, id, ticket, created_at, body, pulls, confirmed_at) \
                 SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7 FROM review_evidence WHERE namespace = ?1",
                params![
                    namespace,
                    id,
                    ticket,
                    created_at,
                    comment.body,
                    pulls_text(&comment.body),
                    at
                ],
            )
            .map_err(text)?
            != 0;
    }
    if changed {
        // Fence a refresh that started before the positive comment write so its older page
        // cannot overwrite the newly established record.
        Claim::invalidate(&transaction, namespace, PROJECTION)?;
    }
    transaction.commit().map_err(text)
}

/// The pull requests `body` names, as a kept record holds them.
fn pulls_text(body: &str) -> String {
    named_pulls(body).into_iter().collect::<Vec<_>>().join("\n")
}

/// The filter of the records updated at `since` or later.
fn updates_since(since: i64) -> Value {
    json!({ "updatedAt": { "gte": time_text(since) }, "or": sources::is_record() })
}

/// Keeps the comment of a page, or only its ticket when the page names no more.
fn keep_node(
    transaction: &Transaction<'_>,
    namespace: &str,
    now: i64,
    node: Node,
) -> Result<(), String> {
    match (node.issue, node.id, node.created_at, node.body) {
        (Some(ticket), Some(id), Some(created_at), Some(body)) => {
            let pulls = pulls_text(&body);
            transaction
                .execute(
                    "INSERT OR REPLACE INTO review_evidence_records\
                     (namespace, id, ticket, created_at, body, pulls, confirmed_at) \
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![namespace, id, ticket.id, created_at, body, pulls, now],
                )
                .map_err(text)?;
        }
        (Some(ticket), None, None, None) => {
            transaction
                .execute(
                    "INSERT OR IGNORE INTO review_evidence_tickets VALUES (?1, ?2, 0, ?3)",
                    params![namespace, ticket.id, now],
                )
                .map_err(text)?;
        }
        // It was moved off its ticket.
        (None, Some(id), _, _) => {
            transaction
                .execute(
                    "DELETE FROM review_evidence_records WHERE namespace = ?1 AND id = ?2",
                    params![namespace, id],
                )
                .map_err(text)?;
        }
        (None, None, _, _) => {}
        (Some(_), ..) => return Err("a tracker comment is incomplete".to_owned()),
    }
    Ok(())
}

/// Records what the last page of a read establishes, in the write that keeps the page.
fn finish(
    transaction: &Transaction<'_>,
    namespace: &str,
    now: i64,
    kind: Kind,
    read: &PagedRead,
) -> Result<(), String> {
    match kind {
        // An update made after the read began may be on a page it had passed, so the next read goes
        // back to that time. A burst read to its end is older, and is not read again.
        Kind::Updates => {
            transaction
                .execute(
                    "UPDATE review_evidence SET read_until = ?2 WHERE namespace = ?1",
                    params![namespace, read.started_at],
                )
                .map_err(text)?;
        }
        Kind::Search => {
            for pull in &read.members {
                transaction
                    .execute(
                        "INSERT OR IGNORE INTO review_evidence_pulls VALUES (?1, ?2, 0, ?3)",
                        params![namespace, pull, now],
                    )
                    .map_err(text)?;
            }
        }
        Kind::Records => {
            for ticket in &read.members {
                transaction
                    .execute(
                        "INSERT OR REPLACE INTO review_evidence_tickets VALUES (?1, ?2, 1, ?3)",
                        params![namespace, ticket, now],
                    )
                    .map_err(text)?;
            }
        }
    }
    transaction
        .execute(
            "UPDATE review_evidence_pulls SET settled = 1 WHERE namespace = ?1 AND NOT EXISTS (\
             SELECT 1 FROM review_evidence_tickets WHERE namespace = ?1 AND complete = 0)",
            [namespace],
        )
        .map_err(text)?;
    transaction
        .execute(
            "DELETE FROM review_evidence_reads WHERE namespace = ?1 AND kind = ?2",
            params![namespace, kind.name()],
        )
        .map(|_| ())
        .map_err(text)
}
