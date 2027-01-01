// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent IX

//! Installed command parsing for the Wave 13 Board owner routes.

use std::process::{Command, Output};

use ix_trace_rs::trace;

fn board(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ix-board"))
        .args(arguments)
        .output()
        .expect("run the built ix-board command")
}

#[test]
#[trace("FR-1696-AC-4", "FR-1698-AC-4", "FR-1700-AC-5", "FR-1701-AC-5")]
fn owner_routes_and_their_scoped_coordinates_are_available() {
    for (arguments, expected) in [
        (&["factory", "advance", "--help"][..], "--owner-step"),
        (&["factory", "forecast", "--help"][..], "--issue"),
        (&["flow", "round", "--help"][..], "--intervene"),
        (&["schedule", "reconcile", "--help"][..], "--instance"),
        (
            &["problem", "feature", "reconcile", "--help"][..],
            "--request",
        ),
        (&["problem", "feature", "status", "--help"][..], "--request"),
    ] {
        let out = board(arguments);
        let help = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{arguments:?}: {out:?}");
        assert!(help.contains(expected), "{arguments:?}: {help}");
    }
}

#[test]
#[trace("FR-079-AC-18", "FR-1700-AC-5")]
fn historical_and_live_schedule_modes_cannot_be_combined() {
    let out = board(&[
        "schedule",
        "record",
        "wake",
        "--program",
        "P",
        "--actions",
        "history.jsonl",
    ]);
    assert_eq!(out.status.code(), Some(2));
    let error = String::from_utf8_lossy(&out.stderr);
    assert!(
        error.contains("--program") && error.contains("--actions"),
        "{error}"
    );
}
