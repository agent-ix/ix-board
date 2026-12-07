// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Compare a reported lane class with a second collection using the same pure state machine.

use super::{Input, Policy};
use crate::fleet::FleetReport;
use crate::fleet::classify::ClassKind;
use crate::fleet::state::{LaneEvidence, lane_state};
use ix_trace_rs::implements;
use serde::Serialize;
use std::collections::BTreeMap;

/// One lane whose independently observed class disagrees with the published report.
#[derive(Clone, Debug, Serialize)]
pub struct Mismatch {
    /// Complete lane address.
    pub lane: String,
    /// Previously reported class.
    pub reported: ClassKind,
    /// Independently recollected class.
    pub observed: ClassKind,
    /// Evidence and contradictions from the second state-machine run.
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
        let Some(context) = row.state_evidence.as_ref() else {
            result
                .unknown
                .push(format!("{}: report has no relay state facts", row.lane));
            continue;
        };
        let Some(input) = ground_truth.remove(&row.lane.to_lowercase()) else {
            result
                .unknown
                .push(format!("{}: no ground-truth observation", row.lane));
            continue;
        };
        let evidence = LaneEvidence::from_sources(
            &context.relay,
            &input,
            u64::try_from(report.run_ms.max(0) / 1000).unwrap_or(0),
        );
        let observed = lane_state(&evidence, &context.thresholds, report.run_ms);
        if !input.complete() || !reported.sources.flags.is_empty() {
            result
                .unknown
                .push(format!("{}: incomplete evidence or flagged host", row.lane));
        }
        if observed.class == ClassKind::Unknown {
            result
                .unknown
                .push(format!("{}: unknown lane class", row.lane));
        }
        for (name, unavailable) in [
            ("pane", input.pane.unknown.is_some()),
            ("build", input.builds.unknown.is_some()),
            ("turn", input.turn.unknown.is_some()),
        ] {
            if unavailable {
                result
                    .unknown
                    .push(format!("{}: {name} ground truth unknown", row.lane));
            }
        }
        if row.class != observed.class {
            let evidence = observed
                .evidence
                .iter()
                .chain(&observed.contradictions)
                .map(|item| format!("{}:{}", item.source, item.item))
                .collect();
            result.mismatches.push(Mismatch {
                lane: row.lane.clone(),
                reported: row.class,
                observed: observed.class,
                evidence,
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
    if result.exit_code != 0 {
        let body = result
            .mismatches
            .iter()
            .map(|item| format!("{}: {:?} → {:?}", item.lane, item.reported, item.observed))
            .chain(result.unknown.iter().cloned())
            .collect::<Vec<_>>()
            .join("; ");
        match policy.recipient.as_deref() {
            None => {
                result.exit_code = 2;
                result.unknown.push(
                    "notification failed: no [fleet.activity] recipient configured".to_owned(),
                );
            }
            Some(recipient) => {
                if let Err(error) = notify(recipient, &format!("Fleet activity self-test: {body}"))
                {
                    result.exit_code = 2;
                    result.unknown.push(format!("notification failed: {error}"));
                }
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use std::cell::RefCell;

    fn empty_report() -> FleetReport {
        FleetReport {
            schema_version: 1,
            complete: true,
            run_ms: 0,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        }
    }

    #[test]
    #[trace("FR-034-AC-30")]
    fn findings_go_to_the_configured_recipient_and_a_missing_one_exits_two() {
        let sent = RefCell::new(Vec::new());
        let policy = Policy {
            recipient: Some("host-a:team:lead".to_owned()),
            ..Policy::default()
        };
        let configured = compare(&empty_report(), BTreeMap::new(), &policy, |to, body| {
            sent.borrow_mut().push((to.to_owned(), body.to_owned()));
            Ok(())
        });
        assert_eq!(configured.exit_code, 2);
        assert_eq!(
            sent.into_inner(),
            [(
                "host-a:team:lead".to_owned(),
                "Fleet activity self-test: no lanes to verify".to_owned()
            )]
        );

        let calls = RefCell::new(0);
        let missing = compare(
            &empty_report(),
            BTreeMap::new(),
            &Policy::default(),
            |_, _| {
                *calls.borrow_mut() += 1;
                Ok(())
            },
        );
        assert_eq!(missing.exit_code, 2);
        assert_eq!(*calls.borrow(), 0);
        assert!(
            missing.unknown.contains(
                &"notification failed: no [fleet.activity] recipient configured".to_owned()
            )
        );
    }
}
