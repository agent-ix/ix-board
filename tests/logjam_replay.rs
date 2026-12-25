// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Replays the recorded logjam cases of `tests/fixtures/logjam-cases`: a stuck ticket shows its
//! cause, action and owner after the limit and not before.

use std::collections::BTreeSet;

use ix_board::logjam::{LogjamInput, build};
use ix_board::logjam_facts::WaitFacts;
use ix_board::{Issue, WorkspaceSnapshot};
use ix_trace_rs::trace;
use serde_json::Value;

const NOW: i64 = 1_800_000_000;

fn stamp(seconds_ago: u64) -> String {
    chrono::DateTime::from_timestamp(NOW - i64::try_from(seconds_ago).unwrap(), 0)
        .expect("timestamp")
        .to_rfc3339()
}

#[test]
#[trace("FR-085-AC-10")]
fn every_recorded_case_replays_as_it_expects() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/logjam-cases");
    let mut cases = 0;
    for entry in std::fs::read_dir(dir).expect("fixtures") {
        let path = entry.expect("entry").path();
        let case: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let limit = case["stuck_after_seconds"].as_u64().unwrap();
        for step in case["replay"].as_array().unwrap() {
            let idle = step["idle_seconds"].as_u64().unwrap();
            let mut issue: Issue = serde_json::from_value(case["issue"].clone()).unwrap();
            issue.updated_at = Some(stamp(idle));
            let members = BTreeSet::from([issue.identifier.to_ascii_uppercase()]);
            let snapshot = WorkspaceSnapshot {
                projects: Vec::new(),
                issues: vec![issue],
                fetched_at: NOW,
            };
            let report = build(&LogjamInput {
                program: "replay",
                snapshot: &snapshot,
                members: &members,
                now: NOW,
                stuck_after_seconds: limit,
                api_limit_until: None,
                facts: &WaitFacts::default(),
            });
            let expected = &step["flagged"];
            let name = path.display();
            match (report.flags.first(), expected.is_null()) {
                (None, true) => {}
                (Some(flag), false) => {
                    assert_eq!(flag.cause.text(), expected["cause"], "{name} at {idle}s");
                    assert_eq!(flag.action, expected["action"], "{name} at {idle}s");
                    assert_eq!(flag.owner, expected["owner"], "{name} at {idle}s");
                }
                (flag, _) => panic!("{name} at {idle}s: got {flag:?}, expected {expected}"),
            }
        }
        cases += 1;
    }
    assert!(cases > 0);
}
