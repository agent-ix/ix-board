// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `plan project`: when each batch of a program's plan starts and finishes, read-only.
//!
//! The estimates come from stays that finished: the plan's own history and observation logs.
//! [`build`] is the whole projection and takes everything it reads as arguments; [`read`] and
//! [`run`] fetch those and print.

pub mod backtest;
mod build;
pub mod estimate;
pub mod forecast;
pub mod model;
pub mod read;
mod render;
mod route;
pub mod samples;
pub mod schedule;

pub use build::{Input, build};
pub use model::Projection;
pub use read::{ProjectArgs, project, run};
pub(crate) use read::{print_projection, project_with_evidence};

use crate::plan::{PlanCode, PlanError};

/// Why a projection could not be made.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ProjectError {
    /// An observation log could not be read.
    #[error("{0}")]
    Log(String),
    /// The change pack or its lifecycle is missing.
    #[error("{0}")]
    Rules(String),
    /// The forecast history could not be read or written.
    #[error("{0}")]
    Forecasts(String),
}

impl From<ProjectError> for PlanError {
    fn from(error: ProjectError) -> Self {
        let code = match error {
            ProjectError::Log(_) | ProjectError::Forecasts(_) => PlanCode::Run,
            ProjectError::Rules(_) => PlanCode::Rules,
        };
        Self::new(code, error.to_string())
    }
}

#[cfg(test)]
mod tests;
