// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Offline inspection of dataset provenance and the shared Linear allocation.

use crate::quota::{
    ClassAdmission, QuotaConfig, QuotaGate, QuotaStatus, RequestCallerCount, RequestClass,
};
use crate::{Clock, Error, SystemClock};
use ix_trace_rs::implements;
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use std::path::Path;

/// Inspectable metadata for one independently refreshed dataset partition.
#[derive(Debug, Serialize)]
pub struct DatasetStatus {
    /// Opaque compatibility identity, containing no credential.
    pub partition: String,
    /// Summary or detailed ticket coverage.
    pub coverage: &'static str,
    /// Actual successful source-fetch start, unknown for legacy rows.
    pub last_successful_sync: Option<i64>,
    /// Last accessible-catalog reconciliation start.
    pub last_full_reconciliation: Option<i64>,
    /// Seconds since the successful source-fetch start.
    pub age_seconds: Option<i64>,
    /// Unknown provenance is never certified fresh.
    pub stale: bool,
}

/// Cache and quota facts read without credentials or network requests.
#[derive(Debug, Serialize)]
pub struct CacheStatus {
    /// Location shared by transport and snapshot coordination.
    pub cache_path: String,
    /// Independent compatible datasets stored in this cache.
    pub datasets: Vec<DatasetStatus>,
    /// Machine/cache-shared allocation and cooldown.
    pub quota: QuotaStatus,
    /// Admitted GraphQL requests grouped by command/program/lane in the preceding hour.
    pub caller_requests_last_hour: Vec<RequestCallerCount>,
    /// End of server cooldown in Unix seconds, rounded up from transport precision.
    pub rate_limit_until: Option<i64>,
    /// Latest refresh counters, null until a refresh has been recorded.
    pub latest_refresh: Option<RefreshCounters>,
}

/// Costs and completion of a source refresh, including failed partial work.
#[derive(Clone, Debug, serde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RefreshCounters {
    /// Full reconciliation or incremental merge.
    pub mode: String,
    /// Whether the complete result was published.
    pub success: bool,
    /// Requests admitted before send during this refresh.
    pub requests_attempted: u64,
    /// Actual reported complexity or conservative estimate when unavailable.
    pub complexity: u64,
    /// Complexity returned explicitly by Linear, when any response supplied it.
    #[serde(default)]
    pub returned_complexity: Option<u64>,
    /// Conservative charges for requests without a returned complexity header.
    #[serde(default)]
    pub estimated_complexity: u64,
    /// Elapsed monotonic time including failed requests.
    pub duration_millis: u64,
}

/// Reads status locally; does not resolve a Linear authorization identity.
pub fn read_status(path: &Path) -> Result<CacheStatus, Error> {
    let quota_gate = QuotaGate::open(
        path,
        &QuotaConfig::from_config(crate::settings::load()?.as_ref())?,
    )?;
    let quota = quota_gate.status()?;
    let caller_requests_last_hour = quota_gate.request_caller_counts_last_hour()?;
    let connection = Connection::open(path).map_err(Error::Cache)?;
    let now = SystemClock.now_epoch_seconds();
    let ttl = crate::cache::ordinary_ttl()?;
    let mut datasets = Vec::new();
    for (table, coverage, sql) in [
        (
            "workspace_snapshot",
            "detail",
            "SELECT cache_key,read_started_at,full_reconciled_at FROM workspace_snapshot",
        ),
        (
            "summary_snapshot",
            "summary",
            "SELECT cache_key,synced_at,full_at FROM summary_snapshot",
        ),
    ] {
        if !table_exists(&connection, table)? {
            continue;
        }
        let columns = {
            let mut statement = connection
                .prepare(&format!("PRAGMA table_info({table})"))
                .map_err(Error::Cache)?;
            statement
                .query_map([], |row| row.get::<_, String>(1))
                .map_err(Error::Cache)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(Error::Cache)?
        };
        let sql = if table == "workspace_snapshot"
            && !columns.iter().any(|column| column == "full_reconciled_at")
        {
            if columns.iter().any(|column| column == "read_started_at") {
                "SELECT cache_key,read_started_at,NULL FROM workspace_snapshot"
            } else {
                "SELECT cache_key,NULL,NULL FROM workspace_snapshot"
            }
        } else {
            sql
        };
        let mut statement = connection.prepare(sql).map_err(Error::Cache)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, Option<i64>>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                ))
            })
            .map_err(Error::Cache)?;
        for row in rows {
            let (partition, sync, full) = row.map_err(Error::Cache)?;
            let age_seconds = sync
                .and_then(|sync| now.checked_sub(sync))
                .filter(|age| *age >= 0);
            datasets.push(DatasetStatus {
                partition,
                coverage,
                last_successful_sync: sync,
                last_full_reconciliation: full,
                age_seconds,
                stale: age_seconds.is_none_or(|age| age >= ttl),
            });
        }
    }
    let latest_refresh = if table_exists(&connection, "refresh_counters")? {
        let bytes: Option<Vec<u8>> = connection
            .query_row(
                "SELECT payload FROM refresh_counters WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .optional()
            .map_err(Error::Cache)?;
        bytes
            .map(|bytes| serde_json::from_slice(&bytes).map_err(Error::CacheDecode))
            .transpose()?
    } else {
        None
    };
    Ok(CacheStatus {
        cache_path: path.display().to_string(),
        datasets,
        rate_limit_until: quota
            .rate_limit_until
            .map(|until| until.div_euclid(1000) + i64::from(until.rem_euclid(1000) > 0)),
        quota,
        caller_requests_last_hour,
        latest_refresh,
    })
}

pub(crate) fn record_refresh_within(
    path: &Path,
    counters: &RefreshCounters,
    deadline: Option<&crate::Deadline<'_>>,
) -> Result<(), Error> {
    let wait = match deadline {
        Some(deadline) => deadline.remaining()?,
        None => std::time::Duration::from_secs(5),
    };
    let connection = Connection::open(path).map_err(Error::Cache)?;
    connection.busy_timeout(wait).map_err(Error::Cache)?;
    connection.execute_batch("CREATE TABLE IF NOT EXISTS refresh_counters(singleton INTEGER PRIMARY KEY CHECK(singleton=1),payload BLOB NOT NULL)").map_err(Error::Cache)?;
    if let Some(deadline) = deadline {
        deadline.remaining()?;
    }
    connection.execute("INSERT INTO refresh_counters(singleton,payload) VALUES(1,?1) ON CONFLICT(singleton) DO UPDATE SET payload=excluded.payload",
        [serde_json::to_vec(counters).map_err(Error::CacheEncode)?]).map_err(Error::Cache)?;
    Ok(())
}

pub(crate) fn begin_refresh(
    path: &Path,
    deadline: Option<&crate::Deadline<'_>>,
) -> Result<(), Error> {
    let wait = match deadline {
        Some(deadline) => deadline.remaining()?,
        None => std::time::Duration::from_secs(5),
    };
    let mut connection = Connection::open(path).map_err(Error::Cache)?;
    connection.busy_timeout(wait).map_err(Error::Cache)?;
    let result = (|| {
        connection.execute_batch("CREATE TABLE IF NOT EXISTS refresh_counters(singleton INTEGER PRIMARY KEY CHECK(singleton=1),payload BLOB NOT NULL)").map_err(Error::Cache)?;
        if let Some(deadline) = deadline {
            deadline.remaining()?;
        }
        let transaction = connection
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .map_err(Error::Cache)?;
        transaction
            .execute("DELETE FROM refresh_counters WHERE singleton=1", [])
            .map_err(Error::Cache)?;
        if let Some(deadline) = deadline {
            deadline.remaining()?;
        }
        transaction.commit().map_err(Error::Cache)
    })();
    if let Some(deadline) = deadline {
        deadline.remaining()?;
    }
    result
}

fn table_exists(connection: &Connection, table: &str) -> Result<bool, Error> {
    connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
            [table],
            |row| row.get(0),
        )
        .map_err(Error::Cache)
}

/// Human-readable equivalent of the offline JSON status.
pub fn render_text(status: &CacheStatus) -> String {
    let mut lines = vec![
        format!("cache_path: {}", status.cache_path),
        format!(
            "rate_limit_until: {}",
            status
                .quota
                .rate_limit_until
                .map_or_else(|| "unknown".to_owned(), |value| value.to_string())
        ),
        format!(
            "local usage this window: requests {} (fallback allocation {}), complexity {} (fallback allocation {}); the allocation applies only without a live server observation",
            status.quota.requests_used,
            status.quota.request_budget,
            status.quota.complexity_used,
            status.quota.complexity_budget
        ),
        format!(
            "reset: requests {}, complexity {}",
            status.quota.request_reset_at, status.quota.complexity_reset_at
        ),
    ];
    for dataset in &status.datasets {
        lines.push(format!("coverage: {} | stale: {} | age_seconds: {} | last_successful_sync: {:?} | last_full_reconciliation: {:?}",dataset.coverage,dataset.stale,dataset.age_seconds.map_or_else(|| "unknown".to_owned(),|age| age.to_string()),dataset.last_successful_sync,dataset.last_full_reconciliation));
    }
    lines.push(format!("latest_refresh: {:?}", status.latest_refresh));
    lines.push("caller requests, last hour:".to_owned());
    for caller in &status.caller_requests_last_hour {
        lines.push(format!(
            "  {} | class: {} | program: {} | lane: {} | requests: {}",
            caller.command,
            match caller.class {
                RequestClass::Operator => "operator",
                RequestClass::Background => "background",
            },
            caller.program.as_deref().unwrap_or("not recorded"),
            caller.lane.as_deref().unwrap_or("not recorded"),
            caller.requests
        ));
    }
    lines.join("\n")
}

/// Additive offline status envelope with the evaluated estimate and dimensional evidence.
#[derive(Debug, Serialize)]
pub struct EvaluatedCacheStatus {
    /// Existing counters and dataset provenance, with unchanged meanings.
    #[serde(flatten)]
    pub status: CacheStatus,
    /// Explanation for a conservative 10,000-unit GraphQL request estimate of an operator call.
    pub decision: crate::quota::QuotaDecision,
    /// Deciding gate and its numbers for operator calls, then for background calls.
    pub admission: Vec<ClassAdmission>,
}

/// Reads cache status and evaluates a labeled request without credentials or network.
#[implements("FR-032-AC-14")]
pub fn read_status_with_decision(path: &Path) -> Result<EvaluatedCacheStatus, Error> {
    let status = read_status(path)?;
    let gate = QuotaGate::open(
        path,
        &QuotaConfig::from_config(crate::settings::load()?.as_ref())?,
    )?;
    let operator = gate.admission(crate::quota::UNKNOWN_COMPLEXITY, RequestClass::Operator)?;
    let background = gate.admission(crate::quota::UNKNOWN_COMPLEXITY, RequestClass::Background)?;
    Ok(EvaluatedCacheStatus {
        status,
        decision: operator.decision.clone(),
        admission: vec![operator, background],
    })
}

/// Labeled text equivalent of the evaluated offline JSON envelope.
pub fn render_evaluated_text(status: &EvaluatedCacheStatus) -> String {
    format!(
        "{}\n{}\nquota decision: {}\nendpoint: {} | estimated_complexity: {}\nblockers: {}\nserver evidence: {}\nlocal generation: {} | local window deadline: {}",
        status
            .admission
            .iter()
            .map(|admission| format!("gate: {}", admission.explanation))
            .collect::<Vec<_>>()
            .join("\n"),
        render_text(&status.status),
        status.decision,
        status.decision.endpoint,
        status.decision.estimated_complexity,
        serde_json::to_string(&status.decision.blockers).expect("typed quota blockers serialize"),
        serde_json::to_string(&status.decision.evidence).expect("typed quota evidence serializes"),
        status.decision.local_generation,
        status.decision.local_window_reset_at
    )
}
