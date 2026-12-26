// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Forecast range shared by the scheduler and scoreboard.

use serde::{Deserialize, Serialize};

/// An instant with its range: the median projection, and the early and late ones.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Span {
    /// Projected from the median of each stage.
    pub median_ms: i64,
    /// Projected from the quicker quarter of each stage.
    pub low_ms: i64,
    /// Projected from the slower quarter of each stage.
    pub high_ms: i64,
}
