// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! What one run of a command may ask of Linear, and the record of what it asked.
//!
//! A run is one process. Its requests carry its identity in the shared request ledger. A run with
//! an observation limit shares it among every Linear client it makes.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use ix_trace_rs::implements;
use rusqlite::{Connection, params};
use serde::Serialize;

use crate::Error;
use crate::quota::{QuotaConfig, QuotaGate, RequestCaller};

/// Linear requests one plan controller run may spend on observing.
pub(crate) const CONTROLLER_OBSERVATION_LIMIT: usize = 8;
/// How long the record of a run is kept, as long as its requests are.
const RETENTION_MS: i64 = 48 * 60 * 60 * 1000;

/// The Linear requests a run may still spend on observing, shared by all its clients.
pub(crate) struct ObservationBudget {
    limit: usize,
    used: AtomicUsize,
}

impl ObservationBudget {
    pub(crate) fn new(limit: usize) -> Arc<Self> {
        Arc::new(Self {
            limit,
            used: AtomicUsize::new(0),
        })
    }

    pub(crate) fn left(&self) -> usize {
        self.limit.saturating_sub(self.used.load(Ordering::Relaxed))
    }

    /// Takes one request from the budget, or refuses it.
    pub(crate) fn take(&self) -> Result<(), Error> {
        self.used
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                (used < self.limit).then_some(used + 1)
            })
            .map(|_| ())
            .map_err(|_| Error::LinearObservationLimitReached { limit: self.limit })
    }

    /// Returns a request that was never sent.
    pub(crate) fn give_back(&self) {
        self.used.fetch_sub(1, Ordering::Relaxed);
    }
}

thread_local! {
    static ACTIVE: RefCell<Option<Arc<ObservationBudget>>> = const { RefCell::new(None) };
}

/// Applies a budget to every Linear request this thread makes until it is dropped, and to every
/// client made meanwhile wherever it is used. A new client therefore starts no new allowance.
pub(crate) struct BudgetScope {
    previous: Option<Arc<ObservationBudget>>,
}

impl BudgetScope {
    #[implements("FR-076-AC-30")]
    pub(crate) fn enter(budget: Arc<ObservationBudget>) -> Self {
        Self {
            previous: ACTIVE.with(|active| active.replace(Some(budget))),
        }
    }

    pub(crate) fn current() -> Option<Arc<ObservationBudget>> {
        ACTIVE.with(|active| active.borrow().clone())
    }
}

impl Drop for BudgetScope {
    fn drop(&mut self) {
        ACTIVE.with(|active| active.replace(self.previous.take()));
    }
}

/// Why a request was made.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Purpose {
    /// It reads evidence.
    Observation,
    /// It reads what an action needs to be right, or proves what it did.
    Verification,
    /// It changes the tracker.
    Mutation,
}

impl Purpose {
    fn text(self) -> &'static str {
        match self {
            Self::Observation => "observation",
            Self::Verification => "verification",
            Self::Mutation => "mutation",
        }
    }
}

/// How the ledger names a request.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RequestLabel<'a> {
    /// The name its GraphQL document gives the operation.
    pub(crate) operation: Option<&'a str>,
    pub(crate) purpose: Purpose,
}

impl<'a> RequestLabel<'a> {
    /// The label of the GraphQL document `query`, sent by a client made to act or to observe.
    #[implements("FR-031-AC-8")]
    pub(crate) fn of(query: &'a str, acting: bool) -> Self {
        let document = query.trim_start();
        let (mutation, rest) = match document.strip_prefix("mutation") {
            Some(rest) => (true, Some(rest)),
            None => (false, document.strip_prefix("query")),
        };
        let operation = rest.map(str::trim_start).and_then(|named| {
            let end = named
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(named.len());
            (end > 0).then(|| &named[..end])
        });
        Self {
            operation,
            purpose: match (mutation, acting) {
                (true, _) => Purpose::Mutation,
                (false, true) => Purpose::Verification,
                (false, false) => Purpose::Observation,
            },
        }
    }
}

/// This process's run identity: when it was first asked for, and the process.
pub(crate) fn run_id() -> &'static str {
    static RUN: OnceLock<String> = OnceLock::new();
    RUN.get_or_init(|| format!("{:x}-{:x}", crate::work_scope::now_ms(), std::process::id()))
}

/// Adds the run columns to a ledger written before them, and the table of runs.
#[implements("FR-031-AC-8")]
pub(crate) fn migrate(connection: &Connection) -> Result<(), Error> {
    crate::source::attempt::migrate(connection)?;
    for column in ["run_id", "operation", "purpose"] {
        let present: bool = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('linear_request_events') \
                 WHERE name = ?1)",
                [column],
                |row| row.get(0),
            )
            .map_err(Error::Cache)?;
        if !present {
            connection
                .execute_batch(&format!(
                    "ALTER TABLE linear_request_events ADD COLUMN {column} TEXT"
                ))
                .map_err(Error::Cache)?;
        }
    }
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS linear_runs (
                run_id TEXT PRIMARY KEY, started_at INTEGER NOT NULL, command TEXT NOT NULL,
                program TEXT, lane TEXT, observation_limit INTEGER, finished_at INTEGER,
                deferred TEXT, github_requests INTEGER NOT NULL DEFAULT 0);",
        )
        .map_err(Error::Cache)?;
    let has_github_requests: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('linear_runs') WHERE name='github_requests')",
            [],
            |row| row.get(0),
        )
        .map_err(Error::Cache)?;
    if !has_github_requests {
        connection
            .execute(
                "ALTER TABLE linear_runs ADD COLUMN github_requests INTEGER NOT NULL DEFAULT 0",
                [],
            )
            .map_err(Error::Cache)?;
    }
    Ok(())
}

/// Names the run and operation of the request just recorded in `connection`'s ledger.
#[implements("FR-031-AC-8")]
pub(crate) fn note(connection: &Connection, label: RequestLabel<'_>) -> Result<(), Error> {
    connection
        .execute(
            "UPDATE linear_request_events SET run_id = ?1, operation = ?2, purpose = ?3 \
             WHERE id = last_insert_rowid()",
            params![run_id(), label.operation, label.purpose.text()],
        )
        .map(|_| ())
        .map_err(Error::Cache)
}

fn open(path: &Path) -> Result<Connection, Error> {
    // Opening the gate creates and migrates the ledger.
    QuotaGate::open(
        path,
        &QuotaConfig::from_config(crate::settings::load()?.as_ref())?,
    )?;
    let connection = Connection::open(path).map_err(Error::Cache)?;
    connection
        .busy_timeout(std::time::Duration::from_secs(5))
        .map_err(Error::Cache)?;
    Ok(connection)
}

/// Records that this process runs `caller`, so a run that asks Linear nothing is seen too.
#[implements("FR-031-AC-9")]
pub(crate) fn begin(path: &Path, caller: &RequestCaller, limit: usize) -> Result<(), Error> {
    let connection = open(path)?;
    let now = crate::work_scope::now_ms();
    connection
        .execute(
            "DELETE FROM linear_runs WHERE started_at < ?1 AND NOT EXISTS (SELECT 1 FROM source_attempts a WHERE a.run_id=linear_runs.run_id AND a.expired IS NULL AND a.dispatched IS NULL)",
            [now.saturating_sub(RETENTION_MS)],
        )
        .and_then(|_| {
            connection.execute(
                "INSERT INTO linear_runs\
                 (run_id, started_at, command, program, lane, observation_limit) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    run_id(),
                    now,
                    caller.command,
                    caller.program,
                    caller.lane,
                    i64::try_from(limit).unwrap_or(i64::MAX)
                ],
            )
        })
        .map(|_| ())
        .map_err(Error::Cache)
}

/// Records that this run ended, and what it left for a later one.
#[implements("FR-031-AC-9")]
pub(crate) fn finish(path: &Path, deferred: Option<&str>) -> Result<(), Error> {
    finish_with_github(path, deferred, 0)
}

/// Records completion and the physical GitHub requests admitted by this parsed command.
#[implements("FR-031-AC-9")]
pub(crate) fn finish_with_github(
    path: &Path,
    deferred: Option<&str>,
    github_requests: u64,
) -> Result<(), Error> {
    open(path)?
        .execute(
            "UPDATE linear_runs SET finished_at = ?2, deferred = ?3, github_requests = ?4 WHERE run_id = ?1 AND finished_at IS NULL",
            params![run_id(), crate::work_scope::now_ms(), deferred, github_requests],
        )
        .map(|_| ())
        .map_err(Error::Cache)
}

/// The Linear and GitHub request counts of one run.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct RunRequests {
    /// The run; absent for requests recorded by a version that did not name it.
    pub run_id: Option<String>,
    /// Unix milliseconds of its start, or of its first request here.
    pub started_at: i64,
    /// Command family.
    pub command: String,
    /// Program, when present.
    pub program: Option<String>,
    /// Lane, when present.
    pub lane: Option<String>,
    /// Admitted Linear requests.
    pub requests: u64,
    /// Physical GitHub requests admitted by the parsed command.
    pub github_requests: u64,
    /// Those of them that observe, which the limit counts.
    pub observations: u64,
    /// The most it may spend on observing, when it has a limit.
    pub observation_limit: Option<i64>,
    /// Admitted requests by GraphQL operation.
    pub operations: BTreeMap<String, u64>,
    /// Unix milliseconds of its end, for a run that records it.
    pub finished_at: Option<i64>,
    /// What it left for a later run.
    pub deferred: Option<String>,
}

/// The Linear requests of each run, oldest run first.
#[derive(Clone, Debug, Serialize)]
pub struct RunReport {
    /// Unix milliseconds the report starts at.
    pub since: i64,
    /// The runs.
    pub runs: Vec<RunRequests>,
}

type Row = (
    Option<String>,
    i64,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
);

/// Reads the requests of every run in the last `seconds`, only of `program` when one is named.
/// Nothing is asked of Linear.
///
/// # Errors
///
/// The ledger cannot be read.
#[implements("FR-031-AC-9")]
pub fn read(path: &Path, seconds: u64, program: Option<&str>) -> Result<RunReport, Error> {
    let connection = open(path)?;
    let span = i64::try_from(seconds)
        .unwrap_or(i64::MAX)
        .saturating_mul(1000);
    let since = crate::work_scope::now_ms().saturating_sub(span);
    let mut statement = connection
        .prepare(
            "SELECT run_id, occurred_at, command, program, lane, operation, purpose \
             FROM linear_request_events WHERE occurred_at >= ?1 ORDER BY id",
        )
        .map_err(Error::Cache)?;
    let rows = statement
        .query_map([since], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
            ))
        })
        .and_then(Iterator::collect::<Result<Vec<Row>, _>>)
        .map_err(Error::Cache)?;
    let mut runs = BTreeMap::new();
    for (run_id, at, command, program, lane, operation, purpose) in rows {
        // Requests without a run are told apart by their caller only.
        let key = match &run_id {
            Some(id) => (Some(id.clone()), String::new(), None, None),
            None => (None, command.clone(), program.clone(), lane.clone()),
        };
        let run = runs.entry(key).or_insert_with(|| RunRequests {
            run_id,
            started_at: at,
            command,
            program,
            lane,
            ..RunRequests::default()
        });
        run.requests += 1;
        run.observations += u64::from(purpose.as_deref() == Some("observation"));
        let operation = operation.unwrap_or_else(|| "not recorded".to_owned());
        *run.operations.entry(operation).or_default() += 1;
    }
    let mut statement = connection
        .prepare(
            "SELECT run_id, started_at, command, program, lane, observation_limit, finished_at, \
             deferred, github_requests FROM linear_runs WHERE started_at >= ?1",
        )
        .map_err(Error::Cache)?;
    let recorded = statement
        .query_map([since], |row| {
            Ok(RunRequests {
                run_id: row.get(0)?,
                started_at: row.get(1)?,
                command: row.get(2)?,
                program: row.get(3)?,
                lane: row.get(4)?,
                observation_limit: row.get(5)?,
                finished_at: row.get(6)?,
                deferred: row.get(7)?,
                github_requests: row.get(8)?,
                ..RunRequests::default()
            })
        })
        .and_then(Iterator::collect::<Result<Vec<_>, _>>)
        .map_err(Error::Cache)?;
    for mut run in recorded {
        let key = (run.run_id.clone(), String::new(), None, None);
        if let Some(asked) = runs.remove(&key) {
            run.requests = asked.requests;
            run.observations = asked.observations;
            run.operations = asked.operations;
        }
        runs.insert(key, run);
    }
    let mut runs = runs
        .into_values()
        .filter(|run| program.is_none_or(|wanted| run.program.as_deref() == Some(wanted)))
        .collect::<Vec<_>>();
    runs.sort_by(|a, b| (a.started_at, &a.run_id).cmp(&(b.started_at, &b.run_id)));
    Ok(RunReport { since, runs })
}

/// The report as text, one line for each run.
#[must_use]
pub fn render_text(report: &RunReport) -> String {
    if report.runs.is_empty() {
        return "no run is recorded".to_owned();
    }
    report
        .runs
        .iter()
        .map(|run| {
            let or = |value: &Option<String>| value.clone().unwrap_or_else(|| "-".to_owned());
            let operations = run
                .operations
                .iter()
                .map(|(name, count)| format!("{name} {count}"))
                .collect::<Vec<_>>()
                .join(", ");
            let limit = run
                .observation_limit
                .map_or_else(String::new, |limit| format!(" of at most {limit}"));
            let deferred = run
                .deferred
                .as_ref()
                .map_or_else(String::new, |deferred| format!(" | deferred: {deferred}"));
            format!(
                "{} {} {} program {} lane {} | Linear requests {}, observing {}{limit} | GitHub requests {} | {}{deferred}",
                crate::flow::pack::time_text(run.started_at.div_euclid(1000)),
                run.run_id.as_deref().unwrap_or("run-not-recorded"),
                run.command,
                or(&run.program),
                or(&run.lane),
                run.requests,
                run.observations,
                run.github_requests,
                if operations.is_empty() {
                    "none"
                } else {
                    &operations
                },
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-031-AC-8")]
    fn a_request_is_labelled_by_its_document_and_the_client_that_sends_it() {
        let label = |query, acting| {
            let label = RequestLabel::of(query, acting);
            (label.operation, label.purpose)
        };
        assert_eq!(
            label("\nquery FlowReviewUpdates($a: B) { c }", false),
            (Some("FlowReviewUpdates"), Purpose::Observation)
        );
        assert_eq!(
            label("query States { c }", true),
            (Some("States"), Purpose::Verification)
        );
        assert_eq!(
            label("mutation ReviewComment { c }", false),
            (Some("ReviewComment"), Purpose::Mutation)
        );
        assert_eq!(label("query { c }", false), (None, Purpose::Observation));
        assert_eq!(label("{ c }", false), (None, Purpose::Observation));
    }

    #[test]
    #[trace("FR-076-AC-30")]
    fn a_budget_is_shared_until_its_scope_ends_and_takes_back_what_was_not_sent() {
        let budget = ObservationBudget::new(2);
        let scope = BudgetScope::enter(Arc::clone(&budget));
        BudgetScope::current().unwrap().take().unwrap();
        budget.take().unwrap();
        assert!(matches!(
            BudgetScope::current().unwrap().take(),
            Err(Error::LinearObservationLimitReached { limit: 2 })
        ));
        budget.give_back();
        assert_eq!(budget.left(), 1);
        drop(scope);
        assert!(BudgetScope::current().is_none());
    }

    #[test]
    #[trace("FR-031-AC-8", "FR-031-AC-9")]
    fn the_report_names_every_request_by_run_and_lists_runs_that_asked_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("quota.sqlite3");
        let now = crate::work_scope::now_ms();
        // A ledger from before runs were recorded.
        Connection::open(&path)
            .unwrap()
            .execute_batch(&format!(
                "CREATE TABLE linear_request_events (
                    id INTEGER PRIMARY KEY AUTOINCREMENT, occurred_at INTEGER NOT NULL,
                    command TEXT NOT NULL, program TEXT, lane TEXT);
                 INSERT INTO linear_request_events(occurred_at, command, program)
                    VALUES ({now}, 'plan.controller', 'FPC');"
            ))
            .unwrap();
        let caller = |command: &str, program: &str| RequestCaller {
            command: command.to_owned(),
            program: Some(program.to_owned()),
            lane: None,
        };
        begin(&path, &caller("plan.controller", "REG"), 8).unwrap();
        let connection = open(&path).unwrap();
        let ask = |query: &str| {
            connection
                .execute(
                    "INSERT INTO linear_request_events(occurred_at, command, program) \
                     VALUES (?1, 'plan.controller', 'REG')",
                    [now],
                )
                .unwrap();
            note(&connection, RequestLabel::of(query, false)).unwrap();
        };
        ask("query A { x }");
        ask("query A { x }");
        ask("mutation B { x }");
        connection
            .execute(
                "INSERT INTO linear_runs(run_id, started_at, command, program) \
                 VALUES ('quiet', ?1, 'plan.controller', 'QSL')",
                [now],
            )
            .unwrap();
        finish_with_github(&path, Some("reviews of 3 pull requests"), 4).unwrap();

        let report = read(&path, 3_600, None).unwrap();
        assert_eq!(report.runs.len(), 3);
        let of = |program: &str| {
            let mut found = read(&path, 3_600, Some(program)).unwrap().runs;
            assert_eq!(found.len(), 1);
            found.remove(0)
        };
        let run = of("REG");
        assert_eq!(run.run_id.as_deref(), Some(run_id()));
        assert_eq!((run.requests, run.observations), (3, 2));
        assert_eq!(run.github_requests, 4);
        assert_eq!(run.observation_limit, Some(8));
        assert_eq!(
            run.operations,
            BTreeMap::from([("A".to_owned(), 2), ("B".to_owned(), 1)])
        );
        assert!(run.finished_at.is_some());
        assert_eq!(of("QSL").requests, 0);
        let old = of("FPC");
        assert_eq!((old.run_id, old.requests), (None, 1));
        let text = render_text(&report);
        assert!(text.contains("Linear requests 3, observing 2 of at most 8 | GitHub requests 4 | A 2, B 1 | deferred: reviews of 3 pull requests"), "{text}");
        assert!(
            text.contains("run-not-recorded plan.controller program FPC"),
            "{text}"
        );
    }
}
