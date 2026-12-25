// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Emit the JSON Schema of an ix-board public wire type for downstream generation.

use ix_board::{
    DriftReport, Project, ProjectChunk, ReadyItem, ScopeHygieneReport, ScopePlanChunk, ScopeStatus,
};

fn main() {
    let name = std::env::args().nth(1).unwrap_or_default();
    let schema = match name.as_str() {
        "AgentsReport" => schemars::schema_for!(ix_board::agents::AgentsReport),
        "ProbeResponse" => schemars::schema_for!(ix_board::agents::ProbeResponse),
        "Project" => schemars::schema_for!(Project),
        "ProjectChunk" => schemars::schema_for!(ProjectChunk),
        "PlanProjection" => schemars::schema_for!(ix_board::project::Projection),
        "ReadyItem" => schemars::schema_for!(ReadyItem),
        "DriftReport" => schemars::schema_for!(DriftReport),
        "ScopeStatus" => schemars::schema_for!(ScopeStatus),
        "ScopeHygieneReport" => schemars::schema_for!(ScopeHygieneReport),
        "ScopePlanChunk" => schemars::schema_for!(ScopePlanChunk),
        _ => {
            eprintln!(
                "usage: cargo run --example export_schema -- <Project|ProjectChunk|ReadyItem|DriftReport|ScopeStatus|ScopeHygieneReport|ScopePlanChunk|AgentsReport|ProbeResponse|PlanProjection>"
            );
            std::process::exit(2);
        }
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&schema).expect("schema is JSON")
    );
}
