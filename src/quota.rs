// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Credential-independent, process-shared admission for every Linear request.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::HeaderMap;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::Serialize;

pub use crate::quota_admission::{ClassAdmission, DimensionGate, RequestClass};
pub use crate::quota_decision::{QuotaBlocker, QuotaDecision, QuotaDimension, QuotaState};
use ix_trace_rs::implements;
use serde_json::Value;

use crate::{Deadline, Error};

/// Conservative charge when the transport cannot estimate a query's complexity.
pub const UNKNOWN_COMPLEXITY: u64 = 10_000;

/// Caller command recorded when a library uses the gate without naming a command.
pub(crate) const UNATTRIBUTED: &str = "unattributed";

/// Non-secret identity for one admitted tracker request.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RequestCaller {
    /// Short command family, such as `lead.recover` or `flow.watch`.
    pub command: String,
    /// Registered program, when the command names one.
    pub program: Option<String>,
    /// Full lane address, when the command names one.
    pub lane: Option<String>,
}

/// Pin the already parsed CLI leaf for all worker threads before dispatch.
#[doc(hidden)]
pub fn install_command(matches: &clap::ArgMatches) {
    crate::source::operation::install(matches);
}

impl RequestCaller {
    /// Builds a conservative caller identity from the command line and, for what it leaves out,
    /// the environment.
    pub fn from_process() -> Self {
        let args = std::env::args().skip(1).collect::<Vec<_>>();
        Self::from_args(&args, |name| std::env::var(name).ok())
    }

    /// The program and lane are for attribution only: the command alone decides the class.
    #[implements("FR-031-AC-10")]
    fn from_args(args: &[String], variable: impl Fn(&str) -> Option<String>) -> Self {
        let named = |flag: &str, fallback: &str| {
            let prefix = format!("{flag}=");
            args.iter()
                .enumerate()
                .find_map(|(index, arg)| {
                    if arg == flag {
                        args.get(index + 1).cloned()
                    } else {
                        arg.strip_prefix(&prefix).map(str::to_owned)
                    }
                })
                .or_else(|| variable(fallback))
                .filter(|value| safe_label(value))
        };
        Self {
            command: process_command_label(args, variable("IX_BOARD_REQUEST_CALLER")),
            program: named("--program", "IX_BOARD_REQUEST_PROGRAM"),
            lane: named("--lane", "IX_BOARD_REQUEST_LANE"),
        }
    }
}

fn process_command_label(args: &[String], override_label: Option<String>) -> String {
    override_label
        .filter(|label| safe_label(label))
        .unwrap_or_else(|| command_label(args))
}

/// One caller's admitted GraphQL requests in the last rolling hour.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct RequestCallerCount {
    /// Command family.
    pub command: String,
    /// Program, when present.
    pub program: Option<String>,
    /// Lane, when present.
    pub lane: Option<String>,
    /// Number of requests admitted for the caller.
    pub requests: u64,
    /// Class that decides which share the caller may use.
    pub class: RequestClass,
}

const REQUEST_CALLER_RETENTION_MS: i64 = 48 * 60 * 60 * 1000;

pub(crate) fn safe_label(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 160
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:/".contains(&byte))
}

pub(crate) fn command_label(args: &[String]) -> String {
    let roots = [
        "lead",
        "coordinator",
        "flow",
        "cadence",
        "scope",
        "program",
        "cache",
        "plan",
        "review",
        "fleet",
        "automation",
        "factory",
        "retro",
        "schedule",
        "failures",
        "hygiene",
        "host",
        "build",
        "drift",
        "orphans",
        "chain",
        "reconcile",
        "next",
        "project-chunk",
        "search",
        "issues",
        "problem",
        "project",
        "roadmap",
        "logjam",
        "skills",
        "agents",
        "auth",
    ];
    let Some(index) = args.iter().position(|arg| roots.contains(&arg.as_str())) else {
        return "other".to_owned();
    };
    let root = &args[index];
    let subcommand = command_subcommands(root).and_then(|allowed| {
        let mut skip_value = false;
        args.iter().skip(index + 1).find_map(|arg| {
            if skip_value {
                skip_value = false;
                return None;
            }
            if command_option_takes_value(arg) {
                skip_value = true;
                return None;
            }
            if arg.starts_with('-') {
                return None;
            }
            allowed.contains(&arg.as_str()).then_some(arg.as_str())
        })
    });
    if root == "coordinator"
        && subcommand == Some("hook")
        && args.iter().any(|arg| arg == "--refresh")
    {
        return "coordinator.hook.refresh".to_owned();
    }
    if root == "cadence" && subcommand == Some("run") {
        let job = args
            .get(index + 2)
            .filter(|arg| !arg.starts_with('-'))
            .filter(|job| safe_label(job))
            .map_or("unknown", String::as_str);
        return format!("cadence.run.{job}");
    }
    match subcommand {
        Some(subcommand) => format!("{root}.{subcommand}"),
        None => root.clone(),
    }
}

fn command_option_takes_value(arg: &str) -> bool {
    !arg.contains('=')
        && matches!(
            arg,
            "--program"
                | "--lane"
                | "--revision"
                | "--change-pack"
                | "--batch-pack"
                | "--landing-pack"
                | "--merged-within"
                | "--fsl"
                | "--diagnostics-format"
                | "--color"
        )
}

fn command_subcommands(root: &str) -> Option<&'static [&'static str]> {
    match root {
        "lead" => Some(&["list", "check", "recover", "events", "stop", "case-adopt"]),
        "review" => Some(&["merge-ready", "post", "gate", "stats", "approval"]),
        "flow" => Some(&["check", "replay", "round", "metrics", "ticket-report"]),
        "schedule" => Some(&["due"]),
        "plan" => Some(&[
            "show",
            "restore-history",
            "build-state",
            "queue",
            "next",
            "add",
            "batch",
            "landing",
            "order",
            "assign",
            "move",
            "reconcile",
            "reconcile-many",
            "hold",
            "release",
            "controller",
            "eject",
            "radius",
        ]),
        "factory" => Some(&["ingest", "log", "replay", "advance", "view", "forecast"]),
        "coordinator" => Some(&["check", "hook", "retry"]),
        "cache" => Some(&["status", "requests"]),
        "auth" => Some(&["login", "status", "logout"]),
        "fleet" => Some(&["tick", "assign", "cycle", "status", "capacity"]),
        "cadence" => Some(&["due", "run"]),
        "hygiene" => Some(&["check", "clean"]),
        "host" => Some(&["check"]),
        "build" => Some(&["status"]),
        "retro" => Some(&["snapshot", "delta"]),
        "project" => Some(&["set-status", "set-priority"]),
        "scope" => Some(&[
            "set", "resolve", "show", "clear", "status", "plan", "hygiene",
        ]),
        "program" => Some(&["list", "show", "create", "set", "delete", "check"]),
        "skills" => Some(&["check"]),
        _ => None,
    }
}

// Only observations of overlapping requests coexist, so live rows normally stay near the
// number of concurrent calls. A database written by an older client can hold a full window
// of them: 75,000 for the largest documented fallback. Keep a hard ceiling above that;
// reaching it still fails closed.
const OBSERVATION_CAPACITY: u64 = 131_072;

/// Linear subscription used only when the server has supplied no actual limit.
#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanTier {
    /// Free subscription (the conservative default).
    #[default]
    Free,
    /// Basic subscription.
    Basic,
    /// Business subscription.
    Business,
    /// Enterprise subscription.
    Enterprise,
}

/// Authentication class used to select documented fallback capacities.
#[derive(Clone, Copy, Debug, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthMode {
    /// Personal API key.
    #[default]
    ApiKey,
    /// OAuth application.
    OAuth,
}

/// Local allocation of Linear's shared allowance. No credential is stored here.
#[derive(Clone, Debug, Serialize)]
pub struct QuotaConfig {
    /// Subscription fallback multiplier.
    pub tier: PlanTier,
    /// Authentication fallback limits.
    pub auth_mode: AuthMode,
    /// Share of both capacities that forms the local fallback allocation and scales the
    /// reserve, strictly positive and at most one half.
    pub share: f64,
    /// Additional fraction held back from this tool's allocation.
    pub reserve_fraction: f64,
    /// Fraction of the governing pool kept for operator calls, strictly positive and at
    /// most one half. The pool is the server capacity, or the local fallback allocation.
    pub operator_share: f64,
    /// Fallback accounting window in seconds.
    pub window_seconds: u64,
}

impl Default for QuotaConfig {
    fn default() -> Self {
        Self {
            tier: PlanTier::Free,
            auth_mode: AuthMode::ApiKey,
            share: 0.5,
            reserve_fraction: 0.1,
            operator_share: 0.1,
            window_seconds: 3600,
        }
    }
}

impl QuotaConfig {
    /// Reads explicit environment overrides and rejects malformed values.
    pub fn from_env() -> Result<Self, Error> {
        Self::from_config(None)
    }

    /// Resolves optional `[linear]` settings, then explicit environment overrides.
    pub fn from_config(document: Option<&toml::Value>) -> Result<Self, Error> {
        let mut config = Self::default();
        if let Some(linear) = document.and_then(|document| document.get("linear")) {
            let table = linear.as_table().ok_or(Error::InvalidQuotaConfig {
                reason: "linear configuration must be a table",
            })?;
            if let Some(value) = table
                .get("plan_tier")
                .filter(|_| std::env::var_os("IX_BOARD_LINEAR_PLAN_TIER").is_none())
            {
                config.tier = match value.as_str() {
                    Some("free") => PlanTier::Free,
                    Some("basic") => PlanTier::Basic,
                    Some("business") => PlanTier::Business,
                    Some("enterprise") => PlanTier::Enterprise,
                    _ => return invalid("unknown Linear plan tier"),
                };
            }
            if let Some(value) = table
                .get("auth_mode")
                .filter(|_| std::env::var_os("IX_BOARD_LINEAR_AUTH_MODE").is_none())
            {
                config.auth_mode = match value.as_str() {
                    Some("api_key") => AuthMode::ApiKey,
                    Some("oauth") => AuthMode::OAuth,
                    _ => return invalid("unknown Linear authentication mode"),
                };
            }
            for (name, env_name, target) in [
                (
                    "quota_share",
                    "IX_BOARD_LINEAR_QUOTA_SHARE",
                    &mut config.share,
                ),
                (
                    "quota_reserve",
                    "IX_BOARD_LINEAR_QUOTA_RESERVE",
                    &mut config.reserve_fraction,
                ),
                (
                    "quota_operator_share",
                    "IX_BOARD_LINEAR_QUOTA_OPERATOR_SHARE",
                    &mut config.operator_share,
                ),
            ] {
                if let Some(value) = table
                    .get(name)
                    .filter(|_| std::env::var_os(env_name).is_none())
                {
                    *target = value
                        .as_float()
                        .or_else(|| value.as_integer().map(|number| number as f64))
                        .ok_or(Error::InvalidQuotaConfig {
                            reason: "quota shares must be finite numbers",
                        })?;
                }
            }
            if let Some(value) = table
                .get("quota_window_seconds")
                .filter(|_| std::env::var_os("IX_BOARD_LINEAR_QUOTA_WINDOW_SECONDS").is_none())
            {
                config.window_seconds = value
                    .as_integer()
                    .and_then(|number| u64::try_from(number).ok())
                    .ok_or(Error::InvalidQuotaConfig {
                        reason: "quota window must be positive integer seconds",
                    })?;
            }
        }
        if let Some(value) = environment("IX_BOARD_LINEAR_PLAN_TIER")? {
            config.tier = match value.as_str() {
                "free" => PlanTier::Free,
                "basic" => PlanTier::Basic,
                "business" => PlanTier::Business,
                "enterprise" => PlanTier::Enterprise,
                _ => return invalid("unknown Linear plan tier"),
            };
        }
        if let Some(value) = environment("IX_BOARD_LINEAR_AUTH_MODE")? {
            config.auth_mode = match value.as_str() {
                "api_key" => AuthMode::ApiKey,
                "oauth" => AuthMode::OAuth,
                _ => return invalid("unknown Linear authentication mode"),
            };
        }
        for (name, target) in [
            ("IX_BOARD_LINEAR_QUOTA_SHARE", &mut config.share),
            (
                "IX_BOARD_LINEAR_QUOTA_RESERVE",
                &mut config.reserve_fraction,
            ),
            (
                "IX_BOARD_LINEAR_QUOTA_OPERATOR_SHARE",
                &mut config.operator_share,
            ),
        ] {
            if let Some(value) = environment(name)? {
                *target = value.parse().map_err(|_| Error::InvalidQuotaConfig {
                    reason: "quota shares must be finite numbers",
                })?;
            }
        }
        if let Some(value) = environment("IX_BOARD_LINEAR_QUOTA_WINDOW_SECONDS")? {
            config.window_seconds = value.parse().map_err(|_| Error::InvalidQuotaConfig {
                reason: "quota window must be positive integer seconds",
            })?;
        }
        config.validate()?;
        Ok(config)
    }

    /// Checks all caller-controlled settings before storage or network access.
    #[implements("FR-032-AC-14")]
    pub fn validate(&self) -> Result<(), Error> {
        if !self.share.is_finite() || self.share <= 0.0 || self.share > 0.5 {
            return invalid("quota share must be finite and satisfy 0 < share <= 0.5");
        }
        if !self.reserve_fraction.is_finite()
            || self.reserve_fraction < 0.0
            || self.reserve_fraction >= 1.0
        {
            return invalid("quota reserve must be finite and satisfy 0 <= reserve < 1");
        }
        if !self.operator_share.is_finite()
            || self.operator_share <= 0.0
            || self.operator_share > 0.5
        {
            return invalid("quota operator share must be finite and satisfy 0 < share <= 0.5");
        }
        if self.window_seconds == 0 || self.window_seconds > 31_536_000 {
            return invalid("quota window must be between 1 second and 1 year");
        }
        Ok(())
    }

    /// Documented hourly fallback request and complexity limits before allocation.
    pub fn fallback_limits(&self) -> (u64, u64) {
        let multiplier = match self.tier {
            PlanTier::Free | PlanTier::Basic => 1,
            PlanTier::Business => 2,
            PlanTier::Enterprise => 5,
        };
        let (requests, complexity) = match self.auth_mode {
            AuthMode::ApiKey => (2500, 3_000_000),
            AuthMode::OAuth => (5000, 2_000_000),
        };
        (requests * multiplier, complexity * multiplier)
    }

    fn allocate(&self, capacity: u64) -> u64 {
        // Capacities are bounded to exact f64 integers at the untrusted header boundary.
        (capacity as f64 * self.share * (1.0 - self.reserve_fraction)).floor() as u64
    }

    fn reserved_headroom(&self, capacity: u64) -> u64 {
        (capacity as f64 * self.share * self.reserve_fraction).ceil() as u64
    }

    /// Fallback accounting window in milliseconds.
    fn window_millis(&self) -> i64 {
        i64::try_from(self.window_seconds)
            .unwrap_or(i64::MAX / 1000)
            .saturating_mul(1000)
    }

    /// Part of a pool a call of this class must leave for operator calls.
    fn kept_for_operators(&self, pool: u64, class: RequestClass) -> u64 {
        match class {
            RequestClass::Operator => 0,
            // Pools are server capacities or allocations of them, exact in f64.
            RequestClass::Background => (pool as f64 * self.operator_share).floor() as u64,
        }
    }
}

fn environment(name: &str) -> Result<Option<String>, Error> {
    match std::env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => invalid("quota setting is not Unicode"),
    }
}

fn invalid<T>(reason: &'static str) -> Result<T, Error> {
    Err(Error::InvalidQuotaConfig { reason })
}

/// Millisecond Unix clock, injectable without changing production admission behavior.
pub trait QuotaClock: Send + Sync {
    /// Current Unix time in milliseconds.
    fn now_epoch_millis(&self) -> i64;
}

/// Production clock for persisted absolute retry and reset deadlines.
pub struct SystemQuotaClock;

impl QuotaClock for SystemQuotaClock {
    fn now_epoch_millis(&self) -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |now| i64::try_from(now.as_millis()).unwrap_or(i64::MAX))
    }
}

/// Persisted state visible without credential resolution or a Linear request.
#[derive(Clone, Debug, Serialize)]
pub struct QuotaStatus {
    /// Active actual-server cooldown, Unix milliseconds; absent when inactive.
    pub rate_limit_until: Option<i64>,
    /// Current locally allocated request capacity.
    pub request_budget: u64,
    /// Current locally allocated complexity capacity.
    pub complexity_budget: u64,
    /// Attempts admitted during the current request window.
    pub requests_used: u64,
    /// Conservative complexity charged during the current complexity window.
    pub complexity_used: u64,
    /// Request accounting reset, Unix milliseconds.
    pub request_reset_at: i64,
    /// Complexity accounting reset, Unix milliseconds.
    pub complexity_reset_at: i64,
    /// Fixed local accounting generation, independent of rolling server reset headers.
    pub local_generation: i64,
    /// Fixed local accounting window deadline, Unix milliseconds.
    pub local_window_reset_at: i64,
}

/// One durable, single-use attempted-request charge. Dropping it keeps the estimate.
/// Only the gate can construct this token; completion consumes it by value.
#[derive(Debug)]
pub struct Reservation {
    id: i64,
    generation: i64,
    estimated_cost: u64,
    database_identity: String,
    server_complexity_generation: i64,
    /// Time of the reservation, which orders its response against other observations.
    reserved_at: i64,
}

impl Reservation {
    // Bind all accounting inputs without retaining provider response bodies.
    fn result_identity(
        &self,
        status: u16,
        headers: &HeaderMap,
        graphql: Option<&Value>,
    ) -> Result<(i64, String), Error> {
        use sha2::{Digest, Sha256};
        let evidence: std::collections::BTreeMap<_, Vec<_>> = headers
            .keys()
            .filter(|name| {
                name.as_str().starts_with("x-ratelimit-")
                    || matches!(name.as_str(), "retry-after" | "x-complexity")
            })
            .map(|name| {
                (
                    name.as_str(),
                    headers.get_all(name).iter().map(|v| v.as_bytes()).collect(),
                )
            })
            .collect();
        let bytes = serde_json::to_vec(&(
            &self.database_identity,
            self.id,
            self.generation,
            self.server_complexity_generation,
            self.reserved_at,
            self.estimated_cost,
            status,
            evidence,
            graphql,
        ))
        .map_err(Error::CacheEncode)?;
        Ok((self.id, format!("{:x}", Sha256::digest(bytes))))
    }
}

/// One observation of Linear's leaky bucket, which refills by its capacity every window.
#[derive(Clone, Copy)]
struct Refill {
    /// Zero when unknown: such an observation gets no refill.
    capacity: u64,
    window: i64,
    remaining: i64,
    observed_at: i64,
    expires_at: i64,
}

impl Refill {
    /// Observed remaining plus the refill since then, never raised above the capacity.
    #[implements("FR-032-AC-15")]
    fn credited(&self, now: i64) -> i64 {
        let elapsed = i128::from(now.saturating_sub(self.observed_at).max(0));
        let refill = i128::from(self.capacity) * elapsed / i128::from(self.window.max(1));
        let refilled = (i128::from(self.remaining) + refill).min(i128::from(self.capacity));
        i64::try_from(refilled)
            .unwrap_or(i64::MAX)
            .max(self.remaining)
    }

    /// First time the credited remaining covers `threshold` and `charge`; the expiry when
    /// the refill cannot reach that below the capacity.
    #[implements("FR-032-AC-15")]
    fn covers_at(&self, threshold: u64, charge: i64) -> i64 {
        let target = i128::from(threshold) + i128::from(charge);
        if target > i128::from(self.capacity) {
            return self.expires_at;
        }
        let missing = (target - i128::from(self.remaining)).max(0);
        let capacity = i128::from(self.capacity.max(1));
        let wait = (missing * i128::from(self.window.max(1)) + capacity - 1) / capacity;
        i64::try_from(i128::from(self.observed_at) + wait)
            .unwrap_or(i64::MAX)
            .min(self.expires_at)
    }
}

/// Refill rate behind a credited observation, for status text.
fn refill_per_minute(evidence: &QuotaBlocker, fallback_window: i64) -> u64 {
    let (Some(capacity), Some(observed), Some(expiry)) =
        (evidence.capacity, evidence.observed_at, evidence.deadline)
    else {
        return 0;
    };
    if observed == 0 {
        return 0;
    }
    let window = if evidence.paired_reset {
        expiry.saturating_sub(observed)
    } else {
        fallback_window
    };
    u64::try_from(i128::from(capacity) * 60_000 / i128::from(window.max(1))).unwrap_or(u64::MAX)
}

/// Local accounting of one dimension, used when no live server observation governs it.
struct LocalDimension {
    dimension: QuotaDimension,
    /// Absent when the server never reported a limit for an endpoint.
    capacity: Option<u64>,
    allocation: u64,
    used: u64,
    estimate: u64,
}

/// Shared quota singleton in the snapshot database, independent of snapshot versions.
pub struct QuotaGate {
    path: PathBuf,
    config: QuotaConfig,
    clock: Arc<dyn QuotaClock>,
}

impl QuotaGate {
    /// Opens shared quota storage. Credentials never participate in its identity.
    pub fn open(path: &Path, config: &QuotaConfig) -> Result<Self, Error> {
        Self::open_within(path, config, None)
    }

    /// Opens storage with SQLite waits bounded by the current read's deadline.
    pub fn open_within(
        path: &Path,
        config: &QuotaConfig,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<Self, Error> {
        Self::initialize(path, config, Arc::new(SystemQuotaClock), deadline)
    }

    /// Opens storage with an explicitly supplied clock for deterministic fixtures.
    pub fn open_with_clock(
        path: &Path,
        config: &QuotaConfig,
        clock: Arc<dyn QuotaClock>,
    ) -> Result<Self, Error> {
        Self::initialize(path, config, clock, None)
    }

    fn initialize(
        path: &Path,
        config: &QuotaConfig,
        clock: Arc<dyn QuotaClock>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<Self, Error> {
        config.validate()?;
        let gate = Self {
            path: path.to_owned(),
            config: config.clone(),
            clock,
        };
        let connection = gate.connection(deadline)?;
        let initialized = connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS linear_shared_quota (
                singleton INTEGER PRIMARY KEY CHECK(singleton = 1),
                cooldown INTEGER NOT NULL DEFAULT 0,
                requests INTEGER NOT NULL DEFAULT 0,
                complexity INTEGER NOT NULL DEFAULT 0,
                request_reset INTEGER NOT NULL DEFAULT 0,
                complexity_reset INTEGER NOT NULL DEFAULT 0,
                request_limit INTEGER,
                complexity_limit INTEGER,
                request_remaining INTEGER,
                complexity_remaining INTEGER,
                endpoint_until INTEGER NOT NULL DEFAULT 0,
                request_budget INTEGER,
                complexity_budget INTEGER,
                endpoint_limit INTEGER,
                endpoint_remaining INTEGER,
                endpoint_reset INTEGER NOT NULL DEFAULT 0,
                endpoint_used INTEGER NOT NULL DEFAULT 0
            );
            INSERT OR IGNORE INTO linear_shared_quota(singleton) VALUES(1);",
            )
            .map_err(Error::Cache);
        if let Some(deadline) = deadline {
            deadline.remaining()?;
        }
        initialized?;
        // Quota storage evolves independently of snapshot cache versions. Older
        // quota tables retain their active cooldown and conservative counters.
        gate.transaction(deadline, |transaction| {
            let mut statement = transaction
                .prepare("PRAGMA table_info(linear_shared_quota)")
                .map_err(Error::Cache)?;
            let names = statement
                .query_map([], |row| row.get::<_, String>(1))
                .map_err(Error::Cache)?
                .collect::<Result<Vec<_>, _>>()
                .map_err(Error::Cache)?;
            drop(statement);
            for (name, definition) in [
                ("endpoint_limit", "INTEGER"),
                ("endpoint_remaining", "INTEGER"),
                ("endpoint_reset", "INTEGER NOT NULL DEFAULT 0"),
                ("endpoint_used", "INTEGER NOT NULL DEFAULT 0"),
                ("database_identity", "TEXT"),
                ("local_generation", "INTEGER NOT NULL DEFAULT 0"),
                ("local_reset", "INTEGER"),
                ("server_complexity_generation", "INTEGER NOT NULL DEFAULT 0"),
                ("server_complexity_debt", "INTEGER NOT NULL DEFAULT 0"),
                ("paired_evidence", "INTEGER NOT NULL DEFAULT 0"),
                ("paired_writer", "INTEGER NOT NULL DEFAULT 0"),
                ("last_clock", "INTEGER NOT NULL DEFAULT 0"),
                ("evidence_error_until", "INTEGER NOT NULL DEFAULT 0"),
            ] {
                if !names.iter().any(|existing| existing == name) {
                    transaction
                        .execute_batch(&format!(
                            "ALTER TABLE linear_shared_quota ADD COLUMN {name} {definition}"
                        ))
                        .map_err(Error::Cache)?;
                }
            }
            // The first migration adds the guard inside this transaction; later
            // opens already enter through the same guarded transaction boundary.
            transaction.execute("UPDATE linear_shared_quota SET paired_writer=1 WHERE singleton=1",[]).map_err(Error::Cache)?;
            let window = gate.config.window_millis();
            let reset = gate.clock.now_epoch_millis().saturating_add(window);
            transaction
                .execute(
                    "UPDATE linear_shared_quota SET
                database_identity=COALESCE(database_identity,lower(hex(randomblob(16)))),
                local_reset=COALESCE(local_reset,CASE WHEN MAX(request_reset,complexity_reset)>0
                    THEN MAX(request_reset,complexity_reset) ELSE ?1 END) WHERE singleton=1",
                    [reset],
                )
                .map_err(Error::Cache)?;
            transaction
                .execute_batch(
                    "CREATE TABLE IF NOT EXISTS linear_quota_reservations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                generation INTEGER NOT NULL,
                estimate INTEGER NOT NULL,
                server_complexity_generation INTEGER NOT NULL
            );",
                )
                .map_err(Error::Cache)?;
            let owned:bool=transaction.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('linear_quota_reservations') WHERE name='paired_owner')",[],|row|row.get(0)).map_err(Error::Cache)?;
            if !owned {
                // Existing tokens belong to a pre-fence writer, whose late response
                // cannot publish cooldown/actual cost after the fence is installed.
                transaction.execute_batch("ALTER TABLE linear_quota_reservations ADD COLUMN paired_owner INTEGER NOT NULL DEFAULT 0").map_err(Error::Cache)?;
            }
            let timed: bool = transaction.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('linear_quota_reservations') WHERE name='reserved_at')",[],|row|row.get(0)).map_err(Error::Cache)?;
            if !timed {
                transaction.execute_batch("ALTER TABLE linear_quota_reservations ADD COLUMN reserved_at INTEGER NOT NULL DEFAULT 0").map_err(Error::Cache)?;
            }
            transaction.execute_batch("CREATE TABLE IF NOT EXISTS linear_quota_observations (
                id INTEGER PRIMARY KEY AUTOINCREMENT, dimension TEXT NOT NULL,
                remaining INTEGER NOT NULL, charge INTEGER NOT NULL DEFAULT 0,
                observed_at INTEGER NOT NULL, expires_at INTEGER NOT NULL,
                provenance TEXT NOT NULL, paired_reset INTEGER NOT NULL, capacity INTEGER
            );").map_err(Error::Cache)?;
            transaction.execute_batch("CREATE INDEX IF NOT EXISTS quota_observation_expiry ON linear_quota_observations(expires_at);
                CREATE INDEX IF NOT EXISTS quota_observation_remaining ON linear_quota_observations(dimension,remaining);").map_err(Error::Cache)?;
            transaction.execute_batch("CREATE TABLE IF NOT EXISTS linear_request_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                occurred_at INTEGER NOT NULL,
                command TEXT NOT NULL,
                program TEXT,
                lane TEXT
            );
            CREATE INDEX IF NOT EXISTS linear_request_events_time ON linear_request_events(occurred_at);").map_err(Error::Cache)?;
            crate::request_runs::migrate(transaction)?;
            let migrated: bool = transaction.query_row("SELECT paired_evidence FROM linear_shared_quota WHERE singleton=1", [], |row| row.get(0)).map_err(Error::Cache)?;
            if !migrated {
                for (dimension, remaining, reset, limit) in [
                    ("requests", "request_remaining", "request_reset", "request_limit"),
                    ("complexity", "complexity_remaining", "complexity_reset", "complexity_limit"),
                    ("endpoint_requests", "endpoint_remaining", "endpoint_reset", "endpoint_limit"),
                ] {
                    let (left, expiry): (Option<i64>, i64) = transaction.query_row(&format!("SELECT {remaining},{reset} FROM linear_shared_quota WHERE singleton=1"), [], |row| Ok((row.get(0)?,row.get(1)?))).map_err(Error::Cache)?;
                    let capacity: Option<i64> = transaction.query_row(&format!("SELECT {limit} FROM linear_shared_quota WHERE singleton=1"), [], |row|row.get(0)).map_err(Error::Cache)?;
                    if let Some(left) = left {
                        if left < 0 || expiry <= 0 {
                            transaction.execute("UPDATE linear_shared_quota SET evidence_error_until=-1 WHERE singleton=1", []).map_err(Error::Cache)?;
                        } else {
                            transaction.execute("INSERT INTO linear_quota_observations(dimension,remaining,charge,observed_at,expires_at,provenance,paired_reset,capacity) VALUES(?1,?2,CASE WHEN ?1='complexity' THEN (SELECT server_complexity_debt FROM linear_shared_quota WHERE singleton=1)+(SELECT COALESCE(SUM(estimate),0) FROM linear_quota_reservations) ELSE 0 END,0,?3,'legacy',0,?4)",params![dimension,left,expiry,capacity]).map_err(Error::Cache)?;
                        }
                    }
                }
                transaction.execute("UPDATE linear_shared_quota SET paired_evidence=1 WHERE singleton=1", []).map_err(Error::Cache)?;
            }
            Self::install_writer_fence(transaction)?;
            Ok(())
        })?;
        Ok(gate)
    }

    fn install_writer_fence(connection: &Connection) -> Result<(), Error> {
        // An old writer cannot establish paired observation/charge ownership.
        // Fence its transaction before send or settlement, rather than infer
        // provenance from its lossy remaining/reset projection. The guard is
        // private to a write transaction and is always zero in committed state.
        let message = "ix-board quota writer upgrade required; rebuild ix-board clients";
        connection
            .execute_batch(&format!(
                "CREATE TRIGGER IF NOT EXISTS linear_quota_require_paired_update
            BEFORE UPDATE ON linear_shared_quota WHEN OLD.paired_writer=0 AND NEW.paired_writer=0
            BEGIN SELECT RAISE(ABORT,'{message}'); END;
            CREATE TRIGGER IF NOT EXISTS linear_quota_require_paired_delete
            BEFORE DELETE ON linear_shared_quota WHEN OLD.paired_writer=0
            BEGIN SELECT RAISE(ABORT,'{message}'); END;"
            ))
            .map_err(Error::Cache)?;
        for (name, operation) in [
            ("insert", "INSERT"),
            ("update", "UPDATE"),
            ("delete", "DELETE"),
        ] {
            connection
                .execute_batch(&format!(
                    "CREATE TRIGGER IF NOT EXISTS linear_quota_require_paired_reservation_{name}
                BEFORE {operation} ON linear_quota_reservations
                WHEN (SELECT paired_writer FROM linear_shared_quota WHERE singleton=1)=0
                BEGIN SELECT RAISE(ABORT,'{message}'); END;"
                ))
                .map_err(Error::Cache)?;
        }
        Ok(())
    }

    fn connection(&self, deadline: Option<&Deadline<'_>>) -> Result<Connection, Error> {
        let timeout = match deadline {
            Some(deadline) => deadline.remaining()?.min(Duration::from_secs(5)),
            None => Duration::from_secs(5),
        };
        let connection = Connection::open(&self.path).map_err(Error::Cache)?;
        connection.busy_timeout(timeout).map_err(Error::Cache)?;
        Ok(connection)
    }

    pub(crate) fn transaction<T>(
        &self,
        deadline: Option<&Deadline<'_>>,
        operation: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let mut connection = self.connection(deadline)?;
        let result = (|| {
            let transaction = connection
                .transaction_with_behavior(TransactionBehavior::Immediate)
                .map_err(Error::Cache)?;
            if let Some(deadline) = deadline {
                deadline.remaining()?;
            }
            let guarded:bool=transaction.query_row("SELECT EXISTS(SELECT 1 FROM pragma_table_info('linear_shared_quota') WHERE name='paired_writer')",[],|row|row.get(0)).map_err(Error::Cache)?;
            if guarded {
                transaction
                    .execute(
                        "UPDATE linear_shared_quota SET paired_writer=1 WHERE singleton=1",
                        [],
                    )
                    .map_err(Error::Cache)?;
            }
            let value = operation(&transaction)?;
            transaction
                .execute(
                    "UPDATE linear_shared_quota SET paired_writer=0 WHERE singleton=1",
                    [],
                )
                .map_err(Error::Cache)?;
            if let Some(deadline) = deadline {
                deadline.remaining()?;
            }
            transaction.commit().map_err(Error::Cache)?;
            Ok(value)
        })();
        if let Some(deadline) = deadline {
            deadline.remaining()?;
        }
        result
    }

    pub(crate) fn effective_now(&self, connection: &Connection) -> Result<i64, Error> {
        connection
            .execute(
                "UPDATE linear_shared_quota SET last_clock=MAX(last_clock,?1) WHERE singleton=1",
                [self.clock.now_epoch_millis()],
            )
            .map_err(Error::Cache)?;
        connection
            .query_row(
                "SELECT last_clock FROM linear_shared_quota WHERE singleton=1",
                [],
                |row| row.get(0),
            )
            .map_err(Error::Cache)
    }

    fn advance(&self, connection: &Connection, now: i64) -> Result<(), Error> {
        let window = self.config.window_millis();
        let Some(reset) = now.checked_add(window) else {
            connection
                .execute(
                    "UPDATE linear_shared_quota SET evidence_error_until=-1 WHERE singleton=1",
                    [],
                )
                .map_err(Error::Cache)?;
            return Ok(());
        };
        connection.execute(
            "UPDATE linear_shared_quota SET
                requests = CASE WHEN local_reset <= ?1 THEN 0 ELSE requests END,
                complexity = CASE WHEN local_reset <= ?1 THEN 0 ELSE complexity END,
                request_remaining = CASE WHEN request_reset <= ?1 THEN NULL ELSE request_remaining END,
                complexity_remaining = CASE WHEN complexity_reset <= ?1 THEN NULL ELSE complexity_remaining END,
                request_budget = CASE WHEN local_reset <= ?1 THEN NULL ELSE request_budget END,
                complexity_budget = CASE WHEN local_reset <= ?1 THEN NULL ELSE complexity_budget END,
                local_generation=local_generation+CASE WHEN local_reset<=?1 THEN ((?1-local_reset)/?3)+1 ELSE 0 END,
                local_reset=CASE WHEN local_reset<=?1 THEN local_reset+(((?1-local_reset)/?3)+1)*?3 ELSE local_reset END,
                server_complexity_generation=server_complexity_generation+CASE WHEN complexity_reset<=?1 THEN 1 ELSE 0 END,
                endpoint_used = CASE WHEN local_reset <= ?1 THEN 0 ELSE endpoint_used END,
                endpoint_remaining = CASE WHEN endpoint_reset <= ?1 THEN NULL ELSE endpoint_remaining END,
                endpoint_reset = CASE WHEN endpoint_reset <= ?1 THEN ?2 ELSE endpoint_reset END,
                request_reset = CASE WHEN request_reset <= ?1 THEN ?2 ELSE request_reset END,
                complexity_reset = CASE WHEN complexity_reset <= ?1 THEN ?2 ELSE complexity_reset END
             WHERE singleton = 1",
            params![now, reset, window],
        ).map_err(Error::Cache)?;
        connection
            .execute(
                "DELETE FROM linear_quota_observations WHERE expires_at<=?1",
                [now],
            )
            .map_err(Error::Cache)?;
        crate::source::attempt::recover_ended(connection, now)?;
        self.retire_unanswered(connection, now, window)?;
        self.project_observations(connection)?;
        Ok(())
    }

    /// Stops charging reservations that got no answer for a whole quota window. Every live
    /// observation includes every pending reservation, so each gives the charge back once.
    #[implements("FR-032-AC-16")]
    fn retire_unanswered(
        &self,
        connection: &Connection,
        now: i64,
        window: i64,
    ) -> Result<(), Error> {
        // A client without the reserved_at column leaves 0; two generations back is at
        // least one whole window ago.
        const RETIRED: &str = "paired_owner=1 AND CASE WHEN reserved_at>0 THEN ?1-reserved_at>?2
            ELSE generation<(SELECT local_generation FROM linear_shared_quota WHERE singleton=1)-1 END
            AND NOT EXISTS(SELECT 1 FROM source_attempts a WHERE a.reservation=linear_quota_reservations.id
                AND (a.dispatched IS NULL OR a.settled IS NULL))";
        // Terminal uncertainty has no actual cost. Seal the original before
        // removing its old-window liability. A late reply cannot reprice it.
        let mut query=connection.prepare("SELECT a.attempt FROM source_attempts a JOIN linear_quota_reservations q
            ON q.id=a.reservation AND q.generation=a.generation AND q.estimate=a.estimate AND q.paired_owner=1
            WHERE a.dispatched IS NOT NULL AND a.settled IS NULL AND a.expired IS NULL
            AND q.reserved_at>0 AND ?1-q.reserved_at>?2 AND EXISTS
            (SELECT 1 FROM source_attempt_events e WHERE e.attempt=a.attempt AND kind='E224')").map_err(Error::Cache)?;
        let expired = query
            .query_map([now, window], |r| r.get::<_, String>(0))
            .and_then(Iterator::collect::<Result<Vec<_>, _>>)
            .map_err(Error::Cache)?;
        drop(query);
        for key in expired {
            if crate::source::attempt::external_liability(connection, &key)? {
                continue;
            }
            connection
                .execute(
                    "UPDATE source_attempts SET settled=?2 WHERE attempt=?1 AND settled IS NULL",
                    params![key, now],
                )
                .map_err(Error::Cache)?;
            connection
                .execute(
                    "INSERT INTO source_attempt_events VALUES (?1,'E234',?2)",
                    params![key, now],
                )
                .map_err(Error::Cache)?;
        }
        let (count, cost): (i64, i64) = connection
            .query_row(
                &format!("SELECT COUNT(*),COALESCE(SUM(estimate),0) FROM linear_quota_reservations WHERE {RETIRED}"),
                [now, window],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(Error::Cache)?;
        if count == 0 {
            return Ok(());
        }
        connection
            .execute(
                "UPDATE linear_quota_observations SET charge=MAX(0,charge-CASE WHEN dimension='complexity' THEN ?1 ELSE ?2 END)",
                [cost, count],
            )
            .map_err(Error::Cache)?;
        connection
            .execute(
                &format!("DELETE FROM linear_quota_reservations WHERE {RETIRED}"),
                [now, window],
            )
            .map_err(Error::Cache)?;
        Ok(())
    }

    fn project_observations(&self, connection: &Connection) -> Result<(), Error> {
        connection.execute("UPDATE linear_shared_quota SET
            request_remaining=(SELECT MIN(remaining) FROM linear_quota_observations WHERE dimension='requests'),
            complexity_remaining=(SELECT MIN(remaining) FROM linear_quota_observations WHERE dimension='complexity'),
            endpoint_remaining=(SELECT MIN(remaining) FROM linear_quota_observations WHERE dimension='endpoint_requests') WHERE singleton=1", []).map_err(Error::Cache)?;
        Ok(())
    }

    fn read(&self, connection: &Connection) -> Result<QuotaStatus, Error> {
        let (fallback_requests, fallback_complexity) = self.config.fallback_limits();
        connection
            .query_row(
                "SELECT cooldown, requests, complexity, local_reset, local_reset,
                    request_limit, complexity_limit, request_budget, complexity_budget,local_generation,last_clock
             FROM linear_shared_quota WHERE singleton = 1",
                [],
                |row| {
                    let cooldown: i64 = row.get(0)?;
                    let requests: Option<u64> = row.get(5)?;
                    let complexity: Option<u64> = row.get(6)?;
                    let request_budget =
                        self.config.allocate(requests.unwrap_or(fallback_requests));
                    let complexity_budget = self
                        .config
                        .allocate(complexity.unwrap_or(fallback_complexity));
                    Ok(QuotaStatus {
                        rate_limit_until: (cooldown > row.get::<_,i64>(10)?).then_some(cooldown),
                        requests_used: row.get(1)?,
                        complexity_used: row.get(2)?,
                        request_reset_at: row.get(3)?,
                        complexity_reset_at: row.get(4)?,
                        local_generation: row.get(9)?,
                        local_window_reset_at: row.get(3)?,
                        request_budget: row
                            .get::<_, Option<u64>>(7)?
                            .map_or(request_budget, |old| old.min(request_budget)),
                        complexity_budget: row
                            .get::<_, Option<u64>>(8)?
                            .map_or(complexity_budget, |old| old.min(complexity_budget)),
                    })
                },
            )
            .map_err(Error::Cache)
    }

    /// Atomically reserves one attempted request and a nonzero complexity charge.
    /// No SQLite transaction remains open while the caller performs network I/O.
    pub fn reserve(
        &self,
        estimated_cost: u64,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<Reservation, Error> {
        self.reserve_evaluated(estimated_cost, deadline)
            .map_err(|error| {
                let Error::QuotaAdmissionRefused { decision } = error else {
                    return error;
                };
                let retry_after = decision
                    .next_reevaluation_at
                    .map_or(Duration::ZERO, |until| {
                        ceil_delay(until, decision.evaluated_at)
                    });
                match decision.state {
                    QuotaState::ServerBackoff => {
                        Error::QuotaAdmissionRefused { decision }.legacy_rate_limit()
                    }
                    QuotaState::LocalWindowHeld
                    | QuotaState::ServerReserveHeld
                    | QuotaState::OperatorShareHeld => {
                        Error::LinearLocalBudgetExhausted { retry_after }
                    }
                    QuotaState::RequestRejected => Error::LinearQueryComplexityExceeded {
                        cost: decision.estimated_complexity,
                        limit: UNKNOWN_COMPLEXITY,
                    },
                    QuotaState::Available | QuotaState::EvidenceUnavailable => {
                        Error::QuotaAdmissionRefused { decision }
                    }
                }
            })
    }

    /// Atomically evaluates and reserves, retaining the exact refusal for SDK consumers.
    /// A direct library call names no command and is admitted as an operator call.
    pub fn reserve_evaluated(
        &self,
        estimated_cost: u64,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<Reservation, Error> {
        self.reserve_evaluated_for(
            estimated_cost,
            &RequestCaller {
                command: UNATTRIBUTED.to_owned(),
                program: None,
                lane: None,
            },
            crate::request_runs::RequestLabel::of("", false),
            deadline,
        )
    }

    /// Atomically reserves an attempted request and records its non-secret command identity.
    #[implements("FR-032-AC-11", "FR-032-AC-12", "FR-032-AC-13")]
    pub(crate) fn reserve_evaluated_for(
        &self,
        estimated_cost: u64,
        caller: &RequestCaller,
        label: crate::request_runs::RequestLabel<'_>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<Reservation, Error> {
        self.reserve_attempt(estimated_cost, caller, label, deadline, None)
    }

    #[implements("FR-031-AC-8", "FR-076-AC-30")]
    pub(crate) fn reserve_attempt(
        &self,
        estimated_cost: u64,
        caller: &RequestCaller,
        label: crate::request_runs::RequestLabel<'_>,
        deadline: Option<&Deadline<'_>>,
        attempt: Option<&crate::source::attempt::Proposal<'_>>,
    ) -> Result<Reservation, Error> {
        self.transaction(deadline, |transaction| {
            let now = self.effective_now(transaction)?;
            self.advance(transaction, now)?;
            let class = attempt.map_or_else(|| RequestClass::of(&caller.command), |attempt| attempt.class);
            let (decision, _) = self.evaluate(transaction, estimated_cost, now, class)?;
            if decision.state != QuotaState::Available {
                return Ok(Err(Error::QuotaAdmissionRefused { decision: Box::new(decision) }));
            }
            let state = self.read(transaction)?;
            let cost = decision.estimated_complexity;
            transaction.execute("UPDATE linear_shared_quota SET requests=requests+1, complexity=complexity+?1,
                 endpoint_used=endpoint_used+1, request_budget=?2, complexity_budget=?3 WHERE singleton=1",
                params![cost,state.request_budget,state.complexity_budget]).map_err(Error::Cache)?;
            transaction.execute("UPDATE linear_quota_observations SET charge=charge+CASE WHEN dimension='complexity' THEN ?1 ELSE 1 END", [cost]).map_err(Error::Cache)?;
            transaction.execute("INSERT INTO linear_quota_reservations(generation,estimate,server_complexity_generation,paired_owner,reserved_at)
                SELECT local_generation,?1,server_complexity_generation,1,?2 FROM linear_shared_quota WHERE singleton=1",params![cost,now]).map_err(Error::Cache)?;
            let reservation_id = transaction.last_insert_rowid();
            if let Some(attempt) = attempt {attempt.reserve(transaction, reservation_id, now, deadline, label.purpose == crate::request_runs::Purpose::Observation)?;}
            transaction.execute(
                "INSERT INTO linear_request_events(occurred_at,command,program,lane) VALUES(?1,?2,?3,?4)",
                params![now, caller.command, caller.program, caller.lane],
            ).map_err(Error::Cache)?;
            crate::request_runs::note(transaction, label)?;
            transaction.execute(
                "DELETE FROM linear_request_events WHERE occurred_at < ?1",
                [now.saturating_sub(REQUEST_CALLER_RETENTION_MS)],
            ).map_err(Error::Cache)?;
            let (database_identity, server_complexity_generation) = transaction.query_row("SELECT database_identity,server_complexity_generation FROM linear_shared_quota WHERE singleton=1",[],|row|Ok((row.get(0)?,row.get(1)?))).map_err(Error::Cache)?;
            Ok(Ok(Reservation { id:reservation_id,generation:state.local_generation,estimated_cost:cost,database_identity,server_complexity_generation,reserved_at:now }))
        })?
    }

    /// Consume the exact invocation in a separate short transaction immediately before send.
    #[implements("FR-031-AC-8")]
    pub(crate) fn dispatch(
        &self,
        attempt: &crate::source::attempt::Proposal<'_>,
        token: &Reservation,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<(), Error> {
        self.transaction(deadline, |tx| {
            let now = self.effective_now(tx)?;
            self.advance(tx, now)?;
            let matches = tx
                .query_row(
                    "SELECT database_identity=?1 FROM linear_shared_quota WHERE singleton=1",
                    [&token.database_identity],
                    |row| row.get::<_, bool>(0),
                )
                .map_err(Error::Cache)?;
            if !matches {
                return Err(Error::InvalidQuotaReservation {
                    reason: "M53 reservation belongs to another ledger",
                });
            }
            attempt.dispatch(tx, token.id, now)
        })
    }

    /// Counts admitted requests by caller since an exact rolling-window boundary.
    pub fn request_caller_counts_since(
        &self,
        since_epoch_millis: i64,
    ) -> Result<Vec<RequestCallerCount>, Error> {
        self.transaction(None, |connection| {
            let mut statement = connection
                .prepare(
                    "SELECT command,program,lane,COUNT(*) FROM linear_request_events
                 WHERE occurred_at >= ?1 GROUP BY command,program,lane
                 ORDER BY COUNT(*) DESC,command,program,lane",
                )
                .map_err(Error::Cache)?;
            let rows = statement
                .query_map([since_epoch_millis], |row| {
                    let command: String = row.get(0)?;
                    Ok(RequestCallerCount {
                        class: RequestClass::of(&command),
                        command,
                        program: row.get(1)?,
                        lane: row.get(2)?,
                        requests: row.get(3)?,
                    })
                })
                .map_err(Error::Cache)?;
            rows.collect::<Result<Vec<_>, _>>().map_err(Error::Cache)
        })
    }

    /// Counts admitted GraphQL requests in the preceding hour from the local cache only.
    pub fn request_caller_counts_last_hour(&self) -> Result<Vec<RequestCallerCount>, Error> {
        self.request_caller_counts_since(
            self.clock.now_epoch_millis().saturating_sub(60 * 60 * 1000),
        )
    }

    /// Evaluates a labeled GraphQL request estimate without granting permission to send.
    /// The answer is the one an operator call gets; see [`Self::admission`] for each class.
    pub fn decision(&self, estimated_cost: u64) -> Result<QuotaDecision, Error> {
        self.decision_within(estimated_cost, None)
    }

    /// Evaluates under the caller's storage deadline without network or credentials.
    pub fn decision_within(
        &self,
        estimated_cost: u64,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<QuotaDecision, Error> {
        self.transaction(deadline, |transaction| {
            let now = self.effective_now(transaction)?;
            self.advance(transaction, now)?;
            Ok(self
                .evaluate(transaction, estimated_cost, now, RequestClass::Operator)?
                .0)
        })
    }

    /// Evaluates one estimate for a caller class and states the deciding gate in plain words.
    pub fn admission(
        &self,
        estimated_cost: u64,
        class: RequestClass,
    ) -> Result<ClassAdmission, Error> {
        self.transaction(None, |transaction| {
            let now = self.effective_now(transaction)?;
            self.advance(transaction, now)?;
            let (decision, gates) = self.evaluate(transaction, estimated_cost, now, class)?;
            Ok(ClassAdmission::new(class, decision, gates))
        })
    }

    #[implements("FR-032-AC-11", "FR-032-AC-12", "FR-032-AC-13")]
    fn evaluate(
        &self,
        connection: &Connection,
        estimated_cost: u64,
        now: i64,
        class: RequestClass,
    ) -> Result<(QuotaDecision, Vec<DimensionGate>), Error> {
        let state = self.read(connection)?;
        let cost = if estimated_cost == 0 {
            UNKNOWN_COMPLEXITY
        } else {
            estimated_cost
        };
        let mut decision = QuotaDecision::new(
            now,
            cost,
            state.local_generation,
            state.local_window_reset_at,
        );
        let (request_limit, complexity_limit, endpoint_limit, endpoint_used, evidence_error): (Option<u64>,Option<u64>,Option<u64>,u64,i64) = connection.query_row("SELECT request_limit,complexity_limit,endpoint_limit,endpoint_used,evidence_error_until FROM linear_shared_quota WHERE singleton=1", [], |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?))).map_err(Error::Cache)?;
        if let Some(until) = state.rate_limit_until.filter(|until| *until > now) {
            decision.blockers.push(QuotaBlocker::nondimensional(
                QuotaState::ServerBackoff,
                Some(until),
            ));
        }
        let pending: u64 = connection
            .query_row(
                "SELECT COUNT(*) FROM linear_quota_reservations",
                [],
                |row| row.get(0),
            )
            .map_err(Error::Cache)?;
        let pending_cost: i64 = connection
            .query_row(
                "SELECT COALESCE(SUM(estimate),0) FROM linear_quota_reservations",
                [],
                |row| row.get(0),
            )
            .map_err(Error::Cache)?;
        decision.legacy_pending_reservations = connection
            .query_row(
                "SELECT COUNT(*) FROM linear_quota_reservations WHERE paired_owner!=1",
                [],
                |row| row.get(0),
            )
            .map_err(Error::Cache)?;
        if decision.legacy_pending_reservations > 0 {
            decision.blockers.push(QuotaBlocker::nondimensional(
                QuotaState::EvidenceUnavailable,
                None,
            ));
        }
        if pending >= 8192 {
            decision.blockers.push(QuotaBlocker::nondimensional(
                QuotaState::EvidenceUnavailable,
                None,
            ));
        }
        if evidence_error == -1 || evidence_error > now {
            decision.blockers.push(QuotaBlocker::nondimensional(
                QuotaState::EvidenceUnavailable,
                (evidence_error > 0).then_some(evidence_error),
            ));
        }
        if cost > UNKNOWN_COMPLEXITY || cost > state.complexity_budget || state.request_budget == 0
        {
            decision.blockers.push(QuotaBlocker::nondimensional(
                QuotaState::RequestRejected,
                None,
            ));
        }
        let fallback = self.config.fallback_limits();
        let mut statement = connection.prepare("SELECT id,dimension,remaining,charge,observed_at,expires_at,provenance,paired_reset,capacity FROM linear_quota_observations ORDER BY id").map_err(Error::Cache)?;
        let observations = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, bool>(7)?,
                    row.get::<_, Option<i64>>(8)?,
                ))
            })
            .map_err(Error::Cache)?;
        for observation in observations {
            let (
                id,
                kind,
                remaining,
                charge,
                observed,
                expiry,
                provenance,
                paired,
                observed_capacity,
            ) = observation.map_err(Error::Cache)?;
            let dimension = match kind.as_str() {
                "requests" => QuotaDimension::Requests,
                "complexity" => QuotaDimension::Complexity,
                "endpoint_requests" => QuotaDimension::EndpointRequests,
                _ => {
                    decision.blockers.push(QuotaBlocker::nondimensional(
                        QuotaState::EvidenceUnavailable,
                        None,
                    ));
                    continue;
                }
            };
            if remaining < 0
                || charge < 0
                || (dimension == QuotaDimension::Complexity && charge < pending_cost)
                || observed_capacity
                    .is_some_and(|capacity| !(0..=9_007_199_254_740_991).contains(&capacity))
                || expiry <= observed
                || !(provenance == "legacy"
                    || provenance == "headers"
                    || provenance
                        .strip_prefix("reservation:")
                        .and_then(|id| id.parse::<i64>().ok())
                        .is_some_and(|id| id > 0))
            {
                decision.blockers.push(QuotaBlocker::nondimensional(
                    QuotaState::EvidenceUnavailable,
                    None,
                ));
                continue;
            }
            let (capacity, used, estimate) = match dimension {
                QuotaDimension::Requests => {
                    (request_limit.unwrap_or(fallback.0), state.requests_used, 1)
                }
                QuotaDimension::Complexity => (
                    complexity_limit.unwrap_or(fallback.1),
                    state.complexity_used,
                    cost,
                ),
                QuotaDimension::EndpointRequests => (endpoint_limit.unwrap_or(0), endpoint_used, 1),
            };
            let capacity = observed_capacity
                .and_then(|capacity| u64::try_from(capacity).ok())
                .unwrap_or(capacity);
            let reserve = self.config.reserved_headroom(capacity);
            // Legacy evidence has no observation time, and an endpoint can lack a limit.
            let refill = Refill {
                capacity: if provenance == "legacy" { 0 } else { capacity },
                window: if paired {
                    expiry - observed
                } else {
                    self.config.window_millis()
                },
                remaining,
                observed_at: observed,
                expires_at: expiry,
            };
            let effective = u64::try_from(refill.credited(now).saturating_sub(charge).max(0))
                .map_err(|_| Error::InvalidQuotaReservation {
                    reason: "observation arithmetic invalid",
                })?;
            let mut evidence = QuotaBlocker::dimensional(
                QuotaState::ServerReserveHeld,
                dimension,
                Some(expiry),
                capacity,
                reserve,
                estimate,
                used,
                u64::try_from(charge).unwrap_or(u64::MAX),
                Some(effective),
                Some(id),
            );
            if dimension == QuotaDimension::EndpointRequests
                && observed_capacity.is_none()
                && endpoint_limit.is_none()
            {
                evidence.capacity = None;
            }
            evidence.observed_at = Some(observed);
            evidence.paired_reset = paired;
            // Report a restrictive representative per dimension without serializing
            // the complete frontier. Every observation is evaluated and every
            // actual blocker remains present independently of this summary.
            if let Some(previous) = decision
                .evidence
                .iter_mut()
                .find(|previous| previous.dimension == evidence.dimension)
            {
                let margin = i128::from(effective) - i128::from(reserve);
                let previous_margin = i128::from(previous.effective_remaining.unwrap_or(0))
                    - i128::from(previous.reserve.unwrap_or(0));
                if (margin, evidence.deadline, evidence.observation_id)
                    < (previous_margin, previous.deadline, previous.observation_id)
                {
                    *previous = evidence.clone();
                }
            } else {
                decision.evidence.push(evidence.clone());
            }
            let floor = reserve.saturating_add(self.config.kept_for_operators(capacity, class));
            if effective < floor.saturating_add(estimate) {
                if effective >= reserve.saturating_add(estimate) {
                    evidence.state = QuotaState::OperatorShareHeld;
                    evidence.reserve = Some(floor);
                }
                evidence.deadline = Some(refill.covers_at(floor.saturating_add(estimate), charge));
                decision.blockers.push(evidence);
            }
        }
        let mut gates = Vec::new();
        for local in [
            LocalDimension {
                dimension: QuotaDimension::Requests,
                capacity: Some(request_limit.unwrap_or(fallback.0)),
                allocation: state.request_budget,
                used: state.requests_used,
                estimate: 1,
            },
            LocalDimension {
                dimension: QuotaDimension::Complexity,
                capacity: Some(complexity_limit.unwrap_or(fallback.1)),
                allocation: state.complexity_budget,
                used: state.complexity_used,
                estimate: cost,
            },
            LocalDimension {
                dimension: QuotaDimension::EndpointRequests,
                capacity: endpoint_limit,
                allocation: endpoint_limit.map_or(0, |limit| self.config.allocate(limit)),
                used: endpoint_used,
                estimate: 1,
            },
        ] {
            gates.extend(self.govern(&mut decision, &local, class));
        }
        decision.finish();
        Ok((decision, gates))
    }

    /// Names the governing limit of one dimension, and applies the local fallback allocation
    /// when no live server observation governs it.
    fn govern(
        &self,
        decision: &mut QuotaDecision,
        local: &LocalDimension,
        class: RequestClass,
    ) -> Option<DimensionGate> {
        if let Some(evidence) = decision
            .evidence
            .iter()
            .find(|evidence| evidence.dimension == Some(local.dimension))
        {
            return Some(DimensionGate::Server {
                dimension: local.dimension,
                capacity: evidence.capacity,
                refill_per_minute: refill_per_minute(evidence, self.config.window_millis()),
                effective_remaining: evidence.effective_remaining.unwrap_or(0),
                outstanding_charge: evidence.outstanding_charge.unwrap_or(0),
                observation_age_seconds: decision
                    .evaluated_at
                    .saturating_sub(evidence.observed_at.unwrap_or(0))
                    / 1000,
                reserve: evidence.reserve.unwrap_or(0),
                operator_share: self
                    .config
                    .kept_for_operators(evidence.capacity.unwrap_or(0), class),
            });
        }
        let capacity = local.capacity?;
        let kept = self.config.kept_for_operators(local.allocation, class);
        let wanted = local.used.saturating_add(local.estimate);
        let reserve = self.config.reserved_headroom(capacity);
        let hold = if wanted > local.allocation {
            Some((QuotaState::LocalWindowHeld, reserve))
        } else if wanted > local.allocation.saturating_sub(kept) {
            Some((QuotaState::OperatorShareHeld, reserve.saturating_add(kept)))
        } else {
            None
        };
        if let Some((state, reserve)) = hold {
            decision.blockers.push(QuotaBlocker::dimensional(
                state,
                local.dimension,
                Some(decision.local_window_reset_at),
                capacity,
                reserve,
                local.estimate,
                local.used,
                0,
                None,
                None,
            ));
        }
        Some(DimensionGate::LocalFallback {
            dimension: local.dimension,
            used: local.used,
            allocation: local.allocation,
            operator_share: kept,
            window_reset_at: decision.local_window_reset_at,
        })
    }

    /// Records actual capacities, observed cost and the latest applicable cooldown.
    /// `graphql` is the complete decoded response, including its open error metadata.
    pub fn observe(
        &self,
        reservation: Reservation,
        status: u16,
        headers: &HeaderMap,
        graphql: Option<&Value>,
    ) -> Result<(), Error> {
        self.observe_within(reservation, status, headers, graphql, None)
    }

    /// Observes a response with SQLite waits under the same operation deadline.
    pub fn observe_within(
        &self,
        reservation: Reservation,
        status: u16,
        headers: &HeaderMap,
        graphql: Option<&Value>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<(), Error> {
        self.observe_response(Some(reservation), status, headers, graphql, deadline)
            .map(|_| ())
    }

    /// Records server metadata without fabricating an attempted-request charge.
    pub fn observe_headers(
        &self,
        status: u16,
        headers: &HeaderMap,
        graphql: Option<&Value>,
    ) -> Result<(), Error> {
        self.observe_response(None, status, headers, graphql, None)
            .map(|_| ())
    }

    /// Records metadata with SQLite waits bounded by the caller's operation.
    pub fn observe_headers_within(
        &self,
        status: u16,
        headers: &HeaderMap,
        graphql: Option<&Value>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<(), Error> {
        self.observe_response(None, status, headers, graphql, deadline)
            .map(|_| ())
    }

    /// Records a response and captures its resulting decision in the same transaction.
    pub fn observe_evaluated_within(
        &self,
        reservation: Reservation,
        status: u16,
        headers: &HeaderMap,
        graphql: Option<&Value>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<QuotaDecision, Error> {
        self.observe_response(Some(reservation), status, headers, graphql, deadline)
    }

    fn observe_response(
        &self,
        reservation: Option<Reservation>,
        status: u16,
        headers: &HeaderMap,
        graphql: Option<&Value>,
        deadline: Option<&Deadline<'_>>,
    ) -> Result<QuotaDecision, Error> {
        self.transaction(deadline, |transaction| {
            let identity=reservation.as_ref().map(|r| r.result_identity(status,headers,graphql)).transpose()?;
            if let Some((id,hash))=&identity {
                let prior:Option<(String,Vec<u8>)>=transaction.query_row(
                    "SELECT result_hash,decision FROM source_settlements WHERE reservation=?1",[id],
                    |r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(Error::Cache)?;
                if let Some((stored,bytes))=prior {
                    if &stored!=hash {return Err(Error::InvalidQuotaReservation{reason:"conflicting original settlement"});}
                    return serde_json::from_slice(&bytes).map_err(Error::CacheDecode);
                }
            }
            let now = self.effective_now(transaction)?;
            self.advance(transaction, now)?;
            let requested_at = reservation.as_ref().map_or(now, |reservation| reservation.reserved_at);
            let provenance = reservation.as_ref().map_or_else(|| "headers".to_owned(), |reservation| format!("reservation:{}", reservation.id));
            if let Some(reservation)=reservation {
                self.settle(transaction,now,reservation,header_integer(headers,"x-complexity"),header_integer(headers,"x-ratelimit-complexity-remaining").is_some())?;
            }
            for (kind, dimension, limit_column) in [
                ("requests", "requests", "request_limit"),
                ("complexity", "complexity", "complexity_limit"),
                ("endpoint-requests", "endpoint_requests", "endpoint_limit"),
            ] {
                let limit = header_integer(headers, &format!("x-ratelimit-{kind}-limit"));
                transaction.execute(&format!("UPDATE linear_shared_quota SET {limit_column}=COALESCE(?1,{limit_column}) WHERE singleton=1"), [limit]).map_err(Error::Cache)?;
                let Some(remaining) = header_integer(headers, &format!("x-ratelimit-{kind}-remaining")) else { continue };
                let reset = header_integer(headers, &format!("x-ratelimit-{kind}-reset")).and_then(|value| i64::try_from(value).ok());
                // An explicitly expired pair is retired, never re-dated as fallback evidence.
                if reset.is_some_and(|reset| reset <= now) { continue; }
                let expiry = reset.unwrap_or_else(|| now.saturating_add(if remaining==0 {(i64::try_from(self.config.window_seconds).unwrap_or(3600)*1000).min(60_000)} else {i64::try_from(self.config.window_seconds).unwrap_or(3600)*1000}));
                let capacity: Option<u64> = transaction.query_row(&format!("SELECT {limit_column} FROM linear_shared_quota WHERE singleton=1"),[],|row|row.get(0)).map_err(Error::Cache)?;
                let capacity = capacity.or_else(|| match dimension {"requests"=>Some(self.config.fallback_limits().0),"complexity"=>Some(self.config.fallback_limits().1),_=>None});
                let charge: i64 = if dimension=="complexity" {
                    transaction.query_row("SELECT COALESCE(SUM(estimate),0) FROM linear_quota_reservations",[],|row|row.get(0)).map_err(Error::Cache)?
                } else { transaction.query_row("SELECT COUNT(*) FROM linear_quota_reservations",[],|row|row.get(0)).map_err(Error::Cache)? };
                // This request was reserved after these were observed, so the server
                // answered it later and its remaining already includes their charges.
                // Overlapping requests have no known server order and stay live.
                transaction.execute("DELETE FROM linear_quota_observations WHERE dimension=?1 AND observed_at<?2",params![dimension,requested_at]).map_err(Error::Cache)?;
                // All still-pending reservations are owned by every newly observed
                // complexity constraint; later settlement adjusts only those estimates.
                let count: u64 = transaction.query_row("SELECT COUNT(*) FROM linear_quota_observations",[],|row|row.get(0)).map_err(Error::Cache)?;
                if count>=OBSERVATION_CAPACITY {
                    transaction.execute("UPDATE linear_shared_quota SET evidence_error_until=CASE WHEN evidence_error_until=-1 THEN -1 ELSE MAX(evidence_error_until,?1) END WHERE singleton=1",[expiry]).map_err(Error::Cache)?;
                } else {
                    transaction.execute("INSERT INTO linear_quota_observations(dimension,remaining,charge,observed_at,expires_at,provenance,paired_reset,capacity) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![dimension,remaining,charge,now,expiry,provenance,reset.is_some(),capacity]).map_err(Error::Cache)?;
                }
            }
            self.project_observations(transaction)?;
            let mut exhausted_reset = 0;
            for kind in ["requests", "complexity", "endpoint-requests"] {
                if header_integer(headers, &format!("x-ratelimit-{kind}-remaining")) == Some(0) {
                    let reset = header_integer(headers, &format!("x-ratelimit-{kind}-reset"))
                        .and_then(|reset| i64::try_from(reset).ok()).filter(|reset| *reset > now)
                        .unwrap_or_else(|| now.saturating_add(60_000));
                    exhausted_reset = exhausted_reset.max(reset);
                }
            }
            let rate_limited = status == 429 || graphql.is_some_and(is_graphql_rate_limit);
            if rate_limited {
                let retry_after = headers.get("retry-after").and_then(|value| value.to_str().ok())
                    .and_then(|value| retry_after_until(value, now));
                let metadata = graphql.and_then(|value| metadata_retry_until(value, now));
                let until = retry_after.into_iter().chain(metadata).chain((exhausted_reset > now).then_some(exhausted_reset))
                    .filter(|until|*until>now).max().unwrap_or_else(|| now.saturating_add(60_000));
                transaction.execute("UPDATE linear_shared_quota SET cooldown=MAX(cooldown,?1) WHERE singleton=1", [until]).map_err(Error::Cache)?;
            }
            let decision=self.evaluate(transaction, UNKNOWN_COMPLEXITY, now, RequestClass::Operator)?.0;
            if let Some((id,hash))=identity {
                let bytes=serde_json::to_vec(&decision).map_err(Error::CacheEncode)?;
                transaction.execute("INSERT INTO source_settlements SELECT reservation,?2,?3 FROM source_attempts
                    WHERE reservation=?1 AND actual IS NOT NULL AND settled IS NOT NULL",params![id,hash,bytes]).map_err(Error::Cache)?;
            }
            Ok(decision)
        })
    }

    fn settle(
        &self,
        transaction: &rusqlite::Transaction<'_>,
        now: i64,
        reservation: Reservation,
        actual: Option<u64>,
        has_remaining: bool,
    ) -> Result<(), Error> {
        let (identity,local_generation,server_generation):(String,i64,i64)=transaction.query_row(
            "SELECT database_identity,local_generation,server_complexity_generation FROM linear_shared_quota WHERE singleton=1",[],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?))
        ).map_err(Error::Cache)?;
        if identity != reservation.database_identity {
            return Err(Error::InvalidQuotaReservation {
                reason: "reservation belongs to a different quota database",
            });
        }
        let stored:Option<(i64,u64,i64)>=transaction.query_row(
            "SELECT generation,estimate,server_complexity_generation FROM linear_quota_reservations WHERE id=?1",[reservation.id],|row|Ok((row.get(0)?,row.get(1)?,row.get(2)?))
        ).optional().map_err(Error::Cache)?;
        if stored.is_none()
            && now.saturating_sub(reservation.reserved_at) > self.config.window_millis()
        {
            // Retired after a whole window without an answer: its charge is already gone.
            let sealed: bool = transaction
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM source_attempts WHERE reservation=?1)",
                    [reservation.id],
                    |r| r.get(0),
                )
                .map_err(Error::Cache)?;
            if sealed {
                return Err(Error::InvalidQuotaReservation {
                    reason: "attempt already retired without an answer",
                });
            }
            return Ok(());
        }
        if stored
            != Some((
                reservation.generation,
                reservation.estimated_cost,
                reservation.server_complexity_generation,
            ))
        {
            return Err(Error::InvalidQuotaReservation {
                reason: "reservation is absent, already observed, or inconsistent",
            });
        }
        let actual = actual.unwrap_or(reservation.estimated_cost);
        crate::source::attempt::settle(transaction, reservation.id, actual, now)?;
        let delta = i64::try_from(actual).map_err(|_| Error::InvalidQuotaReservation {
            reason: "actual complexity exceeds persistent accounting range",
        })? - i64::try_from(reservation.estimated_cost).map_err(|_| {
            Error::InvalidQuotaReservation {
                reason: "reserved complexity exceeds persistent accounting range",
            }
        })?;
        let (local_charge,debt):(i64,i64)=transaction.query_row("SELECT complexity,server_complexity_debt FROM linear_shared_quota WHERE singleton=1",[],|row|Ok((row.get(0)?,row.get(1)?))).map_err(Error::Cache)?;
        let actual_signed = i64::try_from(actual).map_err(|_| Error::InvalidQuotaReservation {
            reason: "actual cost exceeds accounting range",
        })?;
        let observation_overflow:bool=transaction.query_row("SELECT EXISTS(SELECT 1 FROM linear_quota_observations WHERE dimension='complexity' AND charge>?1)",[i64::MAX.saturating_sub(delta.max(0))],|row|row.get(0)).map_err(Error::Cache)?;
        if (local_generation == reservation.generation && local_charge.checked_add(delta).is_none())
            || (server_generation == reservation.server_complexity_generation
                && !has_remaining
                && debt.checked_add(actual_signed).is_none())
            || observation_overflow
        {
            transaction
                .execute(
                    "UPDATE linear_shared_quota SET evidence_error_until=-1 WHERE singleton=1",
                    [],
                )
                .map_err(Error::Cache)?;
            return Ok(());
        }
        if local_generation == reservation.generation {
            let changed=transaction.execute("UPDATE linear_shared_quota SET complexity=complexity+?1 WHERE singleton=1 AND complexity>=?2",
                params![delta,reservation.estimated_cost]).map_err(Error::Cache)?;
            if changed != 1 {
                return Err(Error::InvalidQuotaReservation {
                    reason: "reserved complexity is missing from its accounting window",
                });
            }
        }
        let invalid: bool=transaction.query_row("SELECT EXISTS(SELECT 1 FROM linear_quota_observations WHERE dimension='complexity' AND charge<?1)",[reservation.estimated_cost],|row|row.get(0)).map_err(Error::Cache)?;
        if invalid {
            return Err(Error::InvalidQuotaReservation {
                reason: "observation is missing its reserved complexity charge",
            });
        }
        transaction.execute("UPDATE linear_quota_observations SET charge=charge+?1 WHERE dimension='complexity' AND charge>=?2",params![delta,reservation.estimated_cost]).map_err(Error::Cache)?;
        if server_generation == reservation.server_complexity_generation && !has_remaining {
            transaction.execute("UPDATE linear_shared_quota SET server_complexity_debt=server_complexity_debt+?1 WHERE singleton=1",[actual]).map_err(Error::Cache)?;
        }
        transaction
            .execute(
                "DELETE FROM linear_quota_reservations WHERE id=?1",
                [reservation.id],
            )
            .map_err(Error::Cache)?;
        Ok(())
    }

    /// Returns accounting state without sending a request or reading credentials.
    pub fn status(&self) -> Result<QuotaStatus, Error> {
        self.status_within(None)
    }

    /// Reads accounting state while honoring a bounded operation's deadline.
    pub fn status_within(&self, deadline: Option<&Deadline<'_>>) -> Result<QuotaStatus, Error> {
        self.transaction(deadline, |transaction| {
            let now = self.effective_now(transaction)?;
            self.advance(transaction, now)?;
            self.read(transaction)
        })
    }
}

fn header_integer(headers: &HeaderMap, name: &str) -> Option<u64> {
    headers
        .get(name)?
        .to_str()
        .ok()?
        .parse::<u64>()
        .ok()
        .filter(|value| *value <= 9_007_199_254_740_991)
}

fn ceil_delay(until: i64, now: i64) -> Duration {
    let milliseconds = until.saturating_sub(now).unsigned_abs();
    Duration::from_secs(milliseconds.div_ceil(1000))
}

fn retry_after_until(value: &str, now: i64) -> Option<i64> {
    if let Ok(seconds) = value.parse::<f64>() {
        if seconds.is_finite() && (0.0..=31_536_000.0).contains(&seconds) {
            return Some(now.saturating_add((seconds * 1000.0).ceil() as i64));
        }
        return None;
    }
    chrono::DateTime::parse_from_rfc2822(value)
        .ok()
        .map(|date| date.timestamp_millis())
        .filter(|until| *until > now)
}

fn is_graphql_rate_limit(value: &Value) -> bool {
    value
        .get("errors")
        .and_then(Value::as_array)
        .is_some_and(|errors| {
            errors.iter().any(|error| {
                error.pointer("/extensions/code").and_then(Value::as_str) == Some("RATELIMITED")
            })
        })
}

fn metadata_retry_until(value: &Value, now: i64) -> Option<i64> {
    // Only inspect structured error extensions, never user-controlled issue data.
    let errors = value.get("errors")?.as_array()?;
    errors
        .iter()
        .filter_map(|error| error.get("extensions"))
        .filter_map(|extensions| metadata_object_until(extensions, now, 0))
        .max()
}

fn metadata_object_until(value: &Value, now: i64, depth: usize) -> Option<i64> {
    if depth > 8 {
        return None;
    }
    let object = value.as_object()?;
    object
        .iter()
        .filter_map(|(key, value)| match key.as_str() {
            "retryAfter" | "retry_after" => value
                .as_str()
                .map(str::to_owned)
                .or_else(|| value.as_f64().map(|number| number.to_string()))
                .and_then(|text| retry_after_until(&text, now)),
            "reset" | "resetAt" | "retryUntil" | "retry_until" => value
                .as_i64()
                .or_else(|| value.as_str()?.parse().ok())
                .map(|timestamp| {
                    if timestamp < 100_000_000_000 {
                        timestamp.saturating_mul(1000)
                    } else {
                        timestamp
                    }
                })
                .or_else(|| {
                    chrono::DateTime::parse_from_rfc3339(value.as_str()?)
                        .ok()
                        .map(|date| date.timestamp_millis())
                })
                .filter(|until| *until > now),
            _ => metadata_object_until(value, now, depth + 1),
        })
        .max()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Instant;

    use super::*;
    use crate::Clock;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-031-AC-10")]
    fn the_environment_names_the_program_and_lane_the_command_line_leaves_out() {
        let caller = |args: &[&str], program: Option<&str>, lane: Option<&str>| {
            let args = args.iter().map(|&arg| arg.to_owned()).collect::<Vec<_>>();
            RequestCaller::from_args(&args, |name| match name {
                "IX_BOARD_REQUEST_PROGRAM" => program.map(str::to_owned),
                "IX_BOARD_REQUEST_LANE" => lane.map(str::to_owned),
                _ => None,
            })
        };
        let named = |caller: &RequestCaller| (caller.program.clone(), caller.lane.clone());
        let some = |program: &str, lane: &str| (Some(program.to_owned()), Some(lane.to_owned()));
        let (program, lane) = (Some("ENV"), Some("host:env:review"));

        let ready = caller(&["review", "merge-ready"], program, lane);
        assert_eq!(named(&ready), some("ENV", "host:env:review"));
        assert_eq!(ready.command, "review.merge-ready");
        assert_eq!(
            RequestClass::of(&ready.command),
            RequestClass::Background,
            "a named program or lane grants nothing"
        );
        let flags = [
            "flow",
            "check",
            "--program",
            "FLAG",
            "--lane=host:flag:code",
        ];
        assert_eq!(
            named(&caller(&flags, program, lane)),
            some("FLAG", "host:flag:code")
        );
        // Each is taken on its own, and a flag that is not usable is not replaced.
        assert_eq!(
            named(&caller(
                &["flow", "check", "--program", "FLAG"],
                program,
                lane
            )),
            some("FLAG", "host:env:review")
        );
        assert_eq!(
            named(&caller(
                &["flow", "check", "--program", "two words"],
                program,
                None
            )),
            (None, None)
        );
        for unsafe_value in ["", "two words", "line\nbreak", &"x".repeat(161)] {
            let caller = caller(&["review", "post"], Some(unsafe_value), Some(unsafe_value));
            assert_eq!(named(&caller), (None, None), "{unsafe_value:?}");
        }

        // The ledger and both reports give what was recorded.
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("quota.sqlite");
        let gate = QuotaGate::open(&path, &QuotaConfig::default()).expect("quota gate");
        let label = crate::request_runs::RequestLabel::of("query A { b }", false);
        gate.reserve_evaluated_for(10_000, &ready, label, None)
            .expect("admitted");
        let counts = gate.request_caller_counts_since(0).expect("callers");
        assert_eq!(counts[0].program.as_deref(), program);
        assert_eq!(counts[0].lane.as_deref(), lane);
        let runs = crate::request_runs::read(&path, 3_600, program)
            .expect("runs")
            .runs;
        assert_eq!((runs.len(), runs[0].lane.as_deref()), (1, lane));
    }

    #[test]
    #[trace("FR-076-AC-29", "FR-032-AC-14")]
    fn request_caller_identity_is_command_program_and_lane_only() {
        for (root, subcommand) in [
            ("lead", "case-adopt"),
            ("review", "gate"),
            ("scope", "set"),
            ("fleet", "assign"),
        ] {
            assert_eq!(
                command_label(&[root.into(), subcommand.into()]),
                format!("{root}.{subcommand}"),
                "an operator command keeps its own label"
            );
        }
        let args = [
            "--json".to_owned(),
            "lead".to_owned(),
            "recover".to_owned(),
            "--program".to_owned(),
            "AIDLC".to_owned(),
            "--lane".to_owned(),
            "titan:dev:aidlc-process".to_owned(),
            "--token".to_owned(),
            "secret-value".to_owned(),
        ];
        assert_eq!(command_label(&args), "lead.recover");
        assert!(safe_label("titan:dev:aidlc-process"));
        assert!(!safe_label("secret value"));
        assert_eq!(
            command_label(&[
                "coordinator".into(),
                "hook".into(),
                "--refresh".into(),
                "--program".into(),
                "AIDLC".into(),
            ]),
            "coordinator.hook.refresh"
        );
        assert_eq!(
            command_label(&[
                "coordinator".into(),
                "check".into(),
                "--program".into(),
                "AIDLC".into()
            ]),
            "coordinator.check"
        );
        assert_eq!(
            command_label(&["cadence".into(), "run".into(), "queue-check".into()]),
            "cadence.run.queue-check"
        );
        assert_eq!(
            command_label(&[
                "plan".into(),
                "--program".into(),
                "FPC".into(),
                "controller".into(),
            ]),
            "plan.controller"
        );
        assert_eq!(
            command_label(&[
                "plan".into(),
                "controller".into(),
                "--fsl".into(),
                "show".into(),
            ]),
            "plan.controller"
        );
        assert_eq!(command_label(&["search".into(), "flow".into()]), "search");
        assert_eq!(
            command_label(&["flow".into(), "metrics".into()]),
            "flow.metrics"
        );
        assert_eq!(
            command_label(&["flow".into(), "ticket-report".into()]),
            "flow.ticket-report"
        );
        assert_eq!(command_label(&["agents".into(), "FPC".into()]), "agents");
        assert_eq!(
            command_label(&[
                "retro".into(),
                "snapshot".into(),
                "--program".into(),
                "QSL".into()
            ]),
            "retro.snapshot"
        );
        assert_eq!(
            process_command_label(
                &["coordinator".into(), "check".into(), "--program".into()],
                Some("coordinator.hook.refresh".into()),
            ),
            "coordinator.hook.refresh"
        );
        assert_eq!(
            process_command_label(
                &["coordinator".into(), "check".into(), "--program".into()],
                None,
            ),
            "coordinator.check"
        );
    }

    #[test]
    fn caller_request_report_counts_only_admitted_requests_by_exact_identity() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let gate = QuotaGate::open(
            &directory.path().join("quota.sqlite"),
            &QuotaConfig::default(),
        )
        .expect("open quota");
        let lead = RequestCaller {
            command: "lead.recover".to_owned(),
            program: Some("AIDLC".to_owned()),
            lane: Some("titan:dev:aidlc-process".to_owned()),
        };
        let flow = RequestCaller {
            command: "flow.watch".to_owned(),
            program: Some("FPC".to_owned()),
            lane: None,
        };
        let mut reservations = Vec::new();
        let label = crate::request_runs::RequestLabel::of("query A { b }", false);
        for _ in 0..2 {
            reservations.push(
                gate.reserve_evaluated_for(10_000, &lead, label, None)
                    .expect("admit lead request"),
            );
        }
        reservations.push(
            gate.reserve_evaluated_for(10_000, &flow, label, None)
                .expect("admit flow request"),
        );
        for reservation in reservations {
            gate.observe_evaluated_within(reservation, 200, &HeaderMap::new(), None, None)
                .expect("settle the captured reservation id");
        }
        let counts = gate.request_caller_counts_since(0).expect("read callers");
        assert_eq!(counts.len(), 2);
        assert_eq!(counts[0].command, "lead.recover");
        assert_eq!(counts[0].program.as_deref(), Some("AIDLC"));
        assert_eq!(counts[0].lane.as_deref(), Some("titan:dev:aidlc-process"));
        assert_eq!(counts[0].requests, 2);
        assert_eq!(counts[1].command, "flow.watch");
        assert_eq!(counts[1].program.as_deref(), Some("FPC"));
        assert_eq!(counts[1].requests, 1);
    }

    struct ControlledClock {
        start: Instant,
        elapsed_millis: AtomicU64,
    }

    impl Clock for ControlledClock {
        fn now_epoch_seconds(&self) -> i64 {
            1_800_000_000
        }

        fn monotonic_now(&self) -> Instant {
            self.start + Duration::from_millis(self.elapsed_millis.load(Ordering::SeqCst))
        }
    }

    #[trace("FR-004-AC-14", "FR-031-AC-2")]
    #[test]
    fn expired_deadline_refuses_open_reserve_observe_and_status_before_sqlite() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let path = directory.path().join("quota.sqlite");
        let gate = QuotaGate::open(&path, &QuotaConfig::default()).expect("open quota");
        let clock = ControlledClock {
            start: Instant::now(),
            elapsed_millis: AtomicU64::new(0),
        };
        let deadline = Deadline::start(&clock, Duration::from_millis(10));
        clock.elapsed_millis.store(10, Ordering::SeqCst);
        assert!(matches!(
            gate.reserve(10, Some(&deadline)),
            Err(Error::ReadTimeout { .. })
        ));
        assert!(matches!(
            gate.observe_headers_within(429, &HeaderMap::new(), None, Some(&deadline)),
            Err(Error::ReadTimeout { .. })
        ));
        assert!(matches!(
            gate.status_within(Some(&deadline)),
            Err(Error::ReadTimeout { .. })
        ));
        assert!(matches!(
            QuotaGate::open_within(&path, &QuotaConfig::default(), Some(&deadline)),
            Err(Error::ReadTimeout { .. })
        ));
        let state = gate.status().expect("unbounded status");
        assert_eq!(state.requests_used, 0);
        assert_eq!(state.rate_limit_until, None);
    }

    #[trace("FR-031-AC-4", "FR-031-AC-5")]
    #[test]
    fn durable_ledger_rejects_replayed_completion_without_another_refund() {
        let directory = tempfile::tempdir().expect("temporary directory");
        let gate = QuotaGate::open(
            &directory.path().join("quota.sqlite"),
            &QuotaConfig::default(),
        )
        .expect("quota");
        let original = gate.reserve(10_000, None).expect("reservation");
        // Simulate a duplicate completion at the storage boundary. The public
        // token deliberately provides neither Clone nor a caller constructor.
        let replay = Reservation {
            id: original.id,
            generation: original.generation,
            estimated_cost: original.estimated_cost,
            database_identity: original.database_identity.clone(),
            server_complexity_generation: original.server_complexity_generation,
            reserved_at: original.reserved_at,
        };
        let mut headers = HeaderMap::new();
        headers.insert("x-complexity", "100".parse().expect("cost header"));
        gate.observe(original, 200, &headers, None)
            .expect("first settlement");
        assert!(matches!(
            gate.observe(replay, 200, &headers, None),
            Err(Error::InvalidQuotaReservation { .. })
        ));
        assert_eq!(
            gate.status().expect("one actual charge").complexity_used,
            100
        );
    }

    #[test]
    #[trace("FR-032-AC-16")]
    fn physical_settlement_replays_and_old_window_uncertainty_is_terminal() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("gate");
        let gate = QuotaGate::open(&path, &QuotaConfig::default()).unwrap();
        let caller = RequestCaller {
            command: "plan.controller".into(),
            program: None,
            lane: None,
        };
        let sent = || {
            let proposal = crate::source::attempt::Proposal::linear(
                "fixture",
                b"query",
                RequestClass::Background,
            )
            .unwrap();
            let r = gate
                .reserve_attempt(
                    100,
                    &caller,
                    crate::request_runs::RequestLabel::of("query Fixture { a }", false),
                    None,
                    Some(&proposal),
                )
                .unwrap();
            gate.dispatch(&proposal, &r, None).unwrap();
            r
        };
        let original = sent();
        let token = || Reservation {
            id: original.id,
            generation: original.generation,
            estimated_cost: original.estimated_cost,
            database_identity: original.database_identity.clone(),
            server_complexity_generation: original.server_complexity_generation,
            reserved_at: original.reserved_at,
        };
        let mut headers = HeaderMap::new();
        headers.insert("x-complexity", "7".parse().unwrap());
        let decision = gate
            .observe_evaluated_within(token(), 200, &headers, None, None)
            .unwrap();
        let unanswered = sent();
        assert_eq!(
            gate.observe_evaluated_within(token(), 200, &headers, None, None)
                .unwrap(),
            decision
        );
        assert_eq!(gate.status().unwrap().complexity_used, 107);
        assert!(gate.observe(token(), 429, &headers, None).is_err());
        let later = unanswered.reserved_at + gate.config.window_millis() + 1;
        gate.transaction(None, |tx| {
            gate.advance(tx, later)?;
            gate.advance(tx, later)
        })
        .unwrap();
        let db = Connection::open(&path).unwrap();
        let count:usize=db.query_row("SELECT COUNT(*) FROM source_attempts a JOIN source_attempt_events e ON a.attempt=e.attempt
            WHERE e.kind='E234' AND a.reservation=?1 AND a.actual IS NULL AND a.settled IS NOT NULL",[unanswered.id],|r|r.get(0)).unwrap();
        assert_eq!(count, 1);
        assert!(gate.observe(unanswered, 200, &headers, None).is_err());
        assert_eq!(
            gate.observe_evaluated_within(token(), 200, &headers, None, None)
                .unwrap(),
            decision
        );
    }
}

/// Whether a parsed command declares this Linear operation. This projection
/// does not certify scope, caller authority or available capacity.
#[doc(hidden)]
pub fn declares_linear(matches: &clap::ArgMatches, operation: &str) -> bool {
    crate::source::operation::declared(matches, operation)
}

/// The exact HostCheck subprocess requires the parsed host check leaf.
#[doc(hidden)]
pub fn host_auth_status_allowed() -> bool {
    crate::source::operation::Port::HostAuthStatus
        .admit()
        .is_ok()
}

#[doc(hidden)]
pub use crate::source::operation::Port;
/// Read-only inspection of parsed permissions, with no installed command or credential.
#[doc(hidden)]
pub fn declares_port(matches: &clap::ArgMatches, port: Port) -> bool {
    crate::source::operation::declared_port(matches, port)
}
