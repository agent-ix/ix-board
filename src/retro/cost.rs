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
    CALLS_METRIC, COUNTING_SINCE_METRIC, DISPATCHES_METRIC, FIRST_CALL_METRIC, Harness, Role,
    SOURCE_UP_METRIC, TOKENS_METRIC, TokenKind, Usage,
};

/// Default usage range for a merged pull request's ticket.
pub const DEFAULT_LOOKBACK_SECS: u64 = 7 * 86_400;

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
    /// Tokens by kind over the lookback.
    pub tokens: Usage,
    /// Notional cost in USD; null when a model in the breakdown has no price.
    pub cost_usd: Option<f64>,
    /// Why `cost_usd` is null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_reason: Option<String>,
    /// Usage by role, model and harness.
    pub breakdown: Vec<Breakdown>,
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
    /// Usage that names no ticket, over the window.
    pub overhead: Vec<Breakdown>,
}

type BreakdownKey = (Role, String, Harness);

#[derive(Default)]
struct Accumulated {
    tokens: Usage,
    calls: u64,
    dispatches: u64,
    first_call_input: u64,
}

/// Computes the `cost` family. Any unreadable or uncovered source makes the whole family
/// unavailable rather than a partial or zero value.
#[implements("FR-065-AC-7", "FR-065-AC-9", "FR-065-AC-10")]
pub fn collect(
    config: &RetroConfig,
    frame: Frame,
    sources: &Sources<'_>,
    cost: &dyn CostSource,
) -> CostReport {
    let lookback_secs = config.cost.lookback_secs.max(frame.window_secs);
    let lookback = format_window(lookback_secs);
    let window = format_window(frame.window_secs);
    let mut report = CostReport {
        status: Status::Unavailable,
        reason: None,
        query: format!(
            "{TOKENS_METRIC} increase over {lookback} for tickets attached to pull requests of {} merged in the last {window}; overhead is ticket-less usage over {window}",
            config.repos.join(",")
        ),
        lookback,
        window,
        tickets: Vec::new(),
        overhead: Vec::new(),
    };
    match compute(config, frame, sources, cost, lookback_secs) {
        Ok((tickets, overhead)) => {
            report.status = Status::Ok;
            report.tickets = tickets;
            report.overhead = overhead;
        }
        Err(reason) => report.reason = Some(reason),
    }
    report
}

fn compute(
    config: &RetroConfig,
    frame: Frame,
    sources: &Sources<'_>,
    cost: &dyn CostSource,
    lookback_secs: u64,
) -> Result<(Vec<TicketCost>, Vec<Breakdown>), String> {
    let lookback = format_window(lookback_secs);
    let window = format_window(frame.window_secs);
    let now = frame.now;
    coverage(cost, now, lookback_secs, &lookback)?;
    let merged = merged_tickets(config, frame, sources.linear, sources.github)?;
    let program = format!("(?i){}", regex_escape(&config.team));
    let ticket_usage = usage(cost, now, &program, "ticket!=\"\"", &lookback, true)?;
    let overhead_usage = usage(cost, now, &program, "ticket=\"\"", &window, false)?;
    let days = frame.window_secs as f64 / 86_400.0;
    Ok((
        ticket_rows(merged, &ticket_usage, &config.cost.prices),
        overhead_rows(overhead_usage, days, &config.cost.prices),
    ))
}

/// Overhead rows with tokens per day over a window of `days`.
fn overhead_rows(usage: UsageMap, days: f64, prices: &BTreeMap<String, Price>) -> Vec<Breakdown> {
    usage
        .into_values()
        .flat_map(BTreeMap::into_iter)
        .map(|(key, acc)| {
            let mut row = breakdown(key, acc, prices);
            row.tokens_per_day = (days > 0.0).then(|| total_tokens(&row.tokens) as f64 / days);
            row
        })
        .collect()
}

/// One row per ticket of `tickets`, with its pull requests and its usage priced.
fn ticket_rows(
    tickets: BTreeMap<String, BTreeSet<String>>,
    usage: &UsageMap,
    prices: &BTreeMap<String, Price>,
) -> Vec<TicketCost> {
    let mut out = Vec::new();
    for (ticket, pull_requests) in tickets {
        let rows: Vec<Breakdown> = usage
            .get(&ticket.to_uppercase())
            .into_iter()
            .flatten()
            .map(|(key, acc)| breakdown(key.clone(), acc.clone_totals(), prices))
            .collect();
        let mut tokens = Usage::default();
        for row in &rows {
            tokens = add(tokens, &row.tokens);
        }
        let unpriced: BTreeSet<&str> = rows
            .iter()
            .filter(|row| row.cost_usd.is_none())
            .map(|row| row.model.as_str())
            .collect();
        let (cost_usd, cost_reason) = if unpriced.is_empty() {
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
            pull_requests: pull_requests.into_iter().collect(),
            tokens,
            cost_usd,
            cost_reason,
            breakdown: rows,
        });
    }
    out
}

impl Accumulated {
    fn clone_totals(&self) -> Self {
        Self {
            tokens: self.tokens,
            calls: self.calls,
            dispatches: self.dispatches,
            first_call_input: self.first_call_input,
        }
    }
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

/// Fails unless every harness source was up for the whole lookback and every exporter has
/// counted since before the lookback started.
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

/// Usage over `range`, keyed by upper-case ticket (empty when `by_ticket` is false) and then
/// by role, model and harness.
fn usage(
    cost: &dyn CostSource,
    now: f64,
    program: &str,
    ticket_matcher: &str,
    range: &str,
    by_ticket: bool,
) -> Result<UsageMap, String> {
    let selector = format!("{{program=~\"{program}\",{ticket_matcher}}}");
    let by = "ticket, role, model, harness";
    let mut out = UsageMap::new();
    for sample in cost.query(
        &format!("sum by ({by}, kind) (increase({TOKENS_METRIC}{selector}[{range}]))"),
        now,
    )? {
        let kind = sample
            .labels
            .get("kind")
            .and_then(|k| TokenKind::parse(k))
            .ok_or_else(|| format!("{TOKENS_METRIC} sample has no known kind"))?;
        let value = count(sample.value)?;
        let acc = entry(&mut out, &sample.labels, by_ticket)?;
        match kind {
            TokenKind::Input => acc.tokens.input += value,
            TokenKind::CacheWrite => acc.tokens.cache_write += value,
            TokenKind::CacheRead => acc.tokens.cache_read += value,
            TokenKind::Output => acc.tokens.output += value,
        }
    }
    for metric in [CALLS_METRIC, DISPATCHES_METRIC, FIRST_CALL_METRIC] {
        for sample in cost.query(
            &format!("sum by ({by}) (increase({metric}{selector}[{range}]))"),
            now,
        )? {
            let value = count(sample.value)?;
            let acc = entry(&mut out, &sample.labels, by_ticket)?;
            match metric {
                CALLS_METRIC => acc.calls += value,
                DISPATCHES_METRIC => acc.dispatches += value,
                _ => acc.first_call_input += value,
            }
        }
    }
    Ok(out)
}

type UsageMap = BTreeMap<String, BTreeMap<BreakdownKey, Accumulated>>;

/// The accumulator a sample's labels select.
fn entry<'a>(
    out: &'a mut UsageMap,
    labels: &BTreeMap<String, String>,
    by_ticket: bool,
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
    let ticket = if by_ticket {
        label("ticket").to_uppercase()
    } else {
        String::new()
    };
    Ok(out
        .entry(ticket)
        .or_default()
        .entry((role, label("model"), harness))
        .or_default())
}

/// A counter increase rounded to a whole count; Prometheus extrapolates increases.
fn count(value: f64) -> Result<u64, String> {
    if !value.is_finite() || value < 0.0 {
        return Err(format!("counter increase {value} is not a count"));
    }
    Ok(value.round() as u64)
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
    let usd = |value: Option<f64>, reason: &Option<String>| match value {
        Some(value) => format!("{value:.2}"),
        None => format!("unavailable ({})", reason.as_deref().unwrap_or("no price")),
    };
    let mut lines: Vec<String> = report
        .tickets
        .iter()
        .map(|row| {
            format!(
                "cost {} prs={} tokens={} cost_usd={}",
                row.ticket,
                row.pull_requests.join(","),
                total_tokens(&row.tokens),
                usd(row.cost_usd, &row.cost_reason)
            )
        })
        .collect();
    lines.extend(report.overhead.iter().map(|row| {
        format!(
            "cost overhead role={} model={} harness={} tokens_per_day={:.0} cost_usd={}",
            row.role.as_str(),
            row.model,
            row.harness.as_str(),
            row.tokens_per_day.unwrap_or_default(),
            usd(row.cost_usd, &row.cost_reason)
        )
    }));
    if lines.is_empty() {
        lines.push(format!(
            "cost ok no merged pull request in the last {} and no overhead",
            report.window
        ));
    }
    lines.join("\n")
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
    /// completely.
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
    /// One row per ticket with usage in the window or a pull request merged in it.
    pub tickets: Vec<TicketCost>,
    /// Usage that names no ticket, with tokens per day over the window.
    pub overhead: Vec<Breakdown>,
}

/// Builds the local report from usage read by [`crate::session_cost::read_local`]. The join
/// to merged pull requests uses the same rule as the snapshot family; when it cannot be read
/// the tickets are still reported and the join is `unavailable`.
#[implements("FR-065-AC-11", "FR-065-AC-12")]
pub fn local_report(
    config: &RetroConfig,
    since: f64,
    until: f64,
    usage: &crate::session_cost::LocalUsage,
    linear: &dyn LinearSource,
    github: &dyn GithubSource,
) -> LocalCostReport {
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
    };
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
    let mut tickets = UsageMap::new();
    let mut overhead = UsageMap::new();
    for (key, counts) in &usage.series {
        if !key.program.eq_ignore_ascii_case(&config.team) {
            continue;
        }
        let target = if key.ticket.is_empty() {
            &mut overhead
        } else {
            &mut tickets
        };
        let acc = target
            .entry(key.ticket.to_uppercase())
            .or_default()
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
    report.tickets = ticket_rows(rows, &tickets, &config.cost.prices);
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
    let usd = |value: Option<f64>, reason: &Option<String>| match value {
        Some(value) => format!("{value:.2}"),
        None => format!("unavailable ({})", reason.as_deref().unwrap_or("no price")),
    };
    for row in &report.tickets {
        let prs = if row.pull_requests.is_empty() {
            "-".to_owned()
        } else {
            row.pull_requests.join(",")
        };
        lines.push(format!(
            "cost {} prs={prs} tokens={} cost_usd={}",
            row.ticket,
            total_tokens(&row.tokens),
            usd(row.cost_usd, &row.cost_reason)
        ));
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
                usd(part.cost_usd, &part.cost_reason)
            ));
        }
    }
    for row in &report.overhead {
        lines.push(format!(
            "cost overhead role={} model={} harness={} tokens_per_day={:.0} cost_usd={}",
            row.role.as_str(),
            row.model,
            row.harness.as_str(),
            row.tokens_per_day.unwrap_or_default(),
            usd(row.cost_usd, &row.cost_reason)
        ));
    }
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
