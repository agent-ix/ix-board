// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

#![cfg(feature = "declared-lead-policy")]

use std::process::Command;

use ix_trace_rs::trace;

#[test]
#[trace("FR-057-AC-23")]
fn declared_case_adopt_cli_refuses_untraceable_evidence_before_an_adoption() {
    let output = Command::new(env!("CARGO_BIN_EXE_ix-board"))
        .args([
            "lead",
            "case-adopt",
            "--program",
            "AIDLC",
            "--lane",
            "titan:dev:lead",
            "--ticket",
            "SWM-1",
            "--state",
            "Building",
            "--evidence",
            "free text",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("case adoption requires unique traceable evidence references")
    );
}
