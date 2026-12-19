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

/// Whether one of `prs` is the lane's by the lane pull-request rule, over the cached tracker
/// snapshot's attachments and labels.
fn lane_has_open_pr(
    lane: &str,
    scope: Option<&crate::work_scope::Scope>,
    prs: &[OpenPr],
    issues: &[&crate::Issue],
    requested: &[RequestedPr],
) -> bool {
    let work = super::pr_identity::LaneWork {
        block: scope
            .and_then(|scope| scope.description.as_deref())
            .and_then(crate::block::BlockSlug::from_description),
        tickets: scope
            .map(crate::work_scope::Scope::tickets)
            .unwrap_or_default(),
        requested: requested
            .iter()
            .find(|request| request.lane.eq_ignore_ascii_case(lane))
            .map(|request| (request.repository.as_str(), request.number)),
    };
    prs.iter()
        .any(|pr| super::pr_identity::lane_owns_pr(&work, &pr.url, &pr.title, &pr.head_ref, issues))
}

/// A PR a roster lane's binding requests.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequestedPr {
    /// The lane address.
    pub lane: String,
    /// `owner/name`.
    pub repository: String,
    /// The PR number.
    pub number: u64,
}

/// The open-PR fact for a lane whose turn was not read and which owns no running work: WAITING
/// (`open_pr`) when the record shows an open PR of the lane, unchanged when it shows none, and
/// unchanged but not `evidence_complete` when the record is absent, partial or older than
/// `bound_ms`. Shows the record's time on the report.
#[implements("FR-034-AC-52", "FR-034-AC-53")]
pub fn apply_open_pr_fact(
    report: &mut super::FleetReport,
    record: Option<&OpenPrRecord>,
    snapshot: Option<&crate::WorkspaceSnapshot>,
    requested: &[RequestedPr],
    now_ms: i64,
    bound_ms: i64,
) {
    let issues = snapshot.map_or_else(Vec::new, |snapshot| snapshot.issues.iter().collect());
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
            Some(record)
                if lane_has_open_pr(
                    &row.lane,
                    row.scope.as_ref(),
                    &record.prs,
                    &issues,
                    requested,
                ) =>
            {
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

    fn report(rows: Vec<super::super::LaneRow>) -> super::super::FleetReport {
        super::super::FleetReport {
            schema_version: super::super::SCHEMA_VERSION,
            evidence_complete: true,
            run_ms: 1_000_000,
            rows,
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            open_prs_observed_ms: None,
            host_busy: std::collections::BTreeMap::new(),
            relay_unavailable: false,
        }
    }

    fn pr(number: u64, title: &str, head_ref: &str) -> OpenPr {
        OpenPr {
            url: format!("https://github.com/o/r/pull/{number}"),
            title: title.into(),
            head_ref: head_ref.into(),
        }
    }

    fn record(at_ms: i64, prs: Vec<OpenPr>) -> OpenPrRecord {
        OpenPrRecord {
            at_ms,
            repositories: vec!["o/r".into()],
            complete: true,
            prs,
        }
    }

    fn classes(report: &super::super::FleetReport) -> Vec<(&str, &str, bool)> {
        report
            .rows
            .iter()
            .map(|row| {
                (
                    row.lane.as_str(),
                    row.reason.as_deref().unwrap_or_default(),
                    row.evidence_complete,
                )
            })
            .collect()
    }

    /// The tracker snapshot: SWM-3 carries Block `other`, SWM-5 has PR 5 attached, SWM-4 is in
    /// Block `z`.
    fn snapshot() -> crate::WorkspaceSnapshot {
        use crate::fleet::pr_identity::tests::ticket;
        let mut attached = ticket("SWM-5", &[]);
        attached.pull_requests.push(crate::PullRequestFact {
            url: "https://github.com/o/r/pull/5".into(),
            repo: "o/r".into(),
            number: 5,
            status: crate::PullRequestStatus::Open,
            draft: false,
            created_at: None,
            merged_at: None,
            updated_at: None,
        });
        crate::WorkspaceSnapshot {
            issues: vec![
                ticket("SWM-1", &["block/limits"]),
                ticket("SWM-3", &["block/other"]),
                ticket("SWM-4", &["block/z"]),
                attached,
                ticket("SWM-7", &[]),
                ticket("SWM-8", &[]),
                ticket("SWM-9", &[]),
            ],
            ..crate::WorkspaceSnapshot::default()
        }
    }

    #[test]
    #[trace("FR-034-AC-52", "FR-034-AC-53", "FR-069-AC-12")]
    fn an_idle_lane_with_an_unread_turn_waits_on_its_open_pr_by_the_lane_rule() {
        let mut report = report(vec![
            idle_row("host-a:team:block", "block/limits: finish", "SWM-1"),
            idle_row("host-a:team:ticket", "work", "SWM-7"),
            idle_row("host-a:team:none", "other", "SWM-9"),
            idle_row("host-a:team:route", "block/other: x", "SWM-3"),
            idle_row("host-a:team:attached", "work", "SWM-5"),
            idle_row("host-a:team:bound", "work", "SWM-8"),
            idle_row("host-a:team:foreign", "work", "SWM-4"),
        ]);
        let record = record(
            900_000,
            vec![
                pr(1, "[block/limits] SWM-1: limits", "block/limits"),
                pr(7, "SWM-7: fix", "dev/swm-7-fix"),
                pr(3, "Tidy the reader", "dev/swm-3"),
                pr(5, "Tidy", "dev/tidy"),
                pr(77, "Bump", "dev/bump"),
                pr(4, "[block/z] SWM-4: z", "block/z"),
            ],
        );
        let requested = [RequestedPr {
            lane: "host-a:team:bound".into(),
            repository: "O/R".into(),
            number: 77,
        }];
        let snapshot = snapshot();
        let mut stale = report.clone();
        apply_open_pr_fact(
            &mut report,
            Some(&record),
            Some(&snapshot),
            &requested,
            1_000_000,
            600_000,
        );
        assert_eq!(
            classes(&report),
            [
                ("host-a:team:block", "open_pr", true),
                ("host-a:team:ticket", "open_pr", true),
                ("host-a:team:none", "turn_unknown_no_owned_work", true),
                ("host-a:team:route", "open_pr", true),
                ("host-a:team:attached", "open_pr", true),
                ("host-a:team:bound", "open_pr", true),
                ("host-a:team:foreign", "turn_unknown_no_owned_work", true),
            ]
        );
        assert_eq!(report.open_prs_observed_ms, Some(900_000));
        apply_open_pr_fact(
            &mut stale,
            Some(&record),
            Some(&snapshot),
            &requested,
            2_000_000,
            600_000,
        );
        assert!(
            stale.rows.iter().all(|row| {
                row.class == super::super::ClassKind::Idle && !row.evidence_complete
            })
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
