// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use assert_cmd::Command;
use std::fs;
use std::process::Command as ProcessCommand;
use tempfile::tempdir;

#[test]
fn failure_cluster_cli_groups_ledger_bullets_and_reports_the_file_commit() {
    let repo = tempdir().expect("temporary repository");
    let source = repo.path().join("fsl-replay/src/measure.rs");
    fs::create_dir_all(source.parent().expect("source parent")).expect("source directory");
    fs::write(&source, "pub fn measure() {}\n").expect("source file");
    for args in [
        ["init", "-q"].as_slice(),
        ["config", "user.email", "test@example.invalid"].as_slice(),
        ["config", "user.name", "Test"].as_slice(),
        ["add", "."].as_slice(),
        ["commit", "-q", "-m", "Introduce measure code"].as_slice(),
    ] {
        let status = ProcessCommand::new("git")
            .current_dir(repo.path())
            .args(args)
            .status()
            .expect("git command starts");
        assert!(status.success(), "git command failed: {args:?}");
    }

    let input = format!(
        "## replay panic\nAll panic at `{}:10:2`, `RefCell already borrowed`.\n- `measure::tests::first`\n- `measure::tests::second`\n",
        source.display()
    );
    let output = Command::cargo_bin("ix-board")
        .expect("ix-board binary")
        .args([
            "failures",
            "cluster",
            "--repo",
            repo.path().to_str().expect("temporary path is UTF-8"),
        ])
        .write_stdin(input)
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();
    let output = String::from_utf8(output).expect("cluster output is UTF-8");
    assert!(output.starts_with("2 reds, 1 causes\n"));
    assert!(output.contains("measure::tests::first, measure::tests::second"));
    assert!(output.contains("Introduce measure code"));
    assert!(output.contains("fsl-replay/src/measure.rs"));
}
