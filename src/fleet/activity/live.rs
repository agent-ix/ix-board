// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::store::Store;
use super::{Branch, Builds, Input, Observation, Policy, decide};
use crate::agents::{parse_agents, parse_machines, parse_tabs, parse_workspaces};
use crate::fleet::{ClassKind, FleetConfig, FleetReport, LaneRow};
use ix_build::wire::RequestProjection;
use ix_trace_rs::implements;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::time::{Duration, Instant};

/// Bounded command seam, shared by live host reads and deterministic fixtures.
pub trait Reader {
    /// Collect the shared transcript/worker protocol; unsupported readers remain explicit.
    fn probe(
        &self,
        _target: Option<&str>,
        _request: &crate::agents::ProbeRequest,
        _timeout: Duration,
    ) -> Result<crate::agents::Probe, String> {
        Err("worker probe unavailable".into())
    }
    /// Execute argv locally (`None`) or on the configured SSH target, bounded by timeout.
    fn read(
        &self,
        target: Option<&str>,
        argv: &[&str],
        timeout: Duration,
    ) -> Result<String, String>;
}

/// System command reader; no shell is used locally. Remote arguments are individually quoted.
pub struct SystemReader {
    /// Per-stream command output retention budget.
    pub command_output_limit_bytes: usize,
}
impl Reader for SystemReader {
    #[implements("FR-034-AC-25")]
    fn probe(
        &self,
        target: Option<&str>,
        request: &crate::agents::ProbeRequest,
        timeout: Duration,
    ) -> Result<crate::agents::Probe, String> {
        use crate::agents::{Host, SystemHost};
        let host = match target {
            Some(target) => SystemHost::remote("probe", target),
            None => SystemHost::local(),
        };
        host.with_timeout(timeout)
            .probe(request)
            .map_err(|error| error.to_string())
    }
    #[implements("FR-034-AC-25", "FR-034-AC-27")]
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
        crate::agents::run_with_output_limit(
            &mut command,
            None,
            timeout,
            self.command_output_limit_bytes,
        )
        .map_err(|error| error.to_string())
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

/// Parses one owner's build evidence from a producer status document.
#[implements("FR-034-AC-25")]
pub fn builds(text: &str, lane: &str, policy: &Policy, now: u64) -> Result<Builds, String> {
    let prepared = crate::build_input::prepare_status(text).map_err(|e| e.to_string())?;
    let value = prepared.value;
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
        unknown_fields: prepared.ignored_fields.len(),
        ..Builds::default()
    };
    let mut identities = BTreeSet::new();
    for row in rows {
        let mut value = row.clone();
        let unknown = crate::build_stability::take_unknown_code(&mut value);
        let row: AttributedRequest = serde_json::from_value(value)
            .map_err(|e| format!("invalid attributed request: {e}"))?;
        if !row.owner.eq_ignore_ascii_case(expected) {
            continue;
        }
        if row.request.request_id.is_empty() || !identities.insert(row.request.request_id.clone()) {
            return Err("missing or duplicate request identity".into());
        }
        if let Some(raw) = unknown {
            *out.unknown_code.entry(raw).or_insert(0) += 1;
        }
        let trace = &row.request.trace;
        match trace.lifecycle_state.as_str() {
            "running" if trace.finished_at_ms.is_none() && trace.running_at_ms.is_some() => {
                out.running += 1
            }
            "queued" | "admitted" if trace.finished_at_ms.is_none() => {
                out.queued += 1;
                out.admission_reasons.extend(
                    trace
                        .blocked_reasons
                        .iter()
                        .map(|blocked| blocked.reason.clone()),
                );
            }
            "succeeded" | "failed" | "timed_out" | "cancelled" | "refused" | "supervisor_lost" => {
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
    out.admission_reasons.sort();
    out.admission_reasons.dedup();
    Ok(out)
}

struct HostRead<'a> {
    reader: &'a dyn Reader,
    target: Option<&'a str>,
    deadline: Instant,
}
impl HostRead<'_> {
    fn attempt(&self, argv: &[&str]) -> Result<Option<String>, String> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(None);
        }
        self.reader.read(self.target, argv, remaining).map(Some)
    }
    fn read(&self, argv: &[&str]) -> Result<String, String> {
        self.attempt(argv)?
            .ok_or_else(|| "host evidence timeout before attempt".into())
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

#[implements("FR-034-AC-28")]
fn reports(policy: &Policy) -> BTreeMap<String, Observation<Option<u64>>> {
    if policy.linear_users.is_empty() {
        return BTreeMap::new();
    }
    let client = crate::linear::LinearGraphQlSource::from_env().map_err(|e| e.to_string());
    policy
        .linear_users
        .iter()
        .map(|(lane, author)| {
            let observed = result(
                client
                    .as_ref()
                    .map_err(Clone::clone)
                    .and_then(|client| client.latest_author_comment(author)),
            );
            (lane.to_lowercase(), observed)
        })
        .collect()
}

/// Collect current observations regardless of relay registration lease age.
#[implements("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-27", "FR-034-AC-28")]
pub fn collect(config: &FleetConfig, report: &FleetReport) -> BTreeMap<String, Input> {
    if config.hosts.is_empty() && config.activity.hosts.is_empty() && report.rows.is_empty() {
        return BTreeMap::new();
    }
    let hosts = config
        .hosts
        .iter()
        .map(|host| host.to_lowercase())
        .chain(config.activity.hosts.keys().map(|host| host.to_lowercase()))
        .chain(report.rows.iter().map(|row| row.host.to_lowercase()))
        .collect::<BTreeSet<_>>();
    let deadline = Instant::now() + config.host_timeout;
    let (comment_tx, comment_rx) = std::sync::mpsc::channel();
    let policy = config.activity.clone();
    std::thread::spawn(move || {
        let _ = comment_tx.send(reports(&policy));
    });
    let (tx, rx) = std::sync::mpsc::channel();
    for host in &hosts {
        let (mut config, mut report, tx, host) =
            (config.clone(), report.clone(), tx.clone(), host.clone());
        config.hosts = vec![host.clone()];
        config.host_timeout = config.host_timeout.mul_f64(0.9);
        config
            .activity
            .hosts
            .retain(|label, _| label.eq_ignore_ascii_case(&host));
        config.activity.linear_users.retain(|lane, _| {
            lane.split(':')
                .next()
                .is_some_and(|label| label.eq_ignore_ascii_case(&host))
        });
        report
            .rows
            .retain(|row| row.host.eq_ignore_ascii_case(&host));
        std::thread::spawn(move || {
            let reader = SystemReader {
                command_output_limit_bytes: config.command_output_limit_bytes,
            };
            let inputs = collect_with(&reader, &config, &report, &BTreeMap::new());
            let _ = tx.send((host, inputs));
        });
    }
    drop(tx);
    let mut completed = BTreeSet::new();
    let mut inputs = BTreeMap::new();
    while completed.len() < hosts.len() {
        let Ok((host, observed)) =
            rx.recv_timeout(deadline.saturating_duration_since(Instant::now()))
        else {
            break;
        };
        completed.insert(host);
        inputs.extend(observed);
    }
    for row in &report.rows {
        if !completed.contains(&row.host.to_lowercase()) {
            inputs.insert(
                row.lane.to_lowercase(),
                Input {
                    host_probe: Observation::unknown(
                        "host evidence source timed out; lane liveness unknown",
                    ),
                    ..Input::default()
                },
            );
        }
    }
    if let Ok(comments) = comment_rx.try_recv() {
        for (lane, observed) in comments {
            if let Some(input) = inputs.get_mut(&lane) {
                input.last_report = observed;
            }
        }
    }
    inputs
}

#[implements("FR-034-AC-25", "FR-034-AC-27")]
fn collect_with(
    reader: &dyn Reader,
    config: &FleetConfig,
    report: &FleetReport,
    comments: &BTreeMap<String, Observation<Option<u64>>>,
) -> BTreeMap<String, Input> {
    let deadline = Instant::now() + config.host_timeout;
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
            deadline.saturating_duration_since(Instant::now()),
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
        .read(
            None,
            &["hostname", "-s"],
            deadline.saturating_duration_since(Instant::now()),
        )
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
            deadline,
        };
        let agent_read = read.attempt(&["herdr", "agent", "list"]);
        let host_probe = match &agent_read {
            Ok(Some(_)) => Observation::known(true),
            Ok(None) => {
                Observation::unknown("source budget exhausted before host probe; liveness unknown")
            }
            Err(error) => Observation {
                value: Some(false),
                unknown: Some(error.clone()),
            },
        };
        let topology = (|| {
            let agents =
                parse_agents(&agent_read?.ok_or("source budget exhausted before host probe")?)
                    .map_err(|e| e.to_string())?;
            let tabs =
                parse_tabs(&read.read(&["herdr", "tab", "list"])?).map_err(|e| e.to_string())?;
            let workspaces = parse_workspaces(&read.read(&["herdr", "workspace", "list"])?)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>((agents, tabs, workspaces))
        })();
        let status = read.read(&["ix-build", "status"]);
        match topology {
            Err(error) => {
                for lane in lanes {
                    let input = Input {
                        host_probe: host_probe.clone(),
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
                let request = crate::agents::ProbeRequest {
                    sessions: agents
                        .iter()
                        .take(128)
                        .filter_map(|agent| {
                            let kind = match agent.agent.as_str() {
                                "codex" => crate::agents::HarnessKind::Codex,
                                "claude" => crate::agents::HarnessKind::Claude,
                                _ => return None,
                            };
                            Some(crate::agents::SessionQuery {
                                kind,
                                session_id: agent.session_id()?.to_owned(),
                            })
                        })
                        .collect(),
                    cwds: Vec::new(),
                };
                let probe = reader.probe(
                    read.target,
                    &request,
                    read.deadline.saturating_duration_since(Instant::now()),
                );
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
                        host_probe: host_probe.clone(),
                        workers: probe
                            .as_ref()
                            .map_err(Clone::clone)
                            .and_then(|probe| {
                                agent
                                    .session_id()
                                    .and_then(|session| probe.sessions.get(session))
                                    .map(|session| Observation {
                                        value: Some(session.workers.clone()),
                                        unknown: (!session.lifecycle_availability.complete).then(
                                            || {
                                                format!(
                                                    "worker discovery incomplete: {:?}",
                                                    session.lifecycle_availability.reasons
                                                )
                                            },
                                        ),
                                    })
                                    .ok_or_else(|| "lane session workers unavailable".to_owned())
                            })
                            .unwrap_or_else(Observation::unknown),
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
                                    state.as_mut().map_err(|e| e.clone()).and_then(|state| {
                                        state.observe(
                                            &lane,
                                            &tail,
                                            &agent.terminal_title_stripped,
                                            now,
                                        )
                                    })
                                }),
                        ),
                        branch: result(branch(&read, &agent.cwd)),
                        last_report: comments.get(&lane).cloned().unwrap_or_else(|| {
                            Observation::unknown("no lane-exclusive Linear author configured")
                        }),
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
                        host_probe: host_probe.clone(),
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
#[implements("FR-034-AC-25", "FR-034-AC-27", "FR-034-AC-29")]
pub fn enrich(report: &mut FleetReport, config: &FleetConfig, mut inputs: BTreeMap<String, Input>) {
    let now = u64::try_from(report.run_ms / 1000).unwrap_or(0);
    let mut unregistered = BTreeSet::new();
    for lane in inputs.keys() {
        if !report
            .rows
            .iter()
            .any(|row| row.lane.eq_ignore_ascii_case(lane))
        {
            unregistered.insert(lane.clone());
            report.rows.push(LaneRow {
                lane: lane.clone(),
                host: lane.split(':').next().unwrap_or_default().to_owned(),
                class: ClassKind::Unknown,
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
        if config.capacity_limits.iter().any(|(host, limits)| {
            host.eq_ignore_ascii_case(&row.host) && limits.build_slots.is_some()
        }) {
            input
                .flags
                .push("interim_mode: configured interim build-slot limit".into());
        }
        if unregistered.contains(&row.lane.to_lowercase())
            || row.class == ClassKind::Unreachable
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
        super::reconcile(row, &input, &config.activity, now);
        let mut activity = decide(input, &config.activity, now);
        if let Some(detail) = row.evidence.last() {
            activity.phrases.push(detail.item.clone());
        }
        if !activity.sources.complete() || !activity.sources.flags.is_empty() {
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
            {"owner":"host-a:team:lane", "request_id":"f", "lifecycle_state":"timed_out", "finished_at_ms":6399000}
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

    struct StatusFile {
        path: std::path::PathBuf,
        limit: usize,
        topology: Fixture,
    }

    impl Reader for StatusFile {
        fn read(
            &self,
            target: Option<&str>,
            argv: &[&str],
            timeout: Duration,
        ) -> Result<String, String> {
            if argv == ["ix-build", "status"] {
                assert_eq!(target, Some("ssh-a"));
                // Replay the remote payload through the real bounded command reader.
                return SystemReader {
                    command_output_limit_bytes: self.limit,
                }
                .read(None, &["cat", self.path.to_str().unwrap()], timeout);
            }
            self.topology.read(target, argv, timeout)
        }

        fn probe(
            &self,
            target: Option<&str>,
            request: &crate::agents::ProbeRequest,
            timeout: Duration,
        ) -> Result<crate::agents::Probe, String> {
            self.topology.probe(target, request, timeout)
        }
    }

    #[test]
    #[trace("FR-034-AC-25", "FR-034-AC-27", "FR-034-AC-29", "FR-018-AC-20")]
    fn six_hundred_requests_parse_without_build_defects_and_overflow_stays_named() {
        let state = tempfile::tempdir().unwrap();
        let file = tempfile::NamedTempFile::new().unwrap();
        let requests = (0..600)
            .map(|i| {
                serde_json::json!({
                    "owner": "host-a:team:lane-1",
                    "request_id": format!("request-{i}"),
                    "lifecycle_state": match i { 0 => "running", 1 => "queued", _ => "succeeded" },
                    "running_at_ms": 9000000,
                    "finished_at_ms": if i < 2 { None } else { Some(9000000) },
                    "message": "x".repeat(32 * 1024),
                })
            })
            .collect::<Vec<_>>();
        let text = serde_json::json!({"requests": requests}).to_string();
        assert!(
            text.len() > crate::agents::MAX_PROTOCOL_BYTES,
            "fixture must regress the former shared 16 MiB limit"
        );
        std::fs::write(file.path(), &text).unwrap();
        let config = FleetConfig {
            hosts: vec!["host-a".into()],
            host_timeout: Duration::from_secs(60),
            ledger_path: Some(state.path().join("ledger.sqlite3")),
            activity: Policy {
                hosts: BTreeMap::from([("host-a".into(), "ssh-a".into())]),
                ..Default::default()
            },
            ..Default::default()
        };
        let report = FleetReport {
            schema_version: 2,
            complete: true,
            run_ms: 10000000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let reader = StatusFile {
            path: file.path().to_owned(),
            limit: config.command_output_limit_bytes,
            topology: Fixture(Mutex::new(Vec::new())),
        };
        let inputs = collect_with(&reader, &config, &report, &BTreeMap::new());
        let source = &inputs["host-a:team:lane-1"].builds;
        assert_eq!(source.unknown, None);
        let builds = source.value.as_ref().unwrap();
        assert_eq!(
            (builds.running, builds.queued, builds.finished_recent),
            (1, 1, 598)
        );
        let mut accepted = report.clone();
        enrich(&mut accepted, &config, inputs);
        assert!(
            !accepted
                .defects
                .iter()
                .any(|d| d.reason.contains("ix-build")),
            "{:?}",
            accepted.defects
        );

        let reader = StatusFile {
            limit: text.len() - 1,
            ..reader
        };
        let inputs = collect_with(&reader, &config, &report, &BTreeMap::new());
        assert!(inputs["host-a:team:lane-1"].builds.value.is_none());
        let mut exceeded = report;
        enrich(&mut exceeded, &config, inputs);
        let defect = exceeded
            .defects
            .iter()
            .find(|d| d.reason.contains("output_limit_exceeded"))
            .unwrap();
        assert_eq!(defect.kind, crate::fleet::DefectKind::UnreadableSource);
        assert!(
            defect
                .reason
                .contains(&format!("limit_bytes={}", text.len() - 1))
        );
        assert!(
            defect
                .reason
                .contains(&format!("byte_count={}", text.len()))
        );
        assert!(!defect.reason.contains("unrecognized probe record"));
        assert!(!exceeded.complete);
    }

    #[test]
    #[trace("FR-034-AC-9", "FR-034-AC-27")]
    fn budget_exhausted_before_attempt_leaves_host_liveness_unknown() {
        let config = FleetConfig {
            hosts: vec!["host-a".into()],
            lanes: vec!["host-a:team:lane".into()],
            host_timeout: Duration::ZERO,
            activity: Policy {
                hosts: BTreeMap::from([("host-a".into(), "ssh-a".into())]),
                ..Policy::default()
            },
            ..FleetConfig::default()
        };
        let reader = Fixture(Mutex::new(Vec::new()));
        let report = crate::fleet::build_report(
            &config,
            &crate::fleet::Sources {
                relay: Err(crate::fleet::SourceError("fixture".into())),
                series: None,
                receipts: &crate::fleet::live::ReadReceipts(Ok(
                    crate::fleet::ReceiptRead::default(),
                )),
                weak: &crate::fleet::live::NoWeakSignals,
            },
            1000,
        );
        let inputs = collect_with(&reader, &config, &report, &BTreeMap::new());
        assert_eq!(inputs["host-a:team:lane"].host_probe.value, None);
        assert!(
            inputs["host-a:team:lane"]
                .host_probe
                .unknown
                .as_ref()
                .unwrap()
                .contains("before host probe")
        );
        assert!(
            !reader
                .0
                .lock()
                .unwrap()
                .iter()
                .any(|call| call.contains("agent\", \"list"))
        );
    }
    impl Reader for Fixture {
        fn probe(
            &self,
            _: Option<&str>,
            request: &crate::agents::ProbeRequest,
            _: Duration,
        ) -> Result<crate::agents::Probe, String> {
            Ok(crate::agents::Probe {
                sessions: request
                    .sessions
                    .iter()
                    .map(|session| {
                        (
                            session.session_id.clone(),
                            crate::agents::SessionFiles {
                                lifecycle_availability: crate::agents::Availability::available(),
                                ..Default::default()
                            },
                        )
                    })
                    .collect(),
                ..Default::default()
            })
        }
        fn read(&self, target: Option<&str>, argv: &[&str], _: Duration) -> Result<String, String> {
            self.0.lock().unwrap().push(format!("{target:?} {argv:?}"));
            if target == Some("ssh-b") {
                return Err("host-b offline".into());
            }
            match argv {
                ["hostname", "-s"] => Ok("host-local".into()),
                ["herdr", "machine", "list", "--json"] => Ok("[]".into()),
                ["herdr", "agent", "list"] => Ok(serde_json::json!({"result":{"agents": (1..=4).map(|i| serde_json::json!({"agent":"codex","agent_session":{"value":format!("s{i}")},"agent_status":"idle","pane_id":format!("p{i}"),"tab_id":format!("t{i}"),"workspace_id":"w","cwd":"/work/repo"})).collect::<Vec<_>>()}}).to_string()),
                ["herdr", "tab", "list"] => Ok(serde_json::json!({"result":{"tabs": (1..=4).map(|i| serde_json::json!({"label":format!("lane-{i}"),"tab_id":format!("t{i}"),"workspace_id":"w"})).collect::<Vec<_>>()}}).to_string()),
                ["herdr", "workspace", "list"] => Ok(r#"{"result":{"workspaces":[{"workspace_id":"w","label":"team"}]}}"#.into()),
                ["herdr", "agent", "read", _, "--lines", "30"] => Ok(include_str!("../../../tests/fixtures/fleet-activity/prompt.txt").into()),
                ["ix-build", "status"] => Ok(r#"{"requests":[]}"#.into()),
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
            capacity_limits: BTreeMap::from([(
                "host-a".into(),
                super::super::super::config::HostCapacityLimits {
                    build_slots: Some(2),
                    ..Default::default()
                },
            )]),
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
        let inputs = collect_with(&reader, &config, &report, &BTreeMap::new());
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

#[cfg(test)]
mod build_code_regression {
    use super::*;
    use ix_build::wire::Code;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-034-AC-25")]
    fn every_current_and_legacy_code_and_a_future_code_leave_activity_readable() {
        for code in Code::ALL
            .into_iter()
            .flat_map(|code| {
                [
                    code.as_str().to_owned(),
                    code.as_str().replacen("IB_", "LB_", 1),
                ]
            })
            .chain(["IB_FUTURE_FAILURE".to_owned()])
        {
            let input = serde_json::json!({"requests":[{"owner":"host-a:team:lane","request_id":"one","class":"point","lifecycle_state":"failed","finished_at_ms":9999000,"code":code}]});
            let report = builds(
                &input.to_string(),
                "host-a:team:lane",
                &Policy::default(),
                10000,
            )
            .unwrap();
            assert_eq!(report.finished_recent, 1, "{code}");
            assert_eq!(
                report.unknown_code.get(&code).copied().unwrap_or(0),
                u64::from(code == "IB_FUTURE_FAILURE"),
                "{code}"
            );
            if code == "IB_FUTURE_FAILURE" {
                let activity = decide(
                    Input {
                        builds: Observation::known(report),
                        ..Input::default()
                    },
                    &Policy::default(),
                    10000,
                );
                assert!(activity.sources.builds.unknown.is_none());
                assert!(
                    activity
                        .phrases
                        .iter()
                        .any(|phrase| phrase.contains("IB_FUTURE_FAILURE"))
                );
            }
        }
    }
}

#[cfg(test)]
mod compatibility_regression {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-034-AC-25")]
    fn future_records_and_numeric_spellings_preserve_owner_activity() {
        let text = r#"{"future":{"x":true},"queue_hold":{"id":1,"age":"5"},"requests":[{"owner":"lane","request_id":12,"class":"point","lifecycle_state":"running","position":"2","running_at_ms":"1000","lease_record":{"future":true}}]}"#;
        let report = builds(text, "lane", &Policy::default(), 2).unwrap();
        assert_eq!(report.running, 1);
        assert_eq!(report.queued, 0);
        assert_eq!(report.unknown_fields, 7);
    }
}
