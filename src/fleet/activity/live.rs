// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::store::Store;
use super::{Activity, Branch, Builds, Input, Observation, Policy};
use crate::fleet::contract::herdr;
use crate::fleet::contract::ixbuild::AttributedRequest;
use crate::fleet::{ClassKind, FleetConfig, FleetReport, LaneRow};
use ix_trace_rs::implements;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::time::{Duration, Instant};

/// Bounded command seam, shared by live host reads and deterministic fixtures.
pub trait Reader: Sync {
    /// Collect the shared transcript/worker protocol; unsupported readers remain explicit.
    fn probe(
        &self,
        _target: Option<&str>,
        _request: &crate::agents::ProbeRequest,
        _timeout: Duration,
    ) -> Result<crate::agents::Probe, String> {
        Err("worker probe unavailable".into())
    }
    /// Resolve the Git worktree root; None is a confirmed non-repository directory.
    #[implements("FR-034-AC-28")]
    fn worktree(
        &self,
        target: Option<&str>,
        cwd: &str,
        timeout: Duration,
    ) -> Result<Option<String>, String> {
        self.read(
            target,
            &["git", "-C", cwd, "rev-parse", "--show-toplevel"],
            timeout,
        )
        .map(|root| Some(root.trim().to_owned()))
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
            .map_err(|error| format!("worker_probe: {}", source_error(target, error)))
    }
    #[implements("FR-034-AC-25", "FR-034-AC-27")]
    fn read(
        &self,
        target: Option<&str>,
        argv: &[&str],
        timeout: Duration,
    ) -> Result<String, String> {
        self.execute(target, argv, timeout).map_err(|error| {
            let command = match argv {
                ["herdr", "agent", "read", ..] => "herdr agent read",
                ["herdr", "agent", "list"] => "herdr agent list",
                ["herdr", "tab", "list"] => "herdr tab list",
                ["herdr", "workspace", "list"] => "herdr workspace list",
                ["ix-build", "status"] => "ix-build status",
                _ => argv.first().copied().unwrap_or("empty"),
            };
            format!("command={command}: {}", source_error(target, error))
        })
    }
    #[implements("FR-034-AC-28")]
    fn worktree(
        &self,
        target: Option<&str>,
        cwd: &str,
        timeout: Duration,
    ) -> Result<Option<String>, String> {
        match self.execute(
            target,
            &["git", "-C", cwd, "rev-parse", "--show-toplevel"],
            timeout,
        ) {
            Ok(root) if !root.trim().is_empty() => Ok(Some(root.trim().to_owned())),
            Ok(_) => Err("empty Git worktree root".into()),
            // Git shares exit 128 with other failures. Classify its C-locale
            // diagnostic only at this boundary; other exit-128 errors stay errors.
            Err(crate::agents::AgentsError::CommandFailed {
                exit_code: Some(128),
                stderr,
                ..
            }) if stderr
                == "fatal: not a git repository (or any of the parent directories): .git"
                || stderr.starts_with(
                    "fatal: not a git repository (or any parent up to mount point ",
                ) =>
            {
                Ok(None)
            }
            Err(error) => Err(error.to_string()),
        }
    }
}

#[implements("FR-034-AC-25", "FR-034-AC-27")]
fn source_error(target: Option<&str>, error: crate::agents::AgentsError) -> String {
    use crate::agents::AgentsError;
    match (target, error) {
        (
            Some(target),
            AgentsError::CommandFailed {
                exit_code, stderr, ..
            },
        ) => format!(
            "ssh_command_failed: target={target} exit={} stderr={}",
            exit_code.map_or_else(|| "signal".into(), |code| code.to_string()),
            relay_core::text::sanitise_line(&stderr)
                .chars()
                .take(200)
                .collect::<String>()
        ),
        (Some(target), AgentsError::Spawn { source, .. }) => {
            format!("ssh_spawn_failed: target={target}: {source}")
        }
        (Some(target), AgentsError::Timeout { secs, .. }) => {
            format!("ssh_timeout: target={target} timeout_secs={secs}")
        }
        (_, error) => error.to_string(),
    }
}
impl SystemReader {
    #[implements("FR-034-AC-25", "FR-034-AC-27", "FR-034-AC-28")]
    fn execute(
        &self,
        target: Option<&str>,
        argv: &[&str],
        timeout: Duration,
    ) -> Result<String, crate::agents::AgentsError> {
        let (program, args) = argv
            .split_first()
            .ok_or_else(|| crate::agents::AgentsError::ProbeFormat("empty command".into()))?;
        let mut command = if let Some(target) = target {
            if target.starts_with('-') {
                return Err(crate::agents::AgentsError::ProbeFormat(
                    "invalid SSH target".into(),
                ));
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
                "exec env LC_ALL=C PATH=\"$PATH:$HOME/.local/bin:$HOME/.cargo/bin\" {remote}"
            ));
            command
        } else {
            let mut command = Command::new(program);
            command.args(args);
            command
        };
        command.env("LC_ALL", "C");
        crate::agents::run_with_output_limit(
            &mut command,
            None,
            timeout,
            self.command_output_limit_bytes,
        )
    }
}

#[implements("FR-018-AC-20", "FR-034-AC-25")]
fn worker_limit(reason: &str) -> bool {
    matches!(
        reason,
        "record_size_limit"
            | "header_size_limit"
            | "transcript_size_limit"
            | "collection_byte_limit"
            | "collection_worker_state_limit"
            | "worker_limit"
            | "child_state_limit"
            | "discovery_limit"
            | "lifecycle_not_found_within_limit"
            | "collection_timeout"
    )
}

fn result<T>(value: Result<T, String>) -> Observation<T> {
    match value {
        Ok(value) => Observation::known(value),
        Err(error) => Observation::unknown(error),
    }
}

/// Parses one owner's build evidence from a producer status document.
#[implements("FR-034-AC-25", "FR-034-AC-39")]
pub fn builds(text: &str, lane: &str, policy: &Policy, now: u64) -> Result<Builds, String> {
    let (rows, diagnostics) = build_rows(text)?;
    builds_for(&rows, &diagnostics, lane, policy, now)
}

/// Decodes `ix-build status` through its source adapter; a violation names its rule.
#[implements("FR-034-AC-25", "FR-053-AC-1")]
fn build_rows(text: &str) -> Result<(Vec<AttributedRequest>, BTreeMap<String, usize>), String> {
    let status = crate::fleet::contract::ixbuild::status(text).map_err(|e| e.to_string())?;
    Ok((status.rows, status.ignored))
}

#[implements("FR-034-AC-25", "FR-034-AC-39", "FR-053-AC-4")]
fn builds_for(
    rows: &[AttributedRequest],
    diagnostics: &BTreeMap<String, usize>,
    lane: &str,
    policy: &Policy,
    now: u64,
) -> Result<Builds, String> {
    let configured = policy
        .owners
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(lane))
        .map(|(_, owners)| {
            owners
                .iter()
                .map(|owner| crate::fleet::contract::ixbuild::BuildOwner::parse(owner))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| error.to_string())
        })
        .transpose()?;
    let mut out = Builds {
        diagnostics: super::BuildDiagnostics {
            unknown_fields: diagnostics.clone(),
        },
        ..Builds::default()
    };
    let mut identities = BTreeSet::new();
    for row in rows {
        let owner = match crate::fleet::contract::ixbuild::BuildOwner::parse(&row.owner) {
            Ok(owner) => owner,
            Err(error) if malformed_owner_matches_lane(&row.owner, lane) => {
                return Err(format!("{:?}", error.rule));
            }
            Err(_) => continue,
        };
        let matches = configured.as_ref().map_or_else(
            || crate::fleet::evidence::owner_matches_lane(&owner, lane),
            |owners| crate::fleet::evidence::owner_matches_configured(&owner, owners),
        );
        if !matches {
            continue;
        }
        if row.request.request_id.is_empty() || !identities.insert(row.request.request_id.clone()) {
            return Err("missing or duplicate request identity".into());
        }
        if let Some(raw) = &row.unknown_code {
            *out.unknown_code.entry(raw.clone()).or_insert(0) += 1;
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

/// The first word after global `--flag value` (or `--flag=value`) pairs.
fn subcommand<'a>(args: &[&'a str]) -> Option<&'a str> {
    let mut i = 0;
    while let Some(word) = args.get(i) {
        if !word.starts_with("--") {
            return Some(word);
        }
        i += if word.contains('=') { 1 } else { 2 };
    }
    None
}

/// Pids of build client processes in `ps axww -o pid=,command=` output: `ix-build run`,
/// `ix-build wait` (also after global flags), and `ssh … ix-build run` that runs a build on
/// another host. The ix-build worker and watchdog children are not clients and are skipped.
#[implements("FR-034-AC-44")]
fn build_client_pids(ps: &str) -> Vec<u32> {
    let basename = |word: &str| word.rsplit('/').next().unwrap_or(word).to_owned();
    ps.lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let pid = words.next()?.parse::<u32>().ok()?;
            let argv: Vec<&str> = words.collect();
            let program = basename(argv.first()?);
            let client = match program.as_str() {
                "ix-build" => matches!(subcommand(&argv[1..]), Some("run" | "wait")),
                "ssh" => argv
                    .windows(2)
                    .any(|pair| basename(pair[0]) == "ix-build" && pair[1] == "run"),
                _ => false,
            };
            client.then_some(pid)
        })
        .collect()
}

/// Counts build clients per Herdr tab id from `ps eww -o pid=,command= -p <pids>` output, where
/// each line carries the process environment after its arguments.
#[implements("FR-034-AC-44")]
fn build_clients_by_tab(ps_env: &str) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    for line in ps_env.lines() {
        if let Some(tab) = line
            .split_whitespace()
            .filter_map(|word| word.strip_prefix("HERDR_TAB_ID="))
            .next_back()
            .filter(|tab| !tab.is_empty())
        {
            *out.entry(tab.to_owned()).or_insert(0) += 1;
        }
    }
    out
}

/// Reads the host's build client processes and attributes them to Herdr tabs.
fn read_build_clients(read: &HostRead<'_>) -> Result<BTreeMap<String, u32>, String> {
    let pids = build_client_pids(&read.read(&["ps", "axww", "-o", "pid=,command="])?);
    if pids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let list = pids
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(",");
    // `ps -p` exits 0 while any listed pid is alive (macOS and procps). If every client exited
    // between the two reads it fails, and the lane keeps its owner-attributed build facts.
    read.read(&["ps", "eww", "-o", "pid=,command=", "-p", &list])
        .map(|text| build_clients_by_tab(&text))
}

/// Adds the lane's process-attributed build clients to its owner-attributed builds. Process
/// evidence alone establishes a known build fact when the status read failed.
#[implements("FR-034-AC-44")]
fn with_build_clients(
    builds: Result<Builds, String>,
    clients: &Result<BTreeMap<String, u32>, String>,
    tab_id: &str,
) -> Result<Builds, String> {
    let count = clients
        .as_ref()
        .ok()
        .and_then(|map| map.get(tab_id).copied())
        .unwrap_or(0);
    match builds {
        Ok(mut builds) => {
            builds.processes = count;
            Ok(builds)
        }
        Err(_) if count > 0 => Ok(Builds {
            processes: count,
            ..Builds::default()
        }),
        Err(error) => Err(error),
    }
}

#[implements("FR-053-AC-4")]
fn malformed_owner_matches_lane(raw: &str, lane: &str) -> bool {
    let lane_host = lane.split(':').next().unwrap_or_default();
    if !raw.contains('@') {
        let host = raw.split(':').next().unwrap_or_default();
        return host.eq_ignore_ascii_case(lane_host);
    }
    let lane_tab = lane.rsplit(':').next().unwrap_or_default();
    let Some((_, address)) = raw.split_once('@') else {
        return false;
    };
    let Some((host, label)) = address.split_once(':') else {
        return false;
    };
    host.eq_ignore_ascii_case(lane_host)
        && label
            .rsplit(':')
            .next()
            .is_some_and(|tab| tab.eq_ignore_ascii_case(lane_tab))
}

/// Retains active same-host owners that do not resolve to a discovered lane or configured alias.
#[implements("FR-034-AC-37", "FR-034-AC-39", "FR-053-AC-4")]
fn unattributed_build_owners(
    rows: &[AttributedRequest],
    host: &str,
    lanes: &BTreeSet<String>,
    policy: &Policy,
) -> Result<Vec<crate::fleet::contract::ixbuild::BuildOwner>, String> {
    let mut owners = BTreeSet::new();
    for row in rows {
        let trace = &row.request.trace;
        if trace.finished_at_ms.is_some()
            || !matches!(
                trace.lifecycle_state.as_str(),
                "running" | "queued" | "admitted"
            )
        {
            continue;
        }
        let Ok(owner) = crate::fleet::contract::ixbuild::BuildOwner::parse(&row.owner) else {
            continue;
        };
        if !owner.host.eq_ignore_ascii_case(host) {
            continue;
        }
        let assigned = lanes.iter().any(|lane| {
            owner.matches_lane(lane)
                || policy
                    .owners
                    .iter()
                    .find(|(configured_lane, _)| configured_lane.eq_ignore_ascii_case(lane))
                    .is_some_and(|(_, configured)| {
                        configured.iter().any(|alias| {
                            crate::fleet::contract::ixbuild::BuildOwner::parse(alias).is_ok_and(
                                |candidate| {
                                    crate::fleet::evidence::owner_matches_configured(
                                        &owner,
                                        std::slice::from_ref(&candidate),
                                    )
                                },
                            )
                        })
                    })
        });
        if !assigned {
            owners.insert(owner);
        }
    }
    Ok(owners.into_iter().collect())
}

struct HostRead<'a> {
    reader: &'a dyn Reader,
    target: Option<&'a str>,
    deadline: Instant,
}
impl HostRead<'_> {
    #[implements("FR-034-AC-25", "FR-034-AC-27")]
    fn attempt(&self, argv: &[&str]) -> Result<Option<String>, String> {
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Ok(None);
        }
        self.reader
            .read(self.target, argv, remaining)
            .map(Some)
            .map_err(|error| {
                format!(
                    "host {}: {} failed with {:.3}s remaining: {error}",
                    self.target.unwrap_or("local"),
                    argv.join(" "),
                    remaining.as_secs_f64()
                )
            })
    }
    #[implements("FR-034-AC-25", "FR-034-AC-27")]
    fn read(&self, argv: &[&str]) -> Result<String, String> {
        self.attempt(argv)?.ok_or_else(|| {
            format!(
                "host {}: 0s remaining before {}",
                self.target.unwrap_or("local"),
                argv.join(" ")
            )
        })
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
fn branch(host: &HostRead<'_>, cwd: &str) -> Result<Option<Branch>, String> {
    if cwd.is_empty() {
        return Err("pane cwd unavailable".into());
    }
    let Some(root) = host.reader.worktree(
        host.target,
        cwd,
        host.deadline.saturating_duration_since(Instant::now()),
    )?
    else {
        return Ok(None);
    };
    let cwd = root.as_str();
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
    Ok(Some(Branch {
        name,
        last_commit,
        ahead,
        has_pr,
        last_merge,
    }))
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
                    host_probe: Observation::unknown(format!(
                        "host {} evidence exceeded {}s; lane liveness unknown",
                        row.host,
                        config.host_timeout.as_secs_f64()
                    )),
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

#[implements(
    "FR-034-AC-25",
    "FR-034-AC-27",
    "FR-034-AC-28",
    "FR-034-AC-29",
    "FR-034-AC-40",
    "FR-053-AC-1"
)]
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
        .and_then(|text| herdr::machines(&text).map_err(|e| e.to_string()));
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
                    .scope_lanes
                    .iter()
                    .flatten()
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
        let status_read = HostRead {
            reader,
            target: read.target,
            deadline: Instant::now()
                + read
                    .deadline
                    .saturating_duration_since(Instant::now())
                    .mul_f64(0.6),
        };
        std::thread::scope(|host_scope| {
            // Build evidence does not depend on Herdr topology and must start
            // even when the agent-list read spends the whole host deadline.
            let status_task = host_scope.spawn(|| {
                status_read
                    .read(&["ix-build", "status"])
                    .and_then(|text| build_rows(&text))
            });
            // Build clients attributed by process environment, so a lane's build counts
            // whatever owner string it used and whichever host it runs on.
            let clients_task = host_scope.spawn(|| read_build_clients(&status_read));
            let agent_read = read.attempt(&["herdr", "agent", "list"]);
            let host_probe = match &agent_read {
                Ok(Some(_)) => Observation::known(true),
                Ok(None) => Observation::unknown(
                    "source budget exhausted before host probe; liveness unknown",
                ),
                Err(error) => Observation {
                    value: Some(false),
                    unknown: Some(error.clone()),
                },
            };
            let topology = (|| {
                let agents =
                    herdr::agents(&agent_read?.ok_or("source budget exhausted before host probe")?)
                        .map_err(|e| e.to_string())?;
                let tabs = herdr::tabs(&read.read(&["herdr", "tab", "list"])?)
                    .map_err(|e| e.to_string())?;
                let workspaces = herdr::workspaces(&read.read(&["herdr", "workspace", "list"])?)
                    .map_err(|e| e.to_string())?;
                Ok::<_, String>((agents, tabs, workspaces))
            })();
            match topology {
                Err(error) => {
                    let status = status_task
                        .join()
                        .unwrap_or_else(|_| Err("build reader panicked".into()));
                    for lane in lanes {
                        let input = Input {
                            host_probe: host_probe.clone(),
                            pane: Observation::unknown(error.clone()),
                            workers: Observation::unknown(format!(
                                "worker session topology unavailable: {error}"
                            )),
                            builds: result(status.as_ref().map_err(Clone::clone).and_then(
                                |(rows, diagnostics)| {
                                    builds_for(rows, diagnostics, &lane, policy, now)
                                },
                            )),
                            unattributed_builds: Observation::unknown(
                                "host_lane_topology_unavailable",
                            ),
                            ..Input::default()
                        };
                        inputs.insert(lane, input);
                    }
                }
                Ok((agents, tabs, workspaces)) => {
                    let mut host_lanes = lanes.clone();
                    for agent in &agents {
                        if let (Some(tab), Some(workspace)) = (
                            tabs.iter().find(|tab| {
                                tab.tab_id == agent.tab_id && tab.workspace_id == agent.workspace_id
                            }),
                            workspaces
                                .iter()
                                .find(|workspace| workspace.workspace_id == agent.workspace_id),
                        ) {
                            host_lanes.insert(
                                format!("{}:{}:{}", host, workspace.label, tab.label)
                                    .to_lowercase(),
                            );
                        }
                    }
                    let request = crate::agents::ProbeRequest {
                        worker_record_limit_bytes: policy.worker_record_limit_bytes,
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
                    // Every essential source starts before waiting for another one.
                    // In particular a busy transcript probe must not consume the
                    // whole budget before the first pane is attempted.
                    // Leave time for bounded persistence and optional branch reads.
                    let core_read = HostRead {
                        reader,
                        target: read.target,
                        deadline: Instant::now()
                            + read
                                .deadline
                                .saturating_duration_since(Instant::now())
                                .mul_f64(0.6),
                    };
                    let next = std::sync::atomic::AtomicUsize::new(0);
                    let (status, probe, tails) = std::thread::scope(|scope| {
                        let core_read = &core_read;
                        let probe = scope.spawn(|| {
                            reader.probe(
                                read.target,
                                &request,
                                read.deadline.saturating_duration_since(Instant::now()),
                            )
                        });
                        let agents = &agents;
                        let next = &next;
                        // Four pane sessions plus status/probe remain below normal
                        // SSH multiplexing limits. No per-pane thread explosion.
                        let tasks = (0..4)
                            .map(|_| {
                                scope.spawn(move || {
                                    let mut tails = BTreeMap::new();
                                    loop {
                                        let index =
                                            next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                        let Some(agent) = agents.get(index).filter(|_| index < 256)
                                        else {
                                            break;
                                        };
                                        let tail = core_read
                                            .read(&[
                                                "herdr",
                                                "agent",
                                                "read",
                                                &agent.pane_id,
                                                "--lines",
                                                "30",
                                            ])
                                            .and_then(|text| pane_text(&text));
                                        tails.insert(agent.pane_id.clone(), tail);
                                    }
                                    tails
                                })
                            })
                            .collect::<Vec<_>>();
                        let tails = tasks
                            .into_iter()
                            .filter_map(|task| task.join().ok())
                            .flatten()
                            .map(|(pane, tail)| {
                                let observed = (|| {
                                    let agent = agents
                                        .iter()
                                        .find(|a| a.pane_id == pane)
                                        .ok_or("pane agent missing")?;
                                    let tab = tabs
                                        .iter()
                                        .find(|tab| {
                                            tab.tab_id == agent.tab_id
                                                && tab.workspace_id == agent.workspace_id
                                        })
                                        .ok_or("pane tab missing")?;
                                    let workspace = workspaces
                                        .iter()
                                        .find(|w| w.workspace_id == agent.workspace_id)
                                        .ok_or("pane workspace missing")?;
                                    let lane =
                                        format!("{}:{}:{}", host, workspace.label, tab.label)
                                            .to_lowercase();
                                    let tail = tail?;
                                    state.as_mut().map_err(|e| e.clone())?.observe_before(
                                        &lane,
                                        &tail,
                                        match agent.agent.as_str() {
                                            "codex" => crate::agents::HarnessKind::Codex,
                                            "claude" => crate::agents::HarnessKind::Claude,
                                            _ => crate::agents::HarnessKind::Other,
                                        },
                                        now,
                                        read.deadline,
                                    )
                                })();
                                (pane, observed)
                            })
                            .collect::<BTreeMap<_, _>>();
                        (
                            status_task
                                .join()
                                .unwrap_or_else(|_| Err("build reader panicked".into())),
                            probe
                                .join()
                                .unwrap_or_else(|_| Err("worker reader panicked".into())),
                            tails,
                        )
                    });
                    let clients = clients_task
                        .join()
                        .unwrap_or_else(|_| Err("build client reader panicked".into()));
                    let unattributed_builds =
                        result(status.as_ref().map_err(Clone::clone).and_then(|(rows, _)| {
                            unattributed_build_owners(rows, &host, &host_lanes, policy)
                        }));
                    let mut lane_panes = BTreeMap::<String, BTreeSet<String>>::new();
                    let mut discovered = BTreeSet::new();
                    let mut branches = Vec::new();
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
                        let lane =
                            format!("{}:{}:{}", host, workspace.label, tab.label).to_lowercase();
                        let relay_session_id = report
                            .rows
                            .iter()
                            .find(|row| row.lane.eq_ignore_ascii_case(&lane))
                            .and_then(|row| row.session_id.as_deref());
                        let mut input = Input {
                        unattributed_builds: unattributed_builds.clone(),
                        host_probe: host_probe.clone(),
                        herdr_working: Observation::known(agent.agent_status.eq_ignore_ascii_case("working")),
                        turn: probe
                            .as_ref()
                            .map_err(Clone::clone)
                            .map(|probe| {
                                Observation::known(crate::fleet::evidence::TurnFacts::from_probe(
                                    probe,
                                    agent.session_id(),
                                    relay_session_id,
                                ))
                            })
                            .unwrap_or_else(Observation::unknown),
                        workers: probe
                            .as_ref()
                            .map_err(Clone::clone)
                            .and_then(|probe| {
                                agent
                                    .session_id()
                                    .and_then(|session| probe.sessions.get(session))
                                    .map(|session| {
                                        let failures: Vec<_> = session
                                            .lifecycle_availability
                                            .reasons
                                            .iter()
                                            .filter(|reason| !worker_limit(reason))
                                            .cloned()
                                            .collect();
                                        Observation {
                                            value: Some(session.workers.clone()),
                                            unknown: (!session.lifecycle_availability.complete
                                                && (session
                                                    .lifecycle_availability
                                                    .reasons
                                                    .is_empty()
                                                    || !failures.is_empty()))
                                            .then(|| {
                                                format!("worker discovery incomplete: {failures:?}")
                                            }),
                                        }
                                    })
                                    .ok_or_else(|| format!("lane session workers unavailable: session={:?}; requested_sessions={}; returned_sessions={}", agent.session_id(), request.sessions.len(), probe.sessions.len()))
                            })
                            .unwrap_or_else(Observation::unknown),
                        worker_partial: probe
                            .as_ref()
                            .ok()
                            .and_then(|probe| {
                                agent.session_id().and_then(|id| probe.sessions.get(id))
                            })
                            .map(|session| {
                                session
                                    .lifecycle_availability
                                    .reasons
                                    .iter()
                                    .chain(
                                        session
                                            .workers
                                            .iter()
                                            .flat_map(|worker| worker.issues.iter()),
                                    )
                                    .filter(|reason| worker_limit(reason))
                                    .cloned()
                                    .collect()
                            })
                            .unwrap_or_default(),
                        builds: result(with_build_clients(
                            status
                                .as_ref()
                                .map_err(Clone::clone)
                                .and_then(|(rows, diagnostics)| builds_for(rows, diagnostics, &lane, policy, now)),
                            &clients,
                            &agent.tab_id,
                        )),
                        pane: result(
                            tails.get(&agent.pane_id).cloned().unwrap_or_else(|| Err("pane not attempted".into())),
                        ),

                        last_report: comments.get(&lane).cloned().unwrap_or_else(|| {
                            if policy.linear_users.keys().any(|key| key.eq_ignore_ascii_case(&lane)) {
                                Observation::unknown("configured Linear lookup did not return before the collection deadline")
                            } else {
                                Observation { value: None, unknown: None }
                            }
                        }),
                        ..Input::default()
                    };
                        branches.push((lane.clone(), agent.cwd.clone()));
                        let panes = lane_panes.entry(lane.clone()).or_default();
                        panes.insert(agent.pane_id.clone());
                        if !discovered.insert(lane.clone()) {
                            input.pane = Observation::unknown(format!(
                                "multiple live panes share lane identity {lane}: {}; close one duplicate pane or move it to a distinct tab",
                                panes.iter().cloned().collect::<Vec<_>>().join(", ")
                            ));
                        }
                        inputs.insert(lane, input);
                    }
                    for lane in lanes.difference(&discovered) {
                        let input = Input {
                            host_probe: host_probe.clone(),
                            unattributed_builds: unattributed_builds.clone(),
                            pane: Observation::unknown("no live pane for registered lane"),
                            builds: result(status.as_ref().map_err(Clone::clone).and_then(
                                |(rows, diagnostics)| {
                                    builds_for(rows, diagnostics, lane, policy, now)
                                },
                            )),
                            ..Input::default()
                        };
                        inputs.insert(lane.clone(), input);
                    }
                    // Optional lookups cannot spend the deadline before later
                    // lanes persist pane evidence that was already read.
                    for (lane, cwd) in branches {
                        if let Some(input) = inputs.get_mut(&lane) {
                            match branch(&read, &cwd) {
                                Ok(Some(branch)) => input.branch = Observation::known(branch),
                                Ok(None) => {
                                    input.git_not_a_repo = true;
                                    input.branch = Observation {
                                        value: None,
                                        unknown: None,
                                    };
                                }
                                Err(error) => input.branch = Observation::unknown(error),
                            }
                        }
                    }
                }
            }
        });
    }
    inputs
}
#[implements("FR-034-AC-24", "FR-053-AC-1", "FR-053-AC-3")]
fn pane_text(text: &str) -> Result<String, String> {
    use crate::fleet::contract::pane::{PaneOutput, output};
    match output(text) {
        PaneOutput::Text(text) => Ok(text.to_owned()),
        PaneOutput::Error(error) => Err(format!("herdr_read_error code={}", error.code)),
    }
}

/// Attach observations to all lanes, retaining stale registry and interim warnings.
#[implements("FR-034-AC-25", "FR-034-AC-27", "FR-034-AC-29", "FR-034-AC-43")]
pub fn enrich(report: &mut FleetReport, config: &FleetConfig, mut inputs: BTreeMap<String, Input>) {
    let now = u64::try_from(report.run_ms / 1000).unwrap_or(0);
    let run_ms = report.run_ms;
    let mut unregistered = BTreeSet::new();
    // A lane outside the program scope is never evaluated, whatever a host probe finds.
    if let Some(scope) = &config.scope_lanes {
        inputs.retain(|lane, _| scope.iter().any(|s| s.eq_ignore_ascii_case(lane)));
    }
    for lane in inputs.keys() {
        if let Some(row) = report.rows.iter_mut().find(|row| {
            row.lane.eq_ignore_ascii_case(lane) && row.reason.as_deref() == Some("not_registered")
        }) {
            // A scope lane with no registration that a host probe finds live.
            unregistered.insert(lane.clone());
            row.class = ClassKind::Unknown;
            row.reason = Some("discovered by fresh host probe; registry missing".into());
            report.add_unreadable_lane_source(
                "relay.registry",
                lane,
                format!("fresh host probe discovered unregistered lane {lane}"),
            );
            continue;
        }
        if !report
            .rows
            .iter()
            .any(|row| row.lane.eq_ignore_ascii_case(lane))
        {
            unregistered.insert(lane.clone());
            report.rows.push(LaneRow {
                lane: lane.clone(),
                session_id: None,
                state_evidence: None,
                host: lane.split(':').next().unwrap_or_default().to_owned(),
                class: ClassKind::Unknown,
                reason: Some("discovered by fresh host probe; registry missing".into()),
                contradictions: Vec::new(),
                state_age_secs: None,
                last_event_ms: None,
                evidence: Vec::new(),
                compile_seconds: None,
                focus: None,
                lane_focus: None,
                pause: None,
                thresholds_defaulted: true,
                schema_version: super::super::SCHEMA_VERSION,
                activity: None,
            });
            report.add_unreadable_lane_source(
                "relay.registry",
                lane,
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
        if let Some(context) = &row.state_evidence {
            let facts =
                super::super::state::LaneEvidence::from_sources(&context.relay, &input, now);
            let lane_state = super::super::state::lane_state(
                &facts,
                &context.thresholds,
                i64::try_from(now.saturating_mul(1000)).unwrap_or(i64::MAX),
            );
            row.class = lane_state.class;
            row.reason = lane_state.reason;
            row.contradictions = lane_state.contradictions;
            row.evidence = lane_state.evidence;
            super::super::report::apply_pause(row);
        }
        let mut activity = Activity::from_sources(input, &config.activity);
        if row.class == ClassKind::Idle {
            activity.idle =
                super::idle_proof(&activity.sources, run_ms, config.activity.recent_build_secs);
        }
        if let Some(detail) = row.evidence.last() {
            activity.phrases.push(detail.item.clone());
        }
        let failures = activity.required_failures(row.class);
        if !failures.is_empty() {
            problems.push((
                row.host.clone(),
                row.lane.clone(),
                format!(
                    "{}: {}",
                    row.lane,
                    failures
                        .iter()
                        .map(|(source, reason)| format!("{source}: {reason}"))
                        .collect::<Vec<_>>()
                        .join("; ")
                ),
            ));
        }
        row.activity = Some(activity);
    }
    for (host, lane, problem) in problems {
        report.defects.push(super::super::Defect {
            kind: super::super::DefectKind::UnreadableSource,
            source: "fleet.activity".into(),
            host: Some(host),
            lane: Some(lane),
            reason: problem,
            observed_ms: report.run_ms,
            first_seen_ms: None,
        });
        report.complete = false;
    }
    report.defects.sort();
    report.rows.sort_by(|a, b| a.lane.cmp(&b.lane));
    refresh_state_defects(report);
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
        if row.class == ClassKind::Working {
            host.working += 1;
        } else {
            host.not_working += 1;
        }
    }
    report.hosts = hosts.into_values().collect();
}

/// Rebuild lane-state defects only after host evidence has produced the final classes.
#[implements("FR-034-AC-17")]
pub(crate) fn refresh_state_defects(report: &mut FleetReport) {
    report.defects.retain(|defect| {
        !matches!(
            (defect.kind, defect.source.as_str()),
            (super::super::DefectKind::UnknownLane, "lane_state")
                | (super::super::DefectKind::Contradiction, "lane_state")
                | (super::super::DefectKind::UnreadableSource, "host_probe")
        )
    });
    report.notices.retain(|defect| {
        !(defect.kind == super::super::DefectKind::ClosedPaneHistory
            && defect.source == "turn_state")
    });
    for row in &report.rows {
        let (kind, source) = match row.class {
            ClassKind::Unknown => (
                if row.reason.as_deref() == Some("contradiction") || !row.contradictions.is_empty()
                {
                    super::super::DefectKind::Contradiction
                } else {
                    super::super::DefectKind::UnknownLane
                },
                "lane_state",
            ),
            ClassKind::Unreachable => (super::super::DefectKind::UnreadableSource, "host_probe"),
            // IDLE because nothing runs, but its turn was not read: still a lane defect.
            ClassKind::Idle if row.reason.as_deref() == Some("turn_unknown_no_owned_work") => {
                (super::super::DefectKind::UnknownLane, "lane_state")
            }
            ClassKind::Dead => {
                report.notices.push(super::super::Defect {
                    kind: super::super::DefectKind::ClosedPaneHistory,
                    source: "turn_state".into(),
                    host: Some(row.host.clone()),
                    lane: Some(row.lane.clone()),
                    reason: "closed-pane history is classified as DEAD".into(),
                    observed_ms: report.run_ms,
                    first_seen_ms: None,
                });
                continue;
            }
            _ => continue,
        };
        report.defects.push(super::super::Defect {
            kind,
            source: source.into(),
            host: Some(row.host.clone()),
            lane: Some(row.lane.clone()),
            reason: format!(
                "rule={} age_secs={}",
                row.reason.as_deref().unwrap_or("unknown"),
                row.state_age_secs
                    .map_or_else(|| "unknown".into(), |age| age.to_string())
            ),
            observed_ms: report.run_ms,
            first_seen_ms: None,
        });
    }
    report.defects.sort();
    report.notices.sort();
    report.complete = report.defects.is_empty()
        && report
            .rows
            .iter()
            .all(|row| !matches!(row.class, ClassKind::Unknown | ClassKind::Unreachable));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::contract::Fact;
    use ix_trace_rs::trace;
    use serde::Deserialize;
    use serde_json::json;

    // Process lines captured on draco and titan on 2026-12-01.
    const PS: &str = "\
20279 ix-build run --owner peter@draco:qsl-3542 --ticket QSL-3542 --class block -- cargo test -p fsl-analyze
20285 /Users/peter/.local/bin/ix-build --state /private/tmp/locked-build-501 --config p.json worker r2584 1
20288 /Users/peter/.local/bin/ix-build --state /private/tmp/locked-build-501 --config p.json watchdog r2584 1
28524 ix-build wait 834ea333d855fd874d1e8cb8e620e948:r2584
52235 ssh luna set -e; cd /mnt/build/dev/.worktrees/QSL-2855/filament-driver; ix-build run --owner peter@luna:QSL-2855 -- cargo build -p fsl-cli
60001 grep ix-build run
60002 /bin/zsh -lc ix-build status
60004 /Users/peter/.local/bin/ix-build --state /tmp/s --config=p.json run --owner o -- cargo test
";

    #[test]
    #[trace("FR-034-AC-44")]
    fn build_clients_are_run_wait_and_ssh_run_processes_only() {
        assert_eq!(build_client_pids(PS), vec![20279, 28524, 52235, 60004]);
    }

    #[test]
    #[trace("FR-034-AC-44")]
    fn build_clients_are_counted_per_herdr_tab() {
        let env = "\
20279 ix-build run --owner peter@draco:qsl-3542 -- cargo test HOME=/Users/peter HERDR_TAB_ID=w1F:t29 TERM=xterm
28524 ix-build wait r2584 HERDR_TAB_ID=w1F:t29
52235 ssh luna ix-build run --owner peter@luna:QSL-2855 HERDR_PANE_ID=w1F:p2F HERDR_TAB_ID=w1F:t27
60003 ix-build run -- cargo test HOME=/Users/peter
60005 ix-build run -- env HERDR_TAB_ID=w1F:fake cargo test HERDR_TAB_ID=w1F:t2A
";
        let by_tab = build_clients_by_tab(env);
        assert_eq!(by_tab.get("w1F:t29"), Some(&2));
        assert_eq!(by_tab.get("w1F:t27"), Some(&1));
        // The environment follows the arguments: the last tab id is the real one.
        assert_eq!(by_tab.get("w1F:t2A"), Some(&1));
        assert_eq!(by_tab.len(), 3);
    }

    #[test]
    #[trace("FR-034-AC-44")]
    fn a_ticket_owned_build_counts_for_the_lane_that_runs_it() {
        let clients: Result<BTreeMap<String, u32>, String> =
            Ok(BTreeMap::from([("w1F:t29".to_owned(), 1)]));
        // Owner `qsl-3542` matches no lane, so owner attribution finds nothing.
        let by_owner = Ok(Builds::default());
        let builds = with_build_clients(by_owner, &clients, "w1F:t29").unwrap();
        assert_eq!(builds.processes, 1);
        assert_eq!(
            with_build_clients(Ok(Builds::default()), &clients, "w1F:t2A")
                .unwrap()
                .processes,
            0
        );
        // An unreadable `ix-build status` is still a known build when a client is live.
        let unreadable = Err("ssh_timeout".to_owned());
        assert_eq!(
            with_build_clients(unreadable.clone(), &clients, "w1F:t29")
                .unwrap()
                .processes,
            1
        );
        assert!(with_build_clients(unreadable, &clients, "w1F:t2A").is_err());
        // An unreadable process list leaves owner attribution unchanged.
        let failed: Result<BTreeMap<String, u32>, String> = Err("ps failed".to_owned());
        let owned = Builds {
            running: 1,
            ..Builds::default()
        };
        assert_eq!(
            with_build_clients(Ok(owned.clone()), &failed, "w1F:t29").unwrap(),
            owned
        );
    }

    #[test]
    #[trace("FR-053-AC-4")]
    fn malformed_build_owner_is_scoped_to_the_lane_named_by_its_label() {
        let malformed = "build er@host-a:workspace:lane-a";
        assert!(malformed_owner_matches_lane(
            malformed,
            "host-a:workspace:lane-a"
        ));
        assert!(!malformed_owner_matches_lane(
            malformed,
            "host-a:workspace:lane-b"
        ));
        assert!(!malformed_owner_matches_lane(
            malformed,
            "host-b:workspace:lane-a"
        ));
        assert!(malformed_owner_matches_lane(
            "host-a:workspace:lane-a:extra",
            "host-a:workspace:lane-a"
        ));
        assert!(malformed_owner_matches_lane(
            "host-a:workspace",
            "host-a:workspace:lane-a"
        ));
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fleet-state/ixbuild/running-qsl.json");
        let text = std::fs::read_to_string(fixture)
            .unwrap()
            .replace("peter@draco:qsl-gate", "build er@draco:qsl-gate");
        let status = crate::fleet::contract::ixbuild::status(&text).unwrap();
        assert!(
            builds_for(
                &status.rows,
                &status.ignored,
                "draco:workspace:qsl-gate",
                &Policy::default(),
                1_796_053_096,
            )
            .is_err()
        );
        assert!(
            builds_for(
                &status.rows,
                &status.ignored,
                "draco:workspace:another-lane",
                &Policy::default(),
                1_796_053_096,
            )
            .is_ok()
        );
        let malformed_host_owner = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/fleet-state/ixbuild/running-qsl.json"),
        )
        .unwrap()
        .replace("peter@draco:qsl-gate", "draco:QSL");
        let status = crate::fleet::contract::ixbuild::status(&malformed_host_owner).unwrap();
        assert!(
            builds_for(
                &status.rows,
                &status.ignored,
                "draco:workspace:another-lane",
                &Policy::default(),
                1_796_053_096,
            )
            .is_err()
        );
    }

    #[test]
    #[trace("FR-034-AC-25", "FR-034-AC-39", "FR-053-AC-4")]
    fn lane_address_owner_attributes_build_only_to_the_exact_lane() {
        let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fleet-state/ixbuild/running-qsl.json");
        let text = std::fs::read_to_string(fixture)
            .unwrap()
            .replace("peter@draco:qsl-gate", "terra:QSL:ir-1568");
        let status = crate::fleet::contract::ixbuild::status(&text).unwrap();
        let matched = builds_for(
            &status.rows,
            &status.ignored,
            "terra:QSL:ir-1568",
            &Policy::default(),
            1_796_053_096,
        )
        .unwrap();
        assert_eq!(matched.running, 1);
        let other_lane = builds_for(
            &status.rows,
            &status.ignored,
            "terra:OTHER:ir-1568",
            &Policy::default(),
            1_796_053_096,
        )
        .unwrap();
        assert_eq!(other_lane.running, 0);

        let relay = crate::fleet::classify::LaneInput {
            addr: "terra:QSL:ir-1568".into(),
            stale: false,
            events: Vec::new(),
            activity_unavailable: None,
            registration_unavailable: None,
            registered_age: None,
            has_pane: Some(true),
        };
        let activity = Input {
            host_probe: Observation::known(true),
            herdr_working: Observation::known(false),
            pane: Observation::known(super::super::Pane::default()),
            builds: Observation::known(matched),
            workers: Observation::known(Vec::new()),
            unattributed_builds: Observation::known(Vec::new()),
            turn: Observation::known(crate::fleet::evidence::TurnFacts {
                session_id: Fact::known("session".into(), 2_000),
                turn_open: Fact::known(true, 2_000),
                turn_started_at: Fact::known(Some(1_900), 2_000),
                turn_ended_at: Fact::known(None, 2_000),
                last_record_at: Fact::known(Some(1_999), 2_000),
                open_tool_calls: Fact::known(Vec::new(), 2_000),
                live_children: Fact::known(Vec::new(), 2_000),
            }),
            ..Input::default()
        };
        let evidence = crate::fleet::state::LaneEvidence::from_sources(&relay, &activity, 2_000);
        let thresholds = crate::fleet::Thresholds {
            working_window: Some(Duration::from_secs(600)),
            max_tool_runtime: Some(Duration::from_secs(7_200)),
            no_events_after: Some(Duration::from_secs(1_800)),
            loop_stops: 3,
            dead_after: Duration::from_secs(900),
            stuck_after: Duration::from_secs(1_800),
            max_clock_skew: Duration::from_secs(30),
            contradiction_window: Some(Duration::from_secs(120)),
        };
        let state = crate::fleet::state::lane_state(&evidence, &thresholds, 2_000_000);
        assert_eq!(state.class, ClassKind::Waiting);
        assert_eq!(state.reason.as_deref(), Some("build"));
    }

    fn state_report(class: ClassKind, reason: Option<&str>) -> FleetReport {
        FleetReport {
            schema_version: crate::fleet::SCHEMA_VERSION,
            complete: false,
            run_ms: 1_000,
            hosts: Vec::new(),
            rows: vec![LaneRow {
                lane: "host:team:lane".into(),
                session_id: None,
                state_evidence: None,
                host: "host".into(),
                class,
                reason: reason.map(str::to_owned),
                contradictions: Vec::new(),
                state_age_secs: Some(1),
                last_event_ms: None,
                evidence: Vec::new(),
                compile_seconds: None,
                focus: None,
                lane_focus: None,
                pause: None,
                thresholds_defaulted: false,
                schema_version: crate::fleet::SCHEMA_VERSION,
                activity: None,
            }],
            defects: vec![crate::fleet::Defect {
                kind: crate::fleet::DefectKind::UnknownLane,
                source: "lane_state".into(),
                host: Some("host".into()),
                lane: Some("host:team:lane".into()),
                reason: "relay-only unknown".into(),
                observed_ms: 1_000,
                first_seen_ms: None,
            }],
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        }
    }

    #[test]
    #[trace("FR-034-AC-17", "FR-034-AC-38")]
    fn final_enriched_idle_and_contradiction_drive_defects_and_completeness() {
        let mut idle = state_report(ClassKind::Idle, Some("turn_closed_no_owned_work"));
        enrich(&mut idle, &FleetConfig::default(), BTreeMap::new());
        assert!(idle.complete);
        assert!(idle.defects.is_empty());

        let mut contradiction = state_report(ClassKind::Unknown, Some("contradiction"));
        contradiction.rows[0]
            .contradictions
            .push(crate::fleet::Evidence {
                item: "fresh pane timer".into(),
                ts_ms: Some(1_000),
                source: "herdr.pane".into(),
            });
        enrich(&mut contradiction, &FleetConfig::default(), BTreeMap::new());
        assert!(!contradiction.complete);
        assert!(contradiction.defects.iter().any(|defect| {
            defect.kind == crate::fleet::DefectKind::Contradiction
                && defect.lane.as_deref() == Some("host:team:lane")
        }));
    }

    #[derive(Deserialize)]
    struct ReplayCase {
        name: String,
        lane: String,
        harness: String,
        rollout: String,
        pane: String,
        ixbuild: String,
        relay: String,
        herdr_working: bool,
        turn_bound: bool,
        live_children: usize,
        class: String,
        reason: String,
    }

    #[derive(Deserialize)]
    struct LiveAcceptanceCase {
        lane: String,
        harness: String,
        #[serde(default)]
        transcript: Option<String>,
        now_secs: u64,
        turn_open: bool,
        turn_started_at: Option<u64>,
        turn_ended_at: Option<u64>,
        last_record_at: u64,
        open_tool_calls_known: bool,
        live_child: bool,
        build_running: u32,
        #[serde(default)]
        build_fixture: Option<String>,
        hook: Option<LiveAcceptanceHook>,
        expected_class: String,
        expected_reason: String,
    }

    #[derive(Deserialize)]
    struct LiveAcceptanceHook {
        kind: String,
        server_ms: i64,
    }

    #[test]
    #[trace(
        "FR-034-AC-13",
        "FR-034-AC-33",
        "FR-034-AC-34",
        "FR-034-AC-35",
        "FR-034-AC-37",
        "FR-034-AC-39",
        "FR-034-AC-43"
    )]
    fn live_acceptance_rows_replay_through_the_shared_lane_state_machine() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/fleet-state/live-acceptance");
        let mut fixtures = std::fs::read_dir(&root)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".case.json"))
            .map(|entry| entry.path())
            .collect::<Vec<_>>();
        fixtures.sort();
        assert_eq!(fixtures.len(), 6);

        let thresholds = crate::fleet::Thresholds {
            working_window: Some(Duration::from_secs(600)),
            max_tool_runtime: Some(Duration::from_secs(7_200)),
            no_events_after: Some(Duration::from_secs(1_800)),
            loop_stops: 3,
            dead_after: Duration::from_secs(900),
            stuck_after: Duration::from_secs(1_800),
            max_clock_skew: Duration::from_secs(30),
            contradiction_window: Some(Duration::from_secs(120)),
        };
        for path in fixtures {
            let case: LiveAcceptanceCase =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            if case.harness == "claude_meta" {
                let transcript_path = root.join(case.transcript.as_deref().unwrap());
                let transcript = crate::fleet::contract::transcript::check(
                    &std::fs::read_to_string(transcript_path).unwrap(),
                    crate::fleet::contract::rollout::Window::Head,
                )
                .unwrap();
                assert_eq!(transcript.open_turn, None, "{}", case.lane);
                assert_eq!(transcript.last_turn_closed_at, case.turn_ended_at);
                assert_eq!(transcript.last_record_at, Some(case.last_record_at));
            }
            let children = case
                .live_child
                .then(|| replay_child(0, "redacted-session"))
                .into_iter()
                .collect::<Vec<_>>();
            let builds = if let Some(path) = &case.build_fixture {
                let text = std::fs::read_to_string(root.join(path))
                    .unwrap()
                    .replace("terra:QSL:ir-1568", "terra:QSL:terra-4");
                let status = crate::fleet::contract::ixbuild::status(&text).unwrap();
                let attributed = builds_for(
                    &status.rows,
                    &status.ignored,
                    &case.lane,
                    &Policy::default(),
                    case.now_secs.saturating_mul(1000),
                )
                .unwrap();
                assert_eq!(attributed.running, case.build_running, "{}", case.lane);
                attributed
            } else {
                Builds {
                    running: case.build_running,
                    ..Builds::default()
                }
            };
            let hooks = case.hook.map_or_else(Vec::new, |hook| {
                let kind = match hook.kind.as_str() {
                    "prompt" => crate::fleet::HookKind::Prompt,
                    "pre_tool" => crate::fleet::HookKind::PreTool,
                    "post_tool" => crate::fleet::HookKind::PostTool,
                    "stop" => crate::fleet::HookKind::Stop,
                    "session_end" => crate::fleet::HookKind::SessionEnd,
                    other => panic!("unsupported replay hook {other}"),
                };
                vec![crate::fleet::HookEvent {
                    server_ms: hook.server_ms,
                    kind,
                }]
            });
            let activity = Input {
                host_probe: Observation::known(true),
                workers: Observation::known(children.clone()),
                herdr_working: Observation::known(false),
                builds: Observation::known(builds),
                pane: Observation::known(super::super::Pane::default()),
                turn: Observation::known(crate::fleet::evidence::TurnFacts {
                    session_id: Fact::known("redacted-session".into(), case.now_secs),
                    turn_open: Fact::known(case.turn_open, case.now_secs),
                    turn_started_at: Fact::known(case.turn_started_at, case.now_secs),
                    turn_ended_at: Fact::known(case.turn_ended_at, case.now_secs),
                    last_record_at: Fact::known(Some(case.last_record_at), case.now_secs),
                    open_tool_calls: if case.open_tool_calls_known {
                        Fact::known(Vec::new(), case.now_secs)
                    } else {
                        Fact::unavailable("open_tool_calls_unavailable")
                    },
                    live_children: Fact::known(children, case.now_secs),
                }),
                ..Input::default()
            };
            let relay = crate::fleet::LaneInput {
                addr: case.lane.clone(),
                stale: false,
                events: hooks,
                activity_unavailable: None,
                registration_unavailable: None,
                registered_age: None,
                has_pane: Some(true),
            };
            let evidence =
                crate::fleet::state::LaneEvidence::from_sources(&relay, &activity, case.now_secs);
            let actual = crate::fleet::state::lane_state(
                &evidence,
                &thresholds,
                i64::try_from(case.now_secs.saturating_mul(1000)).unwrap(),
            );
            assert_eq!(
                serde_json::to_value(actual.class).unwrap(),
                serde_json::Value::String(case.expected_class),
                "{}: {actual:?}",
                case.lane
            );
            assert_eq!(
                actual.reason.as_deref(),
                Some(case.expected_reason.as_str())
            );
        }
    }

    #[test]
    #[trace(
        "FR-034-AC-1",
        "FR-034-AC-2",
        "FR-034-AC-3",
        "FR-034-AC-4",
        "FR-034-AC-5",
        "FR-034-AC-6",
        "FR-034-AC-9",
        "FR-034-AC-35"
    )]
    fn captured_lane_regressions_replay_through_contracts_evidence_and_state() {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fleet-state");
        let cases: Vec<ReplayCase> =
            serde_json::from_str(&std::fs::read_to_string(root.join("cases.json")).unwrap())
                .unwrap();
        let thresholds = crate::fleet::Thresholds {
            working_window: Some(Duration::from_secs(600)),
            max_tool_runtime: Some(Duration::from_secs(7200)),
            no_events_after: Some(Duration::from_secs(1800)),
            loop_stops: 3,
            dead_after: Duration::from_secs(900),
            stuck_after: Duration::from_secs(1800),
            max_clock_skew: Duration::from_secs(30),
            contradiction_window: Some(Duration::from_secs(120)),
        };
        let now_secs: u64 = 1_796_053_096;
        let now_ms = now_secs * 1_000;

        for case in cases {
            let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
            let rollout = crate::fleet::contract::rollout::check(
                &read(&case.rollout),
                crate::fleet::contract::rollout::Window::Head,
            )
            .unwrap_or_else(|error| panic!("{} rollout: {error:?}", case.name));
            let pane_text = read(&case.pane);
            let harness = match case.harness.as_str() {
                "codex" => crate::agents::HarnessKind::Codex,
                "claude" => crate::agents::HarnessKind::Claude,
                other => panic!("{} has unsupported harness {other}", case.name),
            };
            let pane = crate::fleet::activity::store::parse(&pane_text, harness)
                .unwrap_or_else(|error| panic!("{} pane: {error}", case.name));
            let status = crate::fleet::contract::ixbuild::status(&read(&case.ixbuild))
                .unwrap_or_else(|error| panic!("{} ix-build: {error:?}", case.name));
            let builds = builds_for(
                &status.rows,
                &status.ignored,
                &case.lane,
                &Policy::default(),
                now_ms,
            )
            .unwrap_or_else(|error| panic!("{} build attribution: {error}", case.name));
            let children = (0..case.live_children)
                .map(|index| {
                    replay_child(index, rollout.session_id.as_deref().unwrap_or("fixture"))
                })
                .collect::<Vec<_>>();
            let turn = if case.turn_bound {
                Fact::known(
                    crate::fleet::evidence::TurnFacts {
                        session_id: Fact::known(
                            rollout.session_id.clone().unwrap_or_default(),
                            now_secs,
                        ),
                        turn_open: Fact::known(rollout.open_turn.is_some(), now_secs),
                        turn_started_at: Fact::known(
                            rollout.open_turn.as_ref().and_then(|turn| turn.started_at),
                            now_secs,
                        ),
                        turn_ended_at: Fact::known(rollout.last_turn_closed_at, now_secs),
                        last_record_at: Fact::known(rollout.last_record_at, now_secs),
                        open_tool_calls: Fact::known(
                            rollout.open_calls.into_values().collect(),
                            now_secs,
                        ),
                        live_children: Fact::known(children.clone(), now_secs),
                    },
                    now_secs,
                )
            } else {
                Fact::unavailable("session_unbound")
            };
            let events = read(&case.relay)
                .lines()
                .enumerate()
                .map(|(position, line)| {
                    crate::fleet::contract::relay::event(line, position)
                        .unwrap_or_else(|error| panic!("{} relay: {error:?}", case.name))
                        .event
                })
                .collect();
            let relay = crate::fleet::LaneInput {
                addr: case.lane.clone(),
                stale: false,
                events,
                activity_unavailable: None,
                registration_unavailable: None,
                registered_age: None,
                has_pane: Some(true),
            };
            let activity = crate::fleet::activity::Input {
                host_probe: crate::fleet::activity::Observation::known(true),
                herdr_working: crate::fleet::activity::Observation::known(case.herdr_working),
                turn: turn.value().cloned().map_or_else(
                    || crate::fleet::activity::Observation::unknown("session_unbound"),
                    crate::fleet::activity::Observation::known,
                ),
                workers: crate::fleet::activity::Observation::known(children),
                builds: crate::fleet::activity::Observation::known(builds),
                pane: crate::fleet::activity::Observation::known(pane),
                ..crate::fleet::activity::Input::default()
            };
            let facts =
                crate::fleet::state::LaneEvidence::from_sources(&relay, &activity, now_secs);
            let actual = crate::fleet::state::lane_state(
                &facts,
                &thresholds,
                i64::try_from(now_ms).unwrap(),
            );
            assert_eq!(
                serde_json::to_value(actual.class).unwrap(),
                serde_json::Value::String(case.class),
                "{}: {actual:?}",
                case.name
            );
            assert_eq!(
                actual.reason.as_deref(),
                Some(case.reason.as_str()),
                "{}",
                case.name
            );
        }
    }

    fn replay_child(index: usize, parent: &str) -> crate::agents::WorkerObservation {
        use crate::agents::{AgentId, EvidenceSource, WorkerRole, WorkerState};
        crate::agents::WorkerObservation {
            id: AgentId(format!("fixture-child-{index}")),
            parent_id: Some(AgentId(parent.to_owned())),
            agent_path: None,
            declared_depth: Some(1),
            role: WorkerRole::Worker,
            state: WorkerState::Running,
            last_activity_at: Some(999),
            state_changed_at: Some(999),
            timestamp_unavailable_reason: None,
            observed_at: 1000,
            source: EvidenceSource::Codex,
            provenance: Vec::new(),
            descendants_complete: true,
            issues: Vec::new(),
        }
    }

    #[test]
    #[trace("FR-034-AC-25", "FR-034-AC-26", "FR-034-AC-39")]
    fn request_owner_matching_windows_and_dead_runs() {
        let policy = Policy::default();
        let requests = json!({"requests": [
            {"owner":"user@HOST-A:lane", "request_id":"a", "lifecycle_state":"running", "running_at_ms":9000000},
            {"owner":"user@host-a:lane", "request_id":"b", "lifecycle_state":"queued"},
            {"owner":"user@host-a:other", "request_id":"c", "lifecycle_state":"running", "running_at_ms":9000000},
            {"owner":"user@host-a:lane", "request_id":"d", "lifecycle_state":"failed", "finished_at_ms":8200000},
            {"owner":"user@host-a:lane", "request_id":"e", "lifecycle_state":"succeeded", "finished_at_ms":6400000},
            {"owner":"user@host-a:lane", "request_id":"f", "lifecycle_state":"timed_out", "finished_at_ms":6399000}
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
        assert!(builds(r#"{"requests":[{"owner":"user@host-a:lane","request_id":"x","lifecycle_state":"mystery"}]}"#, "host-a:team:lane", &policy, 10000).is_err());
        let mut mapped = policy;
        mapped.owners.insert(
            "host-a:team:lane".into(),
            vec![
                "runner@host-a:ticket-a".into(),
                "second@host-a:ticket-b".into(),
            ],
        );
        let requests = r#"{"requests":[{"owner":"runner@host-a:ticket-a","request_id":"x","lifecycle_state":"running","running_at_ms":1000}]}"#;
        assert_eq!(
            builds(requests, "host-a:team:lane", &mapped, 10000)
                .unwrap()
                .running,
            1
        );
    }

    #[test]
    #[trace("FR-034-AC-37", "FR-034-AC-39")]
    fn active_builds_without_a_lane_owner_are_retained_by_host() {
        let requests = json!({"requests": [
            {"owner":"user@host-a:lane", "request_id":"lane", "lifecycle_state":"running", "running_at_ms":9000},
            {"owner":"user@host-a:SWM-605", "request_id":"ticket", "lifecycle_state":"running", "running_at_ms":9000},
            {"owner":"user@host-a:repository", "request_id":"repo", "lifecycle_state":"queued"},
            {"owner":"runner@host-a:ticket-alias", "request_id":"alias", "lifecycle_state":"running", "running_at_ms":9000},
            {"owner":"user@host-b:SWM-605", "request_id":"other-host", "lifecycle_state":"running", "running_at_ms":9000},
            {"owner":"user@host-a:old-ticket", "request_id":"finished", "lifecycle_state":"succeeded", "finished_at_ms":9000}
        ]});
        let (rows, _) = build_rows(&requests.to_string()).unwrap();
        let lanes = BTreeSet::from(["host-a:team:lane".to_owned()]);
        let mut policy = Policy::default();
        policy.owners.insert(
            "host-a:team:lane".into(),
            vec!["runner@host-a:ticket-alias".into()],
        );

        let owners = unattributed_build_owners(&rows, "HOST-A", &lanes, &policy).unwrap();

        assert_eq!(
            owners
                .iter()
                .map(|owner| owner.label.as_str())
                .collect::<Vec<_>>(),
            ["SWM-605", "repository"]
        );
    }
}

#[cfg(test)]
mod host_tests {
    use super::*;
    use ix_trace_rs::trace;
    use std::sync::Mutex;

    struct Fixture(Mutex<Vec<String>>);

    struct ConcurrentFixture {
        inner: Fixture,
        pane_started: (Mutex<bool>, std::sync::Condvar),
        status_started: (Mutex<bool>, std::sync::Condvar),
        observation_path: std::path::PathBuf,
    }
    impl Reader for ConcurrentFixture {
        fn read(
            &self,
            target: Option<&str>,
            argv: &[&str],
            timeout: Duration,
        ) -> Result<String, String> {
            if argv == ["ix-build", "status"] {
                *self.status_started.0.lock().unwrap() = true;
                self.status_started.1.notify_all();
            }
            if argv == ["herdr", "agent", "list"] {
                let (started, _) = self
                    .status_started
                    .1
                    .wait_timeout_while(self.status_started.0.lock().unwrap(), timeout, |started| {
                        !*started
                    })
                    .unwrap();
                assert!(
                    *started,
                    "independent build source must start before waiting for topology"
                );
            }
            if matches!(argv, ["git", ..]) {
                let db = rusqlite::Connection::open(&self.observation_path).unwrap();
                let count: i64 = db
                    .query_row("SELECT COUNT(*) FROM pane_poll", [], |row| row.get(0))
                    .unwrap();
                assert_eq!(
                    count, 4,
                    "every pane must persist before any optional Git read"
                );
            }
            if matches!(argv, ["herdr", "agent", "read", ..]) {
                *self.pane_started.0.lock().unwrap() = true;
                self.pane_started.1.notify_all();
            }
            self.inner.read(target, argv, timeout)
        }
        fn probe(
            &self,
            target: Option<&str>,
            request: &crate::agents::ProbeRequest,
            timeout: Duration,
        ) -> Result<crate::agents::Probe, String> {
            let (ready, timed) = self
                .pane_started
                .1
                .wait_timeout_while(self.pane_started.0.lock().unwrap(), timeout, |ready| {
                    !*ready
                })
                .unwrap();
            if timed.timed_out() && !*ready {
                return Err("pane did not start before worker wait".into());
            }
            let mut probe = self.inner.probe(target, request, timeout)?;
            for session in probe.sessions.values_mut() {
                session.lifecycle_availability.missing("collection_timeout");
            }
            Ok(probe)
        }
    }

    #[test]
    #[trace("FR-034-AC-25", "FR-034-AC-27")]
    fn pane_reads_start_while_worker_probe_waits() {
        let dir = tempfile::tempdir().unwrap();
        let config = FleetConfig {
            hosts: vec!["host-a".into()],
            host_timeout: Duration::from_secs(2),
            ledger_path: Some(dir.path().join("ledger.sqlite3")),
            activity: Policy {
                hosts: BTreeMap::from([("host-a".into(), "ssh-a".into())]),
                ..Default::default()
            },
            ..Default::default()
        };
        let report = FleetReport {
            schema_version: 3,
            complete: true,
            run_ms: 100000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let reader = ConcurrentFixture {
            inner: Fixture(Mutex::new(Vec::new())),
            pane_started: (Mutex::new(false), std::sync::Condvar::new()),
            status_started: (Mutex::new(false), std::sync::Condvar::new()),
            observation_path: dir.path().join("fleet-activity.sqlite3"),
        };
        let inputs = collect_with(&reader, &config, &report, &BTreeMap::new());
        assert_eq!(inputs.len(), 4);
        for input in inputs.values() {
            assert!(input.pane.value.as_ref().unwrap().prompt);
            assert!(input.workers.unknown.is_none(), "{:?}", input.workers);
            assert_eq!(input.worker_partial, ["collection_timeout"]);
        }
    }

    #[test]
    #[trace("FR-034-AC-25", "FR-053-AC-3")]
    fn extra_remote_output_is_named_without_echoing_payload() {
        // Pane text that begins with `{` is plain text; only Herdr's whole error object is an error.
        let text = "{\"result\":{\"text\":\"ready\"}}\nshell-noise";
        assert_eq!(pane_text(text).unwrap(), text);
        let error = pane_text(
            "{\"error\":{\"code\":\"agent_not_idle\",\"message\":\"busy\"},\"id\":\"cli:agent:read\"}\n",
        )
        .unwrap_err();
        assert_eq!(error, "herdr_read_error code=agent_not_idle");
        let error = builds(
            "{\"requests\":[]}\nshell-noise",
            "host-a:team:lane",
            &Policy::default(),
            0,
        )
        .unwrap_err();
        assert!(error.contains("ix-build status JSON") && !error.contains("shell-noise"));
        let error = source_error(
            Some("ssh-a"),
            crate::agents::AgentsError::CommandFailed {
                command: "raw shell invocation with private arguments".into(),
                status: "exit 255".into(),
                exit_code: Some(255),
                stderr: "connection closed\nretry".into(),
            },
        );
        assert!(error.contains("ssh_command_failed: target=ssh-a exit=255"));
        assert!(!error.contains("private arguments") && !error.contains('\n'));
    }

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
                    "owner": "user@host-a:lane-1",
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
            schema_version: 3,
            complete: true,
            run_ms: 10000000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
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
            scope_lanes: Some(vec!["host-a:team:lane".into()]),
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
                ["git", "-C", _, "rev-parse", "--show-toplevel"] => Ok("/work/repo".into()),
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
            scope_lanes: Some(vec![
                "host-a:team:lane-1".into(),
                "host-a:team:lane-2".into(),
                "host-a:team:lane-3".into(),
                "host-a:team:lane-4".into(),
                "host-b:team:lane".into(),
            ]),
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
            schema_version: 3,
            complete: false,
            run_ms: 14 * 3600 * 1000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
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
                .filter(|r| r.host == "host-a" && r.class != ClassKind::Idle)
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
            let input = serde_json::json!({"requests":[{"owner":"user@host-a:lane","request_id":"one","class":"point","lifecycle_state":"failed","finished_at_ms":9999000,"code":code}]});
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
                let activity = Activity::from_sources(
                    Input {
                        builds: Observation::known(report),
                        ..Input::default()
                    },
                    &Policy::default(),
                );
                assert!(activity.sources.builds.unknown.is_none());
                assert!(
                    activity
                        .diagnostics
                        .values()
                        .flatten()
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
        let text = r#"{"future":{"x":true},"queue_hold":{"id":1,"age":"5"},"requests":[{"owner":"user@host:lane","request_id":12,"class":"point","lifecycle_state":"running","position":"2","running_at_ms":"1000","lease_record":{"future":true}}]}"#;
        let report = builds(text, "host:team:lane", &Policy::default(), 2).unwrap();
        assert_eq!(report.running, 1);
        assert_eq!(report.queued, 0);
        assert_eq!(report.diagnostics.unknown_fields.values().sum::<usize>(), 7);
    }
    #[test]
    #[trace("FR-034-AC-25", "FR-034-AC-29")]
    fn ignored_fields_are_deduplicated_by_record_type_and_stay_out_of_human_reasons() {
        let row = serde_json::json!({"owner":"user@host:lane", "request_id":"one", "class":"point", "lifecycle_state":"running", "running_at_ms":1000, "future":{"extra":true}});
        let mut rows = Vec::new();
        for index in 0..100 {
            let mut row = row.clone();
            row["request_id"] = serde_json::json!(index.to_string());
            rows.push(row);
        }
        let text = serde_json::json!({"future":true, "requests":rows, "events":[{"future":true},{"future":true}]}).to_string();
        let builds = builds(&text, "host:team:lane", &Policy::default(), 2).unwrap();
        assert_eq!(builds.running, 100);
        assert_eq!(
            builds.diagnostics.unknown_fields,
            BTreeMap::from([
                ("status".into(), 1),
                ("request".into(), 2),
                ("event".into(), 1)
            ])
        );
        assert_eq!(builds.diagnostics.unknown_fields.values().sum::<usize>(), 4);
        let activity = Activity::from_sources(
            Input {
                builds: Observation::known(builds),
                ..Input::default()
            },
            &Policy::default(),
        );
        assert!(
            activity
                .phrases
                .iter()
                .all(|phrase| !phrase.contains("unknown_fields"))
        );
        let json = serde_json::to_value(activity).unwrap();
        assert_eq!(
            json["sources"]["builds"]["value"]["diagnostics"]["unknown_fields"]["request"],
            2
        );
    }
}

#[cfg(test)]
mod worker_regression {
    use super::*;
    use crate::agents::{
        HarnessKind, PaneProcess, Probe, ProbeRequest, ProbeResponse, SessionQuery,
    };
    use ix_trace_rs::trace;
    use std::path::Path;
    use std::sync::Mutex;

    struct Fixture {
        home: std::path::PathBuf,
        cwd: String,
        status: String,
        seen_limits: Mutex<Vec<u64>>,
    }
    impl Reader for Fixture {
        fn probe(
            &self,
            _: Option<&str>,
            request: &ProbeRequest,
            _: Duration,
        ) -> Result<Probe, String> {
            self.seen_limits
                .lock()
                .unwrap()
                .push(request.worker_record_limit_bytes);
            let mut probe =
                crate::agents::collect_probe(&self.home, request).map_err(|e| e.to_string())?;
            probe.processes.insert(
                "p1".into(),
                (0..200)
                    .map(|_| PaneProcess {
                        comm: "rustc".into(),
                        args: String::new(),
                    })
                    .collect(),
            );
            let text = serde_json::to_string(&ProbeResponse {
                protocol_version: crate::agents::PROBE_VERSION,
                probe,
            })
            .unwrap();
            crate::agents::parse_probe(&text).map_err(|e| e.to_string())
        }
        fn worktree(
            &self,
            target: Option<&str>,
            cwd: &str,
            timeout: Duration,
        ) -> Result<Option<String>, String> {
            assert_eq!(cwd, self.cwd);
            system().worktree(target, cwd, timeout)
        }
        fn read(
            &self,
            _: Option<&str>,
            argv: &[&str],
            timeout: Duration,
        ) -> Result<String, String> {
            match argv {
                ["hostname", "-s"] => Ok("host-a".into()),
                ["herdr", "machine", "list", "--json"] => Ok("[]".into()),
                ["herdr", "agent", "list"] => Ok(serde_json::json!({"result":{"agents":[{"agent":"codex","agent_session":{"value":"s1"},"agent_status":"idle","pane_id":"p1","tab_id":"t1","workspace_id":"w","cwd": self.cwd}]}}).to_string()),
                ["herdr", "tab", "list"] => Ok(r#"{"result":{"tabs":[{"label":"lane","tab_id":"t1","workspace_id":"w"}]}}"#.into()),
                ["herdr", "workspace", "list"] => Ok(r#"{"result":{"workspaces":[{"workspace_id":"w","label":"team"}]}}"#.into()),
                ["herdr", "agent", "read", ..] => Ok(include_str!("../../../tests/fixtures/fleet-activity/prompt.txt").into()),
                ["ix-build", "status"] => Ok(self.status.clone()),
                ["git", ..] => system().read(None, argv, timeout),
                ["gh", "pr", "list", ..] => Ok("[]".into()),
                _ => Err(format!("unexpected command: {argv:?}")),
            }
        }
    }
    fn system() -> SystemReader {
        SystemReader {
            command_output_limit_bytes: FleetConfig::default().command_output_limit_bytes,
        }
    }
    fn report() -> FleetReport {
        FleetReport {
            schema_version: 3,
            complete: true,
            run_ms: 1_800_000_000_000,
            rows: vec![LaneRow {
                lane: "host-a:team:lane".into(),
                session_id: None,
                state_evidence: None,
                host: "host-a".into(),
                class: ClassKind::Working,
                activity: None,
                reason: None,
                contradictions: Vec::new(),
                state_age_secs: None,
                last_event_ms: None,
                evidence: Vec::new(),
                compile_seconds: None,
                focus: None,
                lane_focus: None,
                pause: None,
                thresholds_defaulted: false,
                schema_version: 3,
            }],
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        }
    }
    fn write_child(home: &Path, id: &str, path: &str) {
        let header = serde_json::json!({"type":"session_meta","timestamp":"2026-10-18T10:00:00Z","payload":{"id":id,"parent_thread_id":"s1","agent_path":path,"source":{"subagent":{"thread_spawn":{"parent_thread_id":"s1","depth":1}}}}});
        std::fs::write(home.join(format!(".codex/sessions/{id}.jsonl")), format!("{header}\n{{\"type\":\"event_msg\",\"timestamp\":\"2026-10-18T10:00:01Z\",\"payload\":{{\"type\":\"task_started\",\"turn_id\":\"t\"}}}}\n")).unwrap();
    }
    #[test]
    #[trace("FR-018-AC-20", "FR-034-AC-25", "FR-034-AC-28", "FR-034-AC-29")]
    fn busy_host_preserves_workers_partial_limits_and_child_unknown_without_source_defects() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(home.path().join(".codex/sessions")).unwrap();
        let root = home.path().join(".codex/sessions/root.jsonl");
        let mut transcript =
            include_str!("../../../tests/fixtures/fleet-activity/worker-references.jsonl")
                .to_owned();
        // A hand-authored tool output record exceeds the former 1 MiB record budget.
        transcript.push_str(&format!("{}\n", serde_json::json!({"type":"response_item","payload":{"type":"message","content":"x".repeat(2 * 1024 * 1024)}})));
        std::fs::write(&root, transcript).unwrap();
        write_child(home.path(), "healthy", "/root/healthy");
        write_child(home.path(), "candidate-a", "/root/ambiguous");
        write_child(home.path(), "candidate-b", "/root/ambiguous");
        let requests = (0..600).map(|i| serde_json::json!({"owner":"user@host-a:lane","request_id":format!("r{i}"),"lifecycle_state": if i == 0 {"running"} else {"queued"},"running_at_ms":1000})).collect::<Vec<_>>();
        let reader = Fixture {
            home: home.path().to_owned(),
            cwd: home.path().to_str().unwrap().into(),
            status: serde_json::json!({"requests":requests}).to_string(),
            seen_limits: Mutex::new(Vec::new()),
        };
        let mut config = FleetConfig {
            hosts: vec!["host-a".into()],
            ledger_path: Some(home.path().join("ledger.sqlite3")),
            ..Default::default()
        };
        let comments = BTreeMap::from([("host-a:team:lane".into(), Observation::known(None))]);
        let inputs = collect_with(&reader, &config, &report(), &comments);
        let input = &inputs["host-a:team:lane"];
        assert_eq!(
            input.builds.value.as_ref().map(|b| (b.running, b.queued)),
            Some((1, 599))
        );
        assert!(input.workers.unknown.is_none(), "{:?}", input.workers);
        assert!(input.worker_partial.is_empty());
        assert!(input.git_not_a_repo);
        let workers = input.workers.value.as_ref().unwrap();
        assert_eq!(workers.len(), 4, "{workers:?}");
        assert_eq!(
            workers
                .iter()
                .filter(|w| w.issues.contains(&"child_unknown".into()))
                .count(),
            3
        );
        assert_eq!(
            workers.iter().find(|w| w.id.0 == "healthy").unwrap().state,
            crate::agents::WorkerState::Running
        );
        assert!(
            workers
                .iter()
                .filter(|w| w.issues.contains(&"child_unknown".into()))
                .all(|w| w.state == crate::agents::WorkerState::Unknown)
        );
        let mut accepted = report();
        enrich(&mut accepted, &config, inputs);
        assert!(accepted.defects.is_empty(), "{:?}", accepted.defects);
        assert!(
            accepted.rows[0]
                .activity
                .as_ref()
                .unwrap()
                .diagnostics
                .get("git")
                .unwrap()
                .iter()
                .any(|p| p == "not_a_repo")
        );
        assert!(
            accepted.rows[0]
                .activity
                .as_ref()
                .unwrap()
                .diagnostics
                .get("workers")
                .unwrap()
                .iter()
                .any(|p| p.starts_with("child_unknown:"))
        );
        config.activity.worker_record_limit_bytes = 1024 * 1024;
        let inputs = collect_with(&reader, &config, &report(), &comments);
        let input = &inputs["host-a:team:lane"];
        assert!(input.workers.unknown.is_none());
        assert_eq!(input.worker_partial, vec!["record_size_limit"]);
        assert!(!input.complete());
        let mut partial = report();
        enrich(&mut partial, &config, inputs);
        assert!(partial.defects.is_empty(), "{:?}", partial.defects);
        assert!(
            partial.rows[0]
                .activity
                .as_ref()
                .unwrap()
                .diagnostics
                .get("workers")
                .unwrap()
                .iter()
                .any(|p| p == "record_size_limit")
        );
        assert_eq!(
            *reader.seen_limits.lock().unwrap(),
            vec![16 * 1024 * 1024, 1024 * 1024]
        );
        // A limited child transcript is partial too; healthy siblings remain usable.
        std::fs::write(
            &root,
            include_str!("../../../tests/fixtures/fleet-activity/worker-references.jsonl"),
        )
        .unwrap();
        use std::io::Write;
        let mut child = std::fs::OpenOptions::new()
            .append(true)
            .open(home.path().join(".codex/sessions/healthy.jsonl"))
            .unwrap();
        writeln!(child, "{}", serde_json::json!({"type":"response_item","payload":{"type":"message","content":"x".repeat(2 * 1024 * 1024)}})).unwrap();
        drop(child);
        let inputs = collect_with(&reader, &config, &report(), &comments);
        let input = &inputs["host-a:team:lane"];
        assert!(input.workers.unknown.is_none());
        assert_eq!(input.worker_partial, vec!["record_size_limit"]);
        assert!(
            input
                .workers
                .value
                .as_ref()
                .unwrap()
                .iter()
                .any(|worker| worker.id.0 == "healthy"
                    && worker.issues.contains(&"record_size_limit".into()))
        );
        let mut child_partial = report();
        enrich(&mut child_partial, &config, inputs);
        assert!(
            child_partial.defects.is_empty(),
            "{:?}",
            child_partial.defects
        );
        config
            .activity
            .linear_users
            .insert("host-a:team:lane".into(), "author-one".into());
        let inputs = collect_with(&reader, &config, &report(), &BTreeMap::new());
        assert!(
            inputs["host-a:team:lane"]
                .last_report
                .unknown
                .as_ref()
                .unwrap()
                .contains("configured Linear lookup")
        );
        let mut pending_comment = report();
        enrich(&mut pending_comment, &config, inputs);
        assert!(
            pending_comment.defects.is_empty(),
            "{:?}",
            pending_comment.defects
        );
        let activity = pending_comment.rows[0].activity.as_ref().unwrap();
        assert!(
            activity.diagnostics["Linear"]
                .iter()
                .any(|reason| reason.contains("configured Linear lookup"))
        );
        assert!(
            !activity.diagnostics["Linear"]
                .iter()
                .any(|reason| reason == "unconfigured_optional_source")
        );
        // Exercise the protocol fixture's process count as well as its worker fields.
        let probe = reader
            .probe(
                None,
                &ProbeRequest {
                    sessions: vec![SessionQuery {
                        kind: HarnessKind::Codex,
                        session_id: "s1".into(),
                    }],
                    ..Default::default()
                },
                Duration::from_secs(5),
            )
            .unwrap();
        assert_eq!(probe.processes["p1"].len(), 200);
    }

    #[test]
    #[trace("FR-034-AC-28")]
    fn git_resolves_nested_worktree_cwd_and_keeps_real_errors_unreadable() {
        let dir = tempfile::tempdir().unwrap();
        let system = system();
        let host = HostRead {
            reader: &system,
            target: None,
            deadline: Instant::now() + Duration::from_secs(10),
        };
        assert!(
            branch(&host, dir.path().to_str().unwrap())
                .unwrap()
                .is_none()
        );
        assert!(
            system
                .worktree(
                    None,
                    dir.path().join("missing").to_str().unwrap(),
                    Duration::from_secs(5)
                )
                .is_err()
        );
        let broken = tempfile::tempdir().unwrap();
        let missing_gitdir = broken.path().join("missing-gitdir");
        std::fs::write(
            broken.path().join(".git"),
            format!("gitdir: {}\n", missing_gitdir.display()),
        )
        .unwrap();
        assert!(
            system
                .worktree(
                    None,
                    broken.path().to_str().unwrap(),
                    Duration::from_secs(5)
                )
                .is_err()
        );
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .arg("-C")
                .arg(dir.path())
                .args(args)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        };
        git(&["init", "-b", "ticket-fixture"]);
        git(&[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--allow-empty",
            "-m",
            "fixture",
        ]);
        git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&["remote", "add", "origin", "https://example.invalid/repo"]);
        let nested = dir.path().join("nested/deeper");
        std::fs::create_dir_all(&nested).unwrap();
        let reader = Fixture {
            home: dir.path().to_owned(),
            cwd: nested.to_str().unwrap().into(),
            status: String::new(),
            seen_limits: Mutex::new(Vec::new()),
        };
        let host = HostRead {
            reader: &reader,
            target: None,
            deadline: Instant::now() + Duration::from_secs(10),
        };
        let branch = branch(&host, &reader.cwd).unwrap().unwrap();
        assert_eq!(branch.name, "ticket-fixture");
        assert_eq!(branch.ahead, 0);
        assert_eq!(branch.has_pr.value, Some(false));
    }
}
