// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Offline CLI status and configuration precedence.

use assert_cmd::Command;
use ix_trace_rs::trace;
use serde_json::Value;

fn cli(directory: &tempfile::TempDir) -> Command {
    let mut command = Command::new(assert_cmd::cargo::cargo_bin!("ix-board"));
    command
        .env(
            "IX_BOARD_CACHE_PATH",
            directory.path().join("cache.sqlite3"),
        )
        .env("HOME", directory.path())
        .env_remove("IX_BOARD_CONFIG_PATH")
        .env_remove("IX_BOARD_CACHE_TTL_SECONDS")
        .env_remove("IX_BOARD_LINEAR_PLAN_TIER")
        .env_remove("IX_BOARD_LINEAR_QUOTA_SHARE")
        .env_remove("IX_BOARD_LINEAR_QUOTA_RESERVE")
        .env_remove("IX_BOARD_LINEAR_QUOTA_OPERATOR_SHARE")
        .env_remove("IX_BOARD_LINEAR_AUTH_MODE")
        .env("LINEAR_API_KEY", "");
    command
}

/// Trace: FR-031-AC-6, FR-004-AC-21
#[trace("FR-031-AC-6", "FR-004-AC-21")]
#[test]
fn offline_status_accepts_empty_and_legacy_databases_without_credentials() {
    let directory = tempfile::tempdir().expect("cache");
    let output = cli(&directory)
        .args(["cache", "status", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let status: Value = serde_json::from_slice(&output).expect("JSON status");
    assert_eq!(status["datasets"], serde_json::json!([]));
    assert!(status["latest_refresh"].is_null());
    assert!(status["quota"]["rate_limit_until"].is_null());
    let connection =
        rusqlite::Connection::open(directory.path().join("cache.sqlite3")).expect("cache");
    connection.execute_batch("CREATE TABLE workspace_snapshot(cache_key TEXT PRIMARY KEY,fetched_at INTEGER NOT NULL,payload BLOB NOT NULL);
        INSERT INTO workspace_snapshot VALUES('legacy',1,X'7b7d');").expect("legacy schema");
    let output = cli(&directory)
        .args(["cache", "status", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let status: Value = serde_json::from_slice(&output).expect("legacy JSON status");
    assert_eq!(status["datasets"][0]["coverage"], "detail");
    assert!(status["datasets"][0]["age_seconds"].is_null());
    assert_eq!(status["datasets"][0]["stale"], true);
    assert!(status["datasets"][0]["last_full_reconciliation"].is_null());
    let output = cli(&directory)
        .args(["cache", "status"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).expect("text");
    assert!(text.contains("coverage: detail | stale: true | age_seconds: unknown"));
}

/// Trace: FR-004-AC-11, FR-031-AC-7
#[trace("FR-004-AC-11", "FR-031-AC-7")]
#[test]
fn environment_overrides_configuration_and_invalid_explicit_settings_fail_offline() {
    let directory = tempfile::tempdir().expect("cache");
    let config = directory.path().join("config.toml");
    std::fs::write(&config,"[cache]\nttl_seconds = 0\n[linear]\nplan_tier = 'business'\nquota_share = 0.1\nquota_reserve = 0.0\n").expect("configuration");
    let output = cli(&directory)
        .env("IX_BOARD_CONFIG_PATH", &config)
        .env("IX_BOARD_CACHE_TTL_SECONDS", "600")
        .args(["cache", "status", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let status: Value = serde_json::from_slice(&output).expect("JSON status");
    assert_eq!(status["quota"]["request_budget"], 500);
    assert_eq!(status["quota"]["complexity_budget"], 600_000);
    for invalid in ["0", "-1", "1.5", "oops"] {
        cli(&directory)
            .env("IX_BOARD_CACHE_TTL_SECONDS", invalid)
            .args(["cache", "status"])
            .assert()
            .failure()
            .stderr(predicates::str::contains(
                "cache TTL must be a positive integer",
            ));
    }
    for invalid in ["0", "-0.1", "0.5001", "NaN", "inf", "oops"] {
        cli(&directory)
            .env("IX_BOARD_LINEAR_QUOTA_SHARE", invalid)
            .args(["cache", "status"])
            .assert()
            .failure()
            .stderr(predicates::str::contains(
                "invalid Linear quota configuration",
            ));
    }
}

#[trace("FR-032-AC-1", "FR-032-AC-2", "FR-032-AC-14")]
#[test]
fn offline_status_names_zero_usage_server_reserve_hold_with_owned_deadline() {
    use ix_board::quota::{QuotaConfig, QuotaGate};
    use reqwest::header::HeaderMap;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite3");
    let gate = QuotaGate::open(&path, &QuotaConfig::default()).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let reset = i64::try_from(now).unwrap() + 3_600_000;
    let mut headers = HeaderMap::new();
    for (name, value) in [
        ("x-ratelimit-requests-limit", "10000".to_owned()),
        ("x-ratelimit-requests-remaining", "250".to_owned()),
        ("x-ratelimit-requests-reset", reset.to_string()),
    ] {
        headers.insert(name, value.parse().unwrap());
    }
    gate.observe_headers(200, &headers, None).unwrap();
    let output = cli(&directory)
        .args(["cache", "status", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let status: Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(status["quota"]["requests_used"], 0);
    assert_eq!(status["quota"]["complexity_used"], 0);
    assert!(status["rate_limit_until"].is_null());
    assert_eq!(status["decision"]["state"], "server_reserve_held");
    assert_eq!(status["decision"]["endpoint"], "graphql");
    assert_eq!(status["decision"]["estimated_complexity"], 10000);
    assert_eq!(status["decision"]["blockers"][0]["dimension"], "requests");
    // 251 of 10,000 refill over the observed hour in 90.36 s, long before the reset.
    let clears = status["decision"]["blockers"][0]["deadline"]
        .as_i64()
        .unwrap();
    assert!((reset - 3_600_000 + 80_000..reset - 3_600_000 + 100_000).contains(&clears));
    assert_eq!(status["decision"]["evidence"][0]["deadline"], reset);
    assert_eq!(status["decision"]["blockers"][0]["reserve"], 500);
    let output = cli(&directory)
        .args(["cache", "status"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let text = String::from_utf8(output).unwrap();
    assert!(
        text.contains("locally enforced server reserve hold"),
        "{text}"
    );
    assert!(
        text.contains(&format!("owning deadline Some({clears})")),
        "{text}"
    );
    assert!(text.contains("admission not guaranteed"));
    for part in [
        "gate: HELD for operator calls: Linear's own remaining requests are down to the reserve",
        "gate: HELD for background calls: ",
        "Gate for requests: Linear's server, 25",
        " of 10000 left",
        "166 refill a minute",
        "operator calls stop at 500 (the reserve)",
        "background calls stop at 1500 (reserve 500 + operator share 1000)",
        "Gate for complexity units: local fallback, because there is no live server observation",
    ] {
        assert!(text.contains(part), "missing {part:?} in {text}");
    }
    assert_eq!(status["admission"][0]["class"], "operator");
    assert_eq!(status["admission"][0]["admitted"], false);
    assert_eq!(status["admission"][1]["class"], "background");
    assert_eq!(status["admission"][1]["gates"][0]["source"], "server");
    assert_eq!(status["admission"][1]["gates"][0]["operator_share"], 1000);
    assert_eq!(
        status["admission"][1]["gates"][1]["source"],
        "local_fallback"
    );
    assert!(!text.contains("Linear rate limited"));
}

#[trace("FR-032-AC-14")]
#[test]
fn status_shows_the_class_of_every_caller_row() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("cache.sqlite3");
    cli(&directory).args(["cache", "status"]).assert().success();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let db = rusqlite::Connection::open(&path).unwrap();
    let callers = [
        ("fleet.assign", "operator"),
        ("lead.recover", "operator"),
        ("plan.controller", "background"),
        ("review.post", "background"),
    ];
    for (command, _) in callers {
        db.execute(
            "INSERT INTO linear_request_events(occurred_at,command) VALUES(?1,?2)",
            rusqlite::params![i64::try_from(now).unwrap(), command],
        )
        .unwrap();
    }
    let run = |json: bool| {
        let mut command = cli(&directory);
        command.args(["cache", "status"]);
        if json {
            command.arg("--json");
        }
        command.assert().success().get_output().stdout.clone()
    };
    let status: Value = serde_json::from_slice(&run(true)).unwrap();
    let rows = status["caller_requests_last_hour"].as_array().unwrap();
    assert_eq!(rows.len(), callers.len());
    let text = String::from_utf8(run(false)).unwrap();
    for (command, class) in callers {
        let row = rows.iter().find(|row| row["command"] == command).unwrap();
        assert_eq!(row["class"], class, "{command}");
        assert!(
            text.contains(&format!("{command} | class: {class} |")),
            "{command} in {text}"
        );
    }
}

#[trace("FR-032-AC-14")]
#[test]
fn operator_share_comes_from_the_file_and_the_environment_wins() {
    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("config.toml");
    std::fs::write(
        &config,
        "[linear]\nplan_tier = 'business'\nquota_operator_share = 0.2\n",
    )
    .unwrap();
    // The business fallback allocation is 2,250 requests.
    for (environment, kept) in [(None, 450), (Some("0.4"), 900)] {
        let mut command = cli(&directory);
        command.env("IX_BOARD_CONFIG_PATH", &config);
        if let Some(value) = environment {
            command.env("IX_BOARD_LINEAR_QUOTA_OPERATOR_SHARE", value);
        }
        let output = command
            .args(["cache", "status", "--json"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let status: Value = serde_json::from_slice(&output).unwrap();
        let gate = &status["admission"][1]["gates"][0];
        assert_eq!(gate["allocation"], 2250);
        assert_eq!(gate["operator_share"], kept);
        assert_eq!(status["quota"]["request_budget"], 2250, "share unchanged");
    }
    cli(&directory)
        .env("IX_BOARD_CONFIG_PATH", &config)
        .env("IX_BOARD_LINEAR_QUOTA_OPERATOR_SHARE", "0.6")
        .args(["cache", "status"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("quota operator share must be"));
}
