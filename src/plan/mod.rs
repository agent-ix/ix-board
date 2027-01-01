// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The program's plan and the `plan` commands (FR-075).
//!
//! [`document`] is what the program document stores. [`lifecycle`] reads the declared states and
//! moves, [`rules`] the packs of the three kinds. [`edit`] holds every change of the plan; the
//! one function that changes a state is `Editor::step`. Nothing here knows a state, a guard or a
//! limit by name.

pub mod analysis;
pub mod assign;
pub(crate) mod authority;
mod build_state;
pub mod cli;
pub mod controller;
pub mod delivery;
pub mod document;
pub mod edit;
pub(crate) mod events;
pub mod facts;
pub mod handoff;
mod landing_test;
pub mod lifecycle;
pub mod observe;
pub mod queue;
mod render;
pub mod rules;
#[cfg(test)]
mod tests;
pub mod unplanned;
pub mod waves;

pub use cli::{Command, run};
use serde::Serialize;

use crate::flow::{FlowCode, FlowError};
use crate::program_registry::RegistryError;

/// Why a plan command changed nothing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanCode {
    /// The lifecycle does not declare the operation, or not from the item's state.
    UndeclaredMove,
    /// A limit of the pack would be exceeded.
    Limit,
    /// The program is at another revision than the caller named.
    StaleRevision,
    /// The plan as it is does not allow the command.
    Refused,
    /// Mandatory named handoff evidence is unavailable.
    Handoff,
    /// The plan has no such item.
    UnknownItem,
    /// A pack, a lifecycle or the evaluator is missing or malformed.
    Rules,
    /// The program cannot be resolved.
    Program,
    /// The program store failed.
    #[serde(rename = "FE_STORE")]
    Store,
    /// A rule run gave no answer.
    Run,
    /// A landing group's test ran and failed: the failure is recorded in the plan, and the
    /// command exits non-zero so the build that ran it does not show success.
    TestFailed,
}

impl PlanCode {
    /// The process exit status, per the exit table of FR-075.
    #[must_use]
    pub fn exit(self) -> u8 {
        match self {
            Self::UndeclaredMove
            | Self::Limit
            | Self::StaleRevision
            | Self::Refused
            | Self::Handoff => 2,
            Self::UnknownItem | Self::Rules | Self::Program => 3,
            Self::Store | Self::Run => 4,
            Self::TestFailed => 1,
        }
    }
}

/// A failure with its stable code. Nothing was written.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, thiserror::Error)]
#[error("{message}")]
pub struct PlanError {
    /// Stable code.
    #[serde(rename = "error")]
    pub code: PlanCode,
    /// What happened.
    pub message: String,
}

impl PlanError {
    pub(crate) fn new(code: PlanCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub(crate) fn refused(message: impl Into<String>) -> Self {
        Self::new(PlanCode::Refused, message)
    }
}

impl From<FlowError> for PlanError {
    fn from(error: FlowError) -> Self {
        let code = match error.code {
            FlowCode::Pack | FlowCode::Evaluator => PlanCode::Rules,
            FlowCode::Program => PlanCode::Program,
            FlowCode::Run | FlowCode::Source | FlowCode::Log => PlanCode::Run,
        };
        Self::new(code, error.message)
    }
}

impl From<RegistryError> for PlanError {
    fn from(error: RegistryError) -> Self {
        let code = match error {
            RegistryError::Store(_) => PlanCode::Store,
            _ => PlanCode::Program,
        };
        Self::new(code, error.to_string())
    }
}
