// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Compare reported activity to an independent second collection at the same observation time.

use super::{Input, Policy, Verdict, decide};
use crate::fleet::FleetReport;
use ix_trace_rs::implements;
use serde::Serialize;
use std::collections::BTreeMap;

/// One lane whose independently observed verdict disagrees with the published report.
#[derive(Clone, Debug, Serialize)]
pub struct Mismatch {
    /// Complete lane address.
    pub lane: String,
    /// Previously reported evidence verdict.
    pub reported: Verdict,
    /// Independently recollected verdict.
    pub observed: Verdict,
    /// Ground-truth evidence phrases.
    pub evidence: Vec<String>,
}
/// Hourly self-test result: 0 agreement, 1 mismatches, 2 incomplete or notification failed.
#[derive(Clone, Debug, Serialize)]
pub struct SelfTest {
    /// Stable result schema.
    pub schema_version: u32,
    /// Required process exit code.
    pub exit_code: u8,
    /// Differences by lane.
    pub mismatches: Vec<Mismatch>,
    /// Explicit incomplete evidence or delivery reasons.
    pub unknown: Vec<String>,
}

/// Compare each reported lane against independently collected evidence, then notify once.
/// The caller supplies relay transport so tests exercise comparison without sending messages.
#[implements("FR-034-AC-30")]
pub fn compare(
    report: &FleetReport,
    mut ground_truth: BTreeMap<String, Input>,
    policy: &Policy,
    notify: impl FnOnce(&str, &str) -> Result<(), String>,
) -> SelfTest {
    let mut result = SelfTest {
        schema_version: 1,
        exit_code: 0,
        mismatches: Vec::new(),
        unknown: Vec::new(),
    };
    let now = u64::try_from(report.run_ms / 1000).unwrap_or(0);
    if report.rows.is_empty() {
        result.unknown.push("no lanes to verify".into());
    }
    for row in &report.rows {
        let Some(reported) = &row.activity else {
            result
                .unknown
                .push(format!("{}: report has no activity evidence", row.lane));
            continue;
        };
        let Some(input) = ground_truth.remove(&row.lane.to_lowercase()) else {
            result
                .unknown
                .push(format!("{}: no ground-truth observation", row.lane));
            continue;
        };
        let observed = decide(input, policy, now);
        if !observed.sources.complete() || !reported.sources.flags.is_empty() {
            result
                .unknown
                .push(format!("{}: incomplete evidence or flagged host", row.lane));
        }
        if observed.verdict == Verdict::Unknown || reported.verdict == Verdict::Unknown {
            result
                .unknown
                .push(format!("{}: unknown verdict", row.lane));
        }
        for (name, unavailable) in [
            ("pane", observed.sources.pane.unknown.is_some()),
            ("build", observed.sources.builds.unknown.is_some()),
            ("git", observed.sources.branch.unknown.is_some()),
        ] {
            if unavailable {
                result
                    .unknown
                    .push(format!("{}: {name} ground truth unknown", row.lane));
            }
        }
        if reported.verdict != observed.verdict {
            result.mismatches.push(Mismatch {
                lane: row.lane.clone(),
                reported: reported.verdict,
                observed: observed.verdict,
                evidence: observed.phrases,
            });
        }
    }
    for lane in ground_truth.keys() {
        result
            .unknown
            .push(format!("{lane}: missing from fleet report"));
    }
    if !result.mismatches.is_empty() {
        result.exit_code = 1;
    }
    if !result.unknown.is_empty() {
        result.exit_code = 2;
    }
    match policy.recipient.as_deref() {
        None => {
            result
                .unknown
                .push("self-test recipient is not configured".into());
            result.exit_code = 2;
        }
        Some(recipient) if result.exit_code != 0 => {
            let differences = result
                .mismatches
                .iter()
                .map(|m| {
                    format!(
                        "{}: {} -> {} ({})",
                        m.lane,
                        m.reported.label(),
                        m.observed.label(),
                        m.evidence.join("; ")
                    )
                })
                .collect::<Vec<_>>();
            let text = format!(
                "fleet self-test: {}; unknown: {}",
                differences.join(" | "),
                result.unknown.join("; ")
            );
            if let Err(error) = notify(recipient, &text) {
                result.unknown.push(format!("notification failed: {error}"));
                result.exit_code = 2;
            }
        }
        Some(_) => {}
    }
    result
}
