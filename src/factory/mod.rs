// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The factory event log and its replay (FR-088, FR-089).
//!
//! [`model`] holds the shared types, [`error`] the stable codes, [`event`] the
//! `factory-event/1` contract, [`log`] the locked append-only store every writer shares and
//! [`fold`] the replay that turns the log into the state of every subject.

mod advance;
pub mod cli;
pub mod error;
pub mod event;
pub mod fold;
pub mod forecast;
pub mod ingest;
#[allow(dead_code)] // Consumer wiring follows in SWM-1736.
pub(crate) mod journal_readback;
pub mod log;
pub mod model;
#[allow(dead_code)] // Consumer wiring follows in SWM-1736.
pub(crate) mod source_cursor;
pub mod stream;
#[cfg(test)]
#[allow(clippy::bool_assert_comparison)]
pub(crate) mod tests;
pub mod view;
