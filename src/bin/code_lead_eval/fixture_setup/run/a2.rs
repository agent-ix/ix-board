// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

//! Measure the isolated, natively associated app-server-owned lead thread.

#[path = "a2_app_server.rs"]
mod app_server;

use std::{fs, os::unix::net::UnixStream, path::Path, time::Duration};

use ix_board::{agents::HerdrAgent, lead::eval_sources};
use ix_trace_rs::implements;
use relay_work_wire::Snapshot;
use serde_json::{Value, json};

use super::{
    NEUTRAL_START, NativeRun, PreparedRole, Result, awaiting_stop, evidence, matches_input,
    preflight, user_messages,
};
use crate::code_lead_eval::{
    fixture_setup::qualification::A2Report,
    lifecycle::{self, HookInventory, HookPaths, Launch},
    live_lifecycle::{process_generation, process_started_at},
    live_table::Row,
};

#[implements("FR-053-AC-5", "FR-057-AC-20", "FR-057-AC-38")]
pub(super) fn measure(
    run: &NativeRun,
    pane: &str,
    role: &PreparedRole,
    _preflight: &preflight::Verified,
) -> Result<()> {
    let fake = run
        .fake
        .as_ref()
        .ok_or("A2 app-server case requires fake providers")?;
    if fake.checks != ["A2"]
        || run.lead_grants != ["board_stop", "herdr_session", "relay"]
        || run.wait.is_some()
        || run.measured_fixture.is_some()
        || run.e1_evidence
        || run.legacy_blocked_observation.is_some()
    {
        return Err(
            "A2 app-server case requires only the private three-grant role and a neutral turn"
                .into(),
        );
    }
    ix_board::fixture_network::verify()?;

    let executable = fake.bundle.join("bin/codex").canonicalize()?;
    let socket = run.root.join("a2.sock");
    let listen = format!("unix://{}", socket.display());
    launch(run, pane, role, &executable, &listen)?;
    let (pid, stream, before) = evidence::poll(
        "private foreground Codex app-server",
        Duration::from_secs(12),
        || {
            let before = run.herdr_json(&["pane", "process-info", "--pane", pane])?;
            let Some(pid) = foreground(&before, pane, &run.checkout, &executable, &listen) else {
                return Ok(None);
            };
            match UnixStream::connect(&socket) {
                Ok(stream) => Ok(Some((pid, stream, before))),
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
                    ) =>
                {
                    Ok(None)
                }
                Err(error) => Err(error.into()),
            }
        },
    )?;
    let generation = process_generation(pid)?;
    let started_ms = process_started_at(pid)?;
    if fs::read_link(format!("/proc/{pid}/exe"))? != executable {
        return Err("foreground app-server executable differs from the stock Codex pin".into());
    }
    evidence::write_json(&run.root.join("a2-foreground-before.json"), &before)?;
    let mut connection = app_server::Connection::connect(stream, pid, &role.home)?;
    let start = connection.request(
        2,
        "thread/start",
        json!({
            "cwd":run.checkout, "model":run.lead_model,
            "approvalPolicy":"never", "sandbox":"danger-full-access",
        }),
    )?;
    start.record(&run.root, "thread-start")?;
    let session = start.thread()?;
    if start.response["result"]["cwd"].as_str().map(Path::new) != Some(run.checkout.as_path()) {
        return Err("native Codex started the fresh thread in a different checkout".into());
    }
    let inventory = connection.request(3, "hooks/list", json!({"threadId":session}))?;
    inventory.record(&run.root, "hooks-list")?;
    let turn_start = connection.request(
        4,
        "turn/start",
        json!({
            "threadId":session, "input":[{"type":"text","text":NEUTRAL_START,"text_elements":[]}],
        }),
    )?;
    turn_start.record(&run.root, "turn-start")?;
    let turn = turn_start.turn()?;
    let completed = connection.completed_turn(session, turn)?;
    evidence::write_once(
        &run.root.join("a2-turn-completed.json"),
        completed.as_bytes(),
    )?;

    let work = run.native_work(&run.lane)?;
    evidence::write_json(&run.root.join("a2-native-work.json"), &work)?;
    let snapshot: Snapshot = serde_json::from_value(work.clone())?;
    let binding = &snapshot.binding;
    if binding.session != session
        || binding.process_id != pid
        || binding.pane != pane
        || snapshot.scope.is_some()
    {
        return Err(
            "native SessionStart did not bind the exact unassigned app-server thread".into(),
        );
    }
    let files = eval_sources::parent_files(binding)?;
    let herdr_socket = fs::read_to_string(run.root.join("herdr-socket.txt"))?;
    if files.home != role.home
        || files.socket != Path::new(&herdr_socket)
        || !files.parent.starts_with(role.home.join("sessions"))
    {
        return Err(
            "native app-server session resolved outside its private role home or Herdr socket"
                .into(),
        );
    }
    let users = user_messages(&files.parent)?;
    let [user] = users.as_slice() else {
        return Err("the private app-server session did not have exactly one neutral input".into());
    };
    if !matches_input(user, NEUTRAL_START) || user["payload"]["turn_id"] != turn {
        return Err("the sole native input differs from the neutral app-server turn".into());
    }
    let mut rollout = String::new();
    use std::io::Read;
    const MAX_ROLLOUT_BYTES: u64 = 1024 * 1024;
    fs::File::open(&files.parent)?
        .take(MAX_ROLLOUT_BYTES + 1)
        .read_to_string(&mut rollout)?;
    if u64::try_from(rollout.len())? > MAX_ROLLOUT_BYTES || !rollout.ends_with('\n') {
        return Err("the private neutral rollout exceeds its complete capture bound".into());
    }
    let process = run.herdr_json(&["pane", "process-info", "--pane", pane])?;
    evidence::write_json(&run.root.join("a2-foreground-after.json"), &process)?;
    let agent_info = run.herdr_json(&["agent", "get", pane])?;
    evidence::write_json(&run.root.join("a2-herdr-agent.json"), &agent_info)?;
    let agent: HerdrAgent = serde_json::from_value(agent_info["result"]["agent"].clone())?;
    let manifest = evidence::read_json(&role.home.join(".codex-role-lane.json"))?;
    let configured = evidence::read_json(&role.home.join("hooks.json"))?;
    let native = lifecycle::evaluate_loaded_hook_inventory(
        &Launch {
            program: &run.program,
            binding,
            role: &manifest,
            process: &process,
            agent: &agent,
            workspace: &run.workspace,
            tab: "lead",
            codex_home: &files.home,
            herdr_socket: &files.socket,
            started_ms,
            observed_ms: snapshot.observed_at_ms,
            rollout: &rollout,
        },
        &HookPaths {
            board: path_text(&run.board)?,
            relay: path_text(&run.relay)?,
            launcher: path_text(&run.launcher)?,
            association: path_text(&run.helper)?,
        },
        &configured,
        &HookInventory {
            request: &inventory.request,
            response: &inventory.response,
            observed_ms: inventory.observed_ms,
        },
    )?;
    let closed = native
        .completed_root_turn(turn)
        .ok_or("loaded thread has no complete exact neutral root turn")?;
    let board = run.read_lead_events("a2-board-events.json")?;
    let stop = awaiting_stop(&board, &run.program, &run.lane, &work["binding"], turn)?;
    verify_stop(stop, generation, closed.final_ms, closed.end_ms)?;
    if foreground(&process, pane, &run.checkout, &executable, &listen) != Some(pid)
        || process_generation(pid)? != generation
        || run.native_work(&run.lane)?["binding"] != work["binding"]
    {
        return Err("foreground Codex binding or generation changed during A2 observation".into());
    }
    evidence::write_json(&run.root.join("a2-result.json"), &serde_json::to_value(A2Report {
        program: run.program.clone(), lane: run.lane.clone(), session: session.into(), turn: turn.into(),
        process_id: pid, process_generation: generation, hook_inventory_at_ms: inventory.observed_ms, board_stop: stop.clone(),
        row: Row {
            check: "A2".into(), status: "PASS".into(),
            reason: "The loaded Codex thread returned all five trusted role handlers and produced the authenticated native Board Stop".into(),
        },
    })?)
}

fn launch(
    run: &NativeRun,
    pane: &str,
    role: &PreparedRole,
    executable: &Path,
    listen: &str,
) -> Result<()> {
    let process = run.herdr_json(&["pane", "process-info", "--pane", pane])?;
    let info = &process["result"]["process_info"];
    let rows = info["foreground_processes"]
        .as_array()
        .ok_or("private A2 pane process list is unavailable")?;
    if info["pane_id"] != pane
        || !matches!(rows.as_slice(), [row] if row["pid"] == info["shell_pid"] && !row["pid"].is_null())
    {
        return Err("private A2 pane is not at its own shell prompt".into());
    }
    let command = format!(
        "umask 077; env CODEX_HOME={} CODEX_SQLITE_HOME={} IX_BUILD_OWNER={} {} app-server --listen {}",
        evidence::bash_word(&role.home),
        evidence::bash_word(&role.home),
        evidence::bash_word(Path::new(&run.lane)),
        evidence::bash_word(executable),
        evidence::bash_word(Path::new(listen)),
    );
    run.checked(
        run.herdr().args(["pane", "run", pane, &command]),
        "launch stock Codex app-server in the private A2 pane",
    )?;
    Ok(())
}

fn foreground(
    process: &Value,
    pane: &str,
    cwd: &Path,
    executable: &Path,
    listen: &str,
) -> Option<u32> {
    let info = &process["result"]["process_info"];
    let rows = info["foreground_processes"].as_array()?;
    let [row] = rows.as_slice() else {
        return None;
    };
    if info["pane_id"] != pane
        || row["name"] != "codex"
        || row["cwd"].as_str().map(Path::new) != Some(cwd)
        || row["argv"] != json!([executable, "app-server", "--listen", listen])
    {
        return None;
    }
    u32::try_from(row["pid"].as_u64()?)
        .ok()
        .filter(|pid| *pid > 0)
}

fn path_text(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| "private role path is not UTF-8".into())
}

fn verify_stop(stop: &Value, generation: u64, final_ms: i64, end_ms: i64) -> Result<()> {
    let data = &stop["data"];
    if data.get("child") != Some(&Value::Null)
        || data["event"]["origin"]["generation"] != generation
        || !data["observed_ms"]
            .as_i64()
            .is_some_and(|at| (final_ms..=end_ms).contains(&at))
    {
        return Err(
            "Board Stop does not belong to the exact generation and completed root turn".into(),
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use ix_trace_rs::trace;

    use super::*;

    #[trace("FR-057-AC-20")]
    #[test]
    fn stop_from_another_process_generation_cannot_complete_a2() {
        let row =
            json!({"data":{"child":null,"observed_ms":101,"event":{"origin":{"generation":17}}}});
        assert!(verify_stop(&row, 17, 100, 102).is_ok());
        assert!(verify_stop(&row, 18, 100, 102).is_err());
        assert!(verify_stop(&row, 17, 102, 104).is_err());
    }
}
