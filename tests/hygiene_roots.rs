// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Flat clones and grouped checkouts share the configured-root discovery rules.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use ix_trace_rs::trace;
use std::path::PathBuf;
use std::process::Command;

#[test]
#[trace("FR-048-AC-11", "FR-048-AC-13")]
fn flat_clone_root_is_accepted_from_flag_and_configuration() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().join("dev");
    std::fs::create_dir(&root).unwrap();
    let root = root.canonicalize().unwrap();
    for checkout in ["alpha", "beta", "group/gamma", "too/deep/checkout"] {
        let checkout = root.join(checkout);
        std::fs::create_dir_all(checkout.join("target")).unwrap();
        let output = Command::new("git")
            .args(["init", "--quiet"])
            .arg(&checkout)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(checkout.join(".git").exists());
    }
    std::fs::create_dir_all(root.join("alpha/src/target")).unwrap();
    let expected = vec![
        root.join("alpha/target"),
        root.join("beta/target"),
        root.join("group/gamma/target"),
    ];

    for explicit_root in [true, false] {
        let settings = directory.path().join("settings.toml");
        let config = if explicit_root {
            toml::Value::Table(Default::default())
        } else {
            toml::Value::Table(toml::map::Map::from_iter([(
                "hygiene".to_owned(),
                toml::Value::Table(toml::map::Map::from_iter([(
                    "worktree_root".to_owned(),
                    toml::Value::String(root.to_str().unwrap().to_owned()),
                )])),
            )]))
        };
        std::fs::write(&settings, toml::to_string(&config).unwrap()).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_ix-board"));
        command
            .args([
                "--json",
                "hygiene",
                "check",
                "--host",
                "host-a",
                "--free-floor-gb",
                "1",
            ])
            .env("IX_BOARD_CONFIG_PATH", &settings)
            .env("HOME", directory.path());
        if explicit_root {
            command.arg("--root").arg(&root);
        }
        let output = command.output().unwrap();
        assert!(
            matches!(output.status.code(), Some(0..=2)),
            "explicit_root={explicit_root}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let found = report["targets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|target| PathBuf::from(target["target"].as_str().unwrap()))
            .collect::<Vec<_>>();
        assert_eq!(found, expected, "explicit_root={explicit_root}: {report}");
    }
    assert!(root.join("alpha/src/target").is_dir());
    assert!(root.join("too/deep/checkout/target").is_dir());
}

/// Directories ix-build keeps below `build_target_root` are found, aged and judged by the
/// same command; names ix-build does not give its output are left out.
#[test]
#[trace("FR-048-AC-26")]
fn ix_build_output_is_reported_by_age_and_foreign_names_are_left_alone() {
    let directory = tempfile::tempdir().unwrap();
    let worktrees = directory.path().join("dev");
    let build_root = directory.path().join("targets");
    std::fs::create_dir_all(&worktrees).unwrap();
    let build_root = {
        std::fs::create_dir_all(&build_root).unwrap();
        build_root.canonicalize().unwrap()
    };
    let idle = build_root.join("lane-0123456789abcdef-fedcba9876543210");
    let recent = build_root.join("lane-1111111111111111-2222222222222222");
    let foreign = build_root.join("IR-1677");
    for path in [&idle, &recent, &foreign] {
        std::fs::create_dir_all(path.join("debug")).unwrap();
    }
    let two_hours_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(7_200);
    for path in [
        idle.join("debug"),
        idle.clone(),
        foreign.join("debug"),
        foreign.clone(),
    ] {
        std::fs::File::open(path)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(two_hours_ago))
            .unwrap();
    }
    let settings = directory.path().join("settings.toml");
    std::fs::write(
        &settings,
        format!(
            "[hygiene]\nbuild_target_root = {:?}\n",
            build_root.to_str().unwrap()
        ),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ix-board"))
        .args([
            "--json",
            "hygiene",
            "check",
            "--host",
            "host-a",
            "--free-floor-gb",
            "1",
        ])
        .arg("--root")
        .arg(&worktrees)
        .env("IX_BOARD_CONFIG_PATH", &settings)
        .env("HOME", directory.path())
        .output()
        .unwrap();
    assert!(
        matches!(output.status.code(), Some(0..=2)),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let reasons = report["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|target| {
            (
                PathBuf::from(target["target"].as_str().unwrap()),
                target["reason"].as_str().unwrap().to_owned(),
            )
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(
        reasons.get(&recent).map(String::as_str),
        Some("too_recent"),
        "{report}"
    );
    assert!(
        matches!(
            reasons.get(&idle).map(String::as_str),
            Some("eligible" | "process_evidence_incomplete")
        ),
        "{report}"
    );
    assert!(!reasons.contains_key(&foreign), "{report}");
    assert!(idle.is_dir() && recent.is_dir() && foreign.is_dir());
}
