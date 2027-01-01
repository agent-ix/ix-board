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
