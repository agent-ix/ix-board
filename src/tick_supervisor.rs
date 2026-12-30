// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Process boundary for the tick deadline, including blocked libraries and ledger locks.

use ix_board::fleet::tick::{TICK_SCHEMA_VERSION, TickOutput, Unavailable};
use ix_trace_rs::implements;
use std::io::{Read, Write};
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn capture(pipe: impl Read + Send + 'static) -> mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = pipe.take(16 * 1024 * 1024).read_to_end(&mut bytes);
        let _ = tx.send(bytes);
    });
    rx
}

#[implements("FR-038-AC-25")]
pub(super) fn run(timeout: Duration, json: bool) -> ExitCode {
    match supervise(timeout) {
        Ok((status, stdout, stderr))
            if !json || serde_json::from_slice::<serde_json::Value>(&stdout).is_ok() =>
        {
            let _ = std::io::stdout().write_all(&stdout);
            let _ = std::io::stderr().write_all(&stderr);
            ExitCode::from(status)
        }
        result => {
            let (status, reason) = match result {
                Err(reason) => (1, reason),
                Ok((status, _, stderr)) => {
                    let _ = std::io::stderr().write_all(&stderr);
                    (
                        if status == 0 { 4 } else { status },
                        format!(
                            "tick worker exited {status} without valid JSON; source diagnostics on stderr"
                        ),
                    )
                }
            };
            let output = TickOutput {
                lost_sources: Vec::new(),
                recovery: Vec::new(),
                schema_version: TICK_SCHEMA_VERSION,
                tick_id: 0,
                relay_ms: 0,
                evidence_complete: false,
                incomplete_lanes: Vec::new(),
                incomplete_hosts: Vec::new(),
                actions: Vec::new(),
                suppressed: Vec::new(),
                unavailable: vec![Unavailable {
                    source: "tick_deadline".into(),
                    reason,
                    unwired: false,
                }],
                source_elapsed_ms: Default::default(),
            };
            if json {
                let _ = serde_json::to_writer(std::io::stdout().lock(), &output);
                println!();
            } else {
                println!("{}", output.render_text());
            }
            ExitCode::from(status)
        }
    }
}

/// Prefix of the stage lines a supervised retro snapshot writes to stderr.
pub(super) const STAGE_MARKER: &str = "ix-board-retro-stage-done: ";

/// The stages a stopped snapshot did not finish, from the stage lines it wrote.
#[implements("FR-024-AC-27")]
fn unfinished_stages(stderr: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(stderr);
    let done: Vec<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix(STAGE_MARKER))
        .collect();
    ix_board::retro::SNAPSHOT_STAGES
        .iter()
        .filter(|stage| !done.contains(stage))
        .map(|stage| (*stage).to_owned())
        .collect()
}

fn without_stage_lines(stderr: &[u8]) -> Vec<u8> {
    String::from_utf8_lossy(stderr)
        .lines()
        .filter(|line| !line.starts_with(STAGE_MARKER))
        .map(|line| format!("{line}\n"))
        .collect::<String>()
        .into_bytes()
}

/// `retro snapshot --timeout`: runs the snapshot in a supervised child and stops it at the
/// deadline. A stopped run commits nothing (the record is written last), names the stages that
/// did not finish and exits 1.
#[implements("FR-024-AC-27")]
pub(super) fn run_retro_snapshot(timeout: Duration, json: bool) -> ExitCode {
    let command = match std::env::current_exe() {
        Ok(executable) => {
            let mut command = Command::new(executable);
            command
                .args(std::env::args_os().skip(1))
                .arg("--deadline-worker");
            command
        }
        Err(error) => {
            eprintln!("retro snapshot: {error}");
            return ExitCode::from(4);
        }
    };
    match supervise_partial(command, timeout) {
        Ok((status, stdout, stderr)) => {
            let _ = std::io::stdout().write_all(&stdout);
            let _ = std::io::stderr().write_all(&without_stage_lines(&stderr));
            ExitCode::from(status)
        }
        Err(Stop::Start(reason)) => {
            eprintln!("retro snapshot: {reason}");
            ExitCode::from(4)
        }
        Err(Stop::Deadline(stderr)) => {
            let unfinished = unfinished_stages(&stderr);
            let _ = std::io::stderr().write_all(&without_stage_lines(&stderr));
            let report = serde_json::json!({
                "status": "timeout",
                "timeout_secs": timeout.as_secs(),
                "committed": false,
                "unfinished": unfinished,
            });
            if json {
                println!("{report}");
            } else {
                println!(
                    "retro snapshot stopped after {}s; nothing committed; unfinished: {}",
                    timeout.as_secs(),
                    unfinished.join("; ")
                );
            }
            ExitCode::from(1)
        }
    }
}

fn supervise(timeout: Duration) -> Result<(u8, Vec<u8>, Vec<u8>), String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut command = Command::new(executable);
    command
        .args(std::env::args_os().skip(1))
        .arg("--deadline-worker");
    supervise_command(command, timeout)
}

fn supervise_command(
    command: Command,
    timeout: Duration,
) -> Result<(u8, Vec<u8>, Vec<u8>), String> {
    supervise_partial(command, timeout).map_err(|stop| match stop {
        Stop::Start(reason) => format!("tick {reason}"),
        Stop::Deadline(_) => format!(
            "tick exceeded {}s; sources incomplete; inspect ledger for a transaction committed before cancellation (tick_id=0 means no acknowledged result)",
            timeout.as_secs()
        ),
    })
}

/// Why a supervised run produced no exit status.
#[derive(Debug)]
enum Stop {
    /// The child could not be started or watched.
    Start(String),
    /// The deadline passed; the stderr written so far.
    Deadline(Vec<u8>),
}

/// Runs `command` in its own process group until it exits or `timeout` passes. On the
/// deadline the group is killed and the stderr written so far is returned.
fn supervise_partial(
    mut command: Command,
    timeout: Duration,
) -> Result<(u8, Vec<u8>, Vec<u8>), Stop> {
    let Some(deadline) = Instant::now().checked_add(timeout) else {
        return Err(Stop::Start(
            "timeout is outside the supported clock range".to_owned(),
        ));
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command
        .spawn()
        .map_err(|error| Stop::Start(error.to_string()))?;
    let (Some(out_pipe), Some(err_pipe)) = (child.stdout.take(), child.stderr.take()) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(Stop::Start("stdout unavailable".to_owned()));
    };
    let stdout = capture(out_pipe);
    let stderr = capture(err_pipe);
    loop {
        if let Some(status) = child
            .try_wait()
            .map_err(|error| Stop::Start(error.to_string()))?
        {
            kill_group(child.id());
            let out = stdout.recv_timeout(deadline.saturating_duration_since(Instant::now()));
            let err = stderr.recv_timeout(deadline.saturating_duration_since(Instant::now()));
            if let (Ok(out), Ok(err)) = (out, err) {
                return Ok((
                    u8::try_from(status.code().unwrap_or(4)).unwrap_or(4),
                    out,
                    err,
                ));
            }
            break;
        }
        if Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    // A source subprocess must not outlive the cancelled run or retain its output pipes.
    kill_group(child.id());
    let _ = child.kill();
    let _ = child.wait();
    Err(Stop::Deadline(
        stderr
            .recv_timeout(Duration::from_secs(1))
            .unwrap_or_default(),
    ))
}

fn kill_group(id: u32) {
    #[cfg(unix)]
    if let Ok(pid) = i32::try_from(id)
        && let Some(pid) = rustix::process::Pid::from_raw(pid)
    {
        let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-038-AC-25")]
    fn command_deadline_cancels_a_nonresponsive_source_process() {
        let mut command = Command::new("sleep");
        command.arg("30");
        let result = supervise_command(command, Duration::from_millis(50));
        let reason = result.unwrap_err();
        assert!(reason.contains("sources incomplete"));
        assert!(reason.contains("tick_id=0"));
    }

    #[test]
    #[trace("FR-024-AC-27")]
    fn a_stopped_snapshot_names_the_stages_it_did_not_finish() {
        let mut command = Command::new("sh");
        command.args([
            "-c",
            &format!("echo '{STAGE_MARKER}store_read' >&2; echo note >&2; sleep 30"),
        ]);
        let Err(Stop::Deadline(stderr)) = supervise_partial(command, Duration::from_millis(300))
        else {
            panic!("the run must stop at the deadline");
        };
        let unfinished = unfinished_stages(&stderr);
        assert_eq!(unfinished.len(), ix_board::retro::SNAPSHOT_STAGES.len() - 1);
        assert!(!unfinished.iter().any(|stage| stage == "store_read"));
        assert!(
            unfinished.iter().any(|stage| stage == "store_write"),
            "nothing committed"
        );
        assert_eq!(without_stage_lines(&stderr), b"note\n");
    }
}

#[cfg(test)]
mod lifecycle_tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[ignore = "subprocess fixture invoked only by normal_exit_cleans_remaining_source_processes"]
    #[trace("FR-038-AC-25")]
    #[allow(
        clippy::zombie_processes,
        reason = "fixture intentionally leaves a source child for the supervisor to clean up after worker exit"
    )]
    fn exited_worker_with_live_source_fixture() {
        if std::env::var_os("IX_BOARD_SUPERVISOR_FIXTURE").is_none() {
            return;
        }
        let _child = Command::new("sleep").arg("30").spawn().unwrap();
    }

    #[test]
    #[trace("FR-038-AC-25")]
    fn normal_exit_cleans_remaining_source_processes() {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.env("IX_BOARD_SUPERVISOR_FIXTURE", "1").args([
            "--ignored",
            "--exact",
            "tick_supervisor::lifecycle_tests::exited_worker_with_live_source_fixture",
        ]);
        let (status, stdout, _) = supervise_command(command, Duration::from_secs(3)).unwrap();
        assert_eq!(status, 0);
        assert!(String::from_utf8(stdout).unwrap().contains("1 passed"));
    }
}
