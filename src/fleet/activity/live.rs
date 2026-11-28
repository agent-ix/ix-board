// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::store::Store;
use super::{Branch, Builds, Input, Observation, Policy, decide};
use crate::agents::{parse_agents, parse_machines, parse_tabs, parse_workspaces};
use crate::fleet::{ClassKind, FleetConfig, FleetReport, LaneRow};
use ix_trace_rs::implements;
use locked_build::wire::RequestProjection;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::time::{Duration, Instant};

/// Bounded command seam, shared by live host reads and deterministic fixtures.
pub trait Reader {
    /// Execute argv locally (`None`) or on the configured SSH target, bounded by timeout.
    fn read(
        &self,
        target: Option<&str>,
        argv: &[&str],
        timeout: Duration,
    ) -> Result<String, String>;
}

/// System command reader; no shell is used locally. Remote arguments are individually quoted.
pub struct SystemReader;
impl Reader for SystemReader {
    fn read(
        &self,
        target: Option<&str>,
        argv: &[&str],
        timeout: Duration,
    ) -> Result<String, String> {
        let (program, args) = argv.split_first().ok_or("empty command")?;
        let mut command = if let Some(target) = target {
            if target.starts_with('-') {
                return Err("invalid SSH target".into());
            }
            let remote = argv
                .iter()
                .map(|arg| format!("'{}'", arg.replace('\'', "'\\''")))
                .collect::<Vec<_>>()
                .join(" ");
            let mut command = Command::new("ssh");
            command.args([
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=8",
                "--",
                target,
            ]);
            command.arg(format!(
                "exec env PATH=\"$PATH:$HOME/.local/bin:$HOME/.cargo/bin\" {remote}"
            ));
            command
        } else {
            let mut command = Command::new(program);
            command.args(args);
            command
        };
        crate::agents::run_command(&mut command, None, timeout).map_err(|error| error.to_string())
    }
}

fn result<T>(value: Result<T, String>) -> Observation<T> {
    match value {
        Ok(value) => Observation::known(value),
        Err(error) => Observation::unknown(error),
    }
}

// ix-build owns the additive request projection. Owner is the source's identity field,
// deliberately joined to that shared projection rather than duplicating its lifecycle fields.
#[derive(Deserialize)]
struct AttributedRequest {
    owner: String,
    #[serde(flatten)]
    request: RequestProjection,
}

#[implements("FR-034-AC-25")]
fn builds(text: &str, lane: &str, policy: &Policy, now: u64) -> Result<Builds, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let rows = value
        .get("requests")
        .and_then(serde_json::Value::as_array)
        .ok_or("missing requests")?;
    let expected = policy
        .owners
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(lane))
        .map_or(lane, |(_, owner)| owner.as_str());
    let mut out = Builds {
        interim_mode: value
            .get("interim_mode")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        ..Builds::default()
    };
    let mut identities = BTreeSet::new();
    for row in rows {
        let row: AttributedRequest = serde_json::from_value(row.clone())
            .map_err(|e| format!("invalid attributed request: {e}"))?;
        if !row.owner.eq_ignore_ascii_case(expected) {
            continue;
        }
        if row.request.request_id.is_empty() || !identities.insert(row.request.request_id.clone()) {
            return Err("missing or duplicate request identity".into());
        }
        let trace = &row.request.trace;
        match trace.lifecycle_state.as_str() {
            "running" if trace.finished_at_ms.is_none() && trace.running_at_ms.is_some() => {
                out.running += 1
            }
            "queued" | "admitted" if trace.finished_at_ms.is_none() => out.queued += 1,
            "succeeded" | "failed" | "cancelled" | "refused" | "supervisor_lost" => {
                let finished = trace
                    .finished_at_ms
                    .or(row.request.ended_at_ms)
                    .ok_or("terminal request has no completion time")?
                    / 1000;
                if finished > now {
                    return Err("build clock is ahead of collection clock".into());
                }
                let age = now - finished;
                if age <= policy.recent_build_secs {
                    out.finished_recent += 1;
                }
                if age <= policy.extended_build_secs {
                    out.finished_extended += 1;
                }
            }
            _ => return Err("unknown or inconsistent request lifecycle".into()),
        }
    }
    Ok(out)
}

struct HostRead<'a> {
    reader: &'a dyn Reader,
    target: Option<&'a str>,
    deadline: Instant,
}
impl HostRead<'_> {
    fn read(&self, argv: &[&str]) -> Result<String, String> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("host evidence timeout".into());
        }
        self.reader.read(self.target, argv, remaining)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PullRequest {
    #[serde(rename = "mergedAt")]
    merged_at: Option<String>,
}
fn timestamp(value: &str) -> Option<u64> {
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .and_then(|value| u64::try_from(value.timestamp()).ok())
}

#[implements("FR-034-AC-28")]
fn branch(host: &HostRead<'_>, cwd: &str) -> Result<Branch, String> {
    if cwd.is_empty() {
        return Err("pane cwd unavailable".into());
    }
    let name = host
        .read(&["git", "-C", cwd, "branch", "--show-current"])?
        .trim()
        .to_owned();
    if name.is_empty() {
        return Err("detached HEAD has no lane branch".into());
    }
    let last_commit = host
        .read(&["git", "-C", cwd, "log", "-1", "--format=%ct"])?
        .trim()
        .parse()
        .map_err(|_| "invalid commit time")?;
    let ahead = host
        .read(&["git", "-C", cwd, "rev-list", "--count", "origin/main..HEAD"])?
        .trim()
        .parse()
        .map_err(|_| "invalid branch ahead count")?;
    let remote = host.read(&["git", "-C", cwd, "remote", "get-url", "origin"])?;
    // gh accepts the repo URL, avoiding shell cd and never reading a different working tree.
    let prs = host
        .read(&[
            "gh",
            "pr",
            "list",
            "--repo",
            remote.trim(),
            "--head",
            &name,
            "--state",
            "all",
            "--limit",
            "100",
            "--json",
            "mergedAt",
        ])
        .and_then(|text| serde_json::from_str::<Vec<PullRequest>>(&text).map_err(|e| e.to_string()))
        .and_then(|rows| {
            if rows.len() == 100 {
                Err("PR enumeration limit reached".into())
            } else {
                Ok(rows)
            }
        });
    let (has_pr, last_merge) = match prs {
        Ok(rows) => {
            let times = rows
                .iter()
                .filter_map(|row| row.merged_at.as_deref())
                .map(|time| timestamp(time).ok_or("invalid merge timestamp"))
                .collect::<Result<Vec<_>, _>>();
            (
                Observation::known(!rows.is_empty()),
                result(
                    times
                        .map(|times| times.into_iter().max())
                        .map_err(str::to_owned),
                ),
            )
        }
        Err(error) => (
            Observation::unknown(error.clone()),
            Observation::unknown(error),
        ),
    };
    Ok(Branch {
        name,
        last_commit,
        ahead,
        has_pr,
        last_merge,
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LaneReport {
    lane: String,
}

#[implements("FR-034-AC-28")]
fn reports() -> Result<BTreeMap<String, u64>, String> {
    let client = crate::linear::LinearGraphQlSource::from_env().map_err(|e| e.to_string())?;
    let comments = client.fetch_marker_comments("[ix-lane-report]", "lane", None)?;
    let mut reports = BTreeMap::<String, u64>::new();
    for comment in comments {
        let body = comment
            .body
            .strip_prefix("[ix-lane-report]")
            .ok_or("invalid lane report prefix")?
            .trim();
        let marker: LaneReport = serde_json::from_str(body).map_err(|e| e.to_string())?;
        if !crate::relay_address::is_valid(&marker.lane) {
            return Err("invalid report lane identity".into());
        }
        let at = comment
            .created_at
            .as_deref()
            .and_then(timestamp)
            .ok_or("missing native lane comment time")?;
        reports
            .entry(marker.lane.to_lowercase())
            .and_modify(|previous| *previous = (*previous).max(at))
            .or_insert(at);
    }
    Ok(reports)
}

/// Collect current observations regardless of relay registration lease age.
#[implements("FR-034-AC-24", "FR-034-AC-27", "FR-034-AC-28")]
pub fn collect(config: &FleetConfig, report: &FleetReport) -> BTreeMap<String, Input> {
    if config.hosts.is_empty() && config.activity.hosts.is_empty() && report.rows.is_empty() {
        return BTreeMap::new();
    }
    let comments = reports();
    collect_with(&SystemReader, config, report, &comments)
}

#[implements("FR-034-AC-27")]
fn collect_with(
    reader: &dyn Reader,
    config: &FleetConfig,
    report: &FleetReport,
    comments: &Result<BTreeMap<String, u64>, String>,
) -> BTreeMap<String, Input> {
    let policy = &config.activity;
    let mut inputs = BTreeMap::<String, Input>::new();
    let mut targets = policy
        .hosts
        .iter()
        .map(|(label, target)| (label.to_lowercase(), target.clone()))
        .collect::<BTreeMap<_, _>>();
    let profiles = reader
        .read(
            None,
            &["herdr", "machine", "list", "--json"],
            config.host_timeout,
        )
        .and_then(|text| parse_machines(&text).map_err(|e| e.to_string()));
    if let Ok(profiles) = &profiles {
        for profile in profiles.iter().filter(|p| p.enabled) {
            targets
                .entry(profile.label.to_lowercase())
                .or_insert_with(|| profile.target.clone());
        }
    }
    let local = reader
        .read(None, &["hostname", "-s"], config.host_timeout)
        .ok()
        .map(|name| name.trim().to_lowercase());
    if let Some(local) = local {
        targets.entry(local).or_insert_with(|| "local".into());
    }
    let hosts = config
        .hosts
        .iter()
        .map(|h| h.to_lowercase())
        .chain(report.rows.iter().map(|r| r.host.to_lowercase()))
        .chain(policy.hosts.keys().map(|h| h.to_lowercase()))
        .collect::<BTreeSet<_>>();
    let state = super::super::ledger::resolve_path(config)
        .map_err(|e| e.to_string())
        .and_then(|path| Store::open(&path.with_file_name("fleet-activity.sqlite3")));
    let mut state = state;
    let now = u64::try_from(report.run_ms / 1000).unwrap_or(0);
    for host in hosts {
        let lanes = report
            .rows
            .iter()
            .filter(|r| r.host.eq_ignore_ascii_case(&host))
            .map(|r| r.lane.to_lowercase())
            .chain(
                config
                    .lanes
                    .iter()
                    .filter(|lane| {
                        lane.split(':')
                            .next()
                            .is_some_and(|h| h.eq_ignore_ascii_case(&host))
                    })
                    .map(|s| s.to_lowercase()),
            )
            .collect::<BTreeSet<_>>();
        let Some(target) = targets.get(&host) else {
            for lane in lanes {
                let input = Input {
                    pane: Observation::unknown(format!("no configured access for host {host}")),
                    ..Input::default()
                };
                inputs.insert(lane, input);
            }
            continue;
        };
        let read = HostRead {
            reader,
            target: (target != "local").then_some(target.as_str()),
            deadline: Instant::now() + config.host_timeout,
        };
        let topology = (|| {
            let agents = parse_agents(&read.read(&["herdr", "agent", "list", "--json"])?)
                .map_err(|e| e.to_string())?;
            let tabs = parse_tabs(&read.read(&["herdr", "tab", "list", "--json"])?)
                .map_err(|e| e.to_string())?;
            let workspaces =
                parse_workspaces(&read.read(&["herdr", "workspace", "list", "--json"])?)
                    .map_err(|e| e.to_string())?;
            Ok::<_, String>((agents, tabs, workspaces))
        })();
        let status = read.read(&["ix-build", "status"]);
        match topology {
            Err(error) => {
                for lane in lanes {
                    let input = Input {
                        pane: Observation::unknown(error.clone()),
                        builds: result(
                            status
                                .as_ref()
                                .map_err(Clone::clone)
                                .and_then(|text| builds(text, &lane, policy, now)),
                        ),
                        ..Input::default()
                    };
                    inputs.insert(lane, input);
                }
            }
            Ok((agents, tabs, workspaces)) => {
                let mut discovered = BTreeSet::new();
                for agent in agents.iter().take(256) {
                    let Some(tab) = tabs.iter().find(|tab| {
                        tab.tab_id == agent.tab_id && tab.workspace_id == agent.workspace_id
                    }) else {
                        continue;
                    };
                    let Some(workspace) = workspaces
                        .iter()
                        .find(|workspace| workspace.workspace_id == agent.workspace_id)
                    else {
                        continue;
                    };
                    let lane = format!("{}:{}:{}", host, workspace.label, tab.label).to_lowercase();
                    let mut input = Input {
                        builds: result(
                            status
                                .as_ref()
                                .map_err(Clone::clone)
                                .and_then(|text| builds(text, &lane, policy, now)),
                        ),
                        pane: result(
                            read.read(&["herdr", "agent", "read", &agent.pane_id, "--lines", "30"])
                                .and_then(|text| pane_text(&text))
                                .and_then(|tail| {
                                    state
                                        .as_mut()
                                        .map_err(|e| e.clone())
                                        .and_then(|state| state.observe(&lane, &tail, now))
                                }),
                        ),
                        branch: result(branch(&read, &agent.cwd)),
                        last_report: result(
                            comments
                                .as_ref()
                                .map(|rows| rows.get(&lane).copied())
                                .map_err(Clone::clone),
                        ),
                        ..Input::default()
                    };
                    if !discovered.insert(lane.clone()) {
                        input.pane =
                            Observation::unknown("multiple live panes share lane identity");
                    }
                    inputs.insert(lane, input);
                }
                for lane in lanes.difference(&discovered) {
                    let input = Input {
                        pane: Observation::unknown("no live pane for registered lane"),
                        builds: result(
                            status
                                .as_ref()
                                .map_err(Clone::clone)
                                .and_then(|text| builds(text, lane, policy, now)),
                        ),
                        ..Input::default()
                    };
                    inputs.insert(lane.clone(), input);
                }
            }
        }
    }
    inputs
}

fn pane_text(text: &str) -> Result<String, String> {
    // Herdr agent read is plain text on older releases and an envelope on newer releases.
    if !text.trim_start().starts_with('{') {
        return Ok(text.to_owned());
    }
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    value
        .pointer("/result/text")
        .or_else(|| value.pointer("/result/content"))
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "unrecognized Herdr pane envelope".into())
}

/// Attach observations to all lanes, retaining stale registry and interim warnings.
#[implements("FR-034-AC-27", "FR-034-AC-29")]
pub fn enrich(report: &mut FleetReport, config: &FleetConfig, mut inputs: BTreeMap<String, Input>) {
    let now = u64::try_from(report.run_ms / 1000).unwrap_or(0);
    for lane in inputs.keys() {
        if !report
            .rows
            .iter()
            .any(|row| row.lane.eq_ignore_ascii_case(lane))
        {
            report.rows.push(LaneRow {
                lane: lane.clone(),
                host: lane.split(':').next().unwrap_or_default().to_owned(),
                class: ClassKind::Unreachable,
                reason: Some("discovered by fresh host probe; registry missing".into()),
                state_age_secs: None,
                last_event_ms: None,
                evidence: Vec::new(),
                compile_seconds: None,
                focus: None,
                thresholds_defaulted: true,
                schema_version: super::super::SCHEMA_VERSION,
                activity: None,
            });
            report.add_unreadable_source(
                "relay.registry",
                format!("fresh host probe discovered unregistered lane {lane}"),
            );
        }
    }
    let mut problems = Vec::new();
    for row in &mut report.rows {
        let mut input = inputs.remove(&row.lane.to_lowercase()).unwrap_or_default();
        if row.class == ClassKind::Unreachable
            || report.defects.iter().any(|defect| {
                defect.kind == super::super::DefectKind::StaleHostRegistry
                    && defect
                        .host
                        .as_ref()
                        .is_some_and(|host| host.eq_ignore_ascii_case(&row.host))
            })
        {
            input
                .flags
                .push("stale_host_registry or missing host registry".into());
        }
        let activity = decide(input, &config.activity, now);
        if activity.verdict == super::Verdict::Unknown
            || !activity.sources.flags.is_empty()
            || activity
                .sources
                .builds
                .value
                .as_ref()
                .is_some_and(|b| b.interim_mode)
        {
            problems.push(format!("{}: {}", row.lane, activity.phrases.join("; ")));
        }
        row.activity = Some(activity);
    }
    for problem in problems {
        report.add_unreadable_source("fleet.activity", problem);
    }
    report.rows.sort_by(|a, b| a.lane.cmp(&b.lane));
    // The evidence verdict is authoritative for the status capacity summary.
    let mut hosts = BTreeMap::<String, super::super::HostSummary>::new();
    for row in &report.rows {
        let host = hosts
            .entry(row.host.clone())
            .or_insert_with(|| super::super::HostSummary {
                host: row.host.clone(),
                lanes: 0,
                working: 0,
                not_working: 0,
            });
        host.lanes += 1;
        if row
            .activity
            .as_ref()
            .is_some_and(|a| a.verdict == super::Verdict::Working)
        {
            host.working += 1;
        } else {
            host.not_working += 1;
        }
    }
    report.hosts = hosts.into_values().collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;
    use serde_json::json;

    #[test]
    #[trace("FR-034-AC-25", "FR-034-AC-26")]
    fn request_owner_matching_windows_and_dead_runs() {
        let policy = Policy::default();
        let requests = json!({"requests": [
            {"owner":"HOST-A:team:lane", "request_id":"a", "lifecycle_state":"running", "running_at_ms":9000000},
            {"owner":"host-a:team:lane", "request_id":"b", "lifecycle_state":"queued"},
            {"owner":"host-a:team:other", "request_id":"c", "lifecycle_state":"running", "running_at_ms":9000000},
            {"owner":"host-a:team:lane", "request_id":"d", "lifecycle_state":"failed", "finished_at_ms":8200000},
            {"owner":"host-a:team:lane", "request_id":"e", "lifecycle_state":"succeeded", "finished_at_ms":6400000},
            {"owner":"host-a:team:lane", "request_id":"f", "lifecycle_state":"succeeded", "finished_at_ms":6399000}
        ]});
        let summary = builds(&requests.to_string(), "host-a:team:lane", &policy, 10000).unwrap();
        assert_eq!(
            (
                summary.running,
                summary.queued,
                summary.finished_recent,
                summary.finished_extended
            ),
            (1, 1, 1, 2)
        );
        assert_eq!(
            builds(&requests.to_string(), "host-b:team:lane", &policy, 10000)
                .unwrap()
                .running,
            0
        );
        assert!(builds("{}", "host-a:team:lane", &policy, 10000).is_err());
        assert!(builds(r#"{"requests":[{"owner":"host-a:team:lane","request_id":"x","lifecycle_state":"mystery"}]}"#, "host-a:team:lane", &policy, 10000).is_err());
        let mut mapped = policy;
        mapped
            .owners
            .insert("host-a:team:lane".into(), "runner@host-a:ticket-a".into());
        let requests = r#"{"requests":[{"owner":"runner@host-a:ticket-a","request_id":"x","lifecycle_state":"running","running_at_ms":1000}]}"#;
        assert_eq!(
            builds(requests, "host-a:team:lane", &mapped, 10000)
                .unwrap()
                .running,
            1
        );
    }
}

#[cfg(test)]
mod host_tests {
    use super::*;
    use ix_trace_rs::trace;
    use std::sync::Mutex;

    struct Fixture(Mutex<Vec<String>>);
    impl Reader for Fixture {
        fn read(&self, target: Option<&str>, argv: &[&str], _: Duration) -> Result<String, String> {
            self.0.lock().unwrap().push(format!("{target:?} {argv:?}"));
            if target == Some("ssh-b") {
                return Err("host-b offline".into());
            }
            match argv {
                ["hostname", "-s"] => Ok("host-local".into()),
                ["herdr", "machine", "list", "--json"] => Ok("[]".into()),
                ["herdr", "agent", "list", "--json"] => Ok(serde_json::json!({"result":{"agents": (1..=4).map(|i| serde_json::json!({"agent":"codex","agent_status":"idle","pane_id":format!("p{i}"),"tab_id":format!("t{i}"),"workspace_id":"w","cwd":"/work/repo"})).collect::<Vec<_>>()}}).to_string()),
                ["herdr", "tab", "list", "--json"] => Ok(serde_json::json!({"result":{"tabs": (1..=4).map(|i| serde_json::json!({"label":format!("lane-{i}"),"tab_id":format!("t{i}"),"workspace_id":"w"})).collect::<Vec<_>>()}}).to_string()),
                ["herdr", "workspace", "list", "--json"] => Ok(r#"{"result":{"workspaces":[{"workspace_id":"w","label":"team"}]}}"#.into()),
                ["herdr", "agent", "read", _, "--lines", "30"] => Ok(include_str!("../../../tests/fixtures/fleet-activity/prompt.txt").into()),
                ["ix-build", "status"] => Ok(r#"{"interim_mode":true,"requests":[]}"#.into()),
                ["git", "-C", _, "branch", "--show-current"] => Ok("ticket-a".into()),
                ["git", "-C", _, "log", "-1", "--format=%ct"] => Ok("1".into()),
                ["git", "-C", _, "rev-list", "--count", "origin/main..HEAD"] => Ok("0".into()),
                ["git", "-C", _, "remote", "get-url", "origin"] => Ok("https://github.com/example/project".into()),
                ["gh", "pr", "list", ..] => Ok(r#"[{"mergedAt":"1970-01-01T00:00:10Z"}]"#.into()),
                _ => Err(format!("unexpected command {argv:?}")),
            }
        }
    }

    #[test]
    #[trace("FR-034-AC-27", "FR-034-AC-28")]
    fn configured_stale_host_reads_herdr_over_ssh_and_keeps_healthy_lanes_when_a_host_fails() {
        let dir = tempfile::tempdir().unwrap();
        let config = FleetConfig {
            hosts: vec!["host-a".into(), "host-b".into()],
            lanes: vec!["host-b:team:lane".into()],
            ledger_path: Some(dir.path().join("ledger.sqlite3")),
            activity: Policy {
                hosts: BTreeMap::from([
                    ("host-a".into(), "ssh-a".into()),
                    ("host-b".into(), "ssh-b".into()),
                ]),
                ..Policy::default()
            },
            ..FleetConfig::default()
        };
        let reader = Fixture(Mutex::new(Vec::new()));
        let mut report = FleetReport {
            schema_version: 2,
            complete: false,
            run_ms: 14 * 3600 * 1000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let inputs = collect_with(&reader, &config, &report, &Ok(BTreeMap::new()));
        assert_eq!(inputs.len(), 5);
        assert!(
            inputs["host-b:team:lane"]
                .pane
                .unknown
                .as_deref()
                .unwrap()
                .contains("offline")
        );
        for i in 1..=4 {
            let lane = format!("host-a:team:lane-{i}");
            let input = &inputs[&lane];
            assert!(input.pane.value.as_ref().unwrap().prompt);
            assert_eq!(input.branch.value.as_ref().unwrap().last_commit, 1);
            assert_eq!(
                input.branch.value.as_ref().unwrap().last_merge.value,
                Some(Some(10))
            );
        }
        enrich(&mut report, &config, inputs);
        assert_eq!(
            report
                .rows
                .iter()
                .filter(|r| r.activity.as_ref().unwrap().verdict == super::super::Verdict::Idle)
                .count(),
            4
        );
        assert!(!report.complete);
        let text = crate::fleet::render_text(&report);
        assert!(text.contains("stale_host_registry"));
        assert!(text.contains("interim_mode"));
        assert!(
            reader
                .0
                .lock()
                .unwrap()
                .iter()
                .any(|call| call.starts_with("Some(\"ssh-a\") [\"herdr\", \"agent\", \"read\""))
        );
    }
}
