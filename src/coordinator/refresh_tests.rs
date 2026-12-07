// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Refresh policy through the production caller gate with isolated durable state.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};

use ix_trace_rs::trace;

use super::*;
use crate::coordinator::{Binding, Config, LaneObservation};
use crate::fleet::ClassKind;

const PROGRAM: &str = "refresh-test";
const COORDINATOR: &str = "draco:refresh-test:plan";
const SESSION: &str = "verified-coordinator-session";
const PANE: &str = "verified-coordinator-pane";
const REVISION: &str = "verified-scope-revision";

fn setup(directory: &std::path::Path) -> (Config, Program) {
    let entry = Program {
        coordinator: COORDINATOR.into(),
        scope: directory.join("scope.toml"),
        enforce: true,
    };
    (
        Config {
            state_path: directory.join("guard.sqlite3"),
            programs: BTreeMap::from([(PROGRAM.into(), entry.clone())]),
        },
        entry,
    )
}

fn binding(at: i64) -> Binding {
    Binding {
        session_id: SESSION.into(),
        pane: PANE.into(),
        verified_at_ms: at,
    }
}

fn caller() -> HookCaller<'static> {
    HookCaller {
        session_id: SESSION,
        pane: PANE,
        revision: REVISION,
    }
}

fn unverified(_: &Program, _: Duration) -> Result<Option<Binding>, GuardError> {
    Ok(None)
}

fn fault_observation(at: i64, binding: Option<Binding>) -> Observation {
    Observation {
        observed_ms: at,
        scope_revision: REVISION.into(),
        binding,
        lanes: vec![LaneObservation {
            lane: "draco:refresh-test:code".into(),
            class: ClassKind::Unknown,
            focus: None,
            assignments: Some(Vec::new()),
            unavailable: Some("worker evidence unavailable".into()),
            stale_order: false,
            idle_epoch: None,
            idle_proven_since_ms: None,
            order_ownership: super::super::OrderOwnership::Clear,
            pending_order_tickets: BTreeSet::new(),
            settled_orders: Vec::new(),
            pause: None,
            lane_focus: None,
            focus_check: None,
        }],
        inventory: Inventory {
            historical_ownership_gaps: Vec::new(),
            ownership_baseline_epoch_ms: None,
            ownership_baseline_proof_hash: None,
            observed_ms: at,
            ready: Vec::new(),
            open_tickets: BTreeMap::new(),
            member_tickets: BTreeSet::new(),
            terminal_tickets: BTreeMap::new(),
            complete: false,
            unavailable: vec!["worker source unavailable".into()],
        },
        faults: BTreeMap::from([("worker_source".into(), "worker evidence unavailable".into())]),
    }
}

fn seed(config: &Config, entry: &Program, at: i64) {
    Store::open(&config.state_path)
        .expect("scratch store")
        .observe(PROGRAM, entry, fault_observation(at, Some(binding(at))))
        .expect("persist a verified caller hint");
}

fn assert_empty(output: &HookOutput) {
    assert_eq!(
        serde_json::to_value(output).expect("Claude output"),
        serde_json::json!({})
    );
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-7", "FR-054-AC-8")]
fn a_fresh_matching_report_claims_without_running_refresh() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    seed(&config, &entry, at);
    let calls = Cell::new(0);
    let refresh = |_: &str, _: Duration| -> Result<Report, GuardError> {
        calls.set(calls.get() + 1);
        panic!("fresh matching cache must not read remote sources")
    };
    let output = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| at,
    )
    .expect("cached claim");
    assert_eq!(calls.get(), 0);
    assert!(matches!(&output.decision, Some(HookDecision::Block)));
    assert!(
        output
            .reason
            .as_ref()
            .is_some_and(|reason| reason.contains("worker_source"))
    );
    assert_eq!(
        serde_json::to_value(&output).expect("Claude JSON")["decision"],
        "block"
    );
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-7", "FR-054-AC-8")]
fn failed_refresh_keeps_a_hint_debounces_then_allows_one_later_verified_refresh() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let (config, entry) = setup(directory.path());
    let anchor = crate::coordinator::now_ms();
    let clock = Cell::new(anchor);
    seed(&config, &entry, anchor - 300_000);
    let calls = Cell::new(0);
    let recover = Cell::new(false);
    let refresh = |name: &str, _: Duration| {
        assert_eq!(name, PROGRAM);
        calls.set(calls.get() + 1);
        let attempt = Store::begin_refresh(&config.state_path, COORDINATOR, PROGRAM)
            .expect("real independent refresh marker");
        let current = recover.get().then(|| binding(clock.get()));
        Store::open(&config.state_path)
            .expect("scratch store")
            .observe_attempt(
                PROGRAM,
                &entry,
                fault_observation(clock.get(), current),
                &attempt,
            )
    };
    let first = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| clock.get(),
    )
    .expect("failed source is a typed UNKNOWN report");
    assert_empty(&first);
    assert_eq!(calls.get(), 1);
    let stored = Store::open(&config.state_path).expect("scratch store");
    assert!(
        stored
            .read(COORDINATOR, PROGRAM)
            .expect("cached report")
            .expect("failure report")
            .binding
            .is_none()
    );
    assert_eq!(
        stored
            .binding_hint(COORDINATOR, PROGRAM)
            .expect("durable hint")
            .expect("retained hint")
            .session_id,
        SESSION
    );
    drop(stored);
    clock.set(crate::coordinator::now_ms().saturating_add(1));
    let repeated = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| clock.get(),
    )
    .expect("debounced failed refresh");
    assert_empty(&repeated);
    assert_eq!(
        calls.get(),
        1,
        "a failed fresh attempt must not cause a repeated source read"
    );
    clock.set(clock.get().saturating_add(300_000));
    recover.set(true);
    let recovered = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| clock.get(),
    )
    .expect("later verified refresh");
    assert_eq!(calls.get(), 2, "one new read after the debounce expires");
    assert!(matches!(recovered.decision, Some(HookDecision::Block)));
    let report = Store::open(&config.state_path)
        .expect("scratch store")
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("fresh report");
    assert_eq!(
        report.binding.expect("fresh matching binding").session_id,
        SESSION
    );
    assert!(report.findings.iter().any(|finding| finding.reminders == 1));
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-8")]
fn a_mismatching_hint_never_authorizes_remote_refresh() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    seed(&config, &entry, at - 300_000);
    let calls = Cell::new(0);
    let refresh = |_: &str, _: Duration| -> Result<Report, GuardError> {
        calls.set(calls.get() + 1);
        panic!("an unrelated caller cannot trigger remote work")
    };
    let other = HookCaller {
        session_id: "other-session",
        pane: PANE,
        revision: REVISION,
    };
    let output = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &other,
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| at,
    )
    .expect("unrelated caller is allowed to stop");
    assert_empty(&output);
    assert_eq!(calls.get(), 0);
}

#[test]
#[trace("FR-054-AC-5", "FR-054-AC-7")]
fn a_refresh_with_a_new_native_binding_cannot_claim_for_the_old_caller() {
    let directory = tempfile::tempdir().expect("scratch directory");
    let (config, entry) = setup(directory.path());
    let at = crate::coordinator::now_ms();
    seed(&config, &entry, at - 300_000);
    let calls = Cell::new(0);
    let refresh = |_: &str, _: Duration| {
        calls.set(calls.get() + 1);
        let attempt =
            Store::begin_refresh(&config.state_path, COORDINATOR, PROGRAM).expect("refresh marker");
        let mut moved = binding(at);
        moved.session_id = "new-native-session".into();
        Store::open(&config.state_path)
            .expect("scratch store")
            .observe_attempt(
                PROGRAM,
                &entry,
                fault_observation(at, Some(moved)),
                &attempt,
            )
    };
    let output = claim_for_caller(
        PROGRAM,
        &config,
        &entry,
        &caller(),
        Some(Duration::from_secs(2)),
        &HookReads {
            refresh: &refresh,
            verify: &unverified,
        },
        &|| at,
    )
    .expect("post-refresh binding mismatch is safe");
    assert_empty(&output);
    assert_eq!(calls.get(), 1);
    let report = Store::open(&config.state_path)
        .expect("scratch store")
        .read(COORDINATOR, PROGRAM)
        .expect("read report")
        .expect("fresh report");
    assert!(
        report.findings.iter().all(|finding| finding.reminders == 0),
        "a stale caller must not spend another session's budget"
    );
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-12")]
fn a_verified_current_native_caller_bootstraps_missing_or_old_session_hints() {
    for old_hint in [false, true] {
        let directory = tempfile::tempdir().expect("scratch directory");
        let (config, entry) = setup(directory.path());
        let at = crate::coordinator::now_ms();
        if old_hint {
            seed(&config, &entry, at - 300_000);
        }
        let current = HookCaller {
            session_id: "new-native-session",
            pane: PANE,
            revision: REVISION,
        };
        let verifies = Cell::new(0);
        let refreshes = Cell::new(0);
        let verify = |program: &Program, limit: Duration| {
            assert_eq!(program.coordinator, COORDINATOR);
            assert!(limit <= Duration::from_secs(3));
            verifies.set(verifies.get() + 1);
            Ok(Some(Binding {
                session_id: current.session_id.into(),
                ..binding(at)
            }))
        };
        let refresh = |_: &str, limit: Duration| {
            assert!(limit <= Duration::from_secs(4));
            refreshes.set(refreshes.get() + 1);
            let attempt = Store::begin_refresh(&config.state_path, COORDINATOR, PROGRAM)?;
            Store::open(&config.state_path)?.observe_attempt(
                PROGRAM,
                &entry,
                fault_observation(
                    at,
                    Some(Binding {
                        session_id: current.session_id.into(),
                        ..binding(at)
                    }),
                ),
                &attempt,
            )
        };
        let output = claim_for_caller(
            PROGRAM,
            &config,
            &entry,
            &current,
            Some(Duration::from_secs(4)),
            &HookReads {
                refresh: &refresh,
                verify: &verify,
            },
            &|| at,
        )
        .expect("verified bootstrap");
        assert_eq!(verifies.get(), 1);
        assert_eq!(refreshes.get(), 1);
        assert!(matches!(output.decision, Some(HookDecision::Block)));
    }
}

#[test]
#[trace("FR-054-AC-7", "FR-054-AC-12")]
fn bootstrap_requires_exact_fresh_identity_and_never_runs_in_cached_mode() {
    let at = crate::coordinator::now_ms();
    for candidate in [
        None,
        Some(Binding {
            session_id: "foreign".into(),
            ..binding(at)
        }),
        Some(Binding {
            pane: "foreign-pane".into(),
            ..binding(at)
        }),
        Some(binding(at - 120_001)),
        Some(binding(at + 1)),
    ] {
        let directory = tempfile::tempdir().expect("scratch directory");
        let (config, entry) = setup(directory.path());
        let verifies = Cell::new(0);
        let verify = |_: &Program, _: Duration| {
            verifies.set(verifies.get() + 1);
            Ok(candidate.clone())
        };
        let refresh = |_: &str, _: Duration| -> Result<Report, GuardError> {
            panic!("unverified caller cannot refresh")
        };
        let reads = HookReads {
            refresh: &refresh,
            verify: &verify,
        };
        assert_empty(
            &claim_for_caller(PROGRAM, &config, &entry, &caller(), None, &reads, &|| at)
                .expect("cached mode"),
        );
        assert_eq!(verifies.get(), 0);
        assert_empty(
            &claim_for_caller(
                PROGRAM,
                &config,
                &entry,
                &caller(),
                Some(Duration::from_secs(4)),
                &reads,
                &|| at,
            )
            .expect("unverified bootstrap"),
        );
        assert_eq!(verifies.get(), 1);
    }
}
