// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX
use super::Error;
use crate::{ScopeSelection, TeamKey};
use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    net::SocketAddr,
    path::{Path, PathBuf},
};

fn retention() -> u64 {
    604800
}
fn budget() -> u64 {
    64 * 1024 * 1024
}
fn interval() -> u64 {
    30
}
fn tracker_interval() -> u64 {
    300
}
fn github_interval() -> u64 {
    3600
}
fn tick_interval() -> u64 {
    300
}

/// Runtime configuration, with no credential values in the wire payload.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Configuration schema, currently one.
    pub version: u32,
    /// Metrics listener; use loopback outside a private cluster network.
    pub listen: SocketAddr,
    /// SQLite event/cursor state on a persistent local filesystem; required with scopes.
    #[serde(default)]
    pub state_path: PathBuf,
    /// Maximum SQLite file size, including indices and cached state.
    #[serde(default = "budget")]
    pub max_bytes: u64,
    /// Event retention; cannot exceed seven days in this delivery.
    #[serde(default = "retention")]
    pub retention_seconds: u64,
    /// Lifecycle polling interval, in seconds.
    #[serde(default = "interval")]
    pub activity_interval_seconds: u64,
    /// Tracker polling interval, in seconds.
    #[serde(default = "tracker_interval")]
    pub tracker_interval_seconds: u64,
    /// Minimum time between GitHub collections, shared across workers and restarts.
    #[serde(default = "github_interval")]
    pub github_interval_seconds: u64,
    /// Fleet ledger whose last committed `fleet tick` the exporter serves (FR-038); unset serves none.
    #[serde(default)]
    pub fleet_ledger: Option<PathBuf>,
    /// The configured `fleet tick` interval; a tick older than twice this is not served.
    #[serde(default = "tick_interval")]
    pub fleet_tick_interval_seconds: u64,
    /// Per-ticket token usage read from local session files (FR-065); unset reads none.
    #[serde(default)]
    pub session_cost: Option<crate::session_cost::SessionCostConfig>,
    /// Cost-only mode (no scopes): the registered programs whose `linear_team` keys are the
    /// session cost tracker keys.
    #[serde(default)]
    pub programs: Vec<String>,
    /// The `linear_team` keys of `programs`, resolved from the program registry when the file is
    /// loaded.
    #[serde(skip)]
    pub program_keys: Vec<String>,
    /// Largest number of team series one render may serve; absent, the larger of 1,000 and 250
    /// per scope.
    #[serde(default)]
    pub max_series: Option<usize>,
    /// Explicitly monitored scopes, any number within the series budget, each
    /// resolved from its file entry and the program registry when the file is loaded.
    #[serde(skip)]
    pub scopes: Vec<ScopeConfig>,
}

/// Native work selectors, not display labels.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Selectors {
    /// Linear team boundary; alone intentionally selects the whole team.
    pub team: Option<String>,
    /// Initiative UUIDs or exact authoritative selectors.
    #[serde(default)]
    pub initiatives: Vec<String>,
    /// Project UUIDs or exact authoritative selectors.
    #[serde(default)]
    pub projects: Vec<String>,
    /// Ticket UUIDs or identifiers, including descendants.
    #[serde(default)]
    pub tickets: Vec<String>,
}
impl Selectors {
    pub(crate) fn selection(&self) -> ScopeSelection {
        ScopeSelection {
            team: self.team.clone().map(TeamKey),
            initiatives: self.initiatives.clone(),
            projects: self.projects.clone(),
            tickets: self.tickets.clone(),
            ..Default::default()
        }
    }
}

/// One scope entry of the configuration file. The Linear team, leads and Herdr workspace come
/// from the named program in the program registry.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeFile {
    /// Stable operational team ID used as a bounded metric label.
    pub team_id: String,
    /// Stable assigned-scope ID used as a bounded metric label.
    pub scope_id: String,
    /// Registered program whose team, leads and Herdr workspace this scope uses.
    pub program: String,
    /// Optional narrowing of the program's Linear team.
    #[serde(default)]
    pub selectors: ScopeSelectors,
    /// Existing retro configuration, including gates, policies and source parameters.
    pub retro_config: PathBuf,
}

/// Selectors that narrow a scope inside its program's Linear team.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeSelectors {
    /// Initiative UUIDs or exact authoritative selectors.
    #[serde(default)]
    pub initiatives: Vec<String>,
    /// Project UUIDs or exact authoritative selectors.
    #[serde(default)]
    pub projects: Vec<String>,
    /// Ticket UUIDs or identifiers, including descendants.
    #[serde(default)]
    pub tickets: Vec<String>,
}

/// Scope keys the program registry replaced, with the place that replaced each.
const MOVED_SCOPE: [(&str, &str); 2] = [
    (
        "leads",
        "set `program`; the leads are the program's coordinator, orchestrator and planner",
    ),
    (
        "herdr_teams",
        "set `program`; the Herdr workspace is the program's herdr_workspace",
    ),
];

/// One operational team's assigned work, resolved from its file entry and its program.
#[derive(Clone, Debug)]
pub struct ScopeConfig {
    /// Stable operational team ID used as a bounded metric label.
    pub team_id: String,
    /// Stable assigned-scope ID used as a bounded metric label.
    pub scope_id: String,
    /// Registered program name.
    pub program: String,
    /// Current authoritative selectors, with the program's Linear team; selector revisions are
    /// stored outside labels.
    pub selectors: Selectors,
    /// The program's role addresses, authorized to report this scope.
    pub leads: Vec<String>,
    /// The program's Herdr workspace; assigned leads still restrict attribution.
    pub herdr_teams: Vec<String>,
    /// Existing retro configuration, including gates, policies and source parameters.
    pub retro_config: PathBuf,
}
impl ScopeConfig {
    pub(crate) fn key(&self) -> String {
        format!("{}:{}", self.team_id, self.scope_id)
    }
    pub(crate) fn owns(&self, address: &str) -> bool {
        self.leads.iter().any(|a| a.eq_ignore_ascii_case(address))
    }

    /// Resolves a file entry against its registered program.
    ///
    /// # Errors
    ///
    /// The program names another program or it does not set `linear_team`.
    #[implements("FR-033-AC-16")]
    pub fn resolve(
        file: ScopeFile,
        program: &crate::program_registry::ProgramDefinition,
    ) -> Result<Self, Error> {
        if !file.program.eq_ignore_ascii_case(program.name()) {
            return Err(Error::Program(format!(
                "scope {}:{} names program {:?}, not {:?}",
                file.team_id,
                file.scope_id,
                file.program,
                program.name()
            )));
        }
        let team = program
            .linear_team("the team metrics exporter")
            .map_err(|error| Error::Program(error.to_string()))?;
        Ok(Self {
            team_id: file.team_id,
            scope_id: file.scope_id,
            program: program.name().to_owned(),
            selectors: Selectors {
                team: Some(team.to_owned()),
                initiatives: file.selectors.initiatives,
                projects: file.selectors.projects,
                tickets: file.selectors.tickets,
            },
            leads: program.leads(),
            herdr_teams: vec![program.herdr_workspace().to_owned()],
            retro_config: file.retro_config,
        })
    }
}
/// The only keys a cost-only configuration (no scopes) may set.
const COST_ONLY_KEYS: [&str; 5] = [
    "version",
    "listen",
    "activity_interval_seconds",
    "session_cost",
    "programs",
];

impl Config {
    /// Cost-only mode: no scopes, so the exporter serves only the session cost series and reads
    /// no tracker, GitHub, relay registration or Herdr source.
    pub fn cost_only(&self) -> bool {
        self.scopes.is_empty()
    }

    /// Tracker keys for session cost: each scope's Linear team, or in cost-only mode each
    /// program's `linear_team`.
    #[implements("FR-065-AC-3", "FR-065-AC-13")]
    pub fn tracker_keys(&self) -> crate::session_cost::TrackerKeys {
        crate::session_cost::TrackerKeys::new(
            self.scopes
                .iter()
                .filter_map(|scope| scope.selectors.team.clone())
                .chain(self.program_keys.iter().cloned()),
        )
    }

    /// The team render's series budget: `max_series`, or the larger of 1,000 and 250 per scope.
    #[implements("FR-033-AC-19")]
    pub fn series_budget(&self) -> usize {
        self.max_series
            .unwrap_or_else(|| self.scopes.len().saturating_mul(250).max(1000))
    }

    /// Reads and validates configuration before binding sockets or reading sources, resolving
    /// each scope's program from the relay.
    pub fn load(path: &Path) -> Result<Self, Error> {
        let programs = crate::program_registry::Programs::load()
            .map_err(|error| Error::Program(error.to_string()))?;
        Self::load_from(path, &programs)
    }

    /// Reads and validates configuration against the given programs.
    #[implements("FR-033-AC-12", "FR-033-AC-16", "FR-065-AC-13", "FR-065-AC-14")]
    pub fn load_from(
        path: &Path,
        programs: &crate::program_registry::Programs,
    ) -> Result<Self, Error> {
        let mut value: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
        let object = value
            .as_object_mut()
            .ok_or(Error::Invalid("configuration must be a JSON object"))?;
        let scopes = match object.remove("scopes") {
            None => Vec::new(),
            Some(serde_json::Value::Array(scopes)) => scopes,
            Some(_) => return Err(Error::Invalid("scopes must be an array")),
        };
        if scopes.is_empty()
            && object
                .keys()
                .any(|key| !COST_ONLY_KEYS.contains(&key.as_str()))
        {
            return Err(Error::Invalid(
                "cost-only mode (no scopes) reads only version, listen, \
                 activity_interval_seconds, session_cost and programs",
            ));
        }
        let mut config: Self = serde_json::from_value(value)?;
        for name in &config.programs {
            let program = crate::program_registry::resolve(programs, name)
                .map_err(|error| Error::Program(error.to_string()))?;
            let team = program
                .linear_team("the team metrics exporter")
                .map_err(|error| Error::Program(error.to_string()))?;
            config.program_keys.push(team.to_owned());
        }
        for scope in scopes {
            if let Some(object) = scope.as_object() {
                crate::program_registry::refuse_moved(
                    object.keys().map(String::as_str),
                    "scopes[].",
                    &MOVED_SCOPE,
                )
                .map_err(Error::Program)?;
                if let Some(selectors) = object.get("selectors").and_then(|s| s.as_object()) {
                    crate::program_registry::refuse_moved(
                        selectors.keys().map(String::as_str),
                        "scopes[].selectors.",
                        &[(
                            "team",
                            "set `program`; the team is the program's linear_team",
                        )],
                    )
                    .map_err(Error::Program)?;
                }
            }
            let file: ScopeFile = serde_json::from_value(scope)?;
            let program = crate::program_registry::resolve(programs, &file.program)
                .map_err(|error| Error::Program(error.to_string()))?;
            config.scopes.push(ScopeConfig::resolve(file, &program)?);
        }
        config.validate()?;
        Ok(config)
    }
    /// Rejects unbounded state, unsafe label values and ambiguous monitored identities.
    #[implements(
        "FR-033-AC-12",
        "FR-033-AC-18",
        "FR-033-AC-19",
        "FR-065-AC-13",
        "FR-065-AC-14"
    )]
    pub fn validate(&self) -> Result<(), Error> {
        if self.version != 1 {
            return Err(Error::Invalid("version must be one"));
        }
        if self.max_series == Some(0) {
            return Err(Error::Invalid("max_series must be at least one"));
        }
        if self.cost_only() {
            if self.session_cost.is_none() || self.programs.is_empty() {
                return Err(Error::Invalid(
                    "set scopes, or session_cost with programs for cost-only mode",
                ));
            }
            let unique: BTreeSet<&String> = self.programs.iter().collect();
            if unique.len() != self.programs.len() {
                return Err(Error::Invalid("programs must not repeat a program"));
            }
        } else if !self.programs.is_empty() {
            return Err(Error::Invalid(
                "programs is for cost-only mode; each scope names its own program",
            ));
        } else if self.state_path.as_os_str().is_empty() {
            return Err(Error::Invalid("state_path is required with scopes"));
        }
        if !(1024 * 1024..=64 * 1024 * 1024).contains(&self.max_bytes)
            || self.retention_seconds == 0
            || self.retention_seconds > 604800
            || !(10..=300).contains(&self.activity_interval_seconds)
            || !(60..=3600).contains(&self.tracker_interval_seconds)
            || !(3600..=86400).contains(&self.github_interval_seconds)
            || self.fleet_tick_interval_seconds == 0
        {
            return Err(Error::Invalid(
                "invalid retention, storage budget or polling interval",
            ));
        }
        const _: () = assert!(crate::session_cost::MIN_RETENTION_SECS == 1_209_600);
        if let Some(session_cost) = &self.session_cost
            && session_cost.validate().is_err()
        {
            return Err(Error::Invalid(
                "session_cost.retention_seconds is below the minimum of 1209600 (14 days)",
            ));
        }
        let mut keys = BTreeSet::new();
        for scope in &self.scopes {
            for id in [&scope.team_id, &scope.scope_id] {
                if id.is_empty()
                    || id.len() > 64
                    || !id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
                {
                    return Err(Error::Invalid(
                        "team/scope IDs must be 1..64 ASCII letters, digits, underscore or hyphen",
                    ));
                }
            }
            if !keys.insert(scope.key())
                || scope.leads.is_empty()
                || scope.leads.len() > 32
                || scope.herdr_teams.len() > 16
            {
                return Err(Error::Invalid(
                    "duplicate scope or missing/unbounded leads/workspaces",
                ));
            }
            if scope
                .leads
                .iter()
                .any(|a| a.split(':').count() != 3 || a.split(':').any(str::is_empty))
            {
                return Err(Error::Invalid(
                    "lead identities require server:workspace:tab",
                ));
            }
            let s = &scope.selectors;
            if s.team.is_none()
                && s.projects.is_empty()
                && s.initiatives.is_empty()
                && s.tickets.is_empty()
            {
                return Err(Error::Invalid(
                    "empty scope must not select the entire workspace",
                ));
            }
        }
        Ok(())
    }
}
