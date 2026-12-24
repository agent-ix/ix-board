// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Reads the event a Claude Code hook gets on standard input, bounded in size and time, so a
//! stalled or oversized input cannot hold the hook.

use std::io::Read;
use std::sync::mpsc;
use std::time::Duration;

use ix_trace_rs::implements;
use serde::de::DeserializeOwned;

/// Largest event read.
pub(crate) const MAX_HOOK_BYTES: u64 = 1024 * 1024;

/// The event `reader` gives within `timeout`.
///
/// # Errors
///
/// What was wrong with the input: late, unreadable, too large or not the expected JSON.
#[implements("FR-054-AC-7", "FR-054-AC-8", "FR-072-AC-5")]
pub(crate) fn read<T: DeserializeOwned>(
    reader: impl Read + Send + 'static,
    timeout: Duration,
) -> Result<T, String> {
    let (sender, receiver) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = reader
            .take(MAX_HOOK_BYTES + 1)
            .read_to_end(&mut bytes)
            .map(|_| bytes);
        let _ = sender.send(result);
    });
    let bytes = receiver
        .recv_timeout(timeout)
        .map_err(|_| "stdin deadline exceeded".to_owned())?
        .map_err(|error| error.to_string())?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_HOOK_BYTES {
        return Err("stdin exceeds 1 MiB".to_owned());
    }
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}
