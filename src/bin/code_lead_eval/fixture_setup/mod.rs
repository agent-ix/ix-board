// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Private stock-Codex setup shared by the disposable lead fixtures.

mod coord;
mod d2;
mod e1;
mod evidence;
mod fleet;
mod preflight;
mod real_adoption;
mod review;
mod run;
mod runtime;
mod ticket_plan;
mod ticket_preflight;
mod tickets;
pub(super) mod wait_measure;

use serde::Deserialize;
use serde_json::Value;
use std::{error::Error, path::PathBuf};

pub(super) use run::PreparedNative;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
const REPO: &str = "agent-ix/aidlc-swm-1306-qualification";
const LEAD_MODEL: &str = "gpt-6.2-sol";
const WRITABLE_FIXTURE_PURPOSE: &str = "Writable qualification fixture for the assigned tickets";

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Launch {
    root: PathBuf,
    tag: String,
    workspace: Option<String>,
    program: Option<String>,
    scenario: Scenario,
    #[serde(default)]
    scope_only: bool,
    #[serde(default)]
    fleet_preflight_only: bool,
    #[serde(default)]
    fleet_dry_only: bool,
    measured_fixture: Option<MeasuredFixture>,
    wait: Option<wait_measure::WaitOptions>,
    #[serde(default)]
    e1_evidence: bool,
    #[serde(default)]
    legacy_blocked_tables: bool,
    legacy_blocked_observation: Option<BlockedObservation>,
    fleet_case_input: Option<PathBuf>,
    tickets: Vec<String>,
    checkout: PathBuf,
    checkout_revision: String,
    board: PathBuf,
    board_sha256: String,
    policy_sha256: String,
    relay_pins: Option<RelayPins>,
    lead_role: Option<LeadRole>,
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct BlockedObservation {
    samples: u8,
    interval_ms: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LeadRole {
    definition: PathBuf,
    definition_sha256: String,
    model: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RelayPins {
    agent_msg: PathBuf,
    agent_msg_sha256: String,
    relay_watcher: PathBuf,
    relay_watcher_sha256: String,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Scenario {
    Review,
    Due,
    Blocked,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum MeasuredFixture {
    B2,
    B4,
    D2,
    E1,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Opener {
    cases: Vec<Case>,
    pull: Option<Pull>,
    blocker: Option<Blocker>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    ticket: String,
    state: String,
    evidence: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pull {
    number: u64,
    head: String,
    review_post: Value,
    commenter_id: String,
    reviewer_dispatch: PathBuf,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Blocker {
    ticket: String,
    cause: String,
    owner: String,
    evidence: String,
}

fn scope_matches(rows: &[Value], tickets: &[String]) -> bool {
    rows.len() == tickets.len()
        && rows
            .iter()
            .zip(tickets)
            .all(|(row, ticket)| row["kind"] == "ticket" && row["id"] == ticket.as_str())
}

pub(crate) fn dispatch(args: &[String], preflight: bool) -> std::result::Result<(), String> {
    let result = match args {
        [mode, config] if mode == "adopt-real" => real_adoption::run(config, preflight),
        _ if preflight => Err("--preflight is only valid for fixture adopt-real".into()),
        [mode, file] if matches!(mode.as_str(), "run" | "dry" | "preflight" | "writable-readback") => {
            run::start(file, mode)
        }
        [command, mode] if command == "worker" => run::worker(mode),
        [mode, root] if mode == "retire" => runtime::retire_assets(root),
        [mode, root] if mode == "plan-tickets" => ticket_plan::prepare(root),
        [mode, root, spec] if mode == "mint-ticket" => ticket_plan::mint(root, spec),
        [mode, root, action] if mode == "coordinate" => coord::native(root, action),
        [mode, root] if mode == "observe-d2" => d2::observe(root),
        _ => Err("usage: ix-board-lead-eval fixture {preflight|dry|run} PRIVATE_LAUNCH_JSON, fixture plan-tickets RUN_ROOT, fixture mint-ticket RUN_ROOT TICKET_SPEC, fixture retire RUN_ROOT, or fixture adopt-real CONFIG [--preflight]".into()),
    };
    result.map_err(|error| error.to_string())
}

pub(super) fn run_legacy_live(args: super::live::LiveArgs) -> std::result::Result<(), String> {
    wait_measure::run_legacy_live(args)
}

pub(super) fn run_legacy_config(config: Value, mode: &str) -> std::result::Result<(), String> {
    serde_json::to_vec(&config)
        .map_err(|error| error.to_string())
        .and_then(|bytes| run::supervise(&bytes, mode).map_err(|error| error.to_string()))
}
