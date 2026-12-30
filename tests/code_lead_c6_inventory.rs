// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

#[path = "../src/bin/code_lead_eval/c6_inventory.rs"]
mod c6_inventory;

use ix_trace_rs::trace;
use serde_json::{Value, json};

use c6_inventory::{
    HostAttempt, InventoryFailure, QueueSample, SampleWindow, evaluate_archived_empty,
    evaluate_empty,
};

const PROGRAM: &str = "AIDLC";
const LANE: &str = "titan:dev:aidlc-core";
const EMPTY: &str = r#"{"program":"AIDLC","recovery":[{"lane":"titan:dev:aidlc-core","outcome":"SKIPPED","reason":"no attributed running build"}],"complete":true}"#;

fn queue(state: &str) -> Value {
    json!({"jobs":[{"owner":LANE,"ticket":"SWM-1388","host":"luna","id":11970,
        "admission_id":"fixture-admission","state":state,"cancelling":false}]})
}

const LIVE_WINDOW: SampleWindow = SampleWindow {
    since_ms: 110,
    through_ms: 190,
};

fn sample(report: &Value, observed_ms: u64) -> Option<QueueSample<'_>> {
    Some(QueueSample {
        observed_ms,
        report,
    })
}

#[test]
#[trace("FR-062-AC-2")]
fn stable_central_running_attempt_defeats_the_false_empty_verdict() {
    let running = queue("running");
    let error = evaluate_empty(
        PROGRAM,
        LANE,
        EMPTY,
        LIVE_WINDOW,
        sample(&running, 100),
        sample(&running, 200),
    )
    .unwrap_err();
    let InventoryFailure::Unverified(reason) = error else {
        panic!("expected an unverified empty result, got {error:?}");
    };
    assert!(reason.contains("SWM-1388") && reason.contains("11970"));
    assert!(reason.contains("across the sample window"));
}

#[test]
#[trace("FR-062-AC-2")]
fn terminal_control_remains_healthy_and_unbracketed_samples_stay_unknown() {
    let terminal = queue("succeeded");
    assert!(
        evaluate_empty(
            PROGRAM,
            LANE,
            EMPTY,
            LIVE_WINDOW,
            sample(&terminal, 100),
            sample(&terminal, 200)
        )
        .is_ok()
    );
    let running = queue("running");
    assert!(matches!(
        evaluate_empty(
            PROGRAM,
            LANE,
            EMPTY,
            LIVE_WINDOW,
            sample(&running, 100),
            None
        ),
        Err(InventoryFailure::Unverified(reason)) if reason.contains("before-and-after")
    ));
    assert!(matches!(
        evaluate_empty(
            PROGRAM,
            LANE,
            EMPTY,
            LIVE_WINDOW,
            sample(&running, 150),
            sample(&running, 200)
        ),
        Err(InventoryFailure::Unverified(reason)) if reason.contains("do not bracket")
    ));

    let other = EMPTY.replace(
        "no attributed running build",
        "accepted Stop or current idle delivery unavailable",
    );
    assert!(evaluate_empty(PROGRAM, LANE, &other, LIVE_WINDOW, None, None).is_ok());
}

#[test]
#[trace("FR-062-AC-2")]
fn queue_job_number_cannot_hide_an_admission_change() {
    let before = queue("running");
    let mut after = queue("running");
    after["jobs"][0]["admission_id"] = json!("restarted-admission");
    let error = evaluate_empty(
        PROGRAM,
        LANE,
        EMPTY,
        LIVE_WINDOW,
        sample(&before, 100),
        sample(&after, 200),
    )
    .unwrap_err();
    let InventoryFailure::Changed(reason) = error else {
        panic!("expected a changed inventory, got {error:?}");
    };
    assert!(reason.contains("inventory changed"));
    assert!(!reason.contains("running across the sample window"));
}

#[test]
#[trace("FR-062-AC-2")]
fn a_job_that_finishes_during_capture_leaves_the_empty_sample_unverified() {
    let terminal = queue("succeeded");
    for first in [json!({"jobs":[]}), queue("queued"), queue("running")] {
        let error = evaluate_empty(
            PROGRAM,
            LANE,
            EMPTY,
            LIVE_WINDOW,
            sample(&first, 100),
            sample(&terminal, 200),
        )
        .unwrap_err();
        let InventoryFailure::Changed(reason) = error else {
            panic!("expected a changed inventory, got {error:?}");
        };
        assert!(reason.contains("SWM-1388") && reason.contains("11970"));
        assert!(reason.contains("empty result is unverified"));
    }
}

#[test]
#[trace("FR-062-AC-2")]
fn archived_core_case_uses_the_host_interval_instead_of_later_terminal_reads() {
    let central = queue("running");
    let first = QueueSample {
        report: &central,
        observed_ms: 1_798_596_584_849,
    };
    let host = json!({"store_id":"fixture-luna","requests":[{"request_id":"fixture-luna:r3825",
        "ticket":"SWM-1388","owner":LANE,"lifecycle_state":"succeeded",
        "running_at_ms":1_798_596_522_805u64,"finished_at_ms":1_798_596_614_590u64}]});
    let request = || HostAttempt {
        host: "luna",
        request: "fixture-luna:r3825",
        report: &host,
    };
    // These are the recorded bounds for the single new watcher row, not all
    // earlier rows in the archived watcher log.
    let window = SampleWindow {
        since_ms: 1_798_596_594_841,
        through_ms: 1_798_596_613_340,
    };
    let error =
        evaluate_archived_empty(PROGRAM, LANE, EMPTY, window, first, 11970, request()).unwrap_err();
    assert!(error.contains("SWM-1388") && error.contains("11970") && error.contains("r3825"));
    let later = SampleWindow {
        since_ms: 1_798_596_721_135,
        through_ms: 1_798_596_760_153,
    };
    let error =
        evaluate_archived_empty(PROGRAM, LANE, EMPTY, later, first, 11970, request()).unwrap_err();
    assert!(error.contains("host interval does not establish"));
}
