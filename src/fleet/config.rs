// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The `[fleet]` table of the ix-board configuration file.
//!
//! The working window, `max_tool_runtime` and `no_events_after` belong to the relay
//! (`ix.fleet.config`); a local override of any of them is refused.

use super::FleetError;
use ix_trace_rs::implements;
use std::collections::BTreeMap;
use std::time::Duration;

const RELAY_OWNED: [&str; 6] = [
    "working_window",
    "working_window_secs",
    "max_tool_runtime",
    "max_tool_runtime_secs",
    "no_events_after",
    "no_events_after_secs",
];
/// Default orchestrator cycle, thirty minutes (FR-039).
const DEFAULT_CYCLE_SECS: u64 = 1800;
const KNOWN: [&str; 21] = [
    "command_output_limit_bytes",
    "activity",
    "observed_window_secs",
    "ledger_path",
    "ledger_retention_days",
    "ledger_lock_wait_secs",
    "tick_interval_secs",
    "cycle_interval_secs",
    "grace_secs",
    "prometheus_url",
    "loop_stops",
    "dead_after_secs",
    "max_clock_skew_secs",
    "push_interval_secs",
    "host_timeout_secs",
    "capacity_limits",
    "capacity_rampup_secs",
    "capacity_window_min_secs",
    "capacity_campaign_timeout_secs",
    "saturation_window_secs",
    "saturation_queue_depth",
];

/// `[fleet]` keys replaced by the program registry, with the place that replaced each.
const MOVED: [(&str, &str); 4] = [
    (
        "program",
        "pass --program P to the command; without it the program is the one listing the caller as a lane or role, else the one using its Herdr workspace",
    ),
    (
        "team_keys",
        "pass --program P; the key is the program's linear_team",
    ),
    (
        "saturation_projects",
        "pass --program P; the projects are the program's [scope]",
    ),
    (
        "github_repositories",
        "pass --program P; the repositories are the program's repos",
    ),
];

/// Explicit per-host capacity limits. Values are never inferred from telemetry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostCapacityLimits {
    /// Interim sustainable build slots.
    pub build_slots: Option<u32>,
    /// Optional operator-entered limit on lane demand.
    pub lane_capacity: Option<u32>,
    /// Minimum free memory reserved for the host, in bytes.
    pub memory_reserve_bytes: Option<u64>,
    /// Maximum permitted CPU temperature, in Celsius.
    pub thermal_limit_celsius: Option<f64>,
    /// Prometheus instant-vector selector for this host's CPU temperature.
    pub temperature_selector: Option<String>,
}

/// The relay defaults for the three relay-owned thresholds (ix-relay `[fleet]` documentation).
/// The one definition in ix-board: used only for a lane whose host did not report
/// `ix.fleet.config`, and every such row is marked `thresholds_defaulted`.
pub const RELAY_DEFAULT_WORKING_WINDOW: Duration = Duration::from_secs(10 * 60);
/// Relay default `max_tool_runtime`; see [`RELAY_DEFAULT_WORKING_WINDOW`].
pub const RELAY_DEFAULT_MAX_TOOL_RUNTIME: Duration = Duration::from_secs(2 * 60 * 60);
/// Relay default `no_events_after`; see [`RELAY_DEFAULT_WORKING_WINDOW`].
pub const RELAY_DEFAULT_NO_EVENTS_AFTER: Duration = Duration::from_secs(30 * 60);
/// Window for recent corroboration that contradicts an otherwise quiet lane.
pub const DEFAULT_CONTRADICTION_WINDOW: Duration = Duration::from_secs(120);

/// ix-board-owned fleet settings and the program lanes the fleet evaluates.
#[derive(Clone, Debug, PartialEq)]
pub struct FleetConfig {
    /// Evidence verification thresholds and configured host access.
    pub activity: super::activity::Policy,
    /// Prometheus base URL; unset makes the Prometheus source unreadable.
    pub prometheus_url: Option<String>,
    /// The program's `lanes`: the only lanes evaluated. `None` when no program
    /// is configured, and then every registered lane is evaluated.
    pub scope_lanes: Option<Vec<String>>,
    /// Hosts the capacity writers accept: the hosts with registry lanes, filled at run time by
    /// the writer. Never read from the configuration file.
    pub hosts: Vec<String>,
    /// The `(team, job id)` pairs of the current cadence manifest's jobs for the configured
    /// program, or why the manifest could not be read. Filled at run time by `fleet tick`;
    /// never read from the configuration file. Only these jobs' failed runs are reported.
    pub cadence_jobs: Result<Vec<(String, String)>, String>,
    /// Consecutive stops with no tool use that make a loop.
    pub loop_stops: u32,
    /// Age after which a lane with no event and no pane is dead.
    pub dead_after: Duration,
    /// Largest tolerated difference between the relay clock and this clock.
    pub max_clock_skew: Duration,
    /// How often the watcher pushes; a series older than twice this is stale.
    pub push_interval: Duration,
    /// Longest one host may take to read.
    pub host_timeout: Duration,
    /// Maximum retained bytes per command output stream (default 64 MiB).
    pub command_output_limit_bytes: usize,
    /// Ledger file; unset means the user state directory.
    pub ledger_path: Option<std::path::PathBuf>,
    /// Rows older than this are pruned from the ledger.
    pub ledger_retention: Duration,
    /// Longest a writer waits for the ledger lock.
    pub ledger_lock_wait: Duration,
    /// Interval of `fleet tick`; a span with no tick for twice this is a gap.
    pub tick_interval: Duration,
    /// Orchestrator cycle interval used by `open_cycles`.
    pub cycle_interval: Duration,
    /// Grace of `open_cycles`; unset means one cycle plus one tick.
    pub grace: Option<Duration>,
    /// The registered program the fleet serves, from `--program`; unset means none.
    pub program: Option<String>,
    /// Linear team keys a ticket identifier is recognised by in branch and directory names
    /// (FR-037): the program's `linear_team`. The keys of an assignment are always recognised.
    pub team_keys: Vec<String>,
    /// The observed-ticket window of FR-037; ten minutes by default.
    pub observed_window: Duration,
    /// Explicit host build-slot, memory-reserve and thermal limits.
    pub capacity_limits: BTreeMap<String, HostCapacityLimits>,
    /// Ramp-up duration after adding a lane (default 30 minutes).
    pub capacity_rampup: Duration,
    /// Minimum post-ramp-up measurement duration (default one hour).
    pub capacity_window_min: Duration,
    /// Explicit maximum lifetime of a governed capacity campaign.
    pub capacity_campaign_timeout: Option<Duration>,
    /// Selected M03 program. Command adapters cannot opt out of owner commits.
    pub governed: bool,
    /// Trailing window for fleet saturation duty evidence.
    pub saturation_window: Duration,
    /// Ready-ticket target per needed lane.
    pub saturation_queue_depth: u32,
    /// The `kind:id` initiative and project references whose projects feed fleet buffer
    /// demand: the program scope.
    pub saturation_projects: Vec<String>,
    /// GitHub repositories scanned for ticket identifiers in open PR titles and branches: the
    /// program's repositories.
    pub github_repositories: Vec<String>,
    /// The cached Linear snapshot lane scopes with project or initiative references are decided
    /// against; filled at run time, never read from the configuration file.
    pub membership: Option<std::sync::Arc<crate::WorkspaceSnapshot>>,
    /// The selected program's assignment mode; `ready_queue` without a program.
    pub assignment: crate::program_review::AssignmentMode,
    /// The PRs the selected program's roster bindings request, per lane.
    pub requested_prs: Vec<super::open_prs::RequestedPr>,
}

impl Default for FleetConfig {
    #[implements("FR-034-AC-29")]
    fn default() -> Self {
        Self {
            activity: super::activity::Policy::default(),
            prometheus_url: None,
            scope_lanes: None,
            hosts: Vec::new(),
            cadence_jobs: Ok(Vec::new()),
            loop_stops: 3,
            dead_after: Duration::from_secs(15 * 60),
            max_clock_skew: Duration::from_secs(30),
            push_interval: Duration::from_secs(30),
            host_timeout: Duration::from_secs(20),
            command_output_limit_bytes: 64 * 1024 * 1024,
            ledger_path: None,
            ledger_retention: Duration::from_secs(30 * 86_400),
            ledger_lock_wait: Duration::from_secs(10),
            tick_interval: Duration::from_secs(300),
            cycle_interval: Duration::from_secs(DEFAULT_CYCLE_SECS),
            grace: None,
            program: None,
            team_keys: Vec::new(),
            observed_window: Duration::from_mins(10),
            capacity_limits: BTreeMap::new(),
            capacity_rampup: Duration::from_secs(30 * 60),
            capacity_window_min: Duration::from_secs(60 * 60),
            capacity_campaign_timeout: None,
            governed: false,
            saturation_window: Duration::from_secs(24 * 60 * 60),
            saturation_queue_depth: 2,
            saturation_projects: Vec::new(),
            github_repositories: Vec::new(),
            membership: None,
            assignment: crate::program_review::AssignmentMode::ReadyQueue,
            requested_prs: Vec::new(),
        }
    }
}

fn secs(table: &toml::Table, key: &str, into: &mut Duration) -> Result<(), FleetError> {
    if let Some(value) = table.get(key) {
        let n = value
            .as_integer()
            .and_then(|n| u64::try_from(n).ok())
            .filter(|n| *n > 0)
            .ok_or_else(|| FleetError::Config(format!("{key} must be a positive whole number")))?;
        *into = Duration::from_secs(n);
    }
    Ok(())
}

impl FleetConfig {
    /// Whether `lane` is on the selected program's roster. Without a selected program every lane
    /// is.
    #[must_use]
    #[implements("FR-038-AC-35")]
    pub fn on_roster(&self, lane: &str) -> bool {
        self.scope_lanes
            .as_ref()
            .is_none_or(|lanes| lanes.iter().any(|listed| listed.eq_ignore_ascii_case(lane)))
    }

    /// Serves `program`: its Linear team, scope, repositories and lane roster.
    ///
    /// # Errors
    ///
    /// The program's repositories are not at most 20 unique owner/repository names.
    #[implements("FR-055-AC-9", "FR-041-AC-26", "FR-041-AC-27")]
    pub fn apply_program(
        &mut self,
        program: &crate::program_registry::ProgramDefinition,
    ) -> Result<(), FleetError> {
        self.program = Some(program.name().to_owned());
        self.governed = program.scope().protected();
        self.team_keys = program.scope().linear_team.iter().cloned().collect();
        self.saturation_projects = program.scope_selectors();
        self.github_repositories = program.repositories();
        self.scope_lanes = Some(program.lane_addresses());
        self.assignment = program.scope().assignment;
        self.requested_prs = program
            .scope()
            .lanes
            .iter()
            .filter_map(|lane| {
                let binding = lane.binding.as_ref()?;
                Some(super::open_prs::RequestedPr {
                    lane: lane.address.clone(),
                    repository: binding.domain.clone(),
                    number: binding.request.as_ref()?.pr?,
                })
            })
            .collect();
        let mut unique_repositories = self.github_repositories.clone();
        unique_repositories.sort();
        unique_repositories.dedup();
        if self.github_repositories.len() > 20
            || unique_repositories.len() != self.github_repositories.len()
            || self.github_repositories.iter().any(|repository| {
                let mut parts = repository.split('/');
                let owner = parts.next().unwrap_or_default();
                let name = parts.next().unwrap_or_default();
                parts.next().is_some()
                    || owner.is_empty()
                    || name.is_empty()
                    || !owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                    || !name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            })
        {
            return Err(FleetError::Config(
                "the program's repos must hold at most 20 unique owner/repository names for the fleet"
                    .to_owned(),
            ));
        }
        Ok(())
    }

    /// The program a fleet command serves: `--program`, else the caller's program (FR-055).
    /// `None` only when no program exists and none was named.
    ///
    /// # Errors
    ///
    /// The named program is not registered, or programs are registered and none matches the
    /// caller's workspace.
    #[implements("FR-055-AC-9")]
    pub fn select_program(
        programs: &crate::program_registry::Programs,
        explicit: Option<&str>,
    ) -> Result<Option<crate::program_registry::ProgramDefinition>, FleetError> {
        if explicit.is_none() && programs.names().is_empty() {
            return Ok(None);
        }
        let workspace = if explicit.is_some() {
            Err(String::new())
        } else {
            crate::program_registry::caller()
        };
        crate::program_registry::select(programs, explicit, workspace)
            .map(Some)
            .map_err(|error| match error {
                crate::program_registry::RegistryError::NoProgram { ref workspace, .. } => {
                    FleetError::NoProgram {
                        workspace: workspace.clone(),
                        message: error.to_string(),
                    }
                }
                crate::program_registry::RegistryError::NoIdentity { .. } => {
                    FleetError::NoProgram {
                        workspace: String::new(),
                        message: error.to_string(),
                    }
                }
                other => FleetError::Config(other.to_string()),
            })
    }

    /// Loads the configuration and applies the selected program, if any.
    ///
    /// # Errors
    ///
    /// As [`Self::from_toml`], [`Self::select_program`] and [`Self::apply_program`]; the
    /// programs cannot be read, unless `unreachable` lets the run go on unscoped.
    pub fn for_program(
        file: Option<&toml::Value>,
        env_prometheus: Option<String>,
        explicit: Option<&str>,
        unreachable: WhenRelayUnreachable,
    ) -> Result<(Self, Option<crate::program_registry::ProgramDefinition>), FleetError> {
        let mut config = Self::from_toml(file, env_prometheus)?;
        let programs = programs_for(
            crate::program_registry::Programs::load(),
            explicit,
            unreachable,
        )?;
        let program = Self::select_program(&programs, explicit)?;
        if let Some(program) = &program {
            config.apply_program(program)?;
        }
        Ok((config, program))
    }
}

/// What a fleet command does when the relay holding the programs cannot be reached and no
/// program is named (FR-055).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhenRelayUnreachable {
    /// Run unscoped; the unreadable relay is reported as the run's own defect (`fleet status`).
    RunUnscoped,
    /// Refuse (`fleet tick`, `fleet saturation`).
    Refuse,
}

/// The programs a fleet command selects from. Only `fleet status` with no program named goes on
/// with none when the relay cannot be reached; every other read error, and every error of the
/// other commands, is refused. A program record that does not decode or does not match the
/// schema is not an error here: it is isolated, and is an error only when it is selected.
///
/// # Errors
///
/// The programs cannot be read and the run may not go on unscoped.
#[implements("FR-055-AC-16")]
pub fn programs_for(
    loaded: Result<crate::program_registry::Programs, crate::program_registry::RegistryError>,
    explicit: Option<&str>,
    unreachable: WhenRelayUnreachable,
) -> Result<crate::program_registry::Programs, FleetError> {
    match loaded {
        Ok(programs) => Ok(programs),
        Err(crate::program_registry::RegistryError::Store(_))
            if explicit.is_none() && unreachable == WhenRelayUnreachable::RunUnscoped =>
        {
            Ok(crate::program_registry::Programs::default())
        }
        Err(error) => Err(FleetError::Config(error.to_string())),
    }
}

impl FleetConfig {
    /// Reads the `[fleet]` table of a parsed configuration file. `env_prometheus` is
    /// `IX_PROMETHEUS_URL` and beats the file; `IX_BOARD_LEDGER_PATH` beats `ledger_path`. The
    /// ledger environment is read here, at configuration load, and nowhere else, so a
    /// hand-built [`FleetConfig`] always names the ledger it writes.
    ///
    /// # Errors
    ///
    /// Refuses a relay-owned threshold, a key the program registry replaced, an unknown key, or a
    /// malformed value.
    #[implements("FR-1573-AC-4", "FR-034-AC-29", "FR-041-AC-5", "FR-041-AC-26")]
    pub fn from_toml(
        file: Option<&toml::Value>,
        env_prometheus: Option<String>,
    ) -> Result<Self, FleetError> {
        let mut config = Self::default();
        if let Some(table) = file
            .and_then(|f| f.get("fleet"))
            .and_then(toml::Value::as_table)
        {
            for key in table.keys() {
                if RELAY_OWNED.contains(&key.as_str()) {
                    return Err(FleetError::Config(format!(
                        "{key} is read from the relay ix.fleet.config and cannot be set locally"
                    )));
                }
                if !KNOWN.contains(&key.as_str()) {
                    crate::program_registry::refuse_moved([key.as_str()], "fleet.", &MOVED)
                        .map_err(FleetError::Config)?;
                    return Err(FleetError::Config(format!("unknown key {key}")));
                }
            }
            if let Some(activity) = table.get("activity") {
                config.activity = activity
                    .clone()
                    .try_into()
                    .map_err(|e| FleetError::Config(format!("activity: {e}")))?;
                if !config.activity.valid() {
                    return Err(FleetError::Config("invalid activity policy".into()));
                }
            }
            config.prometheus_url = table
                .get("prometheus_url")
                .and_then(toml::Value::as_str)
                .map(str::to_owned);
            secs(table, "observed_window_secs", &mut config.observed_window)?;
            if let Some(value) = table.get("loop_stops") {
                config.loop_stops = value
                    .as_integer()
                    .and_then(|n| u32::try_from(n).ok())
                    .filter(|n| *n > 0)
                    .ok_or_else(|| {
                        FleetError::Config("loop_stops must be a positive whole number".to_owned())
                    })?;
            }
            secs(table, "dead_after_secs", &mut config.dead_after)?;
            secs(table, "max_clock_skew_secs", &mut config.max_clock_skew)?;
            secs(table, "push_interval_secs", &mut config.push_interval)?;
            secs(table, "host_timeout_secs", &mut config.host_timeout)?;
            if let Some(value) = table.get("command_output_limit_bytes") {
                config.command_output_limit_bytes = value
                    .as_integer()
                    .and_then(|n| usize::try_from(n).ok())
                    .filter(|n| *n > 0)
                    .ok_or_else(|| {
                        FleetError::Config(
                            "command_output_limit_bytes must be a positive whole number".to_owned(),
                        )
                    })?;
            }
            secs(table, "capacity_rampup_secs", &mut config.capacity_rampup)?;
            if table.contains_key("capacity_campaign_timeout_secs") {
                let mut bound = Duration::ZERO;
                secs(table, "capacity_campaign_timeout_secs", &mut bound)?;
                if bound.is_zero() {
                    return Err(FleetError::Config(
                        "capacity_campaign_timeout_secs must be positive".into(),
                    ));
                }
                config.capacity_campaign_timeout = Some(bound);
            }
            secs(
                table,
                "capacity_window_min_secs",
                &mut config.capacity_window_min,
            )?;
            secs(
                table,
                "saturation_window_secs",
                &mut config.saturation_window,
            )?;
            if let Some(value) = table.get("saturation_queue_depth") {
                config.saturation_queue_depth = value
                    .as_integer()
                    .and_then(|value| u32::try_from(value).ok())
                    .filter(|value| *value > 0)
                    .ok_or_else(|| {
                        FleetError::Config(
                            "saturation_queue_depth must be a positive whole number".to_owned(),
                        )
                    })?;
            }
            secs(table, "ledger_lock_wait_secs", &mut config.ledger_lock_wait)?;
            secs(table, "tick_interval_secs", &mut config.tick_interval)?;
            secs(table, "cycle_interval_secs", &mut config.cycle_interval)?;
            if table.contains_key("grace_secs") {
                let mut grace = Duration::ZERO;
                secs(table, "grace_secs", &mut grace)?;
                config.grace = Some(grace);
            }
            if table.contains_key("ledger_retention_days") {
                let mut days = Duration::ZERO;
                secs(table, "ledger_retention_days", &mut days)?;
                config.ledger_retention = days * 86_400;
            }
            config.ledger_path = table
                .get("ledger_path")
                .and_then(toml::Value::as_str)
                .map(std::path::PathBuf::from);
            if let Some(limits) = table.get("capacity_limits") {
                let limits = limits.as_table().ok_or_else(|| {
                    FleetError::Config("capacity_limits must be a host table".to_owned())
                })?;
                for (host, value) in limits {
                    let fields = value.as_table().ok_or_else(|| {
                        FleetError::Config(format!("capacity_limits.{host} must be a table"))
                    })?;
                    if let Some(key) = fields.keys().find(|key| {
                        !matches!(
                            key.as_str(),
                            "build_slots"
                                | "lane_capacity"
                                | "memory_reserve_bytes"
                                | "thermal_limit_celsius"
                                | "temperature_selector"
                        )
                    }) {
                        return Err(FleetError::Config(format!(
                            "unknown key capacity_limits.{host}.{key}"
                        )));
                    }
                    let positive_u64 = |key: &str| -> Result<Option<u64>, FleetError> {
                        fields
                            .get(key)
                            .map(|value| {
                                value
                                    .as_integer()
                                    .and_then(|n| u64::try_from(n).ok())
                                    .filter(|n| *n > 0)
                                    .ok_or_else(|| FleetError::Config(format!(
                                        "capacity_limits.{host}.{key} must be a positive integer"
                                    )))
                            })
                            .transpose()
                    };
                    let build_slots = positive_u64("build_slots")?
                        .map(u32::try_from)
                        .transpose()
                        .map_err(|_| {
                            FleetError::Config(format!(
                                "capacity_limits.{host}.build_slots is too large"
                            ))
                        })?;
                    let lane_capacity = positive_u64("lane_capacity")?
                        .map(u32::try_from)
                        .transpose()
                        .map_err(|_| {
                            FleetError::Config(format!(
                                "capacity_limits.{host}.lane_capacity is too large"
                            ))
                        })?;
                    let thermal_limit_celsius = fields
                        .get("thermal_limit_celsius")
                        .map(|value| {
                            value
                                .as_float()
                                .or_else(|| value.as_integer().map(|n| n as f64))
                                .filter(|n| n.is_finite() && *n > 0.0)
                                .ok_or_else(|| FleetError::Config(format!(
                                    "capacity_limits.{host}.thermal_limit_celsius must be positive"
                                )))
                        })
                        .transpose()?;
                    let temperature_selector = fields.get("temperature_selector").map(|value| {
                        value.as_str().filter(|text| !text.trim().is_empty()).map(str::to_owned)
                            .ok_or_else(|| FleetError::Config(format!("capacity_limits.{host}.temperature_selector must be a nonempty string")))
                    }).transpose()?;
                    config.capacity_limits.insert(
                        host.to_lowercase(),
                        HostCapacityLimits {
                            build_slots,
                            lane_capacity,
                            memory_reserve_bytes: positive_u64("memory_reserve_bytes")?,
                            thermal_limit_celsius,
                            temperature_selector,
                        },
                    );
                }
            }
        }
        if let Some(path) = std::env::var_os("IX_BOARD_LEDGER_PATH").filter(|p| !p.is_empty()) {
            config.ledger_path = Some(std::path::PathBuf::from(path));
        }
        if let Some(url) = env_prometheus.filter(|url| !url.trim().is_empty()) {
            config.prometheus_url = Some(url);
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ix_trace_rs::trace;

    #[test]
    #[trace("FR-038-AC-35")]
    fn only_a_selected_program_limits_lanes_to_its_roster() {
        let mut config = FleetConfig::default();
        assert!(config.on_roster("host-a:other:lane"));
        config.scope_lanes = Some(vec!["Host-A:Prog:Lane-1".to_owned()]);
        assert!(config.on_roster("host-a:prog:lane-1"));
        assert!(!config.on_roster("host-a:prog:retired"));
        config.scope_lanes = Some(Vec::new());
        assert!(!config.on_roster("host-a:prog:lane-1"));
    }

    #[test]
    #[trace("FR-034-AC-29")]
    fn command_output_budget_defaults_overrides_and_refuses_invalid_values() {
        assert_eq!(
            FleetConfig::default().command_output_limit_bytes,
            64 * 1024 * 1024
        );
        let settings: toml::Value =
            toml::from_str("[fleet]\ncommand_output_limit_bytes = 4194304\n").unwrap();
        assert_eq!(
            FleetConfig::from_toml(Some(&settings), None)
                .unwrap()
                .command_output_limit_bytes,
            4194304
        );
        for value in ["0", "-1", "1.5", "'4194304'", "true", "[]"] {
            let settings: toml::Value =
                toml::from_str(&format!("[fleet]\ncommand_output_limit_bytes = {value}\n",))
                    .unwrap();
            assert!(matches!(FleetConfig::from_toml(Some(&settings), None),
                Err(FleetError::Config(message)) if message.contains("command_output_limit_bytes")));
        }
    }

    #[test]
    #[trace("FR-034-AC-29", "FR-018-AC-20")]
    fn worker_record_budget_defaults_overrides_and_refuses_invalid_values() {
        assert_eq!(
            FleetConfig::default().activity.worker_record_limit_bytes,
            16 * 1024 * 1024
        );
        let settings: toml::Value =
            toml::from_str("[fleet.activity]\nworker_record_limit_bytes = 2097152\n").unwrap();
        assert_eq!(
            FleetConfig::from_toml(Some(&settings), None)
                .unwrap()
                .activity
                .worker_record_limit_bytes,
            2097152
        );
        for value in ["0", "-1", "33554433", "1.5", "'2097152'", "true", "[]"] {
            let settings: toml::Value = toml::from_str(&format!(
                "[fleet.activity]\nworker_record_limit_bytes = {value}\n"
            ))
            .unwrap();
            assert!(
                matches!(FleetConfig::from_toml(Some(&settings), None), Err(FleetError::Config(message)) if message.contains("activity"))
            );
        }
        let request: crate::agents::ProbeRequest =
            serde_json::from_str(r#"{"sessions":[],"cwds":[]}"#).unwrap();
        assert_eq!(request.worker_record_limit_bytes, 16 * 1024 * 1024);
        for limit in [0, 33554433, u64::MAX] {
            assert!(
                crate::agents::ProbeRequest {
                    worker_record_limit_bytes: limit,
                    ..Default::default()
                }
                .validate()
                .is_err()
            );
        }
    }

    #[test]
    #[trace("FR-041-AC-5", "FR-041-AC-10")]
    fn temperature_selector_is_configured_per_host_and_rejects_bad_values() {
        let settings: toml::Value = toml::from_str(
            "[fleet.capacity_limits.build_host]\ntemperature_selector = 'cpu_temperature{instance=\"build_host\"}'\n",
        ).unwrap();
        let config = FleetConfig::from_toml(Some(&settings), None).unwrap();
        assert_eq!(
            config.capacity_limits["build_host"]
                .temperature_selector
                .as_deref(),
            Some("cpu_temperature{instance=\"build_host\"}")
        );
        for value in ["''", "42", "true", "[]"] {
            let settings: toml::Value = toml::from_str(&format!(
                "[fleet.capacity_limits.build_host]\ntemperature_selector = {value}\n"
            ))
            .unwrap();
            assert!(FleetConfig::from_toml(Some(&settings), None).is_err());
        }
    }

    #[test]
    #[trace("FR-041-AC-26", "FR-019-AC-8", "FR-055-AC-9")]
    fn a_program_supplies_scope_repositories_and_team_keys_and_old_keys_are_refused() {
        let programs = crate::program_registry::Programs::of([toml::from_str(
            "version = 1\nprogram = \"QSL\"\nlinear_team = \"QSL\"\n\
             [scope]\nset_by = \"a:b:c\"\nset_at_ms = 0\n\
             [[scope.refs]]\nkind = \"initiative\"\nid = \"i-1\"\n\
             [[repos]]\nname = \"example-org/example-repo\"\npurpose = \"compiler\"\n",
        )
        .unwrap()]);
        let registry = String::new();
        let settings: toml::Value = toml::from_str(&registry).unwrap();
        let mut config = FleetConfig::from_toml(Some(&settings), None).unwrap();
        let program = crate::program_registry::resolve(&programs, "QSL").unwrap();
        config.apply_program(&program).unwrap();
        assert_eq!(config.program.as_deref(), Some("QSL"));
        assert_eq!(config.team_keys, ["QSL"]);
        assert_eq!(config.saturation_projects, ["initiative:i-1"]);
        assert_eq!(config.github_repositories, ["example-org/example-repo"]);
        for (key, value, place) in [
            ("program", "\"QSL\"", "--program"),
            ("team_keys", "[\"QSL\"]", "--program"),
            ("saturation_projects", "[\"Example project\"]", "--program"),
            ("github_repositories", "[\"agent-ix/x\"]", "--program"),
        ] {
            let settings: toml::Value =
                toml::from_str(&format!("{registry}[fleet]\n{key} = {value}\n")).unwrap();
            let Err(FleetError::Config(message)) = FleetConfig::from_toml(Some(&settings), None)
            else {
                panic!("{key} must be refused");
            };
            assert!(
                message.contains(&format!("fleet.{key} was removed")) && message.contains(place),
                "{message}"
            );
        }
    }

    #[test]
    #[trace("FR-055-AC-16")]
    fn only_fleet_status_without_a_program_runs_unscoped_when_the_relay_is_unreachable() {
        use crate::program_registry::{Programs, RegistryError};
        let unreachable = || Err(RegistryError::Store("relay connect: refused".to_owned()));
        assert!(
            programs_for(unreachable(), None, WhenRelayUnreachable::RunUnscoped)
                .unwrap()
                .names()
                .is_empty()
        );
        for (explicit, when) in [
            (Some("QSL"), WhenRelayUnreachable::RunUnscoped),
            (None, WhenRelayUnreachable::Refuse),
            (Some("QSL"), WhenRelayUnreachable::Refuse),
        ] {
            assert!(
                matches!(
                    programs_for(unreachable(), explicit, when),
                    Err(FleetError::Config(message)) if message.contains("relay connect")
                ),
                "{explicit:?} {when:?}"
            );
        }
        // Any other read error is refused, even for fleet status.
        assert!(
            programs_for(
                Err(RegistryError::Settings(
                    "[programs.<P>] was removed".to_owned()
                )),
                None,
                WhenRelayUnreachable::RunUnscoped
            )
            .is_err()
        );
        // A readable relay is used as it is.
        let programs = Programs::of([crate::program_review::ProgramScope::new("QSL")]);
        assert_eq!(
            programs_for(Ok(programs), None, WhenRelayUnreachable::Refuse)
                .unwrap()
                .names(),
            ["QSL"]
        );
    }

    #[test]
    #[trace("FR-055-AC-16")]
    fn the_callers_own_unreadable_program_is_an_error_for_every_fleet_command() {
        use crate::program_store::ProgramRecord;
        let programs = crate::program_registry::Programs::new(vec![ProgramRecord {
            name: "QSL".to_owned(),
            revision: 3,
            body: serde_json::json!({
                "version": 2,
                "program": "QSL",
                "lanes": [{"address": "host-b:qsl:lane-1"}]
            }),
            updated_by: "x".to_owned(),
            updated_at_ms: 0,
        }]);
        let chosen = crate::program_registry::select(
            &programs,
            None,
            Ok(crate::program_registry::Caller::Lead(
                "host-b:qsl:lane-1".to_owned(),
            )),
        )
        .unwrap_err();
        let error = chosen.to_string();
        assert!(error.contains("upgrade ix-board"), "{error}");
        assert!(error.contains("stored document was not changed"), "{error}");
        assert!(!error.contains("program delete"), "{error}");
    }
}
