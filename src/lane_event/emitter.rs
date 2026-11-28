// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Bounded, local-only hook writes with serialized rotation.

use super::model::{Event, normalize};
use ix_trace_rs::implements;
use sha2::{Digest, Sha256};
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_INPUT: u64 = 64 * 1024;
pub(super) const MAX_SPOOL: u64 = 1024 * 1024;

#[implements("FR-052-AC-1", "FR-052-AC-2")]
pub(super) fn emit(payload: Option<&str>) {
    let Ok(home) = super::default_home() else {
        return;
    };
    let lane = std::env::var("IX_LANE")
        .ok()
        .or_else(|| std::env::var("IX_RELAY_IDENTITY").ok())
        .filter(|s| !s.trim().is_empty() && s.len() <= 1024);
    let Some(lane) = lane else { return };
    let host = detected_host();
    let mut input = Vec::new();
    if let Some(payload) = payload {
        input.extend_from_slice(
            payload
                .as_bytes()
                .get(..usize::try_from(MAX_INPUT).unwrap_or(0))
                .unwrap_or(payload.as_bytes()),
        );
    } else {
        let _ = io::stdin().lock().take(MAX_INPUT).read_to_end(&mut input);
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    let event = normalize(&input, &lane, &host, now);
    let _ = append(&home.join(".ix/lane-events"), &event, MAX_SPOOL);
}

pub(super) fn detected_host() -> String {
    rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .into_owned()
}

#[implements("FR-052-AC-2")]
pub(super) fn append(directory: &Path, event: &Event, cap: u64) -> io::Result<()> {
    fs::create_dir_all(directory)?;
    let stem = format!("{:x}", Sha256::digest(event.lane.as_bytes()));
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(directory.join(format!("{stem}.lock")))?;
    // A busy or broken filesystem must never stall the agent. The collector has
    // its own lock; this lock serializes all appenders and spool renames.
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(20);
    loop {
        match lock.try_lock() {
            Ok(()) => break,
            Err(std::fs::TryLockError::WouldBlock) if std::time::Instant::now() < deadline => {
                std::thread::yield_now();
            }
            Err(error) => return Err(io::Error::other(error)),
        }
    }
    let mut line = serde_json::to_vec(event)?;
    line.push(b'\n');
    let path = directory.join(format!("{stem}.jsonl"));
    let length = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    if length.saturating_add(u64::try_from(line.len()).unwrap_or(u64::MAX)) > cap {
        match fs::rename(&path, directory.join(format!("{stem}.jsonl.1"))) {
            Ok(()) => (),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(error),
        }
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    // A single O_APPEND write, under the rotation lock, cannot interleave with
    // another emitter. A short write is refused rather than duplicated.
    if file.write(&line)? != line.len() {
        return Err(io::Error::other("short spool append"));
    }
    Ok(())
}
