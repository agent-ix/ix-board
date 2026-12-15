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

/// Whether one of `prs` belongs to the lane holding `scope`: a Block PR to the lane holding its
/// Block's token, any other PR to the lane whose scope names its ticket.
fn lane_has_open_pr(scope: Option<&crate::work_scope::Scope>, prs: &[OpenPr]) -> bool {
    use super::pr_identity::{BlockIdentity, block_identity, contains_ticket};
    let Some(scope) = scope else {
        return false;
    };
    let lane_block = scope
        .description
        .as_deref()
        .and_then(crate::block::BlockSlug::from_description);
    let tickets = scope.tickets();
    prs.iter()
        .any(|pr| match block_identity(&pr.title, &pr.head_ref) {
            BlockIdentity::Block { slug, .. } => lane_block.as_ref() == Some(&slug),
            BlockIdentity::Mismatch { .. } => false,
            BlockIdentity::None => {
                lane_block.is_none()
                    && tickets.iter().any(|ticket| {
                        contains_ticket(&pr.title, ticket) || contains_ticket(&pr.head_ref, ticket)
                    })
            }
        })
}

/// The open-PR fact for a lane whose turn was not read and which owns no running work: WAITING
/// (`open_pr`) when the record shows an open PR of the lane, unchanged when it shows none, and
/// unchanged but not `evidence_complete` when the record is absent, partial or older than
/// `bound_ms`. Shows the record's time on the report.
#[implements("FR-034-AC-52", "FR-034-AC-53")]
pub fn apply_open_pr_fact(
    report: &mut super::FleetReport,
    record: Option<&OpenPrRecord>,
    now_ms: i64,
    bound_ms: i64,
) {
    report.open_prs_observed_ms = record.map(|record| record.at_ms);
    let usable = record.filter(|record| record.complete && record.current(now_ms, bound_ms));
    for row in &mut report.rows {
        if row.class != super::ClassKind::Idle
            || row.reason.as_deref() != Some("turn_unknown_no_owned_work")
        {
            continue;
        }
        match usable {
            None => row.evidence_complete = false,
            Some(record) if lane_has_open_pr(row.scope.as_ref(), &record.prs) => {
                row.class = super::ClassKind::Waiting;
                row.reason = Some("open_pr".into());
            }
            Some(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    fn idle_row(lane: &str, description: &str, ticket: &str) -> super::super::LaneRow {
        let scope: crate::work_scope::Scope = serde_json::from_value(serde_json::json!({
            "refs":[{"kind":"ticket","id":ticket}],"description":description,
            "set_by":"orchestrator","set_at_ms":1
        }))
        .unwrap();
        super::super::LaneRow {
            activity: None,
            lane: lane.into(),
            session_id: None,
            state_evidence: None,
            host: "host-a".into(),
            class: super::super::ClassKind::Idle,
            reason: Some("turn_unknown_no_owned_work".into()),
            contradictions: Vec::new(),
            state_age_secs: None,
            last_event_ms: None,
            evidence: Vec::new(),
            compile_seconds: None,
            observed: None,
            scope: Some(scope),
            pause: None,
            thresholds_defaulted: false,
            evidence_complete: true,
            schema_version: super::super::SCHEMA_VERSION,
        }
    }

    #[test]
    #[trace("FR-034-AC-52", "FR-034-AC-53")]
    fn an_idle_lane_with_an_unread_turn_waits_on_its_open_pr_from_the_record_only() {
        let mut report = super::super::FleetReport {
            schema_version: super::super::SCHEMA_VERSION,
            evidence_complete: true,
            run_ms: 1_000_000,
            rows: vec![
                idle_row("host-a:team:block", "block/limits: finish", "SWM-1"),
                idle_row("host-a:team:ticket", "work", "SWM-7"),
                idle_row("host-a:team:none", "other", "SWM-9"),
            ],
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            open_prs_observed_ms: None,
            host_busy: std::collections::BTreeMap::new(),
            relay_unavailable: false,
        };
        let pr = |title: &str, head_ref: &str| OpenPr {
            url: format!("https://github.com/o/r/pull/{}", title.len()),
            title: title.into(),
            head_ref: head_ref.into(),
        };
        let record = OpenPrRecord {
            at_ms: 900_000,
            repositories: vec!["o/r".into()],
            complete: true,
            prs: vec![
                pr("[block/limits] SWM-1: limits", "block/limits"),
                pr("SWM-7: fix", "peter/swm-7-fix"),
            ],
        };
        let mut stale = report.clone();
        apply_open_pr_fact(&mut report, Some(&record), 1_000_000, 600_000);
        let classes: Vec<_> = report
            .rows
            .iter()
            .map(|row| {
                (
                    row.class,
                    row.reason.clone().unwrap_or_default(),
                    row.evidence_complete,
                )
            })
            .collect();
        assert_eq!(
            classes,
            [
                (super::super::ClassKind::Waiting, "open_pr".to_owned(), true),
                (super::super::ClassKind::Waiting, "open_pr".to_owned(), true),
                (
                    super::super::ClassKind::Idle,
                    "turn_unknown_no_owned_work".to_owned(),
                    true
                ),
            ]
        );
        assert_eq!(report.open_prs_observed_ms, Some(900_000));
        apply_open_pr_fact(&mut stale, Some(&record), 2_000_000, 600_000);
        assert!(
            stale
                .rows
                .iter()
                .all(|row| row.class == super::super::ClassKind::Idle && !row.evidence_complete)
        );
    }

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
