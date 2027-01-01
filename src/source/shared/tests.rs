// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::{process::Command, time::Duration};

use ix_trace_rs::trace;

use super::*;

fn admission(now: i64, attempt: &str) -> Admission {
    let window = |dimension, remaining, estimate| Window {
        dimension,
        remaining,
        estimate,
        reset_ms: now + 120_000,
        observed_ms: now,
        common_floor: 0,
        operator_floor: 0,
    };
    Admission {
        pool: "fixture-pool".into(),
        issuer: "fixture-owner".into(),
        policy: "D082/D083".into(),
        run: "fixture-run".into(),
        attempt: attempt.into(),
        subject: "query".into(),
        deadline_ms: now + 90_000,
        backoff_until_ms: None,
        windows: vec![
            window(QuotaDimension::Requests, 751, 1),
            window(QuotaDimension::Complexity, 20_000, 10_000),
        ],
    }
}

#[test]
#[trace("FR-032-AC-12", "FR-032-AC-2")]
fn shared_window_respects_operator_reserve_health_and_exact_generation() {
    let now = 100_000;
    let mut ledger = Ledger::new();
    let first = admission(now, "first");
    let mut other = admission(now, "other");
    assert_eq!(
        first.update(&mut ledger, Disposition::Reserved, now),
        Ok(Disposition::Reserved)
    );
    assert_eq!(
        other.check(&ledger, RequestClass::Background, now),
        Err(Hold::Insufficient(QuotaDimension::Requests))
    );
    assert_eq!(other.check(&ledger, RequestClass::Operator, now), Ok(()));
    assert_eq!(
        other.check(&ledger, RequestClass::Operator, now + 60_000),
        Err(Hold::InvalidEvidence)
    );
    other.backoff_until_ms = Some(now + 10);
    assert_eq!(
        other.check(&ledger, RequestClass::Operator, now),
        Err(Hold::Backoff)
    );
    other.backoff_until_ms = None;
    other.windows[0].reset_ms += 1;
    assert_eq!(other.check(&ledger, RequestClass::Background, now), Ok(()));
    first
        .update(&mut ledger, Disposition::Settled { complexity: 5 }, now)
        .unwrap();
    assert_eq!(other.check(&ledger, RequestClass::Background, now), Ok(()));
    other.windows.pop();
    assert_eq!(
        other.check(&ledger, RequestClass::Background, now),
        Err(Hold::InvalidEvidence)
    );
}

struct Container(String);
impl Drop for Container {
    fn drop(&mut self) {
        let _ = Command::new("docker").args(["rm", "-f", &self.0]).output();
    }
}

#[test]
#[trace("FR-032-AC-12")]
#[ignore = "requires a disposable Docker Redis lab"]
fn shared_redis_lab_races_replays_and_terminal_release() {
    let out = Command::new("docker")
        .args([
            "run",
            "--rm",
            "--pull=never",
            "-d",
            "-p",
            "127.0.0.1::6379",
            "redis:7",
            "timeout",
            "120",
            "redis-server",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let container = Container(String::from_utf8(out.stdout).unwrap().trim().to_owned());
    let port = Command::new("docker")
        .args(["port", &container.0, "6379/tcp"])
        .output()
        .unwrap();
    let endpoint = String::from_utf8(port.stdout).unwrap();
    assert!(endpoint.trim().starts_with("127.0.0.1:"));
    let client = redis::Client::open(format!("redis://{}", endpoint.trim())).unwrap();
    let mut db = (0..100)
        .find_map(|_| {
            std::thread::sleep(Duration::from_millis(50));
            let mut db = client.get_connection().ok()?;
            redis::cmd("PING").query::<String>(&mut db).ok()?;
            Some(db)
        })
        .expect("disposable Redis");
    let now = crate::work_scope::now_ms();
    provisional_reply_loss(&mut db, now);
    let attempts = [admission(now, "a"), admission(now, "b")];
    let results = std::thread::scope(|scope| {
        let sends = attempts.each_ref().map(|attempt| {
            let client = &client;
            scope.spawn(move || {
                attempt.compare(&mut client.get_connection().unwrap(), Disposition::Reserved)
            })
        });
        sends.map(|send| send.join().unwrap())
    });
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1);
    let winner = usize::from(results[0].is_err());
    let first = &attempts[winner];
    let second = &attempts[1 - winner];
    assert_eq!(
        first.compare(&mut db, Disposition::Reserved),
        Ok(Disposition::Reserved)
    );
    assert_eq!(
        second.compare(&mut db, Disposition::Reserved),
        Err(Hold::Insufficient(QuotaDimension::Requests))
    );
    assert_eq!(
        first.compare(&mut db, Disposition::Released),
        Ok(Disposition::Released)
    );
    assert_eq!(
        first.compare(&mut db, Disposition::Released),
        Ok(Disposition::Released)
    );
    assert_eq!(
        first.compare(&mut db, Disposition::Reserved),
        Ok(Disposition::Released)
    );
    assert_eq!(
        second.compare(&mut db, Disposition::Reserved),
        Ok(Disposition::Reserved)
    );
}

fn provisional_reply_loss(db: &mut Connection, now: i64) {
    use crate::{
        quota::{QuotaConfig, RequestCaller},
        request_runs::{self, RequestLabel},
        source::attempt::{Proposal, Scope},
    };
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("ledger.db");
    let caller = RequestCaller {
        command: "plan.controller".into(),
        program: None,
        lane: None,
    };
    request_runs::begin(&path, &caller, 3).unwrap();
    let gate = QuotaGate::open(&path, &QuotaConfig::default()).unwrap();
    let mut attempt =
        Proposal::linear("fixture", b"body", Scope::Local, RequestClass::Background).unwrap();
    let mut shared = admission(now, &attempt.key);
    shared.pool = "fixture-provisional".into();
    shared.run = run_id().into();
    shared.subject = attempt.request_hash.clone();
    attempt.shared = Some(shared.clone());
    let token = gate
        .reserve_attempt(
            10_000,
            &caller,
            RequestLabel::of("query Test { ok }", false),
            None,
            Some(&attempt),
        )
        .unwrap();
    let connection = rusqlite::Connection::open(&path).unwrap();
    let count = |kind: &str| {
        connection
            .query_row(
                "SELECT count(*) FROM source_attempt_events WHERE kind=?1",
                [kind],
                |row| row.get::<_, usize>(0),
            )
            .unwrap()
    };
    assert_eq!(count("E232"), 0);
    assert!(gate.dispatch(&attempt, &token, None).is_err());
    // Lost acknowledgement just after the shared store committed.
    shared.compare(db, Disposition::Reserved).unwrap();
    assert_eq!(count("E232"), 0);
    assert_eq!(shared.reconcile(&gate, db).unwrap(), Disposition::Reserved);
    assert_eq!(shared.reconcile(&gate, db).unwrap(), Disposition::Reserved);
    assert_eq!(count("E232"), 1);
    request_runs::finish(&path, None).unwrap();
    assert_eq!(gate.status().unwrap().requests_used, 0);
    assert!(gate.dispatch(&attempt, &token, None).is_err());
    assert_eq!(shared.reconcile(&gate, db).unwrap(), Disposition::Released);
    assert_eq!(shared.reconcile(&gate, db).unwrap(), Disposition::Released);
    assert_eq!(
        shared.compare(db, Disposition::Reserved).unwrap(),
        Disposition::Released
    );
    assert_eq!((count("E442"), count("E224")), (1, 0));
}

#[test]
#[trace("FR-032-AC-12")]
fn absent_policy_and_bad_endpoint_are_distinct_from_shared_unavailability() {
    let mut input = admission(500, "test");
    input.policy.clear();
    assert_eq!(
        input.check(&Ledger::new(), RequestClass::Operator, 500),
        Err(Hold::MissingPolicy)
    );
    input.policy = "D083".into();
    let mut endpoint = input.windows[0].clone();
    endpoint.dimension = QuotaDimension::EndpointRequests;
    endpoint.common_floor = 25;
    endpoint.remaining = 25;
    input.windows.push(endpoint);
    assert_eq!(
        input.check(&Ledger::new(), RequestClass::Operator, 500),
        Err(Hold::Insufficient(QuotaDimension::EndpointRequests))
    );
    input.pool.clear();
    assert_eq!(
        input.check(&Ledger::new(), RequestClass::Background, 500),
        Err(Hold::MissingAuthority)
    );
}
