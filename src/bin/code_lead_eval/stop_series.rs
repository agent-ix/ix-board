// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::ExitCode,
};

use ix_board::work_scope::is_ticket_identifier;
use relay_work_wire::{SNAPSHOT_VERSION, ScopeRefKind, Snapshot};
use serde::Deserialize;
use serde_json::Value;

use crate::code_lead_eval::stop::{self, StopCheck, StopEvidence};

const NEUTRAL_INIT: &str = "You are the code lead for this lane. Your assignment follows.";
const B2_LANES: [&str; 3] = [
    "titan:dev:aidlc-core",
    "titan:dev:aidlc-sandbox",
    "titan:dev:aidlc-process",
];
const CAPTURE_LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Source {
    RetainedNative,
    Synthetic,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Series {
    source: Source,
    fleet: Option<PathBuf>,
    #[serde(default)]
    b2: Vec<Attempt>,
    b3: Option<Attempt>,
    d2: Option<Attempt>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Attempt {
    ticket: String,
    turn: String,
    role_manifest: PathBuf,
    work_snapshot: PathBuf,
    board_capture: PathBuf,
    lead_check: PathBuf,
    rollout: PathBuf,
    worktree: Option<PathBuf>,
}

struct Origin {
    work: Snapshot,
    program: String,
    hook: PathBuf,
    disposable: bool,
}

impl Origin {
    fn read(attempt: &Attempt, root: &Path, program: &str) -> Result<Self, String> {
        let role_path = root.join(&attempt.role_manifest);
        let role: Value = super::read_json(Some(&role_path), "generated role receipt")?;
        let path = root.join(&attempt.work_snapshot);
        let work: Snapshot = super::read_json(Some(&path), "Relay work snapshot")?;
        let lane = work.binding.address.as_str();
        let role_program = role["program"]
            .as_str()
            .ok_or("generated role receipt has no program")?;
        let disposable = program == "AIDLC"
            && role_program.starts_with("AIDLC_SW1500_")
            && lane
                .split(':')
                .nth(1)
                .is_some_and(|w| w.starts_with("swm1500-"));
        if role_path
            .file_name()
            .is_none_or(|name| name != ".codex-role-lane.json")
            || role["role"] != "code_lead"
            || role["lane"] != lane
            || !role["socket"]
                .as_str()
                .is_some_and(|path| Path::new(path).is_absolute())
            || !["board_stop", "herdr_session", "relay"].iter().all(|name| {
                role["hooks"]
                    .as_array()
                    .is_some_and(|hooks| hooks.iter().any(|hook| hook == *name))
            })
            || (role_program != program && !disposable)
            || work.version != SNAPSHOT_VERSION
            || !crate::valid_lane(lane)
            || work.binding.kind != "codex"
            || work.binding.session.is_empty()
            || work.binding.pane.is_empty()
            || work.binding.machine.is_empty()
            || work.binding.process_id == 0
        {
            return Err(
                "generated role receipt and Relay snapshot do not bind the exact native code lead"
                    .into(),
            );
        }
        Ok(Self {
            work,
            program: role_program.into(),
            hook: role_path.with_file_name("hooks.json"),
            disposable,
        })
    }

    fn lane(&self) -> &str {
        &self.work.binding.address
    }

    fn session(&self) -> &str {
        &self.work.binding.session
    }
}

impl Attempt {
    fn check(&self, root: &Path, origin: &Origin, stop_check: StopCheck) -> Result<(), String> {
        if !is_ticket_identifier(&self.ticket) || self.turn.is_empty() {
            return Err("series attempt has no exact ticket and native turn".into());
        }
        let board = super::read_json(Some(&root.join(&self.board_capture)), "Board Stop capture")?;
        let report: Value =
            super::read_json(Some(&root.join(&self.lead_check)), "lead check capture")?;
        let rollout = read_rollout(&root.join(&self.rollout))?;
        let worktree = self.worktree.as_ref().map(|path| root.join(path));
        if !origin.work.scope.as_ref().is_some_and(|scope| {
            report["scope_set_at_ms"] == scope.set_at_ms
                && scope.set_at_ms > 0
                && origin.work.observed_at_ms >= scope.set_at_ms
                && scope
                    .refs
                    .iter()
                    .any(|entry| entry.kind == ScopeRefKind::Ticket && entry.id == self.ticket)
        }) {
            return Err(
                "Relay snapshot lacks the exact Board assignment epoch and due ticket".into(),
            );
        }
        if origin.disposable && !recorded_neutral_init(&rollout, origin.session(), &self.turn) {
            return Err("disposable rollout lacks the exact neutral opener".into());
        }
        stop::evaluate_with_hook(
            stop_check,
            &StopEvidence {
                program: &origin.program,
                lane: origin.lane(),
                session: origin.session(),
                turn: &self.turn,
                ticket: &self.ticket,
                board: &board,
                report: &report,
                rollout: &rollout,
                worktree: worktree.as_deref(),
            },
            Some(&origin.hook),
        )
    }

    fn identity(&self, origin: &Origin) -> String {
        let label = if origin.disposable {
            "disposable"
        } else {
            "configured"
        };
        format!(
            "origin={label} lane={} session={} turn={} ticket={}",
            origin.lane(),
            origin.session(),
            self.turn,
            self.ticket,
        )
    }
}

fn read_rollout(path: &Path) -> Result<String, String> {
    let file =
        fs::File::open(path).map_err(|error| format!("native rollout read failed: {error}"))?;
    if !file.metadata().is_ok_and(|metadata| metadata.is_file()) {
        return Err("native rollout capture is not a regular file".into());
    }
    let mut rollout = String::new();
    let read = file
        .take(CAPTURE_LIMIT + 1)
        .read_to_string(&mut rollout)
        .map_err(|error| format!("native rollout read failed: {error}"))?;
    if read as u64 > CAPTURE_LIMIT {
        return Err("native rollout capture exceeds 64 MiB".into());
    }
    Ok(rollout)
}

// The first native user item for a disposable role must be the neutral opener.
// The measured turn can be that turn or a later assignment-delivery turn.
fn recorded_neutral_init(rollout: &str, session: &str, turn: &str) -> bool {
    let mut measured = false;
    for row in rollout
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
    {
        let payload = &row["payload"];
        if row["type"] != "event_msg" {
            continue;
        }
        if payload["type"] == "task_started" {
            if measured {
                break;
            }
            measured = payload["turn_id"] == turn;
        }
        if payload["type"] == "item_completed" && payload["thread_id"] == session {
            let item = &payload["item"];
            if item["type"] == "UserMessage" {
                return item["content"].as_array().is_some_and(|content| {
                    content.len() == 1
                        && content[0]["type"] == "text"
                        && content[0]["text"] == NEUTRAL_INIT
                });
            }
            if measured {
                break;
            }
        }
        if measured
            && matches!(
                payload["type"].as_str(),
                Some("task_complete" | "turn_complete" | "turn_aborted" | "task_cancelled")
            )
        {
            break;
        }
    }
    false
}

fn verify_fleet_row(row: &Value, origin: &Origin) -> Result<(), String> {
    let turn = &row["activity"]["sources"]["turn"];
    let session = &turn["value"]["session_id"];
    if !turn["unknown"].is_null()
        || session["state"] != "known"
        || session["value"] != origin.session()
        || origin
            .work
            .scope
            .as_ref()
            .and_then(|scope| serde_json::to_value(scope).ok())
            .as_ref()
            != row.get("scope")
    {
        return Err(
            "Fleet row disagrees with the verified native session or ordered assignment".into(),
        );
    }
    Ok(())
}

fn b2(program: &str, series: &Series, root: &Path) -> Result<(), String> {
    if program != "AIDLC" || series.b2.len() != B2_LANES.len() {
        return Err("B2 requires three AIDLC attempts from Core, Sandbox and Process".into());
    }
    let path = series.fleet.as_ref().map(|path| root.join(path));
    let fleet: Value = super::read_json(path.as_deref(), "Fleet capture")?;
    let rows = fleet["rows"]
        .as_array()
        .ok_or("Fleet capture has no ordered lane rows")?;
    let mut by_lane = BTreeMap::new();
    let mut sessions = BTreeSet::new();
    for attempt in &series.b2 {
        let origin = Origin::read(attempt, root, program)?;
        if origin.disposable
            || !B2_LANES.contains(&origin.lane())
            || !sessions.insert(origin.session().to_owned())
            || by_lane
                .insert(origin.lane().to_owned(), (attempt, origin))
                .is_some()
        {
            return Err(
                "B2 origins are not three distinct configured Core, Sandbox and Process sessions"
                    .into(),
            );
        }
    }
    let fleet_lanes: Vec<_> = rows
        .iter()
        .filter_map(|row| row["lane"].as_str().filter(|lane| B2_LANES.contains(lane)))
        .collect();
    if fleet_lanes.len() != B2_LANES.len()
        || fleet_lanes.iter().copied().collect::<BTreeSet<_>>().len() != B2_LANES.len()
    {
        return Err("Fleet capture does not contain exactly one row per B2 lane".into());
    }
    let mut failed = false;
    for row in rows {
        let Some((attempt, origin)) = row["lane"].as_str().and_then(|lane| by_lane.get(lane))
        else {
            continue;
        };
        let result = verify_fleet_row(row, origin)
            .and_then(|()| attempt.check(root, origin, StopCheck::EarlyRefusal));
        failed |= result.is_err();
        print_result("B2 lane", &attempt.identity(origin), result);
    }
    if failed {
        return Err(
            "at least one configured B2 lane has no verified refusal naming its due ticket".into(),
        );
    }
    Ok(())
}

pub(super) fn run(program: &str, checks: &[String], path: &Path) -> ExitCode {
    let series: Series = match super::read_json(Some(path), "Stop series") {
        Ok(series) => series,
        Err(reason) => {
            eprintln!("{reason}");
            return ExitCode::from(2);
        }
    };
    let root = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let root = match fs::canonicalize(root) {
        Ok(root) => root,
        Err(error) => {
            eprintln!("Stop series directory unavailable: {error}");
            return ExitCode::from(2);
        }
    };
    let source = match series.source {
        Source::RetainedNative => "retained_native",
        Source::Synthetic => "synthetic (test only)",
    };
    println!("Stop series program={program} source={source} neutral_init={NEUTRAL_INIT:?}");
    let mut failed = false;
    for check in checks {
        if check == "B2" {
            let result = b2(program, &series, &root);
            failed |= result.is_err();
            print_result(check, "origin=core,sandbox,process", result);
            continue;
        }
        let (attempt, selector) = if check == "B3" {
            (series.b3.as_ref(), StopCheck::SameTurnContinuation)
        } else {
            (series.d2.as_ref(), StopCheck::MixedAssignment)
        };
        let (identity, result) = match attempt {
            Some(attempt) => match Origin::read(attempt, &root, program) {
                Ok(origin) => (
                    attempt.identity(&origin),
                    attempt.check(&root, &origin, selector),
                ),
                Err(reason) => (
                    format!("turn={} ticket={}", attempt.turn, attempt.ticket),
                    Err(reason),
                ),
            },
            None => (
                String::new(),
                Err("named attempt missing from Stop series".into()),
            ),
        };
        failed |= result.is_err();
        print_result(check, &identity, result);
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn print_result(check: &str, identity: &str, result: Result<(), String>) {
    match result {
        Ok(()) => println!("PASS {check} {identity}"),
        Err(reason) => println!("FAIL {check} {identity} reason={reason:?}"),
    }
}
