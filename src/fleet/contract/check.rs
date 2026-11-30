// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! `ix-board fleet contracts check`: run every source adapter against live output per host.
//!
//! Hosts are read the way `fleet status` reads them, through [`Reader`]: locally, or over ssh
//! for a configured or Herdr machine-profile target. Each host's sources are captured, passed
//! through their adapter, and reported with producer version, sample count, violations and
//! notices.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};

use super::rollout::Window;
use super::{Source, Violation, herdr, ixbuild, pane, rollout, transcript, version_listed};
use crate::agents::HarnessKind;
use crate::fleet::FleetConfig;
use crate::fleet::activity::Reader;

/// Agents checked per host.
pub const MAX_AGENTS: usize = 64;
/// Tail lines read from each session file.
pub const TAIL_LINES: &str = "200";
/// Pane lines read from each agent.
pub const PANE_LINES: &str = "30";

/// One violation with the item it came from.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    /// The checked item, for example a pane id, session id or `agent list`.
    pub subject: String,
    /// The violation.
    pub violation: Violation,
}

/// A capture that could not be made.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Failure {
    /// The item that was not captured.
    pub subject: String,
    /// Why.
    pub reason: String,
}

/// One source on one host.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceReport {
    /// Host label, or `relay`.
    pub host: String,
    /// Source.
    pub source: Source,
    /// Producer versions seen.
    pub versions: BTreeSet<String>,
    /// Samples checked.
    pub samples: usize,
    /// Contract violations.
    pub violations: Vec<Finding>,
    /// Captures that failed.
    pub failures: Vec<Failure>,
    /// Informational notes, such as producer versions with no contract fixture.
    pub notices: Vec<String>,
}

impl SourceReport {
    fn new(host: &str, source: Source) -> Self {
        Self {
            host: host.to_owned(),
            source,
            versions: BTreeSet::new(),
            samples: 0,
            violations: Vec::new(),
            failures: Vec::new(),
            notices: Vec::new(),
        }
    }

    fn version(&mut self, version: String) {
        if !version_listed(self.source, &version) {
            let notice = format!("producer version {version} has no contract fixture");
            if !self.notices.contains(&notice) {
                self.notices.push(notice);
            }
        }
        self.versions.insert(version);
    }

    fn violation(&mut self, subject: &str, violation: Violation) {
        self.violations.push(Finding {
            subject: subject.to_owned(),
            violation,
        });
    }

    fn failure(&mut self, subject: &str, reason: impl Into<String>) {
        self.failures.push(Failure {
            subject: subject.to_owned(),
            reason: reason.into(),
        });
    }
}

/// The whole check.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractsReport {
    /// Hosts checked.
    pub hosts: Vec<String>,
    /// Per host and source results.
    pub sources: Vec<SourceReport>,
    /// 0 clean, 1 any violation or failed capture, 2 invalid arguments.
    pub exit_code: u8,
}

impl ContractsReport {
    /// Builds a report and its exit code from per-source results.
    #[implements("FR-053-AC-9")]
    pub fn new(hosts: Vec<String>, sources: Vec<SourceReport>) -> Self {
        let failed = sources
            .iter()
            .any(|source| !source.violations.is_empty() || !source.failures.is_empty());
        Self {
            hosts,
            sources,
            exit_code: u8::from(failed),
        }
    }
}

/// `--host` named no configured or discovered host.
#[derive(Debug, thiserror::Error)]
#[error("unknown host {host}; known hosts: {known}")]
pub struct UnknownHost {
    /// The requested host.
    pub host: String,
    /// Known host labels, comma separated.
    pub known: String,
}

/// Host label to ssh target (`None` for the local host).
#[implements("FR-053-AC-9")]
pub fn targets(
    reader: &dyn Reader,
    config: &FleetConfig,
    timeout: Duration,
) -> BTreeMap<String, Option<String>> {
    let mut targets = BTreeMap::new();
    for (label, target) in &config.activity.hosts {
        targets.insert(
            label.to_lowercase(),
            (target != "local").then(|| target.clone()),
        );
    }
    if let Ok(text) = reader.read(None, &["herdr", "machine", "list", "--json"], timeout)
        && let Ok(machines) = herdr::machines(&text)
    {
        for machine in machines.into_iter().filter(|machine| machine.enabled) {
            targets
                .entry(machine.label.to_lowercase())
                .or_insert(Some(machine.target));
        }
    }
    if let Ok(name) = reader.read(None, &["hostname", "-s"], timeout) {
        targets.insert(name.trim().to_lowercase(), None);
    }
    for host in &config.hosts {
        targets.entry(host.to_lowercase()).or_insert(None);
    }
    targets
}

/// Runs the check over the selected hosts, and over the relay when every host is checked.
///
/// # Errors
/// [`UnknownHost`] when `host` names no known host.
#[implements("FR-053-AC-9")]
pub fn run(
    reader: &(dyn Reader + Sync),
    config: &FleetConfig,
    host: Option<&str>,
    relay: Option<&dyn Fn() -> Result<super::relay::RelaySummary, String>>,
) -> Result<ContractsReport, UnknownHost> {
    let timeout = config.host_timeout;
    let mut targets = targets(reader, config, timeout);
    if let Some(host) = host {
        let wanted = host.to_lowercase();
        let Some(target) = targets.remove(&wanted) else {
            return Err(UnknownHost {
                host: host.to_owned(),
                known: targets.keys().cloned().collect::<Vec<_>>().join(", "),
            });
        };
        targets = BTreeMap::from([(wanted, target)]);
    }
    let mut sources = std::thread::scope(|scope| {
        let tasks = targets
            .iter()
            .map(|(label, target)| {
                scope.spawn(move || check_host(reader, label, target.as_deref(), timeout))
            })
            .collect::<Vec<_>>();
        tasks
            .into_iter()
            .flat_map(|task| task.join().unwrap_or_default())
            .collect::<Vec<_>>()
    });
    if host.is_none()
        && let Some(relay) = relay
    {
        let mut report = SourceReport::new("relay", Source::Relay);
        match relay() {
            Ok(summary) => {
                report.samples = summary.events + summary.registrations;
                for violation in summary.violations {
                    report.violation("relay", violation);
                }
            }
            Err(error) => report.failure("relay", error),
        }
        sources.push(report);
    }
    Ok(ContractsReport::new(targets.into_keys().collect(), sources))
}

fn version_of(
    reader: &dyn Reader,
    target: Option<&str>,
    program: &str,
    t: Duration,
) -> Option<String> {
    reader
        .read(target, &[program, "--version"], t)
        .ok()
        .and_then(|text| super::version_number(&text))
}

/// Captures and checks every source of one host.
#[implements("FR-053-AC-9", "FR-053-AC-1")]
pub fn check_host(
    reader: &dyn Reader,
    host: &str,
    target: Option<&str>,
    timeout: Duration,
) -> Vec<SourceReport> {
    let mut lists = SourceReport::new(host, Source::HerdrList);
    let mut panes = SourceReport::new(host, Source::HerdrPane);
    let mut rollouts = SourceReport::new(host, Source::CodexRollout);
    let mut transcripts = SourceReport::new(host, Source::ClaudeTranscript);
    let mut builds = SourceReport::new(host, Source::IxBuild);

    let herdr_version = version_of(reader, target, "herdr", timeout);
    let codex_version = version_of(reader, target, "codex", timeout);
    let claude_version = version_of(reader, target, "claude", timeout);

    match reader.read(target, &["herdr", "machine", "list", "--json"], timeout) {
        Ok(text) => {
            lists.samples += 1;
            if let Err(violation) = herdr::machines(&text) {
                lists.violation("machine list", violation);
            }
        }
        Err(error) => lists.failure("machine list", error),
    }

    match reader.read(target, &["ix-build", "status"], timeout) {
        Ok(text) => {
            builds.samples += 1;
            if let Some(version) = version_of(reader, target, "ix-build", timeout) {
                builds.version(version);
            }
            match ixbuild::check(&text) {
                Ok(summary) => {
                    for violation in summary.owner_violations {
                        builds.violation("ix-build status", violation);
                    }
                }
                Err(violation) => builds.violation("ix-build status", violation),
            }
        }
        Err(error) => builds.failure("ix-build status", error),
    }

    if let Some(version) = &herdr_version {
        lists.version(version.clone());
    }
    let agents = match reader.read(target, &["herdr", "agent", "list"], timeout) {
        Ok(text) => {
            lists.samples += 1;
            match herdr::agents(&text) {
                Ok(agents) => Some(agents),
                Err(violation) => {
                    lists.violation("agent list", violation);
                    None
                }
            }
        }
        Err(error) => {
            lists.failure("agent list", error);
            None
        }
    };
    for (argv, subject, decode) in [
        (
            ["herdr", "tab", "list"],
            "tab list",
            (|text: &str| herdr::tabs(text).map(drop)) as fn(&str) -> Result<(), Violation>,
        ),
        (
            ["herdr", "workspace", "list"],
            "workspace list",
            |text: &str| herdr::workspaces(text).map(drop),
        ),
    ] {
        match reader.read(target, &argv, timeout) {
            Ok(text) => {
                lists.samples += 1;
                if let Err(violation) = decode(&text) {
                    lists.violation(subject, violation);
                }
            }
            Err(error) => lists.failure(subject, error),
        }
    }

    for agent in agents.unwrap_or_default().iter().take(MAX_AGENTS) {
        let (kind, version, sessions) = match agent.agent.as_str() {
            "codex" => (
                HarnessKind::Codex,
                codex_version.as_deref(),
                ".codex/sessions",
            ),
            "claude" => (
                HarnessKind::Claude,
                claude_version.as_deref(),
                ".claude/projects",
            ),
            _ => continue,
        };
        let pane_id = agent.pane_id.as_str();
        match reader.read(
            target,
            &["herdr", "agent", "read", pane_id, "--lines", PANE_LINES],
            timeout,
        ) {
            Ok(text) => match pane::output(&text) {
                pane::PaneOutput::Error(error) => panes.notices.push(format!(
                    "pane {pane_id}: herdr refused the read ({})",
                    error.code
                )),
                pane::PaneOutput::Text(text) => {
                    panes.samples += 1;
                    if let Some(version) = version {
                        panes.version(format!("{}-{version}", kind.as_str()));
                    }
                    if let Err(violation) = pane::facts(text, kind) {
                        panes.violation(pane_id, violation);
                    }
                }
            },
            Err(error) => panes.failure(pane_id, error),
        }
        let Some(session) = agent.session_id() else {
            continue;
        };
        let report = if kind == HarnessKind::Codex {
            &mut rollouts
        } else {
            &mut transcripts
        };
        session_file(reader, target, timeout, kind, sessions, session, report);
    }
    vec![lists, panes, rollouts, transcripts, builds]
}

/// Finds one session file and checks its head and tail windows.
#[implements("FR-053-AC-6", "FR-053-AC-9")]
fn session_file(
    reader: &dyn Reader,
    target: Option<&str>,
    timeout: Duration,
    kind: HarnessKind,
    root: &str,
    session: &str,
    report: &mut SourceReport,
) {
    if session.is_empty()
        || !session
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        report
            .notices
            .push(format!("session id {session:?} is not a file name"));
        return;
    }
    // Remote commands start in the home directory; the local host needs it spelled out.
    let root = match target {
        Some(_) => root.to_owned(),
        None => match std::env::var("HOME") {
            Ok(home) => format!("{home}/{root}"),
            Err(_) => {
                report.failure(session, "HOME is not set");
                return;
            }
        },
    };
    let (depth, pattern) = match kind {
        HarnessKind::Codex => ("4", format!("rollout-*-{session}.jsonl")),
        _ => ("2", format!("{session}.jsonl")),
    };
    let path = match reader.read(
        target,
        &[
            "find",
            &root,
            "-maxdepth",
            depth,
            "-name",
            &pattern,
            "-type",
            "f",
        ],
        timeout,
    ) {
        Ok(found) => match found.lines().map(str::trim).find(|line| !line.is_empty()) {
            Some(path) => path.to_owned(),
            None => {
                report
                    .notices
                    .push(format!("session {session}: no session file found"));
                return;
            }
        },
        Err(error) => {
            report.failure(session, error);
            return;
        }
    };
    for (window, argv) in [
        (Window::Head, ["head", "-n", "2", path.as_str()]),
        (Window::Tail, ["tail", "-n", TAIL_LINES, path.as_str()]),
    ] {
        let text = match reader.read(target, &argv, timeout) {
            Ok(text) => text,
            Err(error) => {
                report.failure(session, error);
                return;
            }
        };
        report.samples += 1;
        let result = match kind {
            HarnessKind::Codex => rollout::check(&text, window).map(|facts| facts.cli_version),
            _ => transcript::check(&text, window).map(|facts| facts.version),
        };
        match result {
            Ok(Some(version)) => report.version(version),
            Ok(None) => {}
            Err(violation) => report.violation(session, violation),
        }
    }
}

/// Human rendering, one line per source plus its findings.
#[implements("FR-053-AC-9")]
pub fn render_text(report: &ContractsReport) -> String {
    let mut out = String::new();
    let mut violations = 0;
    let mut failures = 0;
    for source in &report.sources {
        violations += source.violations.len();
        failures += source.failures.len();
        out.push_str(&format!(
            "{} {} versions={} samples={} violations={} failures={}\n",
            source.host,
            source.source,
            if source.versions.is_empty() {
                "-".to_owned()
            } else {
                source
                    .versions
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(",")
            },
            source.samples,
            source.violations.len(),
            source.failures.len(),
        ));
        for finding in &source.violations {
            out.push_str(&format!(
                "  violation host={} source={} rule={} subject={} sample={:?}\n",
                source.host,
                finding.violation.source,
                finding.violation.rule,
                finding.subject,
                finding.violation.sample
            ));
        }
        for failure in &source.failures {
            out.push_str(&format!(
                "  failure subject={} reason={}\n",
                failure.subject,
                relay_core::text::sanitise_line(&failure.reason)
            ));
        }
        for notice in &source.notices {
            out.push_str(&format!("  notice {notice}\n"));
        }
    }
    out.push_str(&format!(
        "result: {} (violations={violations} failures={failures})\n",
        if report.exit_code == 0 {
            "clean"
        } else {
            "not clean"
        }
    ));
    out
}
