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

fn supervise(timeout: Duration) -> Result<(u8, Vec<u8>, Vec<u8>), String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut command = Command::new(executable);
    command
        .args(std::env::args_os().skip(1))
        .arg("--deadline-worker");
    supervise_command(command, timeout)
}

fn supervise_command(
    mut command: Command,
    timeout: Duration,
) -> Result<(u8, Vec<u8>, Vec<u8>), String> {
    let deadline = Instant::now()
        .checked_add(timeout)
        .ok_or("tick timeout is outside the supported clock range")?;
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command.spawn().map_err(|error| error.to_string())?;
    let stdout = capture(child.stdout.take().ok_or("tick stdout unavailable")?);
    let stderr = capture(child.stderr.take().ok_or("tick stderr unavailable")?);
    loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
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
    // A source subprocess must not outlive the cancelled tick or retain its output pipes.
    kill_group(child.id());
    let _ = child.kill();
    let _ = child.wait();
    Err(format!(
        "tick exceeded {}s; sources incomplete; inspect ledger for a transaction committed before cancellation (tick_id=0 means no acknowledged result)",
        timeout.as_secs()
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
