// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use super::{Activity, Branch, Builds, Input, Observation, Policy};
use crate::fleet::contract::herdr;
use crate::fleet::contract::ixbuild::AttributedRequest;
use crate::fleet::{ClassKind, FleetConfig, FleetReport, LaneRow};
use ix_trace_rs::implements;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::time::{Duration, Instant};

const EXACT_BUILD_SOURCE_REFRESH_AGE_MS: i64 = 8_000;

/// Whether the stderr of `git rev-parse --show-toplevel` says the directory is no repository.
/// A line of its own: an SSH client prints warnings (a post-quantum key exchange notice, for
/// one) on the same stream before git's message, so the whole text is not compared.
fn is_not_a_git_repository(stderr: &str) -> bool {
    stderr.lines().any(|line| {
        line == "fatal: not a git repository (or any of the parent directories): .git"
            || line.starts_with("fatal: not a git repository (or any parent up to mount point ")
    })
}

#[implements("FR-057-AC-30")]
fn protected_child_observation(
    result: Result<Option<usize>, String>,
) -> Option<Observation<usize>> {
    match result {
        Ok(count) => count.map(Observation::known),
        Err(reason) => Some(Observation::unknown(reason)),
    }
}

/// Bounded command seam, shared by live host reads and deterministic fixtures.
pub trait Reader: Sync {
    /// Read the protected occupancy for an exact local registered Codex pane.
    fn protected_children(
        &self,
        _program: &str,
        _lane: &str,
        _pane: &str,
        _session: &str,
        _deadline: Instant,
    ) -> Result<Option<usize>, String> {
        Ok(None)
    }
    /// Collect the shared transcript/worker protocol; unsupported readers remain explicit.
    fn probe(
        &self,
        _target: Option<&str>,
        _request: &crate::agents::ProbeRequest,
        _timeout: Duration,
    ) -> Result<crate::agents::Probe, String> {
        Err("worker probe unavailable".into())
    }
    /// Read the local exact Codex lane and optionally bind its native process
    /// incarnation. Other collectors retain ordinary host transcript scope.
    fn probe_local_codex_lane(
        &self,
        _lane: &str,
        _pane: &str,
        request: &crate::agents::ProbeRequest,
        timeout: Duration,
        resume_program: Option<&str>,
    ) -> Result<(crate::agents::Probe, Option<u32>), String> {
        if resume_program.is_some() {
            return Err("protected local Codex resume proof unavailable".into());
        }
        self.probe(None, request, timeout)
            .map(|probe| (probe, None))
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
    fn protected_children(
        &self,
        program: &str,
        lane: &str,
        pane: &str,
        session: &str,
        deadline: Instant,
    ) -> Result<Option<usize>, String> {
        crate::lead::fleet_child_occupancy(program, lane, pane, session, deadline)
    }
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
    #[cfg(target_os = "linux")]
    #[implements("FR-057-AC-9", "FR-058-AC-2", "FR-058-AC-4")]
    fn probe_local_codex_lane(
        &self,
        lane: &str,
        pane: &str,
        request: &crate::agents::ProbeRequest,
        timeout: Duration,
        resume_program: Option<&str>,
    ) -> Result<(crate::agents::Probe, Option<u32>), String> {
        let start = Instant::now();
        let raw = self.read(
            None,
            &["agent-msg", "work", "--lead", lane, "snapshot"],
            timeout,
        )?;
        let snapshot =
            serde_json::from_str(&raw).map_err(|_| "invalid Codex recipient snapshot")?;
        let binding = codex_recipient_binding(&snapshot, lane, pane, request)
            .ok_or("Codex recipient snapshot does not match the live native lane")?;
        if let Some(program) = resume_program {
            crate::agents::lead_eval::verify_resume_attachment(Some(program), binding)?;
        }
        let probe = crate::agents::SystemHost::local()
            .with_timeout(timeout.saturating_sub(start.elapsed()))
            .probe_codex_recipient(binding, request)?;
        Ok((probe, Some(binding.process_id)))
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
            }) if is_not_a_git_repository(&stderr) => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }
}

#[cfg(target_os = "linux")]
fn codex_recipient_binding<'a>(
    snapshot: &'a relay_work_wire::Snapshot,
    lane: &str,
    pane: &str,
    request: &crate::agents::ProbeRequest,
) -> Option<&'a relay_work_wire::Binding> {
    let binding = &snapshot.binding;
    let [query] = request.sessions.as_slice() else {
        return None;
    };
    (snapshot.version == relay_work_wire::SNAPSHOT_VERSION
        && (0..=10_000)
            .contains(&crate::work_scope::now_ms().saturating_sub(snapshot.observed_at_ms))
        && binding.address.eq_ignore_ascii_case(lane)
        && lane
            .split_once(':')
            .is_some_and(|(host, _)| host.eq_ignore_ascii_case(&binding.machine))
        && binding.pane == pane
        && binding.session == query.session_id
        && binding.process_id != 0
        && binding.kind == "codex"
        && query.kind == crate::agents::HarnessKind::Codex)
        .then_some(binding)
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
    let status = build_status(text)?;
    builds_for(&status.rows, &status.ignored, lane, policy, now)
}

/// Decodes `ix-build status` through its source adapter; a violation names its rule.
#[implements("FR-034-AC-25", "FR-053-AC-1")]
fn build_status(text: &str) -> Result<crate::fleet::contract::ixbuild::Status, String> {
    crate::fleet::contract::ixbuild::status(text).map_err(|error| error.to_string())
}

#[implements("FR-058-AC-2", "FR-062-AC-2")]
fn observed_builds(
    status: &Result<crate::fleet::contract::ixbuild::Status, String>,
    lane: &str,
    policy: &Policy,
    fleet_now: u64,
    exact: bool,
) -> Result<Builds, String> {
    let status = status.as_ref().map_err(Clone::clone)?;
    let now = if exact {
        status
            .observed_at_ms
            .and_then(|at| u64::try_from(at / 1000).ok())
            .ok_or("ix-build status observation time unavailable")?
    } else {
        fleet_now
    };
    builds_for(&status.rows, &status.ignored, lane, policy, now)
}

/// Decode the local status sample whose provider timestamp authorizes explicit wake readback.
#[implements("FR-058-AC-5")]
pub(crate) fn parse_wake_builds(
    text: &str,
    lane: &str,
    policy: &Policy,
    now_ms: i64,
) -> Result<Builds, String> {
    let status = build_status(text)?;
    let observed_at_ms = status
        .observed_at_ms
        .ok_or("ix-build status observation time unavailable")?;
    if !(0..EXACT_BUILD_SOURCE_REFRESH_AGE_MS).contains(&now_ms.saturating_sub(observed_at_ms)) {
        return Err("ix-build status observation is stale or future".into());
    }
    let observed_at_ms = u64::try_from(observed_at_ms)
        .map_err(|_| "ix-build status observation time unavailable")?;
    let mut seen = BTreeSet::new();
    let duplicate_ids = status
        .rows
        .iter()
        .filter_map(|row| {
            let id = row.request.request_id.as_str();
            (!seen.insert(id)).then_some(id)
        })
        .collect();
    builds_for_source(
        &status.rows,
        &status.ignored,
        lane,
        policy,
        observed_at_ms / 1000,
        Some(ExactWakeSource {
            observed_at_ms,
            duplicate_ids,
        }),
    )
}

fn refresh_exact_build_status(
    host: &HostRead<'_>,
    status: Result<crate::fleet::contract::ixbuild::Status, String>,
    now_ms: i64,
) -> Result<crate::fleet::contract::ixbuild::Status, String> {
    let aging = status
        .as_ref()
        .ok()
        .and_then(|status| status.observed_at_ms)
        .is_some_and(|observed| {
            let age = now_ms.saturating_sub(observed);
            !(0..EXACT_BUILD_SOURCE_REFRESH_AGE_MS).contains(&age)
        });
    if !aging {
        return status;
    }

    // The first read runs beside the native probe. Refresh only when that work
    // made its timestamp unusable, using the remaining overall host deadline.
    host.read(&["ix-build", "status"])
        .and_then(|text| build_status(&text))
        .or(status)
}

#[implements("FR-034-AC-25", "FR-034-AC-39", "FR-053-AC-4", "FR-062-AC-2")]
fn builds_for(
    rows: &[AttributedRequest],
    diagnostics: &BTreeMap<String, usize>,
    lane: &str,
    policy: &Policy,
    now: u64,
) -> Result<Builds, String> {
    builds_for_source(rows, diagnostics, lane, policy, now, None)
}

struct ExactWakeSource<'a> {
    observed_at_ms: u64,
    duplicate_ids: BTreeSet<&'a str>,
}

#[implements(
    "FR-034-AC-25",
    "FR-034-AC-39",
    "FR-053-AC-4",
    "FR-058-AC-5",
    "FR-062-AC-2"
)]
fn builds_for_source(
    rows: &[AttributedRequest],
    diagnostics: &BTreeMap<String, usize>,
    lane: &str,
    policy: &Policy,
    now: u64,
    exact_wake: Option<ExactWakeSource<'_>>,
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
        if row.request.request_id.is_empty()
            || !identities.insert(row.request.request_id.clone())
            || exact_wake.as_ref().is_some_and(|source| {
                source
                    .duplicate_ids
                    .contains(row.request.request_id.as_str())
            })
        {
            return Err("missing or duplicate request identity".into());
        }
        if let Some(raw) = &row.unknown_code {
            *out.unknown_code.entry(raw.clone()).or_insert(0) += 1;
        }
        let trace = &row.request.trace;
        if exact_wake.as_ref().is_some_and(|source| {
            [
                trace.queued_at_ms.or(row.request.enqueued_at_ms),
                trace.admitted_at_ms,
                trace.running_at_ms,
                trace.finished_at_ms.or(row.request.ended_at_ms),
            ]
            .into_iter()
            .flatten()
            .any(|time| time > source.observed_at_ms)
        }) {
            return Err("build lifecycle time is later than the exact provider observation".into());
        }
        // Aggregate counters accept suffix matches. Ticket duties need exact
        // lane, explicit configured alias, or an exact host and tab label.
        let exact = configured.is_some()
            || owner.lane_address.is_some()
            || lane
                .split_once(':')
                .is_some_and(|(_, workspace_tab)| owner.label.eq_ignore_ascii_case(workspace_tab))
            || lane
                .rsplit_once(':')
                .is_some_and(|(_, tab)| owner.label.eq_ignore_ascii_case(tab));
        if exact && let Some(mut build) = crate::lead::sources::Build::from_request(row, now) {
            let verified_owner = configured.is_some() || owner.lane_address.is_some();
            build.retain_exact_request_attribution(lane, verified_owner);
            out.tickets.push(build);
        }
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
#[implements("FR-034-AC-44", "FR-058-AC-2", "FR-058-AC-5", "FR-062-AC-2")]
fn with_build_clients(
    builds: Result<Builds, String>,
    clients: &Result<BTreeMap<String, u32>, String>,
    tab_id: &str,
    exact_lane: bool,
) -> Result<Builds, String> {
    let observed_client_count = clients
        .as_ref()
        .ok()
        .map(|map| map.get(tab_id).copied().unwrap_or(0));
    let count = observed_client_count.unwrap_or_default();
    match builds {
        Ok(mut builds) => {
            builds.processes = count;
            builds.observed_client_count = observed_client_count;
            Ok(builds)
        }
        Err(_) if count > 0 && !exact_lane => Ok(Builds {
            processes: count,
            observed_client_count,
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

fn comments_for_sample(
    policy: &Policy,
    read_linear: bool,
    fetch: impl FnOnce(&Policy) -> BTreeMap<String, Observation<Option<u64>>>,
) -> BTreeMap<String, Observation<Option<u64>>> {
    if read_linear {
        fetch(policy)
    } else {
        BTreeMap::new()
    }
}

/// Collect current observations regardless of relay registration lease age.
#[implements("FR-034-AC-24", "FR-034-AC-25", "FR-034-AC-27", "FR-034-AC-28")]
pub fn collect(config: &FleetConfig, report: &FleetReport) -> BTreeMap<String, Input> {
    collect_activity(config, report, None, true)
}

/// Collect host activity without querying Linear; configured Linear signals remain unknown.
#[implements("FR-058-AC-2", "FR-062-AC-3")]
pub(crate) fn collect_cached(
    config: &FleetConfig,
    report: &FleetReport,
) -> BTreeMap<String, Input> {
    collect_activity(config, report, None, false)
}

#[implements("FR-058-AC-2", "FR-058-AC-4")]
pub(in crate::fleet) fn collect_exact_lane(
    config: &FleetConfig,
    report: &FleetReport,
    lane: &str,
) -> BTreeMap<String, Input> {
    collect_activity(config, report, Some(lane), true)
}

fn collect_activity(
    config: &FleetConfig,
    report: &FleetReport,
    exact_lane: Option<&str>,
    read_linear_comments: bool,
) -> BTreeMap<String, Input> {
    if config.hosts.is_empty()
        && config.activity.hosts.is_empty()
        && config.activity.linear_users.is_empty()
        && report.rows.is_empty()
    {
        return BTreeMap::new();
    }
    let hosts = config
        .hosts
        .iter()
        .map(|host| host.to_lowercase())
        .chain(config.activity.hosts.keys().map(|host| host.to_lowercase()))
        .chain(report.rows.iter().map(|row| row.host.to_lowercase()))
        .filter(|host| {
            exact_lane.is_none_or(|lane| {
                lane.split_once(':')
                    .is_some_and(|(label, _)| label.eq_ignore_ascii_case(host))
            })
        })
        .collect::<BTreeSet<_>>();
    let deadline = Instant::now() + config.host_timeout;
    let (comment_tx, comment_rx) = std::sync::mpsc::channel();
    let policy = config.activity.clone();
    std::thread::spawn(move || {
        let _ = comment_tx.send(comments_for_sample(&policy, read_linear_comments, reports));
    });
    let (tx, rx) = std::sync::mpsc::channel();
    for host in &hosts {
        let (mut config, mut report, tx, host) =
            (config.clone(), report.clone(), tx.clone(), host.clone());
        let exact_lane = exact_lane.map(str::to_owned);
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
            let inputs = collect_for(
                &reader,
                &config,
                &report,
                &BTreeMap::new(),
                exact_lane.as_deref(),
            );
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
        if exact_lane.is_none_or(|lane| lane.eq_ignore_ascii_case(&row.lane))
            && !completed.contains(&row.host.to_lowercase())
        {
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
    "FR-053-AC-1",
    "FR-057-AC-9"
)]
fn collect_for(
    reader: &dyn Reader,
    config: &FleetConfig,
    report: &FleetReport,
    comments: &BTreeMap<String, Observation<Option<u64>>>,
    exact_lane: Option<&str>,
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
            .filter(|lane| exact_lane.is_none_or(|exact| exact.eq_ignore_ascii_case(lane)))
            .collect::<BTreeSet<_>>();
        let Some(target) = targets.get(&host) else {
            for lane in lanes {
                let input = Input {
                    host_probe: Observation::unknown(format!(
                        "no configured access for host {host}"
                    )),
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
                    .and_then(|text| build_status(&text))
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
                            workers: Observation::unknown(format!(
                                "worker session topology unavailable: {error}"
                            )),
                            builds: result(observed_builds(
                                &status,
                                &lane,
                                policy,
                                now,
                                exact_lane.is_some(),
                            )),
                            builds_observed_at_ms: status
                                .as_ref()
                                .ok()
                                .and_then(|sample| sample.observed_at_ms),
                            unattributed_builds: Observation::unknown(
                                "host_lane_topology_unavailable",
                            ),
                            ..Input::default()
                        };
                        inputs.insert(lane, input);
                    }
                }
                Ok((agents, tabs, workspaces)) => {
                    let agent_lanes: Vec<_> = agents
                        .iter()
                        .map(|agent| {
                            let tab = tabs.iter().find(|tab| {
                                tab.tab_id == agent.tab_id && tab.workspace_id == agent.workspace_id
                            })?;
                            let workspace = workspaces
                                .iter()
                                .find(|workspace| workspace.workspace_id == agent.workspace_id)?;
                            Some(
                                format!("{}:{}:{}", host, workspace.label, tab.label)
                                    .to_lowercase(),
                            )
                        })
                        .collect();
                    let mut host_lanes = lanes.clone();
                    host_lanes.extend(agent_lanes.iter().flatten().cloned());
                    let selected_agents = || {
                        agents.iter().zip(&agent_lanes).filter(|(_, lane)| {
                            exact_lane.is_none_or(|exact| {
                                lane.as_deref()
                                    .is_some_and(|lane| lane.eq_ignore_ascii_case(exact))
                            })
                        })
                    };
                    let exact_agent = exact_lane.and_then(|exact| {
                        let mut matching_rows = report
                            .rows
                            .iter()
                            .filter(|row| row.lane.eq_ignore_ascii_case(exact));
                        let session = matching_rows.next()?.session_id.as_deref()?;
                        let mut selected = selected_agents();
                        let (agent, _) = selected.next()?;
                        if matching_rows.next().is_some()
                            || selected.next().is_some()
                            || (agent.agent == "codex" && agent.has_non_native_session_report())
                        {
                            return None;
                        }
                        let reported = agents
                            .iter()
                            .filter(|a| a.session_id() == Some(session))
                            .count();
                        match agent.session_id() {
                            Some(attached) if attached == session && reported == 1 => {
                                Some((agent, session))
                            }
                            None if read.target.is_none()
                                && config.program.is_some()
                                && agent.agent == "codex"
                                && reported == 0 =>
                            {
                                Some((agent, session))
                            }
                            _ => None,
                        }
                    });
                    let request = crate::agents::ProbeRequest {
                        worker_record_limit_bytes: policy.worker_record_limit_bytes,
                        sessions: selected_agents()
                            .take(128)
                            .filter_map(|(agent, _)| {
                                let session = if exact_lane.is_some() {
                                    exact_agent
                                        .filter(|(selected, _)| std::ptr::eq(*selected, agent))?
                                        .1
                                } else {
                                    agent.session_id()?
                                };
                                let kind = match agent.agent.as_str() {
                                    "codex" => crate::agents::HarnessKind::Codex,
                                    "claude" => crate::agents::HarnessKind::Claude,
                                    _ => return None,
                                };
                                Some(crate::agents::SessionQuery {
                                    kind,
                                    session_id: session.to_owned(),
                                })
                            })
                            .collect(),
                        cwds: Vec::new(),
                    };
                    // The build status read runs while the worker probe waits.
                    let timeout = read.deadline.saturating_duration_since(Instant::now());
                    let (probe, process_id) = if exact_lane.is_some() && request.sessions.is_empty()
                    {
                        (
                            Err("selected lane lacks a unique scoped native session".into()),
                            None,
                        )
                    } else if let (Some(lane), None, Some((agent, _))) =
                        (exact_lane, read.target, exact_agent)
                        && agent.agent == "codex"
                    {
                        match reader.probe_local_codex_lane(
                            lane,
                            &agent.pane_id,
                            &request,
                            timeout,
                            config
                                .program
                                .as_deref()
                                .filter(|_| agent.session_id().is_none()),
                        ) {
                            Ok((probe, process_id)) => (Ok(probe), process_id),
                            Err(reason) => (Err(reason), None),
                        }
                    } else {
                        (reader.probe(read.target, &request, timeout), None)
                    };
                    let status = status_task
                        .join()
                        .unwrap_or_else(|_| Err("build reader panicked".into()));
                    let status = if exact_lane.is_some() {
                        refresh_exact_build_status(&read, status, crate::work_scope::now_ms())
                    } else {
                        status
                    };
                    let clients = clients_task
                        .join()
                        .unwrap_or_else(|_| Err("build client reader panicked".into()));
                    let unattributed_builds =
                        result(status.as_ref().map_err(Clone::clone).and_then(|sample| {
                            unattributed_build_owners(&sample.rows, &host, &host_lanes, policy)
                        }));
                    let mut lane_panes = BTreeMap::<String, BTreeSet<String>>::new();
                    let mut discovered = BTreeSet::new();
                    let mut branches = Vec::new();
                    for (agent, lane) in selected_agents().take(256) {
                        let Some(lane) = lane.clone() else {
                            continue;
                        };
                        let relay_session_id = report
                            .rows
                            .iter()
                            .find(|row| row.lane.eq_ignore_ascii_case(&lane))
                            .and_then(|row| row.session_id.as_deref());
                        let session = agent.session_id().or_else(|| {
                            exact_agent
                                .filter(|(selected, _)| {
                                    std::ptr::eq(*selected, agent)
                                        && probe.is_ok()
                                        && process_id.is_some()
                                })
                                .map(|(_, session)| session)
                        });
                        let mut input = Input {
                        native: probe.as_ref().ok().and_then(|probe| {
                                let session = session?;
                            if Some(session) != relay_session_id ||
                                    (agent.session_id().is_some() &&
                                        agents.iter().filter(|a| a.session_id() == Some(session)).count() != 1) {
                                return None;
                            }
                            crate::lead::native::Stamp::capture(probe, session, &agent.pane_id, &agent.agent)
                                .map(|stamp| stamp.with_process_id(process_id))
                        }),
                        pane_live: true,
                        unattributed_builds: unattributed_builds.clone(),
                        host_probe: host_probe.clone(),
                        turn: probe
                            .as_ref()
                            .map_err(Clone::clone)
                            .map(|probe| {
                                Observation::known(crate::fleet::evidence::TurnFacts::from_probe(
                                    probe,
                                    session,
                                    relay_session_id,
                                ))
                            })
                            .unwrap_or_else(Observation::unknown),
                        workers: probe
                            .as_ref()
                            .map_err(Clone::clone)
                            .and_then(|probe| {
                                session.and_then(|session| probe.sessions.get(session))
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
                                    .ok_or_else(|| format!("lane session workers unavailable: session={session:?}; requested_sessions={}; returned_sessions={}", request.sessions.len(), probe.sessions.len()))
                            })
                            .unwrap_or_else(Observation::unknown),
                        worker_partial: probe
                            .as_ref()
                            .ok()
                            .and_then(|probe| {
                                session.and_then(|id| probe.sessions.get(id))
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
                                observed_builds(&status, &lane, policy, now, exact_lane.is_some()),
                            &clients,
                            &agent.tab_id,
                            exact_lane.is_some(),
                        )),
                            builds_observed_at_ms: status.as_ref().ok().and_then(|sample| sample.observed_at_ms),
                        last_report: comments.get(&lane).cloned().unwrap_or_else(|| {
                            if policy.linear_users.keys().any(|key| key.eq_ignore_ascii_case(&lane)) {
                                Observation::unknown("configured Linear lookup did not return before the collection deadline")
                            } else {
                                Observation { value: None, unknown: None }
                            }
                        }),
                        ..Input::default()
                    };
                        if read.target.is_none()
                            && agent.agent == "codex"
                            && let Some(program) = config.program.as_deref()
                            && let Some(session) =
                                session.filter(|session| Some(*session) == relay_session_id)
                        {
                            input.protected_children =
                                protected_child_observation(reader.protected_children(
                                    program,
                                    &lane,
                                    &agent.pane_id,
                                    session,
                                    deadline,
                                ));
                        }
                        branches.push((lane.clone(), agent.cwd.clone()));
                        let panes = lane_panes.entry(lane.clone()).or_default();
                        panes.insert(agent.pane_id.clone());
                        if !discovered.insert(lane.clone()) {
                            input.turn = Observation::unknown(format!(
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
                            turn: Observation::unknown("no live pane for registered lane"),
                            builds: result(observed_builds(
                                &status,
                                lane,
                                policy,
                                now,
                                exact_lane.is_some(),
                            )),
                            builds_observed_at_ms: status
                                .as_ref()
                                .ok()
                                .and_then(|sample| sample.observed_at_ms),
                            ..Input::default()
                        };
                        inputs.insert(lane.clone(), input);
                    }
                    // Optional branch lookups run after every lane has its core evidence.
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
/// Attach observations to all lanes, retaining stale registry and interim warnings.
#[implements(
    "FR-034-AC-25",
    "FR-034-AC-27",
    "FR-034-AC-29",
    "FR-034-AC-43",
    "FR-034-AC-47"
)]
pub fn enrich(report: &mut FleetReport, config: &FleetConfig, mut inputs: BTreeMap<String, Input>) {
    let now = u64::try_from(report.run_ms / 1000).unwrap_or(0);
    let run_ms = report.run_ms;
    let mut unregistered = BTreeSet::new();
    // A lane outside the program scope is never evaluated, whatever a host probe finds.
    if let Some(scope) = &config.scope_lanes {
        inputs.retain(|lane, _| scope.iter().any(|s| s.eq_ignore_ascii_case(lane)));
    }
    // A scope lane the registry lacks stays DEAD(not_registered) unless a live pane was found.
    inputs.retain(|lane, input| {
        input.pane_live
            || !report.rows.iter().any(|row| {
                row.lane.eq_ignore_ascii_case(lane)
                    && row.reason.as_deref() == Some("not_registered")
            })
    });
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
                observed: None,
                scope: None,
                pause: None,
                thresholds_defaulted: true,
                evidence_complete: true,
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
        let mut activity = Activity::from_sources(input);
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
        report.defects.push(super::super::Defect::for_lane(
            super::super::DefectKind::UnreadableSource,
            "fleet.activity",
            &host,
            &lane,
            problem,
            report.run_ms,
        ));
        report.evidence_complete = false;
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
                evidence_complete: true,
            });
        host.lanes += 1;
        if row.class == ClassKind::Working {
            host.working += 1;
        } else {
            host.not_working += 1;
        }
    }
    report.hosts = hosts.into_values().collect();
    report.settle_evidence();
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
                report.notices.push(super::super::Defect::for_lane(
                    super::super::DefectKind::ClosedPaneHistory,
                    "turn_state",
                    &row.host,
                    &row.lane,
                    "closed-pane history is classified as DEAD",
                    report.run_ms,
                ));
                continue;
            }
            _ => continue,
        };
        report.defects.push(super::super::Defect::for_lane(
            kind,
            source,
            &row.host,
            &row.lane,
            format!(
                "rule={} age_secs={}",
                row.reason.as_deref().unwrap_or("unknown"),
                row.state_age_secs
                    .map_or_else(|| "unknown".into(), |age| age.to_string())
            ),
            report.run_ms,
        ));
    }
    report.defects.sort();
    report.notices.sort();
    report.settle_evidence();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::contract::Fact;
    use ix_trace_rs::trace;
    use serde::Deserialize;
    use serde_json::json;

    #[test]
    #[trace("FR-057-AC-30")]
    fn fleet_report_exposes_each_protected_journal_failure_as_unknown_occupancy() {
        for reason in [
            "protected child journal coverage is missing",
            "protected child journal has an unresolved native operation",
            "protected child journal contains conflicting evidence",
            "protected child journal version 73 is unsupported",
        ] {
            let activity = Activity::from_sources(Input {
                protected_children: protected_child_observation(Err(reason.into())),
                workers: Observation::known(Vec::new()),
                builds: Observation::known(Builds::default()),
                ..Input::default()
            });
            assert!(!activity.sources.complete());
            assert_eq!(
                activity.sources.protected_children.as_ref().unwrap().value,
                None
            );
            assert_eq!(activity.diagnostics["protected child journal"], [reason]);
            assert!(
                activity
                    .required_failures(ClassKind::Unknown)
                    .contains(&("protected child journal", reason))
            );
        }
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-3")]
    fn observer_comment_sample_never_calls_the_linear_reader() {
        let mut policy = Policy::default();
        policy
            .linear_users
            .insert("host:swm:worker".into(), "lane-author".into());
        let called = std::sync::atomic::AtomicBool::new(false);
        let comments = comments_for_sample(&policy, false, |_| {
            called.store(true, std::sync::atomic::Ordering::SeqCst);
            BTreeMap::new()
        });
        assert!(!called.load(std::sync::atomic::Ordering::SeqCst));
        assert!(comments.is_empty());
    }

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

    struct BuildStatusRefreshReader {
        status: String,
        fail: bool,
        reads: std::sync::Mutex<usize>,
    }

    impl Reader for BuildStatusRefreshReader {
        fn read(&self, _: Option<&str>, argv: &[&str], _: Duration) -> Result<String, String> {
            assert_eq!(argv, ["ix-build", "status"]);
            *self.reads.lock().unwrap() += 1;
            if self.fail {
                return Err("fixture refresh unavailable".into());
            }
            Ok(self.status.clone())
        }
    }

    #[test]
    #[trace("FR-058-AC-2", "FR-062-AC-2")]
    fn exact_lane_refreshes_build_status_aging_during_native_probe() {
        let reader = BuildStatusRefreshReader {
            status: r#"{"observed_at_ms":109000,"requests":[]}"#.into(),
            fail: false,
            reads: std::sync::Mutex::new(0),
        };
        let host = HostRead {
            reader: &reader,
            target: None,
            deadline: Instant::now() + Duration::from_secs(1),
        };
        let before_probe = build_status(r#"{"observed_at_ms":101000,"requests":[]}"#);
        let fresh = refresh_exact_build_status(&host, before_probe, 109000).unwrap();
        assert_eq!(fresh.observed_at_ms, Some(109000));
        assert_eq!(*reader.reads.lock().unwrap(), 1);

        let missing_clock = build_status(r#"{"requests":[]}"#);
        let unchanged = refresh_exact_build_status(&host, missing_clock, 109000).unwrap();
        assert_eq!(unchanged.observed_at_ms, None);
        assert_eq!(*reader.reads.lock().unwrap(), 1);

        let unavailable = BuildStatusRefreshReader {
            status: String::new(),
            fail: true,
            reads: std::sync::Mutex::new(0),
        };
        let host = HostRead {
            reader: &unavailable,
            target: None,
            deadline: Instant::now() + Duration::from_secs(1),
        };
        let aging = build_status(r#"{"observed_at_ms":101000,"requests":[]}"#);
        let retained = refresh_exact_build_status(&host, aging, 109000).unwrap();
        assert_eq!(retained.observed_at_ms, Some(101000));
        assert_eq!(*unavailable.reads.lock().unwrap(), 1);
    }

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
        let builds = with_build_clients(by_owner, &clients, "w1F:t29", false).unwrap();
        assert_eq!(builds.processes, 1);
        assert_eq!(
            with_build_clients(Ok(Builds::default()), &clients, "w1F:t2A", false)
                .unwrap()
                .processes,
            0
        );
        // An unreadable `ix-build status` is still a known build when a client is live.
        let unreadable = Err("ssh_timeout".to_owned());
        assert_eq!(
            with_build_clients(unreadable.clone(), &clients, "w1F:t29", false)
                .unwrap()
                .processes,
            1
        );
        assert!(with_build_clients(unreadable, &clients, "w1F:t29", true).is_err());
        assert!(with_build_clients(Err("ssh_timeout".into()), &clients, "w1F:t2A", true).is_err());
        // An unreadable process list leaves owner attribution unchanged.
        let failed: Result<BTreeMap<String, u32>, String> = Err("ps failed".to_owned());
        let owned = Builds {
            running: 1,
            ..Builds::default()
        };
        assert_eq!(
            with_build_clients(Ok(owned.clone()), &failed, "w1F:t29", false).unwrap(),
            owned
        );
    }

    #[test]
    #[trace("FR-058-AC-5")]
    fn exact_lane_keeps_owner_facts_but_cannot_prove_zero_clients_when_ps_fails() {
        struct ClientReader(Result<String, String>);
        impl Reader for ClientReader {
            fn read(&self, _: Option<&str>, argv: &[&str], _: Duration) -> Result<String, String> {
                if argv == ["ps", "axww", "-o", "pid=,command="] {
                    return Ok("123 ix-build run -- cargo test".into());
                }
                assert_eq!(argv, ["ps", "eww", "-o", "pid=,command=", "-p", "123"]);
                self.0.clone()
            }
        }
        let owned = || Builds {
            running: 1,
            ..Builds::default()
        };
        let collect = |environment| {
            let host = HostRead {
                reader: &ClientReader(environment),
                target: None,
                deadline: Instant::now() + Duration::from_secs(1),
            };
            with_build_clients(Ok(owned()), &read_build_clients(&host), "w1F:t29", true).unwrap()
        };
        let missed = collect(Err("foreground client lookup failed".into()));
        let known = collect(Ok(
            "123 ix-build run -- cargo test HERDR_TAB_ID=w1F:t2A".into()
        ));
        assert_eq!(missed.running, 1);
        assert_eq!(missed.observed_client_count, None);
        assert_eq!(known.observed_client_count, Some(0));
        assert_eq!(
            serde_json::to_value(&missed).unwrap(),
            serde_json::to_value(&known).unwrap()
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
            open_prs_observed_ms: None,
            schema_version: crate::fleet::SCHEMA_VERSION,
            evidence_complete: false,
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
                observed: None,
                scope: None,
                pause: None,
                thresholds_defaulted: false,
                evidence_complete: true,
                schema_version: crate::fleet::SCHEMA_VERSION,
                activity: None,
            }],
            defects: vec![crate::fleet::Defect::for_lane(
                crate::fleet::DefectKind::UnknownLane,
                "lane_state",
                "host",
                "host:team:lane",
                "relay-only unknown",
                1_000,
            )],
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        }
    }

    #[test]
    #[trace("FR-034-AC-17", "FR-034-AC-38")]
    fn final_enriched_idle_and_contradiction_drive_defects_and_completeness() {
        let mut idle = state_report(ClassKind::Idle, Some("turn_closed_no_running_tasks"));
        enrich(&mut idle, &FleetConfig::default(), BTreeMap::new());
        assert!(idle.evidence_complete);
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
        assert!(!contradiction.evidence_complete);
        assert!(contradiction.defects.iter().any(|defect| {
            defect.kind == crate::fleet::DefectKind::Contradiction
                && defect.lane.as_deref() == Some("host:team:lane")
        }));
    }

    #[test]
    #[trace("FR-034-AC-48")]
    fn an_idle_row_carries_the_idle_proof_and_any_unknown_fact_gives_none() {
        let idle_input = || Input {
            turn: Observation::known(crate::fleet::evidence::TurnFacts {
                session_id: Fact::known("native-session".into(), 10_000),
                turn_open: Fact::known(false, 10_000),
                turn_started_at: Fact::known(Some(4_000), 10_000),
                turn_ended_at: Fact::known(Some(5_000), 10_000),
                last_record_at: Fact::known(Some(5_000), 10_000),
                open_tool_calls: Fact::known(Vec::new(), 10_000),
                live_children: Fact::known(Vec::new(), 10_000),
            }),
            workers: Observation::known(Vec::new()),
            builds: Observation::known(super::super::Builds::default()),
            ..Input::default()
        };
        let proof = |class: ClassKind, input: Input| {
            let mut report = state_report(class, None);
            report.run_ms = 10_000_000;
            enrich(
                &mut report,
                &FleetConfig::default(),
                BTreeMap::from([("host:team:lane".to_owned(), input)]),
            );
            report.rows[0].activity.as_ref().unwrap().idle.clone()
        };
        assert!(proof(ClassKind::Idle, idle_input()).is_some());
        assert!(
            proof(ClassKind::Working, idle_input()).is_none(),
            "only IDLE rows carry it"
        );
        let mut turn = idle_input();
        turn.turn = Observation::unknown("turn unreadable");
        assert!(proof(ClassKind::Idle, turn).is_none());
        let mut workers = idle_input();
        workers.workers = Observation::unknown("worker probe failed");
        assert!(proof(ClassKind::Idle, workers).is_none());
        let mut builds = idle_input();
        builds.builds = Observation::unknown("ix-build status unreadable");
        assert!(proof(ClassKind::Idle, builds).is_none());
    }

    #[test]
    #[trace("FR-034-AC-48")]
    fn a_finished_claude_subagent_without_a_timestamp_does_not_stop_the_idle_proof() {
        use crate::agents::{CLAUDE_METADATA_NO_TIMESTAMP, WorkerState};
        let input = |worker: crate::agents::WorkerObservation| Input {
            turn: Observation::known(crate::fleet::evidence::TurnFacts {
                session_id: Fact::known("native-session".into(), 10_000),
                turn_open: Fact::known(false, 10_000),
                turn_started_at: Fact::known(Some(4_000), 10_000),
                turn_ended_at: Fact::known(Some(5_000), 10_000),
                last_record_at: Fact::known(Some(5_000), 10_000),
                open_tool_calls: Fact::known(Vec::new(), 10_000),
                live_children: Fact::known(Vec::new(), 10_000),
            }),
            workers: Observation::known(vec![worker]),
            builds: Observation::known(super::super::Builds::default()),
            ..Input::default()
        };
        let finished = |reason: Option<&str>, state: WorkerState| {
            let mut worker = replay_child(1, "parent");
            worker.state = state;
            worker.last_activity_at = Some(4_500);
            worker.state_changed_at = None;
            worker.timestamp_unavailable_reason = reason.map(str::to_owned);
            worker
        };
        let proved = |worker| crate::fleet::activity::idle_proof(&input(worker), 10_000_000, 1800);
        for state in [WorkerState::Completed, WorkerState::Stopped] {
            assert!(
                proved(finished(Some(CLAUDE_METADATA_NO_TIMESTAMP), state)).is_some(),
                "{state:?}"
            );
        }
        assert!(
            proved(finished(None, WorkerState::Completed)).is_none(),
            "a missing time with no stated reason stays unknown"
        );
        assert!(
            proved(finished(
                Some(CLAUDE_METADATA_NO_TIMESTAMP),
                WorkerState::Unknown
            ))
            .is_none(),
            "only a finished worker gets this"
        );
        let mut running = finished(Some(CLAUDE_METADATA_NO_TIMESTAMP), WorkerState::Running);
        running.last_activity_at = Some(4_500);
        assert!(proved(running).is_none());
    }

    #[test]
    #[trace("FR-034-AC-28")]
    fn a_warning_before_gits_message_still_says_no_repository() {
        let git = "fatal: not a git repository (or any of the parent directories): .git";
        let warning = "** WARNING: connection is not using a post-quantum key exchange algorithm.";
        assert!(is_not_a_git_repository(git));
        assert!(is_not_a_git_repository(&format!("{warning}\n{git}")));
        assert!(is_not_a_git_repository(
            "fatal: not a git repository (or any parent up to mount point /home)\nStopping at filesystem boundary"
        ));
        assert!(!is_not_a_git_repository(&format!(
            "{warning}\nfatal: unsafe repository"
        )));
    }

    #[derive(Deserialize)]
    struct ReplayCase {
        name: String,
        lane: String,
        rollout: String,
        ixbuild: String,
        relay: String,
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
                builds: Observation::known(builds),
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
                turn: turn.value().cloned().map_or_else(
                    || crate::fleet::activity::Observation::unknown("session_unbound"),
                    crate::fleet::activity::Observation::known,
                ),
                workers: crate::fleet::activity::Observation::known(children),
                builds: crate::fleet::activity::Observation::known(builds),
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
        let rows = build_status(&requests.to_string()).unwrap().rows;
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
        status_started: (Mutex<bool>, std::sync::Condvar),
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
            self.inner.read(target, argv, timeout)
        }
        fn probe(
            &self,
            target: Option<&str>,
            request: &crate::agents::ProbeRequest,
            timeout: Duration,
        ) -> Result<crate::agents::Probe, String> {
            let mut probe = self.inner.probe(target, request, timeout)?;
            for session in probe.sessions.values_mut() {
                session.lifecycle_availability.missing("collection_timeout");
            }
            Ok(probe)
        }
    }

    #[test]
    #[trace("FR-034-AC-25", "FR-034-AC-27")]
    fn build_status_starts_before_topology_and_worker_timeouts_stay_partial() {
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
            open_prs_observed_ms: None,
            schema_version: 3,
            evidence_complete: true,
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
            status_started: (Mutex::new(false), std::sync::Condvar::new()),
        };
        let inputs = collect_for(&reader, &config, &report, &BTreeMap::new(), None);
        assert_eq!(inputs.len(), 4);
        for input in inputs.values() {
            assert!(input.workers.unknown.is_none(), "{:?}", input.workers);
            assert_eq!(input.worker_partial, ["collection_timeout"]);
        }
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
            open_prs_observed_ms: None,
            schema_version: 3,
            evidence_complete: true,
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
        let inputs = collect_for(&reader, &config, &report, &BTreeMap::new(), None);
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
        let inputs = collect_for(&reader, &config, &report, &BTreeMap::new(), None);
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
        assert!(!exceeded.evidence_complete);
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
        let inputs = collect_for(&reader, &config, &report, &BTreeMap::new(), None);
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

    struct ExactFixture {
        inner: Fixture,
        home: std::path::PathBuf,
        duplicate: bool,
        missing_session: bool,
        resume_verified: bool,
        observed_at_ms: Option<u64>,
        queried: Mutex<Vec<String>>,
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[trace("FR-057-AC-9", "FR-058-AC-2", "FR-058-AC-4")]
    fn exact_watch_matches_the_verified_recipient_to_unique_herdr_topology() {
        let lane = "host-a:team:lane-2";
        let mut snapshot = relay_work_wire::Snapshot {
            version: relay_work_wire::SNAPSHOT_VERSION,
            observed_at_ms: crate::work_scope::now_ms(),
            binding: relay_work_wire::Binding {
                machine: "host-a".into(),
                pane: "p2".into(),
                session: "s2".into(),
                process_id: 23,
                kind: "codex".into(),
                address: lane.into(),
            },
            scope: None,
            paused: None,
            assignments: Vec::new(),
        };
        let request = crate::agents::ProbeRequest {
            sessions: vec![crate::agents::SessionQuery {
                kind: crate::agents::HarnessKind::Codex,
                session_id: "s2".into(),
            }],
            ..Default::default()
        };
        assert_eq!(
            codex_recipient_binding(&snapshot, lane, "p2", &request),
            Some(&snapshot.binding)
        );
        assert!(codex_recipient_binding(&snapshot, lane, "p3", &request).is_none());
        assert!(codex_recipient_binding(&snapshot, "host-a:team:other", "p2", &request).is_none());
        snapshot.binding.session = "replacement".into();
        assert!(codex_recipient_binding(&snapshot, lane, "p2", &request).is_none());
        snapshot.binding.session = "s2".into();
        snapshot.observed_at_ms -= 10_001;
        assert!(codex_recipient_binding(&snapshot, lane, "p2", &request).is_none());
    }

    impl Reader for ExactFixture {
        fn probe_local_codex_lane(
            &self,
            lane: &str,
            pane: &str,
            request: &crate::agents::ProbeRequest,
            timeout: Duration,
            resume_program: Option<&str>,
        ) -> Result<(crate::agents::Probe, Option<u32>), String> {
            self.queried.lock().unwrap().push(format!("{lane}/{pane}"));
            if let Some(program) = resume_program {
                assert_eq!(program, "AIDLC");
                if !self.resume_verified {
                    return Err("native resume completion is not verified".into());
                }
                self.queried
                    .lock()
                    .unwrap()
                    .push("protected resume verified".into());
            }
            self.probe(None, request, timeout)
                .map(|probe| (probe, Some(23)))
        }

        fn read(
            &self,
            target: Option<&str>,
            argv: &[&str],
            timeout: Duration,
        ) -> Result<String, String> {
            if argv == ["ix-build", "status"] {
                return Ok(serde_json::json!({"observed_at_ms":self.observed_at_ms,"requests":[
                    {"owner":"host-a:team:lane-2","ticket":"SWM-1443","request_id":"selected",
                        "lifecycle_state":"running","queued_at_ms":120_100,"running_at_ms":120_200},
                    {"owner":"host-a:team:lane-3","ticket":"SWM-1442","request_id":"other",
                        "lifecycle_state":"running","queued_at_ms":120_100,"running_at_ms":120_200}
                ]}).to_string());
            }
            let text = self.inner.read(target, argv, timeout)?;
            if argv != ["herdr", "agent", "list"] {
                return Ok(text);
            }
            let mut topology: serde_json::Value = serde_json::from_str(&text).unwrap();
            for (index, agent) in topology["result"]["agents"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .enumerate()
            {
                agent["cwd"] = serde_json::json!(format!("/work/repo-{}", index + 1));
            }
            if self.duplicate {
                topology["result"]["agents"][2]["agent_session"]["value"] = serde_json::json!("s2");
            }
            if self.missing_session {
                topology["result"]["agents"][1]["agent_session"] = serde_json::Value::Null;
            }
            Ok(topology.to_string())
        }

        fn probe(
            &self,
            _: Option<&str>,
            request: &crate::agents::ProbeRequest,
            _: Duration,
        ) -> Result<crate::agents::Probe, String> {
            self.queried.lock().unwrap().extend(
                request
                    .sessions
                    .iter()
                    .map(|query| query.session_id.clone()),
            );
            crate::agents::collect_probe(&self.home, request).map_err(|error| error.to_string())
        }
    }

    #[test]
    #[trace(
        "FR-058-AC-2",
        "FR-058-AC-4",
        "FR-058-AC-5",
        "FR-057-AC-9",
        "FR-062-AC-2"
    )]
    fn exact_watch_probes_one_verified_root_and_retains_its_child_and_producer_clock() {
        let dir = tempfile::tempdir().unwrap();
        let transcripts = dir.path().join(".codex/sessions");
        std::fs::create_dir_all(&transcripts).unwrap();
        std::fs::write(transcripts.join("root.jsonl"), concat!(
            r#"{"timestamp":"2026-10-18T10:00:00Z","type":"session_meta","payload":{"id":"s2","source":"cli"}}"#, "\n",
            r#"{"timestamp":"2026-10-18T10:00:01Z","type":"event_msg","payload":{"type":"task_started","turn_id":"t"}}"#, "\n",
        )).unwrap();
        std::fs::write(transcripts.join("child.jsonl"), concat!(
            r#"{"timestamp":"2026-10-18T10:00:00Z","type":"session_meta","payload":{"id":"child-s2","parent_thread_id":"s2","source":{"subagent":{"thread_spawn":{"parent_thread_id":"s2","depth":1}}}}}"#, "\n",
            r#"{"timestamp":"2026-10-18T10:00:01Z","type":"event_msg","payload":{"type":"task_started","turn_id":"child-turn"}}"#, "\n",
        )).unwrap();
        let lane = "host-a:team:lane-2";
        let mut config = FleetConfig {
            hosts: vec!["host-a".into()],
            scope_lanes: Some(vec![lane.into()]),
            activity: Policy {
                hosts: BTreeMap::from([("host-a".into(), "ssh-a".into())]),
                ..Default::default()
            },
            ..Default::default()
        };
        let mut reader = ExactFixture {
            inner: Fixture(Mutex::new(Vec::new())),
            home: dir.path().to_owned(),
            duplicate: false,
            missing_session: false,
            resume_verified: false,
            observed_at_ms: Some(120_750),
            queried: Mutex::new(Vec::new()),
        };
        let mut report = FleetReport {
            open_prs_observed_ms: None,
            schema_version: 3,
            evidence_complete: true,
            run_ms: 100_000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let ordinary = collect_for(&reader, &config, &report, &BTreeMap::new(), None);
        assert_eq!(*reader.queried.get_mut().unwrap(), ["s1", "s2", "s3", "s4"]);
        assert_eq!(ordinary.len(), 4);
        assert!(
            ordinary[lane]
                .builds
                .value
                .as_ref()
                .unwrap()
                .tickets
                .is_empty()
        );
        enrich(&mut report, &config, ordinary);
        let row = report.rows.iter_mut().find(|row| row.lane == lane).unwrap();
        row.session_id = Some("s2".into());
        reader.inner.0.get_mut().unwrap().clear();
        reader.queried.get_mut().unwrap().clear();

        let selected = collect_for(&reader, &config, &report, &BTreeMap::new(), Some(lane));
        assert_eq!(*reader.queried.get_mut().unwrap(), ["s2"]);
        assert_eq!(selected.len(), 1);
        let input = &selected[lane];
        assert!(input.native.is_some());
        let children = input.workers.value.as_ref().unwrap();
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].id.0, "child-s2");
        assert_eq!(children[0].parent_id.as_ref().unwrap().0, "s2");
        assert_eq!(input.builds_observed_at_ms, Some(120_750));
        assert_eq!(input.builds.value.as_ref().unwrap().tickets.len(), 1);
        assert!(input.unattributed_builds.value.as_ref().unwrap().is_empty());
        let branches: Vec<_> = reader
            .inner
            .0
            .get_mut()
            .unwrap()
            .iter()
            .filter(|call| call.contains("rev-parse"))
            .collect();
        assert_eq!(branches.len(), 1);
        assert!(branches[0].contains("/work/repo-2"));

        reader.observed_at_ms = None;
        let missing_clock = collect_for(&reader, &config, &report, &BTreeMap::new(), Some(lane));
        assert!(missing_clock[lane].builds.value.is_none());
        assert_eq!(missing_clock[lane].builds_observed_at_ms, None);
        reader.observed_at_ms = Some(120_750);
        reader.queried.get_mut().unwrap().clear();
        config
            .activity
            .hosts
            .insert("host-a".into(), "local".into());
        let local = collect_for(&reader, &config, &report, &BTreeMap::new(), Some(lane));
        assert_eq!(
            *reader.queried.get_mut().unwrap(),
            [format!("{lane}/p2"), "s2".into()]
        );
        assert!(local[lane].native.is_some());

        reader.missing_session = true;
        reader.queried.get_mut().unwrap().clear();
        let unscoped = collect_for(&reader, &config, &report, &BTreeMap::new(), Some(lane));
        assert!(reader.queried.get_mut().unwrap().is_empty());
        assert!(unscoped[lane].native.is_none());
        config.program = Some("AIDLC".into());
        reader.queried.get_mut().unwrap().clear();
        let unverified = collect_for(&reader, &config, &report, &BTreeMap::new(), Some(lane));
        assert_eq!(*reader.queried.get_mut().unwrap(), [format!("{lane}/p2")]);
        assert!(unverified[lane].native.is_none());
        assert!(unverified[lane].turn.unknown.is_some());
        reader.resume_verified = true;
        reader.queried.get_mut().unwrap().clear();
        let resumed = collect_for(&reader, &config, &report, &BTreeMap::new(), Some(lane));
        assert_eq!(
            *reader.queried.get_mut().unwrap(),
            [
                format!("{lane}/p2"),
                "protected resume verified".into(),
                "s2".into()
            ],
        );
        assert!(resumed[lane].native.is_some());
        assert_eq!(
            resumed[lane]
                .turn
                .value
                .as_ref()
                .unwrap()
                .session_id
                .value()
                .map(String::as_str),
            Some("s2")
        );
        assert_eq!(
            resumed[lane].workers.value.as_ref().unwrap()[0].id.0,
            "child-s2"
        );

        reader.duplicate = true;
        reader.queried.get_mut().unwrap().clear();
        let duplicate = collect_for(&reader, &config, &report, &BTreeMap::new(), Some(lane));
        assert!(reader.queried.get_mut().unwrap().is_empty());
        assert!(duplicate[lane].native.is_none());
        assert!(duplicate[lane].turn.unknown.is_some());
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
            open_prs_observed_ms: None,
            schema_version: 3,
            evidence_complete: false,
            run_ms: 14 * 3600 * 1000,
            rows: Vec::new(),
            hosts: Vec::new(),
            defects: Vec::new(),
            notices: Vec::new(),
            host_busy: BTreeMap::new(),
            relay_unavailable: false,
        };
        let inputs = collect_for(&reader, &config, &report, &BTreeMap::new(), None);
        assert_eq!(inputs.len(), 5);
        assert!(
            inputs["host-b:team:lane"]
                .workers
                .unknown
                .as_deref()
                .unwrap()
                .contains("offline")
        );
        for i in 1..=4 {
            let lane = format!("host-a:team:lane-{i}");
            let input = &inputs[&lane];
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
        assert!(!report.evidence_complete);
        let text = crate::fleet::render_text(&report);
        assert!(text.contains("stale_host_registry"));
        assert!(text.contains("interim_mode"));
        assert!(
            reader
                .0
                .lock()
                .unwrap()
                .iter()
                .any(|call| call.starts_with("Some(\"ssh-a\") [\"herdr\", \"agent\", \"list\""))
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
                let activity = Activity::from_sources(Input {
                    builds: Observation::known(report),
                    ..Input::default()
                });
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
        let activity = Activity::from_sources(Input {
            builds: Observation::known(builds),
            ..Input::default()
        });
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
            open_prs_observed_ms: None,
            schema_version: 3,
            evidence_complete: true,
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
                observed: None,
                scope: None,
                pause: None,
                thresholds_defaulted: false,
                evidence_complete: true,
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
        let inputs = collect_for(&reader, &config, &report(), &comments, None);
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
        let inputs = collect_for(&reader, &config, &report(), &comments, None);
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
        let inputs = collect_for(&reader, &config, &report(), &comments, None);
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
        let inputs = collect_for(&reader, &config, &report(), &BTreeMap::new(), None);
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
