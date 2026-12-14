// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The retro `cost` family: tokens and notional cost per merged pull request (FR-065).
//!
//! Usage comes from the `ix_session_*` counters `ix-team-exporter` serves from local session
//! files ([`crate::session_cost`]); the join from ticket to merged pull request uses the
//! Linear attachments and GitHub pull requests the snapshot already reads.

use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::catalog::Status;
use super::config::{RetroConfig, format_window};
use super::metrics::{Frame, pull_request_ref};
use super::sources::{GithubSource, LinearSource, Sources};
use crate::session_cost::{
    BORN_LABEL, CALLS_METRIC, COUNTING_SINCE_METRIC, DISPATCHES_METRIC, FIRST_CALL_METRIC, Harness,
    RETENTION_METRIC, Role, SOURCE_UP_METRIC, TOKENS_METRIC, TokenKind, UNATTRIBUTED_KEY, Usage,
};

/// Default usage range for a merged pull request's ticket.
pub const DEFAULT_LOOKBACK_SECS: u64 = 7 * 86_400;

/// How far the lookback must stay below the collector's series retention: a day covers the
/// pass interval, scrape staleness and clock skew between hosts.
pub const RETENTION_MARGIN_SECS: u64 = 86_400;

/// USD per million tokens of each kind.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Price {
    /// Fresh input.
    pub input: f64,
    /// Cache write.
    pub cache_write: f64,
    /// Cache read.
    pub cache_read: f64,
    /// Output.
    pub output: f64,
}

impl Price {
    fn per_million(&self, kind: TokenKind) -> f64 {
        match kind {
            TokenKind::Input => self.input,
            TokenKind::CacheWrite => self.cache_write,
            TokenKind::CacheRead => self.cache_read,
            TokenKind::Output => self.output,
        }
    }

    fn cost(&self, usage: &Usage) -> f64 {
        TokenKind::ALL
            .iter()
            .map(|kind| usage.get(*kind) as f64 * self.per_million(*kind) / 1_000_000.0)
            .sum()
    }
}

/// The price table used when the retro configuration sets no `cost.prices`.
pub fn default_prices() -> BTreeMap<String, Price> {
    [
        ("claude-fable-5-2", 8.0, 10.0, 0.20, 40.0),
        ("claude-opus-5-5", 4.0, 5.0, 0.20, 20.0),
        ("claude-sonnet-5-5", 2.0, 2.5, 0.10, 10.0),
    ]
    .into_iter()
    .map(|(model, input, cache_write, cache_read, output)| {
        (
            model.to_owned(),
            Price {
                input,
                cache_write,
                cache_read,
                output,
            },
        )
    })
    .collect()
}

/// The `cost` object of the retro configuration file.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CostFile {
    /// Usage range ending at the snapshot, such as `7d`.
    #[serde(default)]
    pub lookback: Option<String>,
    /// USD per million tokens by model id; replaces the default table.
    #[serde(default)]
    pub prices: Option<BTreeMap<String, Price>>,
}

/// Resolved cost settings.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CostSettings {
    /// Usage range in seconds.
    pub lookback_secs: u64,
    /// USD per million tokens by model id.
    pub prices: BTreeMap<String, Price>,
}

impl Default for CostSettings {
    fn default() -> Self {
        Self {
            lookback_secs: DEFAULT_LOOKBACK_SECS,
            prices: default_prices(),
        }
    }
}

impl CostSettings {
    /// Settings from the file's `cost` object; an absent object or field takes the default.
    #[implements("FR-065-AC-8")]
    pub fn from_file(file: Option<CostFile>) -> Result<Self, super::ConfigError> {
        let file = file.unwrap_or_default();
        Ok(Self {
            lookback_secs: match file.lookback {
                Some(text) => super::parse_window(&text)?,
                None => DEFAULT_LOOKBACK_SECS,
            },
            prices: file.prices.unwrap_or_else(default_prices),
        })
    }
}

/// One Prometheus instant-vector sample.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    /// Label values.
    pub labels: BTreeMap<String, String>,
    /// Sample value.
    pub value: f64,
}

/// Prometheus instant queries.
pub trait CostSource {
    /// The instant vector of `expression` evaluated at Unix second `at`.
    fn query(&self, expression: &str, at: f64) -> Result<Vec<Sample>, String>;
}

/// A cost source that cannot be read, with the reason.
pub struct UnavailableCost(pub String);

impl CostSource for UnavailableCost {
    fn query(&self, _: &str, _: f64) -> Result<Vec<Sample>, String> {
        Err(self.0.clone())
    }
}

/// Instant queries against a Prometheus HTTP API base URL.
pub struct PrometheusCost {
    /// Prometheus base URL.
    pub url: String,
}

#[derive(Deserialize)]
struct QueryResponse {
    status: String,
    data: Option<QueryData>,
}

#[derive(Deserialize)]
struct QueryData {
    #[serde(rename = "resultType")]
    result_type: String,
    result: Vec<VectorSample>,
}

#[derive(Deserialize)]
struct VectorSample {
    metric: BTreeMap<String, String>,
    value: (f64, String),
}

impl CostSource for PrometheusCost {
    fn query(&self, expression: &str, at: f64) -> Result<Vec<Sample>, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| "Prometheus client unavailable".to_owned())?;
        let endpoint = format!("{}/api/v1/query", self.url.trim_end_matches('/'));
        let body: QueryResponse = client
            .get(endpoint)
            .query(&[("query", expression), ("time", &at.to_string())])
            .send()
            .map_err(|_| "Prometheus query request failed".to_owned())?
            .error_for_status()
            .map_err(|_| "Prometheus query response was unsuccessful".to_owned())?
            .json()
            .map_err(|_| "Prometheus query response is not valid JSON".to_owned())?;
        let data = body
            .data
            .filter(|d| body.status == "success" && d.result_type == "vector")
            .ok_or_else(|| "Prometheus query did not return an instant vector".to_owned())?;
        data.result
            .into_iter()
            .map(|sample| {
                let value = sample
                    .value
                    .1
                    .parse::<f64>()
                    .map_err(|_| "Prometheus sample value is not a number".to_owned())?;
                Ok(Sample {
                    labels: sample.metric,
                    value,
                })
            })
            .collect()
    }
}

/// Usage of one role, model and harness.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Breakdown {
    /// Tracker key of an overhead row (`unattributed` when the session named no known key);
    /// absent on ticket rows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Role.
    pub role: Role,
    /// Model id.
    pub model: String,
    /// Harness.
    pub harness: Harness,
    /// Tokens by kind.
    pub tokens: Usage,
    /// Model calls.
    pub calls: u64,
    /// Dispatches whose first call was observed.
    pub dispatches: u64,
    /// Mean context tokens of a dispatch's first call; null with no dispatch.
    pub first_call_input_mean: Option<f64>,
    /// Mean context tokens per call; null with no call.
    pub context_per_call_mean: Option<f64>,
    /// Notional cost in USD; null when the model has no price.
    pub cost_usd: Option<f64>,
    /// Why `cost_usd` is null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_reason: Option<String>,
    /// Tokens per day over the window; set on overhead rows only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_per_day: Option<f64>,
}

/// One ticket with the pull requests merged in the window that it is attached to.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TicketCost {
    /// Tracker id.
    pub ticket: String,
    /// `owner/name#number` of each merged pull request.
    pub pull_requests: Vec<String>,
    /// Tokens by kind; null when no usage was recorded or a counter could not be read.
    pub tokens: Option<Usage>,
    /// Notional cost in USD; null when the tokens are null or a model has no price.
    pub cost_usd: Option<f64>,
    /// Why `tokens` or `cost_usd` is null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Usage by role, model and harness.
    pub breakdown: Vec<Breakdown>,
}

/// A tracker key that more than one registered program uses.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SharedKey {
    /// Tracker key.
    pub key: String,
    /// The programs that use it.
    pub programs: Vec<String>,
}

/// Registered programs by tracker key, or why the registry could not be read.
pub type KeyOwners = Result<BTreeMap<String, BTreeSet<String>>, String>;

/// What the `cost` family reads besides the snapshot's sources.
pub struct CostInput<'a> {
    /// Prometheus instant queries.
    pub source: &'a dyn CostSource,
    /// Registered programs by tracker key.
    pub key_owners: &'a KeyOwners,
}

/// The `cost` family of a retro record (FR-065).
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CostReport {
    /// `ok`, or `unavailable` with a reason and no rows.
    pub status: Status,
    /// Why the family is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Usage range of the ticket rows.
    pub lookback: String,
    /// Window of the merged pull requests and the overhead rows.
    pub window: String,
    /// Counting rule.
    pub query: String,
    /// One row per ticket attached to a pull request merged in the window.
    pub tickets: Vec<TicketCost>,
    /// Usage that names no ticket, over the window, by tracker key.
    pub overhead: Vec<Breakdown>,
    /// Why `overhead` is empty although usage may exist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overhead_reason: Option<String>,
    /// The program's tracker keys that other programs share; their overhead is not the
    /// program's alone.
    pub shared_keys: Vec<SharedKey>,
    /// Why `shared_keys` could not be determined.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_keys_reason: Option<String>,
}

type BreakdownKey = (Role, String, Harness);

#[derive(Clone, Default)]
struct Accumulated {
    tokens: Usage,
    calls: u64,
    dispatches: u64,
    first_call_input: u64,
}

/// Usage keyed by ticket (ticket rows) or tracker key (overhead), then role, model, harness.
type UsageMap = BTreeMap<String, BTreeMap<BreakdownKey, Accumulated>>;

/// Usage that could be read, and the reason for every ticket or key whose usage could not.
#[derive(Default)]
struct Grown {
    usage: UsageMap,
    broken: BTreeMap<String, String>,
}

/// Computes the `cost` family. A failed query or an uncovered source makes the whole family
/// unavailable; a counter that cannot be read exactly makes its own row unavailable. Neither
/// reads as zero.
#[implements("FR-065-AC-7", "FR-065-AC-9", "FR-065-AC-10")]
pub fn collect(
    config: &RetroConfig,
    frame: Frame,
    sources: &Sources<'_>,
    input: &CostInput<'_>,
) -> CostReport {
    let lookback_secs = config.cost.lookback_secs.max(frame.window_secs);
    let lookback = format_window(lookback_secs);
    let window = format_window(frame.window_secs);
    let (shared_keys, shared_keys_reason) = shared_keys(config, input.key_owners);
    let mut report = CostReport {
        status: Status::Unavailable,
        reason: None,
        query: format!(
            "counter value at the end minus the value at the start: over {lookback} for tickets attached to pull requests of {} merged in the last {window}, over {window} for overhead",
            config.repos.join(",")
        ),
        lookback,
        window,
        tickets: Vec::new(),
        overhead: Vec::new(),
        overhead_reason: None,
        shared_keys,
        shared_keys_reason,
    };
    match compute(config, frame, sources, input.source, lookback_secs) {
        Ok((tickets, overhead)) => {
            report.status = Status::Ok;
            report.tickets = tickets;
            match overhead {
                Ok(rows) => report.overhead = rows,
                Err(reason) => report.overhead_reason = Some(reason),
            }
        }
        Err(reason) => report.reason = Some(reason),
    }
    report
}

type Computed = (Vec<TicketCost>, Result<Vec<Breakdown>, String>);

fn compute(
    config: &RetroConfig,
    frame: Frame,
    sources: &Sources<'_>,
    cost: &dyn CostSource,
    lookback_secs: u64,
) -> Result<Computed, String> {
    let lookback = format_window(lookback_secs);
    let now = frame.now;
    coverage(cost, now, lookback_secs, &lookback)?;
    let merged = merged_tickets(config, frame, sources.linear, sources.github)?;
    let tickets = if merged.is_empty() {
        Grown::default()
    } else {
        growth(
            cost,
            &format!(
                "ticket=~\"{}\"",
                alternation(merged.keys().map(String::as_str))
            ),
            now - lookback_secs as f64,
            now,
            true,
        )?
    };
    let overhead_keys = config
        .linear_teams
        .iter()
        .map(String::as_str)
        .chain([UNATTRIBUTED_KEY]);
    let overhead = growth(
        cost,
        &format!("key=~\"{}\",ticket=\"\"", alternation(overhead_keys)),
        now - frame.window_secs as f64,
        now,
        false,
    )?;
    let days = frame.window_secs as f64 / 86_400.0;
    let overhead = if overhead.broken.is_empty() {
        Ok(overhead_rows(overhead.usage, days, &config.cost.prices))
    } else {
        Err(overhead.broken.into_values().collect::<Vec<_>>().join("; "))
    };
    Ok((
        ticket_rows(
            merged,
            &tickets,
            &config.cost.prices,
            "no usage recorded on the hosts that report",
        ),
        overhead,
    ))
}

/// The program's tracker keys that another registered program also uses.
#[implements("FR-065-AC-10")]
fn shared_keys(config: &RetroConfig, owners: &KeyOwners) -> (Vec<SharedKey>, Option<String>) {
    match owners {
        Ok(owners) => (
            config
                .linear_teams
                .iter()
                .filter_map(|key| {
                    let programs = owners.get(key)?;
                    (programs.len() > 1).then(|| SharedKey {
                        key: key.clone(),
                        programs: programs.iter().cloned().collect(),
                    })
                })
                .collect(),
            None,
        ),
        Err(reason) => (
            Vec::new(),
            Some(format!("program registry unreadable: {reason}")),
        ),
    }
}

/// Overhead rows by tracker key, with tokens per day over a window of `days`.
fn overhead_rows(usage: UsageMap, days: f64, prices: &BTreeMap<String, Price>) -> Vec<Breakdown> {
    usage
        .into_iter()
        .flat_map(|(key, rows)| rows.into_iter().map(move |row| (key.clone(), row)))
        .map(|(key, (breakdown_key, acc))| {
            let mut row = breakdown(breakdown_key, acc, prices);
            row.key = Some(key);
            row.tokens_per_day = (days > 0.0).then(|| total_tokens(&row.tokens) as f64 / days);
            row
        })
        .collect()
}

/// One row per ticket of `tickets`, with its pull requests and its usage priced. A ticket
/// whose counters could not be read, or with no usage at all, has null tokens and cost with
/// the reason.
fn ticket_rows(
    tickets: BTreeMap<String, BTreeSet<String>>,
    grown: &Grown,
    prices: &BTreeMap<String, Price>,
    no_usage: &str,
) -> Vec<TicketCost> {
    let mut out = Vec::new();
    for (ticket, pull_requests) in tickets {
        let pull_requests = pull_requests.into_iter().collect();
        let key = ticket.to_uppercase();
        let rows: Vec<Breakdown> = grown
            .usage
            .get(&key)
            .into_iter()
            .flatten()
            .map(|(key, acc)| breakdown(key.clone(), acc.clone(), prices))
            .collect();
        let unreadable = grown.broken.get(&key).cloned();
        if unreadable.is_some() || rows.is_empty() {
            out.push(TicketCost {
                ticket,
                pull_requests,
                tokens: None,
                cost_usd: None,
                reason: Some(unreadable.unwrap_or_else(|| no_usage.to_owned())),
                breakdown: Vec::new(),
            });
            continue;
        }
        let mut tokens = Usage::default();
        for row in &rows {
            tokens = add(tokens, &row.tokens);
        }
        let unpriced: BTreeSet<&str> = rows
            .iter()
            .filter(|row| row.cost_usd.is_none())
            .map(|row| row.model.as_str())
            .collect();
        let (cost_usd, reason) = if unpriced.is_empty() {
            (Some(rows.iter().filter_map(|row| row.cost_usd).sum()), None)
        } else {
            (
                None,
                Some(format!(
                    "no price for model {}",
                    unpriced.into_iter().collect::<Vec<_>>().join(", ")
                )),
            )
        };
        out.push(TicketCost {
            ticket,
            pull_requests,
            tokens: Some(tokens),
            cost_usd,
            reason,
            breakdown: rows,
        });
    }
    out
}

fn add(mut sum: Usage, other: &Usage) -> Usage {
    sum.input += other.input;
    sum.cache_write += other.cache_write;
    sum.cache_read += other.cache_read;
    sum.output += other.output;
    sum
}

fn total_tokens(usage: &Usage) -> u64 {
    TokenKind::ALL.iter().map(|kind| usage.get(*kind)).sum()
}

fn breakdown(key: BreakdownKey, acc: Accumulated, prices: &BTreeMap<String, Price>) -> Breakdown {
    let (role, model, harness) = key;
    let price = prices.get(&model);
    Breakdown {
        key: None,
        cost_usd: price.map(|price| price.cost(&acc.tokens)),
        cost_reason: price
            .is_none()
            .then(|| format!("no price for model {model}")),
        first_call_input_mean: (acc.dispatches > 0)
            .then(|| acc.first_call_input as f64 / acc.dispatches as f64),
        context_per_call_mean: (acc.calls > 0)
            .then(|| acc.tokens.context() as f64 / acc.calls as f64),
        role,
        model,
        harness,
        tokens: acc.tokens,
        calls: acc.calls,
        dispatches: acc.dispatches,
        tokens_per_day: None,
    }
}

/// Fails unless every harness source was up for the whole lookback, every exporter that served
/// session series inside the lookback is still served at its end, every exporter has counted
/// since before the lookback started, and the lookback plus [`RETENTION_MARGIN_SECS`] is below
/// every collector's series retention, so no series a reader needs was dropped inside the range.
#[implements("FR-065-AC-9")]
fn coverage(
    cost: &dyn CostSource,
    now: f64,
    lookback_secs: u64,
    lookback: &str,
) -> Result<(), String> {
    let up = cost.query(
        &format!("min by (harness) (min_over_time({SOURCE_UP_METRIC}[{lookback}]))"),
        now,
    )?;
    for harness in Harness::ALL {
        let value = up
            .iter()
            .find(|s| s.labels.get("harness").map(String::as_str) == Some(harness.as_str()))
            .map(|s| s.value);
        match value {
            Some(v) if v >= 1.0 => {}
            Some(_) => {
                return Err(format!(
                    "the {} session source was down within the last {lookback}",
                    harness.as_str()
                ));
            }
            None => {
                return Err(format!(
                    "no {SOURCE_UP_METRIC} series for harness {} within the last {lookback}",
                    harness.as_str()
                ));
            }
        }
    }
    absent_exporters(cost, now, lookback)?;
    retention(cost, now, lookback_secs, lookback)?;
    let since = cost.query(&format!("max({COUNTING_SINCE_METRIC})"), now)?;
    let start = now - lookback_secs as f64;
    match since.first() {
        Some(sample) if sample.value <= start => Ok(()),
        Some(_) => Err(format!(
            "a session collector started counting inside the last {lookback}"
        )),
        None => Err(format!("no {COUNTING_SINCE_METRIC} series")),
    }
}

/// Every exporter that served [`SOURCE_UP_METRIC`] at any time in the lookback must have a sample
/// at its end: the series of one that is gone have no value at either end and would drop out of
/// the sums unseen, and which rows they belong to cannot be told.
fn absent_exporters(cost: &dyn CostSource, now: f64, lookback: &str) -> Result<(), String> {
    let exporters = |samples: Vec<Sample>| -> BTreeSet<String> {
        samples
            .iter()
            .map(|sample| exporter(&sample.labels))
            .collect()
    };
    let in_range = exporters(cost.query(
        &format!("last_over_time({SOURCE_UP_METRIC}[{lookback}])"),
        now,
    )?);
    let at_end = exporters(cost.query(SOURCE_UP_METRIC, now)?);
    let missing: Vec<String> = in_range.difference(&at_end).cloned().collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{} exporter instance(s) served session series within the last {lookback} but have no sample at the snapshot ({}), so their usage cannot be read",
        missing.len(),
        missing.join("; ")
    ))
}

/// The lookback plus [`RETENTION_MARGIN_SECS`] must be below every collector's series
/// retention. A series is dropped only after the retention without growth, so a series a reader
/// sees at the range start and not at its end did not grow inside the range, and a series counted
/// again after being dropped is a new series with its own `born` label.
fn retention(
    cost: &dyn CostSource,
    now: f64,
    lookback_secs: u64,
    lookback: &str,
) -> Result<(), String> {
    let shortest = cost
        .query(RETENTION_METRIC, now)?
        .iter()
        .map(|sample| sample.value)
        .reduce(f64::min)
        .ok_or_else(|| format!("no {RETENTION_METRIC} series"))?;
    if ((lookback_secs + RETENTION_MARGIN_SECS) as f64) < shortest {
        return Ok(());
    }
    Err(format!(
        "the lookback {lookback} plus a one-day margin is not below the collector series retention of {shortest} seconds, so a series could be dropped and counted again inside the range"
    ))
}

/// Labels a session series sets itself; the rest name the exporter that served it.
const SERIES_LABELS: [&str; 8] = [
    "__name__", "key", "ticket", "role", "model", "harness", "kind", BORN_LABEL,
];

/// The exporter a sample came from: its labels other than the series' own.
fn exporter(labels: &BTreeMap<String, String>) -> String {
    labels
        .iter()
        .filter(|(name, _)| !SERIES_LABELS.contains(&name.as_str()))
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// A counter sample as a whole count.
fn count(value: f64) -> Option<u64> {
    (value.is_finite() && value >= 0.0 && value.fract() == 0.0).then_some(value as u64)
}

/// How much each series matching `selector` grew from `start` to `end`: the counter value at
/// `end` minus the value at `start`. The collector keeps its counters across restarts, so a
/// series absent at `start` from an exporter that was serving then had not been born and
/// started at zero. A series present at `start` and absent at `end` from an exporter served at
/// `end` was dropped after the series retention without growth, which [`retention`] puts
/// before `start`, so it grew by zero. A counter that went down, a series whose exporter stopped
/// being served, or a series from an exporter not served at `start` makes its ticket or key
/// unreadable instead.
#[implements("FR-065-AC-7", "FR-065-AC-9")]
fn growth(
    cost: &dyn CostSource,
    selector: &str,
    start: f64,
    end: f64,
    by_ticket: bool,
) -> Result<Grown, String> {
    let serving: BTreeSet<String> = cost
        .query(SOURCE_UP_METRIC, start)?
        .iter()
        .map(|sample| exporter(&sample.labels))
        .collect();
    let serving_at_end: BTreeSet<String> = cost
        .query(SOURCE_UP_METRIC, end)?
        .iter()
        .map(|sample| exporter(&sample.labels))
        .collect();
    let mut grown = Grown::default();
    for metric in [
        TOKENS_METRIC,
        CALLS_METRIC,
        DISPATCHES_METRIC,
        FIRST_CALL_METRIC,
    ] {
        let expression = format!("{metric}{{{selector}}}");
        let index = |samples: Vec<Sample>| -> BTreeMap<BTreeMap<String, String>, f64> {
            samples
                .into_iter()
                .map(|mut sample| {
                    sample.labels.remove("__name__");
                    (sample.labels, sample.value)
                })
                .collect()
        };
        let at_end = index(cost.query(&expression, end)?);
        let at_start = index(cost.query(&expression, start)?);
        let identities: BTreeSet<&BTreeMap<String, String>> =
            at_end.keys().chain(at_start.keys()).collect();
        for labels in identities {
            let label = |name: &str| labels.get(name).cloned().unwrap_or_default();
            let outer = if by_ticket {
                label("ticket").to_uppercase()
            } else {
                label("key")
            };
            let described = || {
                format!(
                    "{metric} role={} model={} harness={}",
                    label("role"),
                    label("model"),
                    label("harness")
                )
            };
            let value = match (at_end.get(labels).copied(), at_start.get(labels).copied()) {
                (Some(last), Some(first)) => match (count(last), count(first)) {
                    (Some(last), Some(first)) if last >= first => Ok(last - first),
                    (Some(_), Some(_)) => {
                        Err(format!("{} went down inside the window", described()))
                    }
                    _ => Err(format!("{} is not a whole count", described())),
                },
                (Some(last), None) if serving.contains(&exporter(labels)) => {
                    count(last).ok_or_else(|| format!("{} is not a whole count", described()))
                }
                (Some(_), None) => Err(format!(
                    "{} has no value at the window start because its exporter was not served then",
                    described()
                )),
                (None, Some(first)) if serving_at_end.contains(&exporter(labels)) => count(first)
                    .map(|_| 0)
                    .ok_or_else(|| format!("{} is not a whole count", described())),
                (None, _) => Err(format!(
                    "{} stopped being served inside the window",
                    described()
                )),
            };
            match value {
                Ok(value) => {
                    let acc = entry(&mut grown.usage, labels, outer)?;
                    match metric {
                        TOKENS_METRIC => {
                            let kind = TokenKind::parse(&label("kind")).ok_or_else(|| {
                                format!("{TOKENS_METRIC} sample has no known kind")
                            })?;
                            match kind {
                                TokenKind::Input => acc.tokens.input += value,
                                TokenKind::CacheWrite => acc.tokens.cache_write += value,
                                TokenKind::CacheRead => acc.tokens.cache_read += value,
                                TokenKind::Output => acc.tokens.output += value,
                            }
                        }
                        CALLS_METRIC => acc.calls += value,
                        DISPATCHES_METRIC => acc.dispatches += value,
                        _ => acc.first_call_input += value,
                    }
                }
                Err(reason) => {
                    grown.broken.entry(outer).or_insert(reason);
                }
            }
        }
    }
    // A ticket or key with any unreadable counter has none of its rows reported.
    for outer in grown.broken.keys() {
        grown.usage.remove(outer);
    }
    Ok(grown)
}

/// The accumulator a sample's labels select under `outer`.
fn entry<'a>(
    out: &'a mut UsageMap,
    labels: &BTreeMap<String, String>,
    outer: String,
) -> Result<&'a mut Accumulated, String> {
    let label = |name: &str| labels.get(name).cloned().unwrap_or_default();
    let role = Role::parse(&label("role")).ok_or_else(|| {
        format!(
            "{TOKENS_METRIC} sample has unknown role {:?}",
            label("role")
        )
    })?;
    let harness = match label("harness").as_str() {
        "claude" => Harness::Claude,
        "codex" => Harness::Codex,
        other => return Err(format!("sample has unknown harness {other:?}")),
    };
    Ok(out
        .entry(outer)
        .or_default()
        .entry((role, label("model"), harness))
        .or_default())
}

/// A fully anchored Prometheus alternation of literal values.
fn alternation<'a>(values: impl IntoIterator<Item = &'a str>) -> String {
    values
        .into_iter()
        .map(regex_escape)
        .collect::<Vec<_>>()
        .join("|")
}

fn regex_escape(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let special = "\\.+*?()|[]{}^$\"".contains(c);
            special.then_some('\\').into_iter().chain([c])
        })
        .collect()
}

/// Tickets attached to a pull request of the program's repositories merged in the window,
/// with those pull requests.
fn merged_tickets(
    config: &RetroConfig,
    frame: Frame,
    linear: &dyn LinearSource,
    github: &dyn GithubSource,
) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let start = frame.now - frame.window_secs as f64;
    let mut merged = BTreeSet::new();
    for repo in &config.repos {
        for pr in github
            .pull_requests(repo, start)
            .map_err(|error| format!("GitHub unavailable: {repo}: {error}"))?
        {
            if pr.merged_at.is_some_and(|at| frame.contains(at)) {
                merged.insert((pr.repo.to_lowercase(), pr.number));
            }
        }
    }
    let snapshot = linear
        .workspace(start)
        .map_err(|error| format!("Linear unavailable: {error}"))?;
    let mut tickets: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for issue in &snapshot.issues {
        let attached: Vec<(String, u64)> = issue
            .attachment_urls
            .iter()
            .filter_map(|url| pull_request_ref(url))
            .filter(|(repo, number)| merged.contains(&(repo.to_lowercase(), *number)))
            .collect();
        if attached.is_empty() {
            continue;
        }
        if !issue.attachments_complete {
            return Err(format!(
                "Linear unavailable: attachments of {} were not fully read",
                issue.identifier
            ));
        }
        tickets
            .entry(issue.identifier.to_uppercase())
            .or_default()
            .extend(
                attached
                    .into_iter()
                    .map(|(repo, number)| format!("{repo}#{number}")),
            );
    }
    Ok(tickets)
}

/// Text lines of the family.
pub fn render_text(report: &CostReport) -> String {
    if report.status == Status::Unavailable {
        return format!(
            "cost unavailable {}",
            report.reason.as_deref().unwrap_or("no reason recorded")
        );
    }
    let mut lines = Vec::new();
    for row in &report.tickets {
        lines.push(ticket_line(row));
    }
    if let Some(reason) = &report.overhead_reason {
        lines.push(format!("cost overhead unavailable {reason}"));
    }
    lines.extend(report.overhead.iter().map(overhead_line));
    lines.extend(shared_key_lines(
        &report.shared_keys,
        report.shared_keys_reason.as_deref(),
    ));
    if report.tickets.is_empty() && report.overhead.is_empty() && report.overhead_reason.is_none() {
        lines.push(format!(
            "cost ok no merged pull request in the last {} and no overhead",
            report.window
        ));
    }
    lines.join("\n")
}

fn usd(value: Option<f64>, reason: Option<&str>) -> String {
    match value {
        Some(value) => format!("{value:.2}"),
        None => format!("unavailable ({})", reason.unwrap_or("no price")),
    }
}

fn ticket_line(row: &TicketCost) -> String {
    let prs = if row.pull_requests.is_empty() {
        "-".to_owned()
    } else {
        row.pull_requests.join(",")
    };
    match &row.tokens {
        Some(tokens) => format!(
            "cost {} prs={prs} tokens={} cost_usd={}",
            row.ticket,
            total_tokens(tokens),
            usd(row.cost_usd, row.reason.as_deref())
        ),
        None => format!(
            "cost {} prs={prs} tokens=unavailable cost_usd=unavailable ({})",
            row.ticket,
            row.reason.as_deref().unwrap_or("no reason recorded")
        ),
    }
}

fn overhead_line(row: &Breakdown) -> String {
    format!(
        "cost overhead key={} role={} model={} harness={} tokens_per_day={:.0} cost_usd={}",
        row.key.as_deref().unwrap_or("-"),
        row.role.as_str(),
        row.model,
        row.harness.as_str(),
        row.tokens_per_day.unwrap_or_default(),
        usd(row.cost_usd, row.cost_reason.as_deref())
    )
}

fn shared_key_lines(shared: &[SharedKey], reason: Option<&str>) -> Vec<String> {
    let mut lines: Vec<String> = shared
        .iter()
        .map(|key| {
            format!(
                "shared key {}: programs {}; its tickets and overhead are not this program's alone",
                key.key,
                key.programs.join(", ")
            )
        })
        .collect();
    if let Some(reason) = reason {
        lines.push(format!("shared keys unknown: {reason}"));
    }
    lines
}

/// One harness source of a local report.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LocalSourceStatus {
    /// Harness.
    pub harness: Harness,
    /// Directory read.
    pub path: Option<String>,
    /// `ok`, or `unavailable` with a reason.
    pub status: Status,
    /// Why the source was not read completely.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// `retro cost-local`: usage read directly from this host's session files for a stated window
/// (FR-065). It writes no collector state and changes no exported counter.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LocalCostReport {
    /// Plain statement of what the report covers.
    pub coverage: String,
    /// Program whose usage is reported.
    pub program: String,
    /// Window start, UTC.
    pub since: String,
    /// Window end (exclusive), UTC.
    pub until: String,
    /// `ok`, or `unavailable` with a reason and no rows when a session source was not read
    /// completely or the tracker keys are not all known.
    pub status: Status,
    /// Why the report is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The session sources read.
    pub sources: Vec<LocalSourceStatus>,
    /// `ok` when tickets were joined to pull requests merged in the window.
    pub pull_request_join: Status,
    /// Why the join is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pull_request_join_reason: Option<String>,
    /// One row per ticket of the program's tracker keys with usage in the window, and per
    /// ticket attached to a pull request of the program merged in it.
    pub tickets: Vec<TicketCost>,
    /// Usage that names no ticket, by tracker key, with tokens per day over the window.
    pub overhead: Vec<Breakdown>,
    /// The program's tracker keys that other programs share: their tickets and overhead may
    /// belong to another program.
    pub shared_keys: Vec<SharedKey>,
}

/// Builds the local report from usage read by [`crate::session_cost::read_local`]. The join
/// to merged pull requests uses the same rule as the snapshot family; when it cannot be read
/// the tickets are still reported and the join is `unavailable`. When the registered programs
/// cannot be read, the other programs' tracker keys are unknown, so their tickets could read
/// as this program's overhead: the report is unavailable.
#[implements("FR-065-AC-11", "FR-065-AC-12")]
pub fn local_report(
    config: &RetroConfig,
    window: (f64, f64),
    usage: &crate::session_cost::LocalUsage,
    joins: (&dyn LinearSource, &dyn GithubSource),
    key_owners: &KeyOwners,
) -> LocalCostReport {
    let (since, until) = window;
    let (linear, github) = joins;
    let sources: Vec<LocalSourceStatus> = usage
        .sources
        .iter()
        .map(|(harness, (path, result))| LocalSourceStatus {
            harness: *harness,
            path: path.as_ref().map(|p| p.display().to_string()),
            status: if result.is_ok() {
                Status::Ok
            } else {
                Status::Unavailable
            },
            reason: result.as_ref().err().cloned(),
        })
        .collect();
    let since_text = crate::drift::format_timestamp(since);
    let until_text = crate::drift::format_timestamp(until);
    let (shared, _) = shared_keys(config, key_owners);
    let mut report = LocalCostReport {
        coverage: format!(
            "this host only: session files on this machine, calls from {since_text} up to {until_text}; other hosts and other windows are not included"
        ),
        program: config.team.clone(),
        since: since_text,
        until: until_text,
        status: Status::Ok,
        reason: None,
        sources,
        pull_request_join: Status::Unavailable,
        pull_request_join_reason: None,
        tickets: Vec::new(),
        overhead: Vec::new(),
        shared_keys: shared,
    };
    if let Err(reason) = key_owners {
        report.status = Status::Unavailable;
        report.reason = Some(format!(
            "program registry unreadable, so other programs' ticket keys are unknown: {reason}"
        ));
        return report;
    }
    if let Some(failed) = report
        .sources
        .iter()
        .find(|s| s.status == Status::Unavailable)
    {
        report.status = Status::Unavailable;
        report.reason = Some(format!(
            "the {} session source was not read completely: {}",
            failed.harness.as_str(),
            failed.reason.as_deref().unwrap_or("no reason recorded")
        ));
        return report;
    }
    let mut tickets = Grown::default();
    let mut overhead = UsageMap::new();
    for (key, counts) in &usage.series {
        let ours = config
            .linear_teams
            .iter()
            .any(|team| team.eq_ignore_ascii_case(&key.key));
        let target = if key.ticket.is_empty() {
            if !ours && key.key != UNATTRIBUTED_KEY {
                continue;
            }
            overhead.entry(key.key.clone()).or_default()
        } else {
            if !ours {
                continue;
            }
            tickets.usage.entry(key.ticket.to_uppercase()).or_default()
        };
        let acc = target
            .entry((key.role, key.model.clone(), key.harness))
            .or_default();
        acc.tokens = add(acc.tokens, &counts.usage);
        acc.calls += counts.calls;
        acc.dispatches += counts.dispatches;
        acc.first_call_input += counts.first_call_input;
    }
    let window_secs = (until - since).max(0.0);
    let frame = Frame {
        now: until,
        window_secs: window_secs as u64,
        end_exclusive: true,
    };
    let mut rows: BTreeMap<String, BTreeSet<String>> = tickets
        .usage
        .keys()
        .map(|t| (t.clone(), BTreeSet::new()))
        .collect();
    match merged_tickets(config, frame, linear, github) {
        Ok(merged) => {
            report.pull_request_join = Status::Ok;
            for (ticket, prs) in merged {
                rows.entry(ticket).or_default().extend(prs);
            }
        }
        Err(reason) => report.pull_request_join_reason = Some(reason),
    }
    report.tickets = ticket_rows(
        rows,
        &tickets,
        &config.cost.prices,
        "no usage recorded on this host in the window",
    );
    report.overhead = overhead_rows(overhead, window_secs / 86_400.0, &config.cost.prices);
    report
}

/// Text lines of the local report.
pub fn render_local_text(report: &LocalCostReport) -> String {
    let mut lines = vec![
        format!("coverage: {}", report.coverage),
        format!("program: {}", report.program),
    ];
    for source in &report.sources {
        lines.push(format!(
            "source {} {} {}",
            source.harness.as_str(),
            source.path.as_deref().unwrap_or("-"),
            source.reason.as_deref().unwrap_or("ok")
        ));
    }
    if report.status == Status::Unavailable {
        lines.push(format!(
            "cost unavailable {}",
            report.reason.as_deref().unwrap_or("no reason recorded")
        ));
        return lines.join("\n");
    }
    if report.pull_request_join == Status::Unavailable {
        lines.push(format!(
            "pull request join unavailable: {}",
            report
                .pull_request_join_reason
                .as_deref()
                .unwrap_or("no reason recorded")
        ));
    }
    for row in &report.tickets {
        lines.push(ticket_line(row));
        for part in &row.breakdown {
            lines.push(format!(
                "  role={} model={} harness={} tokens={} calls={} dispatches={} first_call_input_mean={} context_per_call_mean={} cost_usd={}",
                part.role.as_str(),
                part.model,
                part.harness.as_str(),
                total_tokens(&part.tokens),
                part.calls,
                part.dispatches,
                part.first_call_input_mean.map_or("-".to_owned(), |v| format!("{v:.0}")),
                part.context_per_call_mean.map_or("-".to_owned(), |v| format!("{v:.0}")),
                usd(part.cost_usd, part.cost_reason.as_deref())
            ));
        }
    }
    lines.extend(report.overhead.iter().map(overhead_line));
    lines.extend(shared_key_lines(&report.shared_keys, None));
    lines.join("\n")
}

/// A local-report window bound: a duration back from `now` (`7d`), a UTC date (`2026-12-01`)
/// or a UTC timestamp (`2026-12-01T06:00:00Z`).
#[implements("FR-065-AC-11")]
pub fn parse_bound(text: &str, now: f64) -> Result<f64, super::RetroError> {
    if let Ok(seconds) = super::parse_window(text) {
        return Ok(now - seconds as f64);
    }
    if text.len() == 10 {
        return super::parse_day(text);
    }
    crate::drift::timestamp_epoch(text).map_err(|_| super::RetroError::Date(text.to_owned()))
}
