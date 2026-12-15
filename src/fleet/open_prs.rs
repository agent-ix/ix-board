// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The open-PR record: the tick's scan of a program's open pull requests, kept in the relay's
//! Redis for `record_bound` so `fleet status` and `scope blocks` read it without a GitHub
//! request.

use std::time::Duration;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::FleetConfig;
use super::github::OpenPullRequest;

/// One open pull request in the record.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OpenPr {
    /// Web URL.
    pub url: String,
    /// Title.
    pub title: String,
    /// Head branch.
    pub head_ref: String,
}

impl From<OpenPullRequest> for OpenPr {
    fn from(pr: OpenPullRequest) -> Self {
        Self {
            url: pr.url,
            title: pr.title,
            head_ref: pr.head_ref_name,
        }
    }
}

/// A program's open pull requests as one tick scanned them.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OpenPrRecord {
    /// When the scan finished, in relay milliseconds.
    pub at_ms: i64,
    /// The repositories scanned, `owner/name`.
    pub repositories: Vec<String>,
    /// Whether every repository was read to its last page.
    pub complete: bool,
    /// The open pull requests.
    pub prs: Vec<OpenPr>,
}

impl OpenPrRecord {
    /// Whether the record is no older than `bound_ms` at `now_ms`.
    #[must_use]
    #[implements("FR-034-AC-49")]
    pub fn current(&self, now_ms: i64, bound_ms: i64) -> bool {
        (0..=bound_ms).contains(&now_ms.saturating_sub(self.at_ms))
    }
}

/// How long a tick-written record serves: two tick intervals, so one missed tick does not void
/// it.
#[must_use]
#[implements("FR-034-AC-49", "FR-059-AC-6")]
pub fn record_bound(config: &FleetConfig) -> Duration {
    config.tick_interval.saturating_mul(2)
}

fn connect() -> Result<(String, redis::Connection), String> {
    let settings = relay_core::config::load_core(Default::default())
        .map_err(|error| format!("relay settings: {error}"))?;
    let timeout = Duration::from_millis(500);
    let conn = redis::Client::open(settings.url.value.as_str())
        .and_then(|client| client.get_connection_with_timeout(timeout))
        .map_err(|error| format!("relay redis: {error}"))?;
    conn.set_read_timeout(Some(timeout))
        .and_then(|()| conn.set_write_timeout(Some(timeout)))
        .map_err(|error| format!("relay redis: {error}"))?;
    Ok((settings.prefix.value, conn))
}

fn key(prefix: &str, program: &str) -> String {
    format!("{prefix}board:fleet:open-prs:v1:{}", program.to_lowercase())
}

/// Stores `record` for `program`, expiring after `bound`.
///
/// # Errors
///
/// The relay's Redis could not be reached or refused the write.
#[implements("FR-069-AC-5")]
pub fn write(program: &str, record: &OpenPrRecord, bound: Duration) -> Result<(), String> {
    let (prefix, mut conn) = connect()?;
    let body = serde_json::to_string(record).map_err(|error| error.to_string())?;
    let bound_ms = u64::try_from(bound.as_millis()).unwrap_or(u64::MAX).max(1);
    redis::cmd("SET")
        .arg(key(&prefix, program))
        .arg(body)
        .arg("PX")
        .arg(bound_ms)
        .query::<()>(&mut conn)
        .map_err(|error| format!("open-PR record write: {error}"))
}

/// The stored record for `program`; `None` when there is none.
///
/// # Errors
///
/// The relay's Redis could not be read, or the record does not decode.
#[implements("FR-069-AC-5")]
pub fn read(program: &str) -> Result<Option<OpenPrRecord>, String> {
    let (prefix, mut conn) = connect()?;
    let body: Option<String> = redis::cmd("GET")
        .arg(key(&prefix, program))
        .query(&mut conn)
        .map_err(|error| format!("open-PR record read: {error}"))?;
    body.map(|body| {
        serde_json::from_str(&body).map_err(|error| format!("open-PR record decode: {error}"))
    })
    .transpose()
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    #[test]
    #[trace("FR-034-AC-49", "FR-059-AC-6")]
    fn a_record_serves_for_two_tick_intervals() {
        let config = FleetConfig::default();
        assert_eq!(record_bound(&config), Duration::from_secs(600));
        let bound = i64::try_from(record_bound(&config).as_millis()).unwrap();
        let record = OpenPrRecord {
            at_ms: 1_000,
            repositories: vec!["example-org/example".to_owned()],
            complete: true,
            prs: Vec::new(),
        };
        assert!(record.current(1_000 + bound, bound));
        assert!(!record.current(1_001 + bound, bound));
        assert!(
            !record.current(999, bound),
            "a record from the future is not current"
        );
        let text = serde_json::to_string(&record).unwrap();
        assert_eq!(serde_json::from_str::<OpenPrRecord>(&text).unwrap(), record);
    }
}
