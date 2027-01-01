// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Protected hosted OpenShell authority for the assignment-file Stop (FR-057-AC-32).

use std::path::Path;
#[cfg(target_os = "linux")]
use std::time::Duration;
use std::time::Instant;

use ix_trace_rs::implements;

use super::{AssignmentHarness, Event, assignment::Assignment};

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "linux")]
pub(super) const CALLBACK_TIMEOUT: Duration = Duration::from_millis(1250);

pub(super) struct Stop<'a> {
    pub(super) config: &'a Path,
    pub(super) raw_event: &'a [u8],
    pub(super) deadline: Instant,
}

impl Stop<'_> {
    #[implements("FR-057-AC-32")]
    pub(super) fn verify(
        self,
        assignment: &Assignment,
        event: &Event,
        harness: AssignmentHarness,
    ) -> Result<(), &'static str> {
        const UNAVAILABLE: &str = "The protected hosted OpenShell Stop callback is unavailable or does not match this assignment and native turn.";
        if harness != AssignmentHarness::Codex {
            return Err("Hosted OpenShell Stop authority requires a main Codex Stop.");
        }
        verify(
            self.config,
            self.raw_event,
            self.deadline,
            assignment,
            event,
        )
        .ok_or(UNAVAILABLE)
    }
}

#[cfg(target_os = "linux")]
use linux::verify;

#[cfg(not(target_os = "linux"))]
fn verify(_: &Path, _: &[u8], _: Instant, _: &Assignment, _: &Event) -> Option<()> {
    None
}
