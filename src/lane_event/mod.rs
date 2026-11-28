// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Local agent activity ingestion and collection (FR-052).

mod collector;
mod emitter;
mod model;
#[cfg(test)]
mod tests;

use clap::Subcommand;
use ix_trace_rs::implements;
use std::path::PathBuf;

/// Local hook emission subcommands.
#[derive(Debug, Subcommand)]
pub enum EmitCommand {
    /// Read hook JSON on stdin (or Codex notify JSON in the final argument).
    Emit {
        /// Optional Codex notify JSON; otherwise read stdin.
        payload: Option<String>,
    },
}

/// Local textfile collection subcommands.
#[derive(Debug, Subcommand)]
pub enum CollectCommand {
    /// Tail local streams once; suitable for a cadence job.
    Collect {
        /// node_exporter textfile destination; alternatively IX_LANE_METRICS_FILE.
        #[arg(long, env = "IX_LANE_METRICS_FILE")]
        textfile: PathBuf,
        /// Local event spool and checkpoint directory.
        #[arg(long)]
        spool: Option<PathBuf>,
        /// Codex sessions directory.
        #[arg(long)]
        sessions: Option<PathBuf>,
    },
}

/// Execute a parsed hook command. Local failures always return success.
#[implements("FR-052-AC-1")]
pub fn run_emit(command: EmitCommand) -> std::process::ExitCode {
    let EmitCommand::Emit { payload } = command;
    emitter::emit(payload.as_deref());
    std::process::ExitCode::SUCCESS
}

/// Execute a collection pass without initializing credentials or network clients.
#[implements("FR-052-AC-3")]
pub fn run_collect(command: CollectCommand) -> std::process::ExitCode {
    let CollectCommand::Collect {
        textfile,
        spool,
        sessions,
    } = command;
    let result = default_home().and_then(|home| {
        collector::collect(
            &spool.unwrap_or_else(|| home.join(".ix/lane-events")),
            &sessions.unwrap_or_else(|| home.join(".codex/sessions")),
            &textfile,
        )
    });
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("lane-events: {error}");
            std::process::ExitCode::from(1)
        }
    }
}

fn default_home() -> std::io::Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "HOME is unavailable"))
}
