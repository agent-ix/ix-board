// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{
    fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

use ix_board::{
    agents::parse_agents,
    work_scope::{Scope, is_ticket_identifier},
};
use relay_core::Message;
use relay_work_wire::{SNAPSHOT_VERSION, Snapshot};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;

use super::lifecycle::{
    self, Continuity, HookInventory, HookPaths, InitialAssignment, Launch, Progress, RestartSample,
    Wake,
};

pub(crate) struct Inputs<'a> {
    pub(crate) lane: Option<&'a str>,
    pub(crate) ticket: Option<&'a str>,
    pub(crate) session: Option<&'a str>,
    pub(crate) capture: Option<&'a Path>,
    pub(crate) rollout: Option<&'a Path>,
    pub(crate) board: Option<&'a Path>,
    pub(crate) receipts: Option<&'a Path>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    snapshot: PathBuf,
    launch: Option<LaunchFiles>,
    restart: Option<RestartFiles>,
    handoff: Option<HandoffFiles>,
    run: Option<RunWindow>,
    #[serde(default)]
    wakes: Vec<WakeFiles>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LaunchFiles {
    role: PathBuf,
    process: PathBuf,
    agents: PathBuf,
    codex_home: PathBuf,
    herdr_socket: PathBuf,
    started_at_ms: i64,
    hooks: Option<HookFiles>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HookFiles {
    config: PathBuf,
    request: PathBuf,
    response: PathBuf,
    observed_at_ms: i64,
    board: String,
    relay: String,
    launcher: String,
    association: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RestartFiles {
    before_snapshot: PathBuf,
    before_status: PathBuf,
    after_status: PathBuf,
    watcher_frame: PathBuf,
    request: String,
    resumed_at_ms: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HandoffFiles {
    next_ticket: String,
    next_report: PathBuf,
    next_worktree: Option<PathBuf>,
    assignment_original_id: Option<String>,
    assignment_message: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunWindow {
    since_ms: i64,
    through_ms: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WakeFiles {
    original_id: String,
    message: PathBuf,
    terminal_frame: Option<PathBuf>,
}

pub(crate) fn includes(check: &str) -> bool {
    matches!(check, "A1" | "A2" | "A3" | "E1" | "E2")
}

pub(crate) fn run(program: &str, checks: &[String], inputs: Inputs<'_>) -> ExitCode {
    if checks.iter().any(|check| !includes(check)) {
        eprintln!("Lifecycle checks use a separate saved-source invocation");
        return ExitCode::from(2);
    }
    let Some(lane) = inputs.lane.filter(|lane| crate::valid_lane(lane)) else {
        eprintln!("Lifecycle checks require one fully-qualified --lane");
        return ExitCode::from(2);
    };
    let sources = load_sources(&inputs, lane);
    let mut failed = false;
    for check in checks {
        let result = sources.as_ref().map_err(Clone::clone).and_then(
            |(root, capture, snapshot)| match check.as_str() {
                "A1" | "A2" => launch(check, program, lane, root, capture, snapshot, &inputs),
                "A3" => restart(program, lane, root, capture, snapshot, &inputs),
                "E1" | "E2" => continuity(check, program, root, capture, snapshot, &inputs),
                _ => Err("unrecognized lifecycle check".into()),
            },
        );
        let ticket = inputs.ticket.unwrap_or("all-assigned");
        match result {
            Ok(()) => println!("PASS {check} program={program} lane={lane} ticket={ticket}"),
            Err(reason) => {
                failed = true;
                println!(
                    "FAIL {check} program={program} lane={lane} ticket={ticket} reason={reason:?}"
                );
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn load_sources<'a>(
    inputs: &Inputs<'a>,
    lane: &str,
) -> Result<(&'a Path, Capture, Snapshot), String> {
    let path = inputs.capture.ok_or("missing --lifecycle-capture")?;
    let capture: Capture = json(Some(path), "--lifecycle-capture")?;
    let root = path.parent().unwrap_or_else(|| Path::new("."));
    let snapshot = snapshot(root, &capture.snapshot, lane, inputs.session)?;
    Ok((root, capture, snapshot))
}

fn snapshot(
    root: &Path,
    path: &Path,
    lane: &str,
    session: Option<&str>,
) -> Result<Snapshot, String> {
    let snapshot: Snapshot = json(Some(&root.join(path)), "relay work snapshot")?;
    if snapshot.version != SNAPSHOT_VERSION
        || snapshot.binding.address != lane
        || snapshot.binding.kind != "codex"
        || snapshot.binding.session.is_empty()
        || snapshot.observed_at_ms <= 0
        || session.is_some_and(|session| snapshot.binding.session != session)
    {
        return Err("relay work snapshot is outside the exact Codex lane or session".into());
    }
    Ok(snapshot)
}

fn launch(
    check: &str,
    program: &str,
    lane: &str,
    root: &Path,
    capture: &Capture,
    snapshot: &Snapshot,
    inputs: &Inputs<'_>,
) -> Result<(), String> {
    let files = capture
        .launch
        .as_ref()
        .ok_or("lifecycle capture has no launch records")?;
    let role = json(Some(&root.join(&files.role)), "generated role binding")?;
    let process = json(Some(&root.join(&files.process)), "Herdr process inventory")?;
    let agents = text(Some(&root.join(&files.agents)), "Herdr agent inventory")?;
    let agents =
        parse_agents(&agents).map_err(|error| format!("Herdr agent inventory: {error}"))?;
    let mut matching = agents
        .iter()
        .filter(|agent| agent.pane_id == snapshot.binding.pane);
    let agent = matching
        .next()
        .ok_or("Herdr inventory has no bound agent")?;
    if matching.next().is_some() {
        return Err("Herdr inventory has multiple agents in the bound pane".into());
    }
    let (_, tail) = lane.split_once(':').ok_or("invalid lane workspace")?;
    let (workspace, tab) = tail.split_once(':').ok_or("invalid lane tab")?;
    let rollout = text(inputs.rollout, "--rollout")?;
    let launch = Launch {
        program,
        binding: &snapshot.binding,
        role: &role,
        process: &process,
        agent,
        workspace,
        tab,
        codex_home: &files.codex_home,
        herdr_socket: &files.herdr_socket,
        started_ms: files.started_at_ms,
        observed_ms: snapshot.observed_at_ms,
        rollout: &rollout,
    };
    if check == "A1" {
        return lifecycle::evaluate_launch(&launch);
    }
    let hooks = files
        .hooks
        .as_ref()
        .ok_or("native effective hook inventory is unavailable")?;
    let config = json(
        Some(&root.join(&hooks.config)),
        "generated hook configuration",
    )?;
    let request = json(
        Some(&root.join(&hooks.request)),
        "native hooks/list request",
    )?;
    let response = json(
        Some(&root.join(&hooks.response)),
        "native hooks/list response",
    )?;
    let board = json(inputs.board, "--board-capture")?;
    lifecycle::evaluate_hooks(
        &launch,
        &HookPaths {
            board: &hooks.board,
            relay: &hooks.relay,
            launcher: &hooks.launcher,
            association: &hooks.association,
        },
        &config,
        &HookInventory {
            request: &request,
            response: &response,
            observed_ms: hooks.observed_at_ms,
        },
        &board,
    )
}

fn restart(
    program: &str,
    lane: &str,
    root: &Path,
    capture: &Capture,
    after: &Snapshot,
    inputs: &Inputs<'_>,
) -> Result<(), String> {
    let ticket = ticket(inputs)?;
    let files = capture
        .restart
        .as_ref()
        .ok_or("lifecycle capture has no restart records")?;
    let before = snapshot(
        root,
        &files.before_snapshot,
        lane,
        Some(&after.binding.session),
    )?;
    let before_status = json(
        Some(&root.join(&files.before_status)),
        "pre-restart ix-build status",
    )?;
    let after_status = json(
        Some(&root.join(&files.after_status)),
        "post-restart ix-build status",
    )?;
    let watcher = json(
        Some(&root.join(&files.watcher_frame)),
        "post-restart watcher frame",
    )?;
    lifecycle::evaluate_restart(
        program,
        ticket,
        &files.request,
        &RestartSample {
            binding: Some(&before.binding),
            ix_build: &before_status,
            at_ms: before.observed_at_ms,
        },
        &RestartSample {
            binding: Some(&after.binding),
            ix_build: &after_status,
            at_ms: after.observed_at_ms,
        },
        files.resumed_at_ms,
        &watcher,
    )
}

fn continuity(
    check: &str,
    program: &str,
    root: &Path,
    capture: &Capture,
    snapshot: &Snapshot,
    inputs: &Inputs<'_>,
) -> Result<(), String> {
    let rollout = text(inputs.rollout, "--rollout")?;
    let board = json(inputs.board, "--board-capture")?;
    let receipts = json(inputs.receipts, "--receipt-capture")?;
    let records = capture
        .wakes
        .iter()
        .map(|files| {
            let message =
                json::<Message>(Some(&root.join(&files.message)), "original relay message")?;
            let terminal: Option<Value> = files
                .terminal_frame
                .as_ref()
                .map(|path| json(Some(&root.join(path)), "terminal watcher frame"))
                .transpose()?;
            Ok::<_, String>((files.original_id.as_str(), message, terminal))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let wakes: Vec<_> = records
        .iter()
        .map(|(id, message, terminal)| Wake {
            original_id: id,
            message,
            terminal_frame: terminal.as_ref(),
        })
        .collect();
    let evidence = Continuity {
        program,
        binding: &snapshot.binding,
        rollout: &rollout,
        board: &board,
        receipts: &receipts,
        wakes: &wakes,
    };
    if check == "E2" {
        let window = capture
            .run
            .as_ref()
            .ok_or("lifecycle capture has no complete run window")?;
        if window.through_ms > snapshot.observed_at_ms {
            return Err("verified lane snapshot predates the end of the run window".into());
        }
        return lifecycle::evaluate_run(&evidence, window.since_ms, window.through_ms);
    }
    let completed_ticket = ticket(inputs)?;
    let files = capture
        .handoff
        .as_ref()
        .ok_or("lifecycle capture has no handoff records")?;
    let id = files
        .assignment_original_id
        .as_deref()
        .ok_or("E1 handoff requires the original Fleet assignment ID")?;
    let message = files
        .assignment_message
        .as_deref()
        .ok_or("E1 handoff requires the original Fleet assignment message")?;
    let next_report = json(Some(&root.join(&files.next_report)), "next-duty lead check")?;
    let scope = snapshot
        .scope
        .as_ref()
        .ok_or("verified lane snapshot has no scope")?;
    let scope: Scope = serde_json::to_value(scope)
        .and_then(serde_json::from_value)
        .map_err(|error| format!("verified lane scope: {error}"))?;
    let assignment = json::<Message>(
        Some(&root.join(message)),
        "original Fleet assignment message",
    )?;
    lifecycle::evaluate_handoff(
        &evidence,
        &Progress {
            scope: &scope,
            completed_ticket,
            next_ticket: &files.next_ticket,
            next_report: &next_report,
            next_worktree: files.next_worktree.as_deref(),
        },
        &InitialAssignment {
            original_id: id,
            message: &assignment,
        },
    )
}

fn ticket<'a>(inputs: &Inputs<'a>) -> Result<&'a str, String> {
    inputs
        .ticket
        .filter(|ticket| is_ticket_identifier(ticket))
        .ok_or_else(|| "requires an exact --ticket".into())
}

fn text(path: Option<&Path>, label: &str) -> Result<String, String> {
    let path = path.ok_or_else(|| format!("missing {label}"))?;
    fs::read_to_string(path).map_err(|error| format!("{label} read failed: {error}"))
}

fn json<T: DeserializeOwned>(path: Option<&Path>, label: &str) -> Result<T, String> {
    let raw = text(path, label)?;
    serde_json::from_str(&raw).map_err(|error| format!("{label} JSON: {error}"))
}
