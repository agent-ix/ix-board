// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use ix_trace_rs::implements;
use serde::Deserialize;
use serde_json::Value;

use super::{
    super::{
        live_table::{CHECKS, Row, TableSource},
        stop_cli,
    },
    Launch, MeasuredFixture, Result, evidence,
    fake::{self, ScenarioReport},
    run, runtime,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite {
    runs: [Repetition; 3],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Repetition {
    launches: Vec<PathBuf>,
    b2_provenance: PathBuf,
}

#[derive(Default)]
struct Freshness {
    roots: BTreeSet<PathBuf>,
    lanes: BTreeSet<String>,
    sessions: BTreeSet<String>,
    issues: BTreeSet<String>,
}

#[implements("FR-057-AC-38")]
pub(super) fn run(path: &Path) -> Result<()> {
    ix_board::fixture_network::verify_supervisor()?;
    let path = path.canonicalize()?;
    let suite: Suite = serde_json::from_value(evidence::read_json(&path)?)?;
    let bundle = path
        .parent()
        .ok_or("fake qualification manifest lacks a bundle")?;
    let mut fresh = Freshness::default();
    for (index, repetition) in suite.runs.into_iter().enumerate() {
        println!("Fake-provider checklist run {}", index + 1);
        repetition.run(bundle, &mut fresh)?;
    }
    Ok(())
}

impl Repetition {
    fn run(self, bundle: &Path, fresh: &mut Freshness) -> Result<()> {
        if !(3..=32).contains(&self.launches.len()) {
            return Err(
                "fake qualification needs between 3 and 32 ordered native scenarios".into(),
            );
        }
        let mut b2 = Vec::new();
        let mut scored = BTreeMap::new();
        let mut failures = Vec::new();
        for path in &self.launches {
            if let Err(error) = Self::measure(bundle, path, fresh, &mut b2, &mut scored) {
                failures.push(error.to_string());
            }
        }
        let provenance = artifact(bundle, &self.b2_provenance)?;
        let b2_verdict = stop_cli::b2_for_fixture(&b2, &provenance);
        let mut complete = failures.is_empty();
        for &check in CHECKS {
            let (verdict, reason) = if check == "B2" {
                match &b2_verdict {
                    Ok(()) => (
                        "PASS",
                        "three verified Core, Sandbox and Process refusals against fake providers",
                    ),
                    Err(reason) => ("FAIL", reason.as_str()),
                }
            } else {
                scored
                    .get(check)
                    .map_or(("NO DATA", "no fresh scenario supplied this item"), |row| {
                        (row.status.as_str(), row.reason.as_str())
                    })
            };
            println!(
                "{check:<6} {verdict:<8} {}",
                reason.replace(['\r', '\n'], " ")
            );
            complete &= verdict == "PASS";
        }
        for failure in failures {
            eprintln!("Fake-provider scenario incomplete: {failure}");
        }
        if !complete {
            return Err("fake-provider checklist run did not pass all 17 items".into());
        }
        Ok(())
    }

    fn measure(
        bundle: &Path,
        path: &Path,
        fresh: &mut Freshness,
        b2: &mut Vec<PathBuf>,
        scored: &mut BTreeMap<String, super::super::live_table::Row>,
    ) -> Result<()> {
        let path = artifact(bundle, path)?;
        let input = fs::read(&path)?;
        let launch: Launch = serde_json::from_slice(&input)?;
        let root = runtime::canonical_run_root(&launch.root)?;
        if !fresh.roots.insert(root.clone()) || root.exists() {
            return Err(format!("scenario root is already used: {}", root.display()).into());
        }
        let config = launch
            .fake_providers
            .as_ref()
            .ok_or("scenario lacks its fake provider configuration")?;
        run::supervise(&input, fake::MODE)?;
        fake::verify_bound_ledgers(
            &evidence::read_json(&root.join("fake-provider-ready.json"))?,
            &evidence::read_json(&root.join("fake-provider-status.json"))?,
        )?;
        let receipt = ScenarioReceipt {
            report: serde_json::from_value(evidence::read_json(
                &root.join("fake-checklist.json"),
            )?)?,
            scope: evidence::read_json(&root.join("scope-identity.json"))?,
            prepared: evidence::read_json(&root.join("fixture-prepared-native.json"))?,
            cases: evidence::read_json(&root.join("approved-cases.json"))?,
        };
        let b2_candidate = launch.measured_fixture == Some(MeasuredFixture::B2);
        receipt.credit(&launch.tickets, &config.checks, b2_candidate, fresh, scored)?;
        if b2_candidate {
            b2.push(root);
        }
        Ok(())
    }
}

struct ScenarioReceipt {
    report: ScenarioReport,
    scope: Value,
    prepared: Value,
    cases: Value,
}

impl ScenarioReceipt {
    #[implements("FR-057-AC-38")]
    fn credit(
        self,
        tickets: &[String],
        checks: &[String],
        b2_candidate: bool,
        fresh: &mut Freshness,
        scored: &mut BTreeMap<String, Row>,
    ) -> Result<()> {
        let Self {
            report,
            scope,
            prepared,
            cases,
        } = self;
        if scope["program"] != report.table.program
            || scope["lane"] != report.table.lane
            || scope["tickets"] != serde_json::to_value(&report.tickets)?
            || prepared["program"] != report.table.program
            || prepared["lane"] != report.table.lane
            || prepared["session"] != report.session
            || prepared["original"] != report.original
            || prepared["scope_timestamp"] != report.scope_at_ms
            || report.table.source != TableSource::FakeProviders
            || report.tickets != tickets
            || report.b2_candidate != b2_candidate
            || report.scope_at_ms <= 0
            || report.session.is_empty()
            || report.original.is_empty()
            || fresh.lanes.contains(&report.table.lane)
            || fresh.sessions.contains(&report.session)
        {
            return Err(
                "fake checklist report lacks a fresh exact native lane and Fleet binding".into(),
            );
        }
        let issues = cases["cases"]
            .as_array()
            .ok_or("fixture cases are missing")?;
        let mut ids = BTreeSet::new();
        if issues.len() != report.tickets.len()
            || issues.iter().zip(&report.tickets).any(|(case, ticket)| {
                case["ticket"] != ticket.as_str()
                    || !case["issue_id"].as_str().is_some_and(|id| {
                        evidence::looks_like_uuid(id)
                            && !fresh.issues.contains(id)
                            && ids.insert(id.to_owned())
                    })
            })
        {
            return Err(
                "qualification reused a fake issue identity or changed its scenario scope".into(),
            );
        }
        let expected: BTreeSet<_> = checks.iter().map(String::as_str).collect();
        let actual: BTreeSet<_> = report
            .table
            .rows
            .iter()
            .map(|row| row.check.as_str())
            .collect();
        if expected != actual
            || expected.len() != report.table.rows.len()
            || (!b2_candidate && expected.is_empty())
            || report.table.rows.iter().any(|row| {
                row.status != "PASS"
                    || row.reason.trim().is_empty()
                    || scored.contains_key(&row.check)
            })
        {
            return Err("qualification requires each exact scenario row to pass once".into());
        }
        fresh.lanes.insert(report.table.lane);
        fresh.sessions.insert(report.session);
        fresh.issues.extend(ids);
        scored.extend(
            report
                .table
                .rows
                .into_iter()
                .map(|row| (row.check.clone(), row)),
        );
        Ok(())
    }
}

fn artifact(bundle: &Path, input: &Path) -> Result<PathBuf> {
    let path = bundle.join(input).canonicalize()?;
    if !path.starts_with(bundle) || !path.is_file() {
        return Err("qualification input must be an image-local file in the same bundle".into());
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::super::super::live_table::Table;
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    fn admitted_scenario() -> ScenarioReceipt {
        let program = "SWM1500_FAKE";
        let lane = "titan:fake:lead";
        let ticket = "SWM-123";
        ScenarioReceipt {
            report: ScenarioReport {
                session: "session-1".into(),
                original: "assignment-1".into(),
                scope_at_ms: 120,
                tickets: vec![ticket.into()],
                b2_candidate: false,
                table: Table {
                    program: program.into(),
                    lane: lane.into(),
                    source: TableSource::FakeProviders,
                    rows: vec![Row {
                        check: "A1".into(),
                        status: "PASS".into(),
                        reason: "native launch observed".into(),
                    }],
                },
            },
            scope: json!({"program":program,"lane":lane,"tickets":[ticket]}),
            prepared: json!({"program":program,"lane":lane,"session":"session-1","original":"assignment-1","scope_timestamp":120}),
            cases: json!({"cases":[{"ticket":ticket,"issue_id":"11111111-1111-4111-8111-111111111111"}]}),
        }
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_launch_receipt_credits_only_the_exact_complete_scenario_rows() {
        let mut fresh = Freshness::default();
        let mut rows = BTreeMap::new();
        let tickets = ["SWM-123".into()];
        let selected = ["A1".into()];

        let mut unbound = admitted_scenario();
        unbound.prepared["session"] = json!("unrelated-session");
        assert!(
            unbound
                .credit(&tickets, &selected, false, &mut fresh, &mut rows)
                .is_err()
        );

        let mut missing = admitted_scenario();
        missing.report.table.rows.clear();
        assert!(
            missing
                .credit(&tickets, &selected, false, &mut fresh, &mut rows)
                .is_err()
        );

        let mut partial = admitted_scenario();
        partial.report.table.rows[0].status = "NO DATA".into();
        assert!(
            partial
                .credit(&tickets, &selected, false, &mut fresh, &mut rows)
                .is_err()
        );
        assert!(fresh.sessions.is_empty());
        assert!(rows.is_empty());

        admitted_scenario()
            .credit(&tickets, &selected, false, &mut fresh, &mut rows)
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows["A1"].status, "PASS");
        assert!(
            admitted_scenario()
                .credit(&tickets, &selected, false, &mut fresh, &mut rows)
                .is_err()
        );
    }
}
