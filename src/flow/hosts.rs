// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The build and token records of other hosts, fetched over SSH for the host that runs a
//! scheduled round (FR-087-AC-9).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ix_trace_rs::implements;

use super::{FlowCode, FlowError};

/// Where a host keeps its `builds.jsonl`, newest layout first.
const BUILDS_AT: [&str; 2] = [
    ".ix/ix-build/state/builds.jsonl",
    ".ix/locked-build/state/builds.jsonl",
];
/// The collector's durable token records.
const RECORDS_AT: &str = ".local/state/ix-team-exporter/session-cost.records.jsonl";
const FETCH_TIMEOUT: Duration = Duration::from_secs(60);
const FETCH_LIMIT: usize = 256 * 1024 * 1024;

/// The files of the hosts that could be fetched.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Gathered {
    pub builds: Vec<PathBuf>,
    pub tokens: Vec<PathBuf>,
}

/// Reads one file of a host's home directory.
pub(super) type Fetch<'a> = dyn Fn(&str, &str) -> Result<String, String> + 'a;

/// A name `ssh` takes as a host, never an option.
fn plain_target(host: &str) -> bool {
    host.starts_with(|c: char| c.is_ascii_alphanumeric())
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '@'))
}

/// `cat` of `$HOME/<tail>` on `host` over SSH.
pub(super) fn ssh_cat(host: &str, tail: &str) -> Result<String, String> {
    let mut command = Command::new("ssh");
    command
        .args(["-o", "BatchMode=yes", "-o", "ConnectTimeout=8", "--", host])
        .arg(format!("cat \"$HOME/{tail}\""));
    crate::agents::run_with_output_limit(&mut command, None, FETCH_TIMEOUT, FETCH_LIMIT)
        .map_err(|error| error.to_string())
}

/// Fetches each host's records into `cache/<host>/` and returns the files written. A host or
/// file that cannot be fetched is passed to `note` and left out.
///
/// # Errors
///
/// A host name is not a plain SSH target, or the cache cannot be written.
#[implements("FR-087-AC-9")]
pub(super) fn gather(
    hosts: &[String],
    cache: &Path,
    fetch: &Fetch<'_>,
    note: &mut impl FnMut(&str),
) -> Result<Gathered, FlowError> {
    let mut gathered = Gathered::default();
    for host in hosts {
        if !plain_target(host) {
            return Err(FlowError::new(
                FlowCode::Pack,
                format!("[flow] hosts: {host:?} is not an SSH host name"),
            ));
        }
        let dir = cache.join(host);
        std::fs::create_dir_all(&dir).map_err(|error| io(&dir, &error))?;
        let keep = |name: &str, text: String| {
            let path = dir.join(name);
            std::fs::write(&path, text).map_err(|error| io(&path, &error))?;
            Ok::<PathBuf, FlowError>(path)
        };
        let mut reasons = Vec::new();
        let mut builds = None;
        for tail in BUILDS_AT {
            match fetch(host, tail) {
                Ok(text) => {
                    builds = Some(text);
                    break;
                }
                Err(reason) => reasons.push(format!("{tail}: {reason}")),
            }
        }
        match builds {
            Some(text) => gathered.builds.push(keep("builds.jsonl", text)?),
            None => note(&format!(
                "{host}: no builds.jsonl could be fetched ({})",
                reasons.join("; ")
            )),
        }
        match fetch(host, RECORDS_AT) {
            Ok(text) => {
                keep("session-cost.records.jsonl", text)?;
                // The records are read by the name of the state file they sit next to; only the
                // name is used, so the file is left empty.
                gathered
                    .tokens
                    .push(keep("session-cost.json", String::new())?);
            }
            Err(reason) => note(&format!(
                "{host}: no token records could be fetched: {reason}"
            )),
        }
    }
    Ok(gathered)
}

fn io(path: &Path, error: &std::io::Error) -> FlowError {
    FlowError::new(FlowCode::Pack, format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests;
