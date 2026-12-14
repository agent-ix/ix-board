// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The retro configuration file and the `--window` duration (FR-024).

use std::path::{Path, PathBuf};

use ix_trace_rs::implements;
use serde::{Deserialize, Serialize};
use thiserror::Error as ThisError;

/// Fields every configuration must carry.
const REQUIRED_FIELDS: [&str; 2] = ["program", "gate_tickets"];

/// Default window when `--window` is absent.
pub const DEFAULT_WINDOW: &str = "24h";

/// Failures loading the configuration or parsing the window.
#[derive(Debug, ThisError)]
pub enum ConfigError {
    /// The file could not be read.
    #[error("retro config {path}: cannot read: {source}")]
    Read {
        /// Configuration path.
        path: PathBuf,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// The file is not valid JSON or has a field of the wrong shape.
    #[error("retro config {path}: invalid: {message}")]
    Invalid {
        /// Configuration path.
        path: PathBuf,
        /// Decoder message.
        message: String,
    },
    /// A required field is absent.
    #[error("retro config {path}: required field `{field}` is missing")]
    MissingField {
        /// Configuration path.
        path: PathBuf,
        /// Missing field name.
        field: &'static str,
    },
    /// A field holds a value the command cannot use.
    #[error("retro config {path}: field `{field}`: {message}")]
    BadValue {
        /// Configuration path.
        path: PathBuf,
        /// Field name.
        field: &'static str,
        /// What is wrong.
        message: String,
    },
    /// A key the program registry replaced is present.
    #[error("retro config {path}: {message}")]
    Moved {
        /// Configuration path.
        path: PathBuf,
        /// The key and the place that replaced it.
        message: String,
    },
    /// The configured program cannot be resolved from the program registry.
    #[error("retro config {path}: program: {message}")]
    Program {
        /// Configuration path.
        path: PathBuf,
        /// Registry message.
        message: String,
    },
    /// The `--window` text is not a duration.
    #[error("window {0:?} must be a positive whole number followed by s, m, h or d")]
    Window(String),
}

/// `pr_idle_hours`, `pr_oversize_lines` and `in_progress_stale_hours`.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Thresholds {
    /// Hours without update after which an open pull request is idle.
    pub pr_idle_hours: Option<u64>,
    /// Added plus deleted lines above which a pull request is oversize.
    pub pr_oversize_lines: Option<u64>,
    /// Hours without a state change or pull-request update after which a started issue is stale.
    pub in_progress_stale_hours: Option<u64>,
}

/// Repository and branch whose check-runs define main status.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MainCheck {
    /// `owner/name`.
    pub repo: String,
    /// Branch name.
    pub branch: String,
}

/// Keys the program registry replaced, with the program field that replaced each.
const MOVED: [(&str, &str); 6] = [
    (
        "team",
        "set `program`; the store directory is the program name",
    ),
    (
        "linear_teams",
        "set `program`; the Linear team is the program's linear_team",
    ),
    (
        "projects",
        "set `program`; the projects are the program's [scope] refs",
    ),
    (
        "repos",
        "set `program`; the repositories are the program's repos",
    ),
    (
        "herdr_teams",
        "set `program`; the Herdr workspace is the program's herdr_workspace",
    ),
    (
        "relay_leads",
        "set `program`; the leads are the program's coordinator, orchestrator and planner",
    ),
];

/// The retro configuration file: the program name and retro's own settings (FR-024).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RetroFile {
    program: String,
    #[serde(default)]
    department: Option<super::department::Config>,
    gate_tickets: Vec<String>,
    #[serde(default)]
    thresholds: Thresholds,
    #[serde(default)]
    main_check: Option<MainCheck>,
    #[serde(default)]
    local_paths: Vec<PathBuf>,
    #[serde(default)]
    slot_process: Option<String>,
    #[serde(default)]
    orphan_slot_hours: Option<u64>,
    #[serde(default)]
    gate_log: Option<PathBuf>,
    #[serde(default)]
    message_stale_minutes: Option<u64>,
    #[serde(default)]
    decision_label: Option<String>,
    #[serde(default)]
    baseline_taken_at: Option<String>,
    #[serde(default)]
    review_round_limit: Option<u64>,
    #[serde(default)]
    cost: Option<super::cost::CostFile>,
}

/// The resolved retro configuration: the file's own settings plus the program's team, projects,
/// repositories, Herdr workspace and leads from the program registry (FR-024).
#[derive(Clone, Debug, Serialize)]
pub struct RetroConfig {
    /// Optional versioned department evidence and assessment configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub department: Option<super::department::Config>,
    /// Store directory name: the program name in lower case.
    pub team: String,
    /// The program's Linear team key, whose open issues count toward scope metrics.
    pub linear_teams: Vec<String>,
    /// The program's Linear project names, whose issues count toward progress metrics.
    pub projects: Vec<String>,
    /// Issue identifiers whose transitive blockers define the path.
    pub gate_tickets: Vec<String>,
    /// The program's `owner/name` repositories, whose pull requests belong to the team.
    pub repos: Vec<String>,
    /// The program's Herdr workspace, read for utilization metrics.
    pub herdr_teams: Vec<String>,
    /// Metric thresholds.
    pub thresholds: Thresholds,
    /// Optional main-branch check configuration.
    pub main_check: Option<MainCheck>,
    /// Optional directories read for prunable worktrees and disk bytes.
    pub local_paths: Vec<PathBuf>,
    /// Optional process-name substring identifying build-slot wrappers.
    pub slot_process: Option<String>,
    /// Age in hours after which an orphaned slot wrapper counts.
    pub orphan_slot_hours: Option<u64>,
    /// Optional path to the gate log JSONL.
    pub gate_log: Option<PathBuf>,
    /// The program's role addresses, read for undelivered messages.
    pub relay_leads: Vec<String>,
    /// Minutes after which a pending relay message is stale.
    pub message_stale_minutes: Option<u64>,
    /// Optional Linear label marking issues that wait on an owner decision.
    pub decision_label: Option<String>,
    /// Optional UTC time naming the baseline record.
    pub baseline_taken_at: Option<String>,
    /// Optional reviewer-round policy limit for additive churn metrics.
    pub review_round_limit: Option<u64>,
    /// Usage range and price table of the `cost` family.
    pub cost: super::cost::CostSettings,
}

impl RetroConfig {
    /// Reads the configuration file and resolves its program from the relay.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        Self::load_with(path, || {
            crate::program_registry::Programs::load().map_err(|error| error.to_string())
        })
    }

    /// Reads the configuration file and resolves its program from `programs`.
    pub fn load_from(
        path: &Path,
        programs: &crate::program_registry::Programs,
    ) -> Result<Self, ConfigError> {
        Self::load_with(path, || Ok(programs.clone()))
    }

    /// Validates the file first, so a file error never depends on the relay.
    #[implements("FR-024-AC-17", "FR-024-AC-26")]
    fn load_with(
        path: &Path,
        programs: impl FnOnce() -> Result<crate::program_registry::Programs, String>,
    ) -> Result<Self, ConfigError> {
        let program_error = |message: String| ConfigError::Program {
            path: path.to_owned(),
            message,
        };
        let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.to_owned(),
            source,
        })?;
        let file = RetroFile::parse(path, &text)?;
        let programs = programs().map_err(program_error)?;
        let program = crate::program_registry::resolve(&programs, &file.program)
            .map_err(|error| program_error(error.to_string()))?;
        Self::resolve(path, file, &program)
    }

    /// Validates configuration text read from `path` against its already resolved program.
    #[implements("FR-024-AC-26")]
    pub fn parse(
        path: &Path,
        text: &str,
        program: &crate::program_registry::ProgramDefinition,
    ) -> Result<Self, ConfigError> {
        Self::resolve(path, RetroFile::parse(path, text)?, program)
    }

    #[implements("FR-024-AC-26")]
    fn resolve(
        path: &Path,
        file: RetroFile,
        program: &crate::program_registry::ProgramDefinition,
    ) -> Result<Self, ConfigError> {
        if !file.program.eq_ignore_ascii_case(program.name()) {
            return Err(ConfigError::BadValue {
                path: path.to_owned(),
                field: "program",
                message: format!("names {:?}, not {:?}", file.program, program.name()),
            });
        }
        let mut config = Self::for_program(program).map_err(|error| ConfigError::Program {
            path: path.to_owned(),
            message: error.to_string(),
        })?;
        config.department = file.department;
        config.gate_tickets = file.gate_tickets;
        config.thresholds = file.thresholds;
        config.main_check = file.main_check;
        config.local_paths = file.local_paths;
        config.slot_process = file.slot_process;
        config.orphan_slot_hours = file.orphan_slot_hours;
        config.message_stale_minutes = file.message_stale_minutes;
        config.decision_label = file.decision_label;
        config.baseline_taken_at = file.baseline_taken_at;
        config.review_round_limit = file.review_round_limit;
        config.cost = super::cost::CostSettings::from_file(file.cost).map_err(|error| {
            ConfigError::BadValue {
                path: path.to_owned(),
                field: "cost",
                message: error.to_string(),
            }
        })?;
        if let Some(gate_log) = file.gate_log {
            config.gate_log = Some(gate_log);
        }
        if let Some(baseline) = &config.baseline_taken_at
            && crate::drift::timestamp_epoch(baseline).is_err()
        {
            return Err(ConfigError::BadValue {
                path: path.to_owned(),
                field: "baseline_taken_at",
                message: format!("{baseline:?} is not a UTC timestamp"),
            });
        }
        config.validate_department()?;
        Ok(config)
    }

    /// Configuration of a program with no retro file, used by `retro snapshot --program`.
    ///
    /// # Errors
    ///
    /// The program does not set `linear_team`.
    #[implements("FR-024-AC-24", "FR-024-AC-26")]
    pub fn for_program(
        program: &crate::program_registry::ProgramDefinition,
    ) -> Result<Self, crate::program_registry::RegistryError> {
        let team = program.name().to_lowercase();
        Ok(Self {
            department: None,
            linear_teams: vec![program.linear_team("retro")?.to_owned()],
            projects: program.scope_selectors(),
            gate_tickets: Vec::new(),
            repos: program.repositories(),
            herdr_teams: vec![program.herdr_workspace().to_owned()],
            thresholds: Thresholds::default(),
            main_check: None,
            local_paths: Vec::new(),
            slot_process: None,
            orphan_slot_hours: None,
            gate_log: Some(retro_home().join(&team).join("gate.jsonl")),
            relay_leads: program.leads(),
            message_stale_minutes: None,
            decision_label: None,
            baseline_taken_at: None,
            review_round_limit: None,
            cost: super::cost::CostSettings::default(),
            team,
        })
    }

    /// Validates department configuration before any source or store operation.
    pub fn validate_department(&self) -> Result<(), ConfigError> {
        if let Some(department) = &self.department {
            department
                .validate()
                .map_err(|message| ConfigError::BadValue {
                    path: PathBuf::from("<department>"),
                    field: "department",
                    message,
                })?;
        }
        Ok(())
    }
}

impl RetroFile {
    /// Parses the file, naming the file and field of every refusal.
    #[implements("FR-024-AC-17", "FR-024-AC-26")]
    fn parse(path: &Path, text: &str) -> Result<Self, ConfigError> {
        let invalid = |message: String| ConfigError::Invalid {
            path: path.to_owned(),
            message,
        };
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|error| invalid(error.to_string()))?;
        let object = value
            .as_object()
            .ok_or_else(|| invalid("expected a JSON object".to_owned()))?;
        crate::program_registry::refuse_moved(object.keys().map(String::as_str), "", &MOVED)
            .map_err(|message| ConfigError::Moved {
                path: path.to_owned(),
                message,
            })?;
        for field in REQUIRED_FIELDS {
            if object.get(field).is_none_or(serde_json::Value::is_null) {
                return Err(ConfigError::MissingField {
                    path: path.to_owned(),
                    field,
                });
            }
        }
        if let Some(policies) = value
            .get("department")
            .and_then(|d| d.get("policies"))
            .and_then(serde_json::Value::as_array)
        {
            for policy in policies {
                for (field, variants) in [
                    ("comparator", &["gt", "gte", "lt", "lte"][..]),
                    ("statistic", &["value", "count", "median", "p90"][..]),
                    (
                        "basis",
                        &["current", "since_previous", "since_baseline"][..],
                    ),
                    ("key_reduction", &["worst_severity"][..]),
                ] {
                    if let Some(selected) = policy.get(field).filter(|v| !v.is_null())
                        && !selected.as_str().is_some_and(|s| variants.contains(&s))
                    {
                        return Err(invalid(format!(
                            "department.policies.{field}: invalid selection {selected}"
                        )));
                    }
                }
            }
        }
        let file: Self =
            serde_json::from_value(value).map_err(|error| invalid(error.to_string()))?;
        if file.program.trim().is_empty() {
            return Err(ConfigError::BadValue {
                path: path.to_owned(),
                field: "program",
                message: "must not be empty".to_owned(),
            });
        }
        Ok(file)
    }
}

fn retro_home() -> PathBuf {
    std::env::var_os("TEAM_RETRO_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .or_else(|| std::env::var_os("USERPROFILE"))
                .map(PathBuf::from)
                .map(|home| home.join(".local").join("state").join("team-retro"))
        })
        .unwrap_or_else(|| PathBuf::from(".local/state/team-retro"))
}

/// Parses `90s`, `20m`, `4h` or `2d` into seconds.
pub fn parse_window(text: &str) -> Result<u64, ConfigError> {
    let bad = || ConfigError::Window(text.to_owned());
    let text = text.trim();
    let split = text.find(|c: char| !c.is_ascii_digit()).ok_or_else(bad)?;
    let (digits, unit) = text.split_at(split);
    let count: u64 = digits.parse().map_err(|_| bad())?;
    let scale = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86_400,
        _ => return Err(bad()),
    };
    match count.checked_mul(scale) {
        Some(0) | None => Err(bad()),
        Some(seconds) => Ok(seconds),
    }
}

/// Renders seconds in the largest exact unit, the form stored in `window`.
pub fn format_window(seconds: u64) -> String {
    for (scale, unit) in [(86_400, "d"), (3600, "h"), (60, "m")] {
        if seconds.is_multiple_of(scale) {
            return format!("{}{unit}", seconds / scale);
        }
    }
    format!("{seconds}s")
}
