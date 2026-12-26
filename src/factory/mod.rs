// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The factory event log and its replay (FR-088, FR-089).
//!
//! [`model`] holds the shared types, [`error`] the stable codes, [`event`] the
//! `factory-event/1` contract, [`log`] the locked append-only store every writer shares and
//! [`fold`] the replay that turns the log into the state of every subject.

pub mod cli;
pub mod error;
pub mod event;
pub mod fold;
pub mod forecast;
pub mod ingest;
pub mod log;
pub mod model;
pub mod stream;
pub mod view {
    #[path = "stalls.rs"]
    pub mod stalls;
}
#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
mod tests;
