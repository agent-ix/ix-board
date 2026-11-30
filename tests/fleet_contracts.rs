// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use std::time::Duration;

use ix_board::fleet::FleetConfig;
use ix_board::fleet::activity::Reader;
use ix_board::fleet::contract::check;
use ix_trace_rs::trace;

struct FixtureReader {
    bad_owner: bool,
}

impl Reader for FixtureReader {
    fn read(
        &self,
        _target: Option<&str>,
        argv: &[&str],
        _timeout: Duration,
    ) -> Result<String, String> {
        let output = match argv {
            ["hostname", "-s"] => "host-a\n".to_owned(),
            ["herdr", "machine", "list", "--json"] => "[]".to_owned(),
            ["herdr", "--version"] => "herdr 0.9.1".to_owned(),
            ["codex", "--version"] => "codex-cli 0.171.0".to_owned(),
            ["claude", "--version"] => "2.1.332 (Claude Code)".to_owned(),
            ["ix-build", "--version"] => "ix-build 0.2.0".to_owned(),
            ["herdr", "agent", "list"] => r#"{"result":{"agents":[]}}"#.to_owned(),
            ["herdr", "tab", "list"] => r#"{"result":{"tabs":[]}}"#.to_owned(),
            ["herdr", "workspace", "list"] => r#"{"result":{"workspaces":[]}}"#.to_owned(),
            ["ix-build", "status"] => {
                let status = include_str!("fixtures/contracts/ix_build/0.2.0/status-host-a.json");
                if self.bad_owner {
                    status.replace(
                        "\"owner\": \"user@host-a:tag-prob\"",
                        "\"owner\": \"bad-owner\"",
                    )
                } else {
                    status.to_owned()
                }
            }
            _ => return Err(format!("unexpected fixture command: {argv:?}")),
        };
        Ok(output)
    }
}

fn config() -> FleetConfig {
    let mut config = FleetConfig::default();
    config
        .activity
        .hosts
        .insert("host-a".into(), "local".into());
    config
}

#[test]
#[trace("FR-053-AC-9")]
fn clean_fixture_host_has_no_contract_violations() {
    let report = check::run(
        &FixtureReader { bad_owner: false },
        &config(),
        Some("host-a"),
        None,
    )
    .unwrap();

    assert_eq!(report.exit_code, 0);
    assert_eq!(report.hosts, ["host-a"]);
    assert!(
        report
            .sources
            .iter()
            .all(|source| source.violations.is_empty())
    );
    assert!(check::render_text(&report).contains("host-a ix_build"));
}

#[test]
#[trace("FR-053-AC-9")]
fn injected_owner_violation_is_reported_with_host_source_and_rule() {
    let report = check::run(
        &FixtureReader { bad_owner: true },
        &config(),
        Some("host-a"),
        None,
    )
    .unwrap();
    let text = check::render_text(&report);

    assert_eq!(report.exit_code, 1);
    assert!(text.contains("host-a ix_build"));
    assert!(text.contains("ixbuild_owner_shape"));
    assert!(text.contains("bad-owner"));
}
