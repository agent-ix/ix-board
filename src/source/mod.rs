// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Source-operation ownership and publication.

pub(crate) mod attempt;
mod interval;
pub(crate) use interval::{LINEAR_OVERLAP, continuation};
pub(crate) mod operation;
pub(crate) mod refresh;
#[allow(dead_code)] // Production admission awaits the protected pool and owner binding.
mod shared;
