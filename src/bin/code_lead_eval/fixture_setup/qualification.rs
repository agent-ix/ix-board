// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use ix_trace_rs::implements;
use serde::Deserialize;

use super::{
    super::{live_table::CHECKS, stop_cli},
    Launch, Result, evidence,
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
    ix_board::fixture_network::verify_start()?;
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
                        "three verified disposable Core, Sandbox and Process refusals",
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
        let execution = run::supervise(&input, fake::MODE);
        let report = match evidence::read_json(&root.join("fake-checklist.json")) {
            Ok(report) => report,
            Err(error) => {
                execution?;
                return Err(error);
            }
        };
        let report: ScenarioReport = serde_json::from_value(report)?;
        let scope = evidence::read_json(&root.join("scope-identity.json"))?;
        let prepared = evidence::read_json(&root.join("fixture-prepared-native.json"))?;
        let cases = evidence::read_json(&root.join("approved-cases.json"))?;
        if scope["program"] != report.table.program
            || scope["lane"] != report.table.lane
            || scope["tickets"] != serde_json::to_value(&report.tickets)?
            || prepared["session"] != report.session
            || prepared["original"] != report.original
            || prepared["scope_timestamp"] != report.scope_at_ms
            || report.scope_at_ms <= 0
            || !fresh.lanes.insert(report.table.lane)
            || !fresh.sessions.insert(report.session)
        {
            return Err(
                "fake checklist report lacks a fresh exact native lane and Fleet binding".into(),
            );
        }
        let issues = cases["cases"]
            .as_array()
            .ok_or("fixture cases are missing")?;
        if issues.len() != report.tickets.len()
            || issues.iter().zip(&report.tickets).any(|(case, ticket)| {
                case["ticket"] != ticket.as_str()
                    || !case["issue_id"]
                        .as_str()
                        .is_some_and(|id| fresh.issues.insert(id.into()))
            })
        {
            return Err(
                "qualification reused a fake issue identity or changed its scenario scope".into(),
            );
        }
        for row in report.table.rows {
            if scored.contains_key(&row.check) {
                return Err(
                    format!("several scenarios claimed checklist item {}", row.check).into(),
                );
            }
            scored.insert(row.check.clone(), row);
        }
        execution?;
        fake::verify_consumption(&evidence::read_json(
            &root.join("fake-provider-status.json"),
        )?)?;
        if report.b2_candidate {
            b2.push(root);
        }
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
