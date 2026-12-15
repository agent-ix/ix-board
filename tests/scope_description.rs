// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `scope set` keeps, clears or replaces the description of a program and a lane scope, through
//! the real binary against a seeded Linear cache and a throwaway Redis (`docker`, redis:7).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use ix_board::program_review::ProgramScope;
use ix_board::{
    Clock, Error, Issue, IssueId, LinearGraphQlSource, Project, ProjectId, ProjectStatusCategory,
    ReadService, SystemClock, TeamKey, WorkflowStateType, WorkspaceSnapshot, WorkspaceSource,
};
use ix_cli_kit::secrets::SecretStore;
use ix_trace_rs::trace;
use serde_json::Value;
use std::ffi::OsString;

#[path = "support/relay.rs"]
mod relay_support;

use relay_support::TestRelay;

const KEY: &str = "scope-description-fixture";

struct Seed(WorkspaceSnapshot);

impl WorkspaceSource for Seed {
    fn cache_namespace(&self) -> String {
        LinearGraphQlSource::from_credential_store(
            &SecretStore::system(),
            Some(OsString::from(KEY)),
            || None,
            "https://api.linear.app/graphql",
        )
        .expect("fixture source")
        .cache_namespace()
    }

    fn fetch_workspace(&self) -> Result<WorkspaceSnapshot, Error> {
        Ok(self.0.clone())
    }
}

fn issue(id: &str) -> Issue {
    Issue {
        id: IssueId(format!("{id}-uuid")),
        identifier: id.to_owned(),
        title: format!("Title {id}"),
        description: None,
        state: "Specced".to_owned(),
        state_name: "Specced".to_owned(),
        state_type: WorkflowStateType::Unstarted,
        parent_id: None,
        team_key: TeamKey("SWM".to_owned()),
        assignee_id: None,
        assignee_name: None,
        project_id: Some(ProjectId("p1".to_owned())),
        project_milestone_id: None,
        priority: 2.0,
        sort_order: 0.0,
        blocked_by: Vec::new(),
        created_at: None,
        updated_at: None,
        attachment_urls: Vec::new(),
        attachments_complete: true,
        labels: Vec::new(),
        labels_complete: true,
        started_at: None,
        completed_at: None,
        pull_requests: Vec::new(),
    }
}

fn snapshot() -> WorkspaceSnapshot {
    WorkspaceSnapshot {
        projects: vec![Project {
            id: ProjectId("p1".to_owned()),
            identifier: None,
            name: "Ledger".to_owned(),
            updated_at: None,
            description: String::new(),
            content: None,
            status: "Started".to_owned(),
            status_name: None,
            status_category: ProjectStatusCategory::Started,
            priority: 1,
            sort_order: 0.0,
            target_date: None,
            team_keys: vec![TeamKey("SWM".to_owned())],
            milestones: Vec::new(),
            initiatives: Vec::new(),
        }],
        issues: vec![issue("SWM-1"), issue("SWM-2")],
        fetched_at: SystemClock.now_epoch_seconds(),
    }
}

#[trace("FR-055-AC-23")]
#[test]
fn scope_set_keeps_clears_or_replaces_the_description_of_a_program_and_a_lane() {
    let mut program = ProgramScope::new("DEMO");
    program.coordinator = Some("host-a:demo:lead".to_owned());
    program.herdr_workspace = Some("demo".to_owned());
    let relay = TestRelay::with_programs([program]);
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("linear.sqlite3");
    ReadService::open(Seed(snapshot()), &cache)
        .unwrap()
        .workspace_snapshot()
        .unwrap();
    let config = dir.path().join("config.toml");
    std::fs::write(&config, "").unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let run = |args: &[&str]| {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_ix-board"));
        relay.env(&mut command);
        let output = command
            .env("IX_BOARD_CONFIG_PATH", &config)
            .env("IX_BOARD_CACHE_PATH", &cache)
            .env("IX_BOARD_CACHE_TTL_SECONDS", "3600")
            .env("LINEAR_API_KEY", KEY)
            .env("XDG_CONFIG_HOME", dir.path())
            .env("HTTPS_PROXY", "http://127.0.0.1:9")
            .env("ALL_PROXY", "http://127.0.0.1:9")
            .env_remove("NO_PROXY")
            .env("PATH", &bin)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        output
    };
    let description = |output: &std::process::Output| -> Value {
        serde_json::from_slice::<Value>(&output.stdout).unwrap()["scope"]["description"].clone()
    };
    for owner in [["--program", "DEMO"], ["--lane", "host-b:demo:lane-1"]] {
        let set = |extra: &[&str]| {
            let mut args = vec!["--json", "scope", "set", owner[0], owner[1], "SWM-1"];
            args.extend_from_slice(extra);
            run(&args)
        };
        let shown = || description(&run(&["--json", "scope", "show", owner[0], owner[1]]));
        // A new description replaces it.
        assert_eq!(
            description(&set(&["--description", "alpha"])),
            "alpha",
            "{owner:?}"
        );
        // No --description keeps it, and the output shows it.
        assert_eq!(description(&set(&[])), "alpha", "{owner:?}");
        assert_eq!(shown(), "alpha", "{owner:?}");
        let text = run(&["scope", "set", owner[0], owner[1], "SWM-2"]);
        assert!(
            String::from_utf8_lossy(&text.stdout).contains("description: alpha"),
            "{owner:?}: {text:?}"
        );
        // --description "" clears it.
        assert_eq!(
            description(&set(&["--description", ""])),
            Value::Null,
            "{owner:?}"
        );
        assert_eq!(shown(), Value::Null, "{owner:?}");
        let text = run(&["scope", "show", owner[0], owner[1]]);
        assert!(
            String::from_utf8_lossy(&text.stdout).contains("description: (none)"),
            "{owner:?}: {text:?}"
        );
    }
}
