// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use ix_trace_rs::implements;
use relay_work_wire::Snapshot;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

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
        if config.checks == ["A2"] {
            let (workspace, program) =
                run::fixture_identity(&launch.tag, launch.workspace, launch.program, false)?;
            let lane = format!("titan:{workspace}:lead");
            return A2Receipt::read(&root)?.credit(&program, &lane, fresh, scored);
        }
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

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct A2Report {
    pub(super) program: String,
    pub(super) lane: String,
    pub(super) session: String,
    pub(super) turn: String,
    pub(super) process_id: u32,
    pub(super) process_generation: u64,
    pub(super) hook_inventory_at_ms: i64,
    pub(super) board_stop: Value,
    pub(super) row: Row,
}

struct A2Receipt {
    report: A2Report,
    work: Snapshot,
    thread: Value,
    hooks_request: Value,
    hooks_response: Value,
    turn_input: Value,
    turn_completed: Value,
    board_events: Value,
}

impl A2Receipt {
    fn read(root: &Path) -> Result<Self> {
        let load = |name: &str| evidence::read_json(&root.join(name));
        let events = load("a2-board-events.json")?;
        if events["exit"] != 0
            || root.join("fixture-prepared-native.json").try_exists()?
            || root.join("fresh-fixture-tickets.json").try_exists()?
            || load("cleanup-summary.json")?["retired"] != true
        {
            return Err(
                "A2 requires the retired, unassigned app-server case and its Board events".into(),
            );
        }
        Ok(Self {
            report: serde_json::from_value(load("a2-result.json")?)?,
            work: serde_json::from_value(load("a2-native-work.json")?)?,
            thread: load("a2-thread-start-response.json")?,
            hooks_request: load("a2-hooks-list-request.json")?,
            hooks_response: load("a2-hooks-list-response.json")?,
            turn_input: load("a2-turn-start-request.json")?,
            turn_completed: load("a2-turn-completed.json")?,
            board_events: serde_json::from_str(evidence::exact_text(&events, "stdout")?)?,
        })
    }

    #[implements("FR-057-AC-20", "FR-057-AC-38")]
    fn credit(
        self,
        program: &str,
        lane: &str,
        fresh: &mut Freshness,
        scored: &mut BTreeMap<String, Row>,
    ) -> Result<()> {
        let report = self.report;
        let completed = &self.turn_completed["params"];
        let binding = &self.work.binding;
        if report.program != program
            || report.lane != lane
            || binding.address != lane
            || binding.kind != "codex"
            || binding.process_id != report.process_id
            || binding.session != report.session
            || self.work.scope.is_some()
            || !self.work.assignments.is_empty()
            || report.process_id == 0
            || report.process_generation == 0
            || !(1..=self.work.observed_at_ms).contains(&report.hook_inventory_at_ms)
            || !evidence::looks_like_uuid(&report.session)
            || !evidence::looks_like_uuid(&report.turn)
            || self.thread["result"]["thread"]["id"] != report.session
            || self.hooks_request["method"] != "hooks/list"
            || self.hooks_request["params"] != json!({"threadId":report.session})
            || self.hooks_request["id"].is_null()
            || self.hooks_response["id"] != self.hooks_request["id"]
            || !self.hooks_response["result"]["data"]
                .as_array()
                .is_some_and(|rows| rows.len() == 1)
            || self.turn_input["method"] != "turn/start"
            || self.turn_input["params"]["threadId"] != report.session
            || self.turn_input["params"]["input"]
                != json!([{"type":"text","text":run::NEUTRAL_START,"text_elements":[]}])
            || self.turn_completed["method"] != "turn/completed"
            || completed["threadId"] != report.session
            || completed["turn"]["id"] != report.turn
            || completed["turn"]["status"] != "completed"
            || report.row.check != "A2"
            || report.row.status != "PASS"
            || report.row.reason.trim().is_empty()
            || fresh.lanes.contains(lane)
            || fresh.sessions.contains(&report.session)
            || scored.contains_key("A2")
        {
            return Err(
                "A2 receipt lacks the fresh exact loaded thread and completed neutral turn".into(),
            );
        }
        let stop = run::awaiting_stop(
            &self.board_events,
            program,
            lane,
            &serde_json::to_value(binding)?,
            &report.turn,
        )?;
        if stop != &report.board_stop
            || stop["data"].get("child") != Some(&Value::Null)
            || stop["data"]["event"]["origin"]["generation"] != report.process_generation
        {
            return Err(
                "A2 receipt lacks the authenticated Board Stop from that Codex generation".into(),
            );
        }
        fresh.lanes.insert(report.lane);
        fresh.sessions.insert(report.session);
        scored.insert(report.row.check.clone(), report.row);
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
    use ix_trace_rs::trace;
    use serde_json::json;

    use super::{super::super::live_table::Table, *};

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

    fn a2_receipt(program: &str, lane: &str) -> A2Receipt {
        let session = "11111111-1111-4111-8111-111111111111";
        let turn = "22222222-2222-4222-8222-222222222222";
        let binding = json!({"machine":"titan","pane":"w1:p1","session":session,
            "process_id":42,"kind":"codex","address":lane});
        let stop = json!({"id":"1-0","data":{
            "program":program,"lane":lane,"session":session,"child":null,"event":{
                "decision_point":"lane_awaiting_assignment","rule_id":"LaneAwaitingFleetAssignment",
                "resolution":"matched","tracker_read":"none","scope_revision":0,
                "result":"await_assignment","action":"allow_stop","outcome":"awaiting_assignment",
                "origin":{"binding":binding,"generation":8,"turn_id":turn},
            },
        }});
        A2Receipt {
            report: A2Report {
                program: program.into(),
                lane: lane.into(),
                session: session.into(),
                turn: turn.into(),
                process_id: 42,
                process_generation: 8,
                hook_inventory_at_ms: 110,
                board_stop: stop.clone(),
                row: Row {
                    check: "A2".into(),
                    status: "PASS".into(),
                    reason: "loaded and stopped".into(),
                },
            },
            work: serde_json::from_value(json!({"version":3,"observed_at_ms":120,
                "binding":binding,"assignments":[],"scope":null,"paused":null}))
            .unwrap(),
            thread: json!({"result":{"thread":{"id":session}}}),
            hooks_request: json!({"id":3,"method":"hooks/list","params":{"threadId":session}}),
            hooks_response: json!({"id":3,"result":{"data":[{}]}}),
            turn_input: json!({"method":"turn/start","params":{"threadId":session,
                "input":[{"type":"text","text":run::NEUTRAL_START,"text_elements":[]} ]}}),
            turn_completed: json!({"method":"turn/completed","params":{"threadId":session,
                "turn":{"id":turn,"status":"completed"}}}),
            board_events: json!({"program":program,"halt_declarations":[stop]}),
        }
    }

    #[trace("FR-057-AC-20", "FR-057-AC-38")]
    #[test]
    fn dedicated_a2_requires_the_loaded_thread_and_credits_it_once() {
        let program = "SWM1500_FAKE";
        let lane = "titan:fake:lead";
        let mut fresh = Freshness::default();
        let mut rows = BTreeMap::new();

        let mut other_thread = a2_receipt(program, lane);
        other_thread.hooks_request["params"]["threadId"] = json!(other_thread.report.turn);
        assert!(
            other_thread
                .credit(program, lane, &mut fresh, &mut rows)
                .is_err()
        );

        let mut checkout_only = a2_receipt(program, lane);
        checkout_only.hooks_request["params"] = json!({"cwds":["/private/checkout"]});
        assert!(
            checkout_only
                .credit(program, lane, &mut fresh, &mut rows)
                .is_err()
        );

        let mut wrong_generation = a2_receipt(program, lane);
        wrong_generation.report.process_generation += 1;
        assert!(
            wrong_generation
                .credit(program, lane, &mut fresh, &mut rows)
                .is_err()
        );
        assert!(fresh.lanes.is_empty() && fresh.sessions.is_empty() && rows.is_empty());

        a2_receipt(program, lane)
            .credit(program, lane, &mut fresh, &mut rows)
            .unwrap();
        assert_eq!(rows["A2"].status, "PASS");
        assert!(fresh.issues.is_empty());
        assert!(
            a2_receipt(program, lane)
                .credit(program, lane, &mut fresh, &mut rows)
                .is_err()
        );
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
